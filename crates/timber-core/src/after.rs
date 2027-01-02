//! An installation's newest report, read across its channel's chain, and
//! each channel an `after` makes moved to what the installations it comes
//! after last reported (a-channel-is-its-component-and-its-name,
//! an-environment-that-waits-converges-only-by-a-promotion,
//! status-reads-what-an-environment-runs-from-its-reports,
//! a-claim-counts-only-through-a-signer-the-policy-names,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head,
//! a-listed-signer-that-cannot-be-read-is-unreadable,
//! a-channels-head-is-read-from-its-chain;
//! a-pushed-machines-report-is-a-claim-beside-its-version).
//!
//! Each report an apply signs is recorded through the drive store before it is
//! attached beside its index (timber-records-a-report-before-it-attaches-it),
//! so the drive store holds every report of an installation. Reading them
//! ([`kept_reports`]) and counting them ([`newest_of`]) are apart, so the
//! policy's move and apply read them from the drive store's source alone ([`newest`],
//! [`acted_reports`]) and status reads them as last read included, each
//! counting alike. A report counts only through a signer the policy lets
//! claim one of that installation ([`reporters`],
//! a-claim-counts-only-through-a-signer-the-policy-names,
//! a-report-signer-that-names-installations-counts-only-for-them), and the newest
//! is the one whose apply came last by the moment it names, never by the
//! time the target says it converged, which is the machine's clock.
//! Reports are told newest first and none older than the first that
//! counts is told. Reading writes nothing.
//!
//! A channel an `after` makes whose installation names no soak time moves
//! only where every installation it comes after last reported one index,
//! and then by the policy's move, `timber follow` with no version, the one
//! move every move makes: the host's signer one of its promoters, its
//! policy judged as every check judges, each soak its policy requires as a
//! soak on a move forward, on which it waits, and as a report of its
//! installation on a move back ([`check::for_cause`]), the claim naming
//! `ci` and the reports it moved on, the drive store appended before the
//! store is written (a-channel-move-is-signed-by-whoever-makes-it,
//! an-after-channel-moves-only-to-what-every-environment-last-reported,
//! a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head).
//!
//! The same run moves each auto channel bound to another that comes after
//! no installation, or that an `after` makes whose installation names a
//! soak time, on its requirements, after the channel it is bound to where
//! that one moves too
//! (stable-moves-once-every-requirement-of-its-policy-holds,
//! a-soak-counts-the-versions-after-it). An `after`'s channel first
//! follows its installations back at once, where every one last reported
//! one index older than its head, on their reports, judged with no soak,
//! since a soak gates only a move forward ([`check::for_cause`]).
//! Otherwise the versions its bound channel's chain moved to that are
//! newer, by semantic version, than its head, or each of them where its
//! head does not count, are judged newest first, as of the act's moment,
//! and it moves to the first whose every requirement
//! holds, naming as its cause the bound channel's promotion to it and each
//! claim that met a requirement of its own, in the policy's order, a soak
//! by the report that started it and a check by its signed result, so a
//! channel that requires checks alone moves with no person's act. A
//! check's results the landing answers as last fetched make the channel
//! unreadable, since a copy proves no absence. Where none holds it waits on the
//! newest, naming the first requirement that version wants, recording
//! nothing; where none is newer it is there already; and where it holds
//! none and its bound channel's chain holds none it is not answered.
//! Which channels an `after` makes is learned through the policy seam
//! alone, its channels answer (a-channel-is-its-component-and-its-name).
//! Nothing here starts on its own, and an apply moves no channel: a
//! host that signs as one of a channel's promoters runs the move as a step of
//! its own
//! (the-core-starts-nothing-after-an-offer-or-a-landing).

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    Act, Asker, Audience, Branch, Cause, ChannelId, Claim, ClaimKind, ComponentName,
    DeclaredChannel, DeclaredInstallation, Digest, DriveStore, Envelope, InstallationName, Moved,
    NamedSigner, Promotion, Required, Seam, SeamError, SeamResult, Seams, SignerId, Source,
    UnknownKey, Why,
};

use crate::check::{self, Asked, Chained, Gathered, Subject};
use crate::machines;
use crate::moves::Counting;
use crate::names;
use crate::promotion::{head_counts, held, moved, timed, Asking, HeadCounts, Move, Moving, Wants};
use crate::release::{judged_at, newest_known, MOVE};
use crate::{
    acted_reports, answer_json, chosen, declared, policy_at, policy_channels_at, recorded, tell,
    Governed, History, Landed, Promoted, Refusing, ReportClaim, Reported, Reports, VersionsOf,
    BOUND,
};

/// An installation's newest report: the digest of the claim's envelope
/// and what it reports.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Newest {
    pub claim: Digest,
    #[serde(serialize_with = "one_report")]
    pub report: Reported,
}

/// A report as an answer shows it: the claim's body with its moment `at` as
/// text in UTC under `reported_at` in its place.
fn one_report<S: Serializer>(report: &Reported, serializer: S) -> Result<S::Ok, S::Error> {
    timed(json!(report), "reported_at", report.at).serialize(serializer)
}

/// An installation's newest report and the signer the policy names that
/// made it, which counted it
/// (a-claim-counts-only-through-a-signer-the-policy-names); and, where
/// that signer is every machine of a pinned domain, the machine whose
/// key made it, none for any other signer
/// (a-policy-signer-names-every-machine-of-its-domain-for-reports,
/// who-signed-is-read-from-the-key).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Counted {
    pub newest: Newest,
    pub signer: SignerId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machine: Option<CountedMachine>,
}

/// The machine of a pinned trust domain whose key made a counted report:
/// its name and its id, the leaf of its first key event (`principal`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CountedMachine {
    pub name: String,
    pub id: Digest,
}

/// The report claims of `installation` of `component` attached to each
/// of `indexes`, each index asked of `claims_of` once, in the order
/// given, which is the order the chain first moved to it, and each
/// index's claims in the order it answers them; read by body and not
/// yet counted (a-channel-moves-only-from-the-version-it-is-at,
/// a-channels-head-is-read-from-its-chain). What `claims_of` answers in
/// place of an index's claims is the answer, the first in that order.
pub fn reports(
    claims_of: &mut dyn FnMut(&Digest) -> SeamResult<Vec<Envelope>>,
    indexes: &[Digest],
    installation: &InstallationName,
    component: &ComponentName,
) -> SeamResult<Reports> {
    let mut asked: Vec<&Digest> = Vec::new();
    let mut attached = Vec::new();
    for index in indexes {
        if asked.contains(&index) {
            continue;
        }
        asked.push(index);
        for envelope in claims_of(index)? {
            let Some(report) = Claim::from_envelope(&envelope)
                .as_ref()
                .and_then(Reported::of)
                .filter(|r| r.installation == *installation && r.component == *component)
            else {
                continue;
            };
            attached.push(ReportClaim {
                index: index.clone(),
                envelope,
                report,
            });
        }
    }
    Ok(Reports {
        installation: installation.clone(),
        component: component.clone(),
        attached,
    })
}

/// Of `reports`, the newest that counts through those of `reporters` that
/// may claim a report of their installation, the others never asked, so a
/// listing this host cannot read for another installation leaves this one's
/// answer readable
/// (a-report-signer-that-names-installations-counts-only-for-them): taken
/// latest `at` first, the later in chain order where two name one
/// moment, each told until one counts, and none older than it told
/// (a-claim-counts-only-through-a-signer-the-policy-names,
/// a-listed-signer-that-cannot-be-read-is-unreadable). A report whose
/// signer cannot be told before one counts makes the answer unreadable
/// naming it, with what could not be read, since it may be the newest.
/// Absent naming the installation where none counts, saying so where the
/// policy lets no signer claim a report, or none claim one of that
/// installation (absent-refused-and-unreadable-are-three-answers).
///
/// `machine` is the machine the roster gives the installation, none
/// where no roster gives it one. Where it is some, each signer of every
/// machine among `reporters` is told in its place by the listings of that
/// machine's standing keys, read from the host's copy of the pinned
/// domain's ledger before any report is told ([`machines::listings`]),
/// and a report counted through one names the machine. Where it is none,
/// a report counts through no signer of every machine and no ledger is
/// read; where those are the only reporters, the answer is absent naming
/// the installation, saying no roster gives it a machine (126,
/// a-policy-signer-names-every-machine-of-its-domain-for-reports).
pub fn newest_of(
    seams: &Seams,
    reporters: &[NamedSigner],
    reports: &Reports,
    machine: Option<&Digest>,
) -> SeamResult<Counted> {
    let (installation, component) = (&reports.installation, &reports.component);
    let what = format!("a counted report of installation {installation} of {component}");
    let counting: Vec<NamedSigner> = reporters
        .iter()
        .filter(|s| s.may_report(component, installation))
        .cloned()
        .collect();
    let listed = match machine {
        Some(machine) => {
            let mut listed = Vec::new();
            for reporter in &counting {
                if reporter.names_every_machine() {
                    listed.extend(machines::listings(seams, reporter, machine)?);
                } else {
                    listed.push(reporter.clone());
                }
            }
            listed
        }
        None if !counting.is_empty() && counting.iter().all(NamedSigner::names_every_machine) => {
            return Err(SeamError::absent(
                &Source::new(Seam::Store, BOUND),
                format!(
                    "{what}: the policy lets only signers of every machine claim a report, and no roster gives {installation} a machine"
                ),
            ));
        }
        None => counting.clone(),
    };
    let mut newest_first: Vec<(usize, &ReportClaim)> =
        reports.attached.iter().enumerate().collect();
    newest_first.sort_by(|(i, a), (j, b)| (b.report.at, j).cmp(&(a.report.at, i)));
    let own = names::own(seams);
    let read_for = names::ReadFor {
        repository: &own,
        component: Some(component),
    };
    for (_, attached) in newest_first {
        let told = tell(
            &seams.signers,
            &listed,
            &attached.index,
            &attached.envelope,
            Some(ClaimKind::Report),
        )
        .map_err(|not| untold(reports, attached, not))?;
        // One of another repository is passed over for an older one of this
        // (each-claim-that-timber-signs-names-its-repository-and-its-component).
        let told = names::hold(told, &attached.envelope, &read_for)?;
        if told.counts {
            let signer = told.made_by.expect("a counted claim names who made it");
            let machine = listed
                .iter()
                .filter(|listing| listing.id == signer)
                .find_map(|listing| listing.machines.as_ref()?.machine.as_ref())
                .map(|machine| CountedMachine {
                    name: machine.name.clone(),
                    id: machine.id.clone(),
                });
            return Ok(Counted {
                newest: Newest {
                    claim: told.envelope,
                    report: attached.report.clone(),
                },
                signer,
                machine,
            });
        }
    }
    Err(SeamError::absent(
        &Source::new(Seam::Store, BOUND),
        if !counting.is_empty() {
            what
        } else if reporters
            .iter()
            .any(|s| s.kinds.contains(&ClaimKind::Report))
        {
            format!("{what}: the policy lets no signer claim a report of it")
        } else {
            format!("{what}: the policy lets no signer claim a report")
        },
    ))
}

/// What a signer answered in place of telling `attached`, unreadable
/// naming the report, with the signer's source and words
/// (a-listed-signer-that-cannot-be-read-is-unreadable).
fn untold(reports: &Reports, attached: &ReportClaim, not: SeamError) -> SeamError {
    let what = format!(
        "the report {} of installation {} of {} on {}",
        attached.envelope.digest(),
        reports.installation,
        reports.component,
        attached.index
    );
    match not {
        SeamError::Unreadable(u) => {
            SeamError::unreadable(&u.source, format!("{what}: {}", u.what), u.said)
        }
        other => SeamError::unreadable(other.source(), what, Some(other.to_string())),
    }
}

/// The signers the policy at `landed` lets claim a report, read from the
/// signers its answer for a layout carries, each with what it may claim,
/// the one answer that lists every signer the policy names; none where it
/// declares no policy for a layout
/// (a-claim-counts-only-through-a-signer-the-policy-names). Apply, the
/// policy's move on reports and status count an installation's reports
/// through those of them that count for it alike ([`newest_of`])
/// (a-pushed-machines-report-is-a-claim-beside-its-version).
pub fn reporters(seams: &Seams, landed: &Landed) -> SeamResult<Vec<NamedSigner>> {
    let signers = match policy_at(seams.policy.as_ref(), landed, &Audience::Layout) {
        Ok(Required::Layout { signers, .. }) => signers,
        Ok(_) | Err(SeamError::Absent(_)) => Vec::new(),
        Err(not) => return Err(not),
    };
    Ok(signers
        .into_iter()
        .filter(|s| s.kinds.contains(&ClaimKind::Report))
        .collect())
}

/// The policy's move's and apply's newest report of `installation` of `component`:
/// of the reports the drive store holds of it, read from its source
/// ([`acted_reports`]), the newest that counts through `reporters`
/// ([`newest_of`]), `machine` the machine the roster gives the
/// installation, none where none does
/// (nothing-acts-on-a-chain-read-as-last-read,
/// timbers-records-are-events-of-its-store-for-each-drive).
pub fn newest(
    seams: &Seams,
    installation: &InstallationName,
    component: &ComponentName,
    reporters: &[NamedSigner],
    machine: Option<&Digest>,
) -> SeamResult<Counted> {
    let reports = acted_reports(
        &Chained(seams.drive_store.as_ref()),
        installation,
        component,
    )?;
    newest_of(seams, reporters, &reports, machine)
}

/// What the policy's move on reports is asked: the one component named or
/// the only one declared
/// (a-version-belongs-to-a-declared-component,
/// a-channel-is-its-component-and-its-name), the branch whose landed
/// head holds the policy, the identity of the host running it, which
/// signs each move as one of its channel's promoters and is recorded as who asked
/// (a-channel-move-is-signed-by-whoever-makes-it), and the moment of the
/// act, in seconds since the Unix epoch, so the core reads no clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FollowAsk {
    pub branch: Branch,
    pub component: Option<ComponentName>,
    pub signer: SignerId,
    pub at: u64,
}

/// What a channel an `after` makes, or one the policy's move moves on its
/// requirements, came to (absent-refused-and-unreadable-are-three-answers).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "after", rename_all = "snake_case")]
pub enum After {
    /// Every installation it comes after last reported one index, and the
    /// channel moved to it or was there already, as a promotion answers
    /// (a-channel-is-its-component-and-its-name).
    Promoted(Promoted),
    /// Not every installation it comes after last reported one index, or
    /// one's newest report could not be found: each named, in `after`'s
    /// order, with its newest report or the answer given in its place;
    /// nothing was signed or appended
    /// (absent-refused-and-unreadable-are-three-answers).
    Held {
        #[serde(serialize_with = "each_report")]
        reports: Vec<(InstallationName, SeamResult<Newest>)>,
    },
    /// The version judged wants a requirement that may yet hold: named,
    /// with the version, for a soak the time it ran, and for checks each
    /// one not met; nothing was signed, appended or recorded (57).
    Waits {
        #[serde(flatten)]
        waits: timber_seams::Waits,
        /// Each key that a policy below the head was read without.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        unknown_keys: Vec<UnknownKey>,
    },
}

/// The channels an `after` makes, in the order the channels answer lists
/// them, each answered on its own: a refusal of one leaves the moves of the others standing
/// (a-channel-moves-only-from-the-version-it-is-at).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Follows {
    #[serde(serialize_with = "each_channel")]
    pub channels: Vec<(ChannelId, SeamResult<After>)>,
}

/// Each installation's newest report in the one form, naming it.
fn each_report<S: Serializer>(
    reports: &[(InstallationName, SeamResult<Newest>)],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let answers: Vec<Value> = reports
        .iter()
        .map(|(installation, answer)| {
            let mut value = answer_json(answer);
            value["installation"] = json!(installation);
            value
        })
        .collect();
    answers.serialize(serializer)
}

/// Each channel's answer in the one form, naming its channel with its
/// component (a-channel-is-its-component-and-its-name), as the policy's
/// move on a publish names each channel it moves.
fn each_channel<S: Serializer>(
    channels: &[(ChannelId, SeamResult<After>)],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let answers: Vec<Value> = channels
        .iter()
        .map(|(channel, answer)| {
            let mut value = answer_json(answer);
            value["channel"] = json!(channel);
            value
        })
        .collect();
    answers.serialize(serializer)
}

/// Each channel in force at the branch's landed head that an `after`
/// makes, of the component `ask` names, moved to what the installations
/// it comes after last reported, in this order: the newest report of
/// each, the channel held where any is absent or unreadable or they name
/// two indexes, and otherwise moved to the one index by the one move
/// every move makes ([`moved`]), the policy's, naming `ci` and the
/// reports' digests as its cause, the host's signer recorded as who
/// asked, whatever approvers the channel names
/// (a-channel-move-is-signed-by-whoever-makes-it,
/// a-channel-is-its-component-and-its-name,
/// an-after-channel-moves-only-to-what-every-environment-last-reported).
/// A channel there already appends nothing, so a run with nothing new
/// appends nothing. A host whose signer is none of a channel's promoters
/// is refused for that channel naming both, and reads none of its
/// reports (offering-is-never-trusting). An empty list where no channel
/// an `after` makes is in force. A refusal of the whole act, the branch's
/// head not landed or several components and none named, is recorded as
/// a refusal of the act `promote` naming the branch and its head, and no
/// channel ([`recorded`];
/// timbers-records-are-events-of-its-store-for-each-drive).
pub fn follow(seams: &Seams, history: &History, ask: &FollowAsk) -> SeamResult<Follows> {
    let newest = newest_known(seams, history, &ask.branch, &MOVE);
    follow_at(seams, history, ask, newest.map(|known| known.landed))
}

/// [`follow`] under the policy at `head`, which the caller read as the newest
/// landing of the branch: a publish of a branch ([`crate::release`]), and one
/// who says as of when it is known ([`crate::release::newest_known`]).
pub fn follow_at(
    seams: &Seams,
    history: &History,
    ask: &FollowAsk,
    head: SeamResult<Landed>,
) -> SeamResult<Follows> {
    let mut refusing = Refusing {
        branch: Some(ask.branch.clone()),
        revision: judged_at(&head, history, &ask.branch),
        component: ask.component.clone(),
        ..Refusing::of(Act::Promote, ask.at)
    };
    let answer = head.and_then(|head| reports_followed(seams, history, ask, head, &mut refusing));
    recorded(seams, answer, refusing)
}

/// The move on reports `ask` names, under the policy at `at_head`, its refusals of
/// the whole act unrecorded, `refusing` naming the component it resolved; each
/// channel's refusal recorded on its own.
fn reports_followed(
    seams: &Seams,
    history: &History,
    ask: &FollowAsk,
    at_head: Landed,
    refusing: &mut Refusing,
) -> SeamResult<Follows> {
    // The head, landed
    // (the-policy-is-read-from-a-landed-revision), the component it
    // declares (a-version-belongs-to-a-declared-component), and the
    // channels in force of it that an `after` makes, of another branch than
    // the default one its own alone, and of that one none that a pattern makes
    // (a-channel-is-its-component-and-its-name).
    let declared = declared(seams.policy.as_ref(), &at_head)?;
    let component = chosen(&declared, ask.component.as_ref(), at_head.revision())?;
    refusing.component = Some(component.name.clone());
    let governed = Governed::of(seams, at_head.branch())?;
    let channels = policy_channels_at(seams.policy.as_ref(), &at_head)?;
    let mut left: Vec<DeclaredChannel> = governed
        .moved_by_the_policy(channels)
        .into_iter()
        .filter(|c| c.channel.component_name() == component.name)
        .filter(|c| c.moves_on_reports() || c.moves_on_requirements())
        .collect();
    if left.is_empty() {
        return Ok(Follows { channels: vec![] });
    }
    // Each after the channel it is bound to where that one moves too, in
    // the channels answer's order otherwise; a cycle, which the profile
    // refuses and a fake may script, in the answer's order.
    let mut after = Vec::with_capacity(left.len());
    while !left.is_empty() {
        let waits = |c: &DeclaredChannel| {
            c.bound_channel()
                .is_some_and(|to| left.iter().any(|other| other.channel == to))
        };
        let next = left.iter().position(|c| !waits(c)).unwrap_or(0);
        after.push(left.remove(next));
    }

    // The installations the policy declares at the head, each one's channel
    // the chain its reports are read across
    // (a-channel-moves-only-from-the-version-it-is-at), and the signers
    // the policy lets claim a report, which they count through
    // (a-claim-counts-only-through-a-signer-the-policy-names); what stops
    // reading either is each report's answer.
    let installations = governed.installations(seams.policy.as_ref(), &at_head);
    let reporters = reporters(seams, &at_head);

    // 2 to 4: each channel on its own
    // (a-channel-moves-only-from-the-version-it-is-at).
    // A refused move is recorded through the drive store as a refusal of the
    // act `promote`, naming the revision the policy was read at
    // (timbers-records-are-events-of-its-store-for-each-drive).
    let following = Following {
        ask,
        at_head: &at_head,
        component,
        installations: &installations,
        reporters: &reporters,
    };
    let channels = after
        .iter()
        .filter_map(|listed| {
            let mut refusing = Refusing {
                branch: Some(ask.branch.clone()),
                revision: Some(at_head.revision().clone()),
                component: Some(component.name.clone()),
                channel: Some(listed.channel.name.clone()),
                ..Refusing::of(Act::Promote, ask.at)
            };
            let moved = if listed.moves_on_requirements() {
                match on_requirements(seams, history, &following, listed, &mut refusing) {
                    Ok(None) => return None,
                    Ok(Some(after)) => Ok(after),
                    Err(not) => Err(not),
                }
            } else {
                one(
                    seams,
                    history,
                    &following,
                    listed,
                    &listed.after,
                    &mut refusing,
                )
            };
            let moved = recorded(seams, moved, refusing);
            Some((listed.channel.clone(), moved))
        })
        .collect();
    Ok(Follows { channels })
}

/// The policy of `channel` at the landed head, absent naming the head
/// where it declares none (the-policy-is-read-from-a-landed-revision).
fn channel_policy(seams: &Seams, at_head: &Landed, channel: &ChannelId) -> SeamResult<Required> {
    let head = at_head.revision();
    policy_at(
        seams.policy.as_ref(),
        at_head,
        &Audience::Channel(channel.clone()),
    )
    .map_err(|not| match not {
        SeamError::Absent(a) => SeamError::absent(&a.source, format!("{} at {head}", a.what)),
        other => other,
    })
}

/// Each promotion of `channel`'s chain, in order, with its envelope's
/// digest; none where the drive store holds none of it. A chain read as
/// last read serves, since a chain only grows (a-channels-head-is-read-from-its-chain).
pub(crate) fn promotions(
    drive_store: &dyn DriveStore,
    channel: &ChannelId,
) -> SeamResult<Vec<(Digest, Promotion)>> {
    let claims = match drive_store.chain(channel) {
        Ok(chain) => chain.claims,
        Err(SeamError::Absent(_)) => Vec::new(),
        Err(not) => return Err(not),
    };
    Ok(claims
        .iter()
        .filter_map(|envelope| {
            let claim = Claim::from_envelope(envelope)?;
            Some((envelope.digest(), Promotion::of(&claim)?))
        })
        .collect())
}

/// One auto channel bound to another moved on its requirements, as this
/// module says: the host's signer one of its promoters for a move on
/// requirements ([`check::may_sign`]); an `after`'s channel followed back
/// on its installations' reports where each last reported one index older
/// than its head; otherwise the newest version its bound channel held,
/// newer than its head where that counts, whose every requirement holds as
/// of the act's moment, moved to by the one move every move makes; waiting on the
/// newest where none holds, there already where none is newer, and not
/// answered, `None`, where it and its bound channel hold none.
fn on_requirements(
    seams: &Seams,
    history: &History,
    f: &Following<'_>,
    listed: &DeclaredChannel,
    refusing: &mut Refusing,
) -> SeamResult<Option<After>> {
    let channel = &listed.channel;
    let required = channel_policy(seams, f.at_head, channel)?;
    check::may_sign(
        listed,
        &required,
        &f.ask.signer,
        Asker::Ci,
        Some(&Cause::Requirements(vec![])),
    )?;
    let drive_store = seams.drive_store.as_ref();
    let head = promotions(drive_store, channel)?
        .pop()
        .map(|(_, promotion)| promotion.to);
    let policys_move = |to: &Moved, cause: &Cause, refusing: &mut Refusing| {
        refusing.version = Some(to.version.clone());
        refusing.index = Some(to.index.clone());
        Ok(
            match moved(
                seams,
                history,
                &Move {
                    branch: &f.ask.branch,
                    at_head: f.at_head,
                    component: f.component,
                    listed,
                    required: &required,
                    asked: Asking::Policy {
                        to,
                        cause,
                        signer: &f.ask.signer,
                    },
                    at: f.ask.at,
                },
                refusing,
            )? {
                Moving::Promoted(promoted) => Some(After::Promoted(promoted)),
                Moving::Wants(wants) => Some(wants.answered(channel, true)?),
            },
        )
    };

    // 1: an `after`'s channel follows its installations back at once, on
    // their reports, where each last reported one index older than its
    // head (a-soak-counts-the-versions-after-it).
    if let (false, Some(at)) = (listed.after.is_empty(), head.as_ref()) {
        let reports: Vec<SeamResult<Newest>> = listed
            .after
            .iter()
            .map(|installation| reported(seams, f, installation))
            .collect();
        if let Some(Ok(first)) = reports.first() {
            let one = reports.iter().all(|r| {
                r.as_ref()
                    .is_ok_and(|n| n.report.index == first.report.index)
            });
            let older =
                check::by_version(&first.report.version, &at.version) == std::cmp::Ordering::Less;
            if one && older {
                let back = Moved {
                    version: first.report.version.clone(),
                    index: first.report.index.clone(),
                };
                let cause = Cause::Reports(
                    reports
                        .iter()
                        .filter_map(|r| r.as_ref().ok().map(|n| n.claim.clone()))
                        .collect(),
                );
                return policys_move(&back, &cause, refusing);
            }
        }
    }

    // 2: the versions its bound channel's chain moved to, newer than its
    // head, each once by its newest promotion to it, newest first; and each
    // of them where the head does not count, since such a head says nothing
    // of where the channel is. One of another branch, which a person moved the
    // bound channel to, the policy takes no further
    // (each-bolt-moves-an-alpha-channel-of-its-own).
    let Some(bound) = listed.bound_channel() else {
        return Ok(None);
    };
    let counted = match &head {
        Some(at) => {
            let chain = held(drive_store, channel)?;
            let counts = head_counts(seams, history, f.at_head, (listed, &required), None, &chain)?;
            matches!(counts, HeadCounts::Yes(..)).then_some(at)
        }
        None => None,
    };
    let of = VersionsOf::branch(seams.landing.as_ref(), f.at_head.branch())?;
    let mut candidates: Vec<(Digest, Moved)> = Vec::new();
    for (digest, promotion) in promotions(drive_store, &bound)?.into_iter().rev() {
        let newer = counted.is_none_or(|at| {
            check::by_version(&promotion.to.version, &at.version) == std::cmp::Ordering::Greater
        });
        if newer
            && of.names(&promotion.to.version)
            && !candidates
                .iter()
                .any(|(_, c)| c.index == promotion.to.index)
        {
            candidates.push((digest, promotion.to));
        }
    }
    candidates.sort_by(|(_, a), (_, b)| check::by_version(&b.version, &a.version));

    // 3: there already where none is newer, and not answered where it and
    // its bound channel hold none.
    if candidates.is_empty() {
        return match &head {
            Some(at) => policys_move(at, &Cause::Requirements(vec![]), refusing),
            None => Ok(None),
        };
    }

    // 4: each judged as of the act's moment, the first counted moved to; one
    // that no move of the bound channel that counts moved to, or that is
    // withdrawn, is passed over, and is the answer where every one is.
    let bound = Counting::of(seams, history, f.at_head);
    let (mut newest, mut not_held): (Option<Wants>, Option<SeamError>) = (None, None);
    for (promotion, to) in candidates {
        match check::held_by(&bound, listed, &to.index) {
            Ok(()) => {}
            Err(not @ SeamError::Refused(_)) => {
                not_held.get_or_insert(not);
                continue;
            }
            Err(not) => return Err(not),
        }
        let subject = Subject::At(to.clone());
        let gathered = Gathered::of(
            seams,
            history,
            &Asked {
                branch: &f.ask.branch,
                at_head: f.at_head,
                component: f.component,
                subject: &subject,
                counted: None,
                at: f.ask.at,
                acted: true,
            },
        );
        let judging = gathered.read()?;
        match judging.not_withdrawn(&gathered.checking(), channel, None) {
            Ok(()) => {}
            Err(not @ SeamError::Refused(_)) => {
                not_held.get_or_insert(not);
                continue;
            }
            Err(not) => return Err(not),
        }
        let (count, met) = judging.judge_own(&gathered.checking(), (channel, &required))?;
        match count.claims() {
            Ok(_) => {
                let cause = Cause::Requirements(std::iter::once(promotion).chain(met).collect());
                return policys_move(&to, &cause, refusing);
            }
            Err(lacks) => {
                newest.get_or_insert(Wants {
                    to,
                    lacks,
                    unknown_keys: judging.unknown_keys.clone(),
                });
            }
        }
    }
    match (newest, not_held) {
        (Some(wants), _) => Ok(Some(wants.answered(channel, true)?)),
        (None, Some(not)) => Err(not),
        (None, None) => unreachable!("a version was judged or passed over"),
    }
}

/// What every channel that comes after the installation is followed with.
struct Following<'a> {
    ask: &'a FollowAsk,
    at_head: &'a Landed,
    component: &'a timber_seams::Component,
    installations: &'a SeamResult<Vec<DeclaredInstallation>>,
    reporters: &'a SeamResult<Vec<NamedSigner>>,
}

/// One channel an `after` makes, coming after `after`, followed: its
/// policy at the head (the-policy-is-read-from-a-landed-revision), the
/// host's signer one of its promoters (offering-is-never-trusting), the
/// newest report of each installation it comes after, counted through the
/// signers the policy lets claim a report, which its policy's report of
/// that installation names
/// (a-claim-counts-only-through-a-signer-the-policy-names), and the move
/// to the one index they name, `refusing` naming its version and index.
fn one(
    seams: &Seams,
    history: &History,
    f: &Following<'_>,
    listed: &DeclaredChannel,
    after: &[InstallationName],
    refusing: &mut Refusing,
) -> SeamResult<After> {
    let channel = &listed.channel;
    let required = channel_policy(seams, f.at_head, channel)?;

    // The host's signer one of the channel's promoters, or nothing of its
    // reports is read (offering-is-never-trusting).
    let promoters = required.promoted_by();
    if !promoters.iter().any(|s| s.id == f.ask.signer) {
        return Err(SeamError::refused(
            &Source::new(Seam::Policy, BOUND),
            Why::NotPromoter {
                channel: channel.clone(),
                signer: f.ask.signer.clone(),
                promoters: promoters.iter().map(|s| s.id.clone()).collect(),
            },
            None,
        ));
    }

    // The newest report of each installation it comes after.
    let reports: Vec<(InstallationName, SeamResult<Newest>)> = after
        .iter()
        .map(|installation| {
            let newest = reported(seams, f, installation);
            (installation.clone(), newest)
        })
        .collect();
    let one = match reports.first() {
        Some((_, Ok(first)))
            if reports.iter().all(|(_, r)| {
                r.as_ref()
                    .is_ok_and(|n| n.report.index == first.report.index)
            }) =>
        {
            Moved {
                version: first.report.version.clone(),
                index: first.report.index.clone(),
            }
        }
        _ => return Ok(After::Held { reports }),
    };
    refusing.version = Some(one.version.clone());
    refusing.index = Some(one.index.clone());
    let cause = Cause::Reports(
        reports
            .iter()
            .filter_map(|(_, newest)| newest.as_ref().ok().map(|n| n.claim.clone()))
            .collect(),
    );

    // The one move every move makes, the policy's, naming `ci` and the
    // reports it moved on
    // (a-channel-move-is-signed-by-whoever-makes-it,
    // a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
    match moved(
        seams,
        history,
        &Move {
            branch: &f.ask.branch,
            at_head: f.at_head,
            component: f.component,
            listed,
            required: &required,
            asked: Asking::Policy {
                to: &one,
                cause: &cause,
                signer: &f.ask.signer,
            },
            at: f.ask.at,
        },
        refusing,
    )? {
        Moving::Promoted(promoted) => Ok(After::Promoted(promoted)),
        Moving::Wants(wants) => wants.answered(channel, false),
    }
}

/// The newest report of `installation`, as the drive store holds its reports,
/// and counted through the signers the policy lets claim a report
/// (a-claim-counts-only-through-a-signer-the-policy-names); absent
/// naming the installation where the policy declares none of that name in
/// the component (a-channel-moves-only-from-the-version-it-is-at).
fn reported(
    seams: &Seams,
    f: &Following<'_>,
    installation: &InstallationName,
) -> SeamResult<Newest> {
    let component = &f.component.name;
    f.installations
        .as_ref()
        .map_err(SeamError::clone)?
        .iter()
        .find(|e| e.name == *installation && e.channel.component_name() == *component)
        .ok_or_else(|| {
            SeamError::absent(
                &Source::new(Seam::Policy, BOUND),
                format!(
                    "installation {installation} of {component} at {}",
                    f.at_head.revision()
                ),
            )
        })?;
    let reporters = f.reporters.as_ref().map_err(SeamError::clone)?;
    // No target answers a roster, so no installation an `after` names is
    // any machine's instance (126).
    newest(seams, installation, component, reporters, None).map(|counted| counted.newest)
}
