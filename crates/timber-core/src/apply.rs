//! `timber apply`: one installation converged on the version its
//! channel's chain names, the head's move checked as every check of a move
//! checks it, a bound channel's version one its bound channel's chain
//! held among them, and the claims the channel's policy requires of it
//! judged, before the target is handed anything
//! (a-channel-moves-only-from-the-version-it-is-at,
//! a-reconciler-verifies-before-every-apply,
//! a-channel-is-its-component-and-its-name,
//! every-act-resolves-a-name-to-a-digest-first,
//! a-channels-head-is-read-from-its-chain).
//!
//! The installation, its channel and its target are learned through the
//! policy seam alone, at the governed branch's landed head
//! (the-policy-is-read-from-a-landed-revision); the channel's head
//! through the drive store alone, read from its chain and never from the
//! channel's name in the store (a-channels-head-is-read-from-its-chain);
//! the target through the binding's maker where the policy carries the
//! repository's definition of the adapter the installation's `target`
//! table names (timber-meets-each-system-through-an-adapter), and
//! otherwise through the one bound by that name
//! (the-host-binds-its-seams-in-one-file). The
//! target is handed the installation with its own settings as the policy
//! answered them, and reads them itself (timber-keeps-no-credential,
//! the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy).
//! Each credential the target names is read once, through the binding's
//! reader, before the target's tool starts, and a credential that is not
//! read stops the apply there
//! (timber-gets-each-credential-through-secretspec,
//! an-apply-that-cannot-read-its-credential-changes-nothing).
//!
//! Apply moves no name and appends nothing
//! (a-name-moves-only-from-the-digest-it-is-expected-at,
//! a-channel-moves-only-from-the-version-it-is-at). It signs one claim,
//! the report of what the host observed the target answer once it
//! converged, as the party running it, and writes nothing to the store
//! but that report beside the index it is about
//! (timber-signs-only-what-its-own-party-observed,
//! an-attestation-is-kept-only-beside-its-digest): only once the
//! target's report names the index applied, and, where the installation
//! ran the head already, only where its newest report names another
//! index or none, so a report the store failed to hold is made again and
//! one held is never made twice. A chain the drive store answers as last read
//! is not applied from, since its head may be behind the one held and an
//! apply from it could take the installation back
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). What
//! stops the target is the answer, in its own words
//! (absent-refused-and-unreadable-are-three-answers).
//!
//! The target's apply may wait on a person, who answers what its runs ask
//! at the terminal, so the drive store is let go before it, and opened
//! again as usual for the report after
//! (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize, Serializer};
use timber_seams::{
    Act, Asker, Audience, Branch, ChannelId, ChannelName, Claim, ClaimKind, Component,
    ComponentName, CredentialName, Digest, Envelope, Fingerprint, Given, Held, Installation,
    InstallationName, InstallationReport, Manifest, MemberId, Moved, Record, Revision, Running,
    Seam, SeamError, SeamResult, Seams, SignerId, Source, Store, Target, TargetTable, Verified,
    Version, Why,
};

use crate::check::{self, Subject};
use crate::counted::{self, Waits};
use crate::promotion::{held, listed, promotion_of};
use crate::stored;
use crate::{
    acted_reports, answer_json, chosen, declared, newest_of, policy_at, recorded, reporters,
    History, Landed, Promotion, Refusing, BOUND, LOCAL,
};

/// What an apply is asked: the installation of that name in the one
/// component named, or the only one declared
/// (a-version-belongs-to-a-declared-component,
/// a-channel-is-its-component-and-its-name), at the landed head of the
/// branch whose policy declares it
/// (the-policy-is-read-from-a-landed-revision); the identity of the party
/// running it, which signs the report
/// (timber-signs-only-what-its-own-party-observed); and the moment of the
/// act, in seconds since the Unix epoch, so the core reads no clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ApplyAsk {
    pub branch: Branch,
    pub component: Option<ComponentName>,
    pub installation: InstallationName,
    pub signer: SignerId,
    pub at: u64,
}

/// What an apply answers: the installation, its component, the channel it
/// follows, and the version and index its chain's head names; who moved
/// the channel there, the head's asker's kind, the signer the signer seam
/// told its signature by and, for a person's move, the member that signer
/// is (a-reconciler-verifies-before-every-apply); whether the
/// target was asked to apply it, which it is not where the installation
/// ran it already; what `current` answered before, and what the target's
/// report says it `running` after, each its digest or its own answer, an
/// unread one with its reason; the `report` claim's digest, or the
/// answer given in its place; where this apply signed that report and it
/// does not count, `uncounted`, the host's signer, which the policy lets
/// claim no report of the installation, or the policy's own answer where it
/// cannot say; and, for a person's move, the change of the
/// channel's approvers that waits, where one does
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Applied {
    pub installation: InstallationName,
    pub component: ComponentName,
    pub channel: ChannelName,
    pub version: Version,
    pub index: Digest,
    pub asker: Asker,
    pub signer: SignerId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<MemberId>,
    pub applied: bool,
    #[serde(serialize_with = "one_answer")]
    pub current: SeamResult<Digest>,
    #[serde(serialize_with = "one_answer")]
    pub running: SeamResult<Running>,
    #[serde(serialize_with = "one_answer")]
    pub report: SeamResult<Digest>,
    #[serde(
        serialize_with = "one_answer_where_any",
        skip_serializing_if = "Option::is_none"
    )]
    pub uncounted: Option<SeamResult<SignerId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waits: Option<Waits>,
}

/// The body of a report claim, what the host that ran an apply observed
/// the target answer once it converged: the installation and its
/// component, the channel it follows, the version and index applied, the
/// digest the target reported it runs and the time the target says it
/// converged, and `at`, the moment of the apply that made it, in seconds
/// since the Unix epoch, by which an installation's newest report is
/// ordered. `credentials` names the fingerprint of each credential the
/// apply used, by its name, and is left out where the apply used none, so
/// a report with none is as one made before it
/// (each-report-names-a-fingerprint-of-each-credential-it-used).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reported {
    #[serde(alias = "environment")] // boom: allow environment
    pub installation: InstallationName,
    pub component: ComponentName,
    pub channel: ChannelName,
    pub version: Version,
    pub index: Digest,
    pub runs: Digest,
    pub converged_at: String,
    pub at: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub credentials: BTreeMap<CredentialName, Fingerprint>,
}

impl Reported {
    /// The report `claim` holds, or `None` for a claim of another kind,
    /// one whose body is not a report's, or one about another digest than
    /// the index it reports.
    pub fn of(claim: &Claim) -> Option<Reported> {
        if claim.kind != ClaimKind::Report {
            return None;
        }
        let reported: Reported = serde_json::from_value(claim.body.clone()).ok()?;
        (reported.index == claim.subject).then_some(reported)
    }

    /// The claim about the index applied, made for `revision`, the
    /// revision the index names, with no build identity, which a report
    /// has none of (every-claim-names-its-revision-and-its-build).
    pub fn claim(&self, revision: Revision) -> Claim {
        Claim {
            subject: self.index.clone(),
            kind: ClaimKind::Report,
            revision,
            build: None,
            body: serde_json::to_value(self).expect("a report is plain data"),
        }
    }
}

/// An answer in the one form every surface renders.
fn one_answer<T: Serialize, S: Serializer>(
    answer: &SeamResult<T>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    answer_json(answer).serialize(serializer)
}

/// [`one_answer`] of `answer`'s, or null where there is none.
fn one_answer_where_any<T: Serialize, S: Serializer>(
    answer: &Option<SeamResult<T>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    answer.as_ref().map(answer_json).serialize(serializer)
}

fn policy() -> Source {
    Source::new(Seam::Policy, BOUND)
}

fn drive_store() -> Source {
    Source::new(Seam::DriveStore, BOUND)
}

/// The head of `channel`'s chain as the drive store holds it now: its
/// envelope, the promotion it holds, and the promotion before it, none
/// where the head is the chain's first; absent naming the channel where
/// the drive store holds none, and unreadable naming the chain, with the
/// drive store's words, where the drive store answered it as last read
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// a-channels-head-is-read-from-its-chain).
fn head_of(seams: &Seams, channel_id: &ChannelId) -> SeamResult<Head> {
    let chain = held(seams.drive_store.as_ref(), channel_id)?;
    let Some((envelope, before)) = chain.split_last() else {
        return Err(SeamError::absent(
            &drive_store(),
            format!("head of the chain of {channel_id}"),
        ));
    };
    Ok(Head {
        promotion: promotion_of(channel_id, envelope)?,
        before: match before.last() {
            Some(envelope) => Some(promotion_of(channel_id, envelope)?),
            None => None,
        },
        envelope: envelope.clone(),
    })
}

/// The head of a channel's chain, the move an apply runs: its envelope,
/// its promotion, and the promotion before it in the chain.
struct Head {
    envelope: Envelope,
    promotion: Promotion,
    before: Option<Promotion>,
}

/// An installation's target as an apply finds it: made by the binding's
/// maker from the repository's definition of the table's adapter where
/// the policy carries one, or bound by the adapter's name.
pub(crate) enum FoundTarget<'a> {
    Made(Box<dyn Target>),
    Bound(&'a dyn Target),
}

impl FoundTarget<'_> {
    pub(crate) fn target(&self) -> &dyn Target {
        match self {
            FoundTarget::Made(made) => made.as_ref(),
            FoundTarget::Bound(bound) => *bound,
        }
    }
}

/// The target of an installation whose target table is `table`: the one
/// the binding's maker makes from the repository's definition of the
/// table's adapter where the policy carries one, what stops the maker the
/// answer (timber-meets-each-system-through-an-adapter), and otherwise
/// the one bound by the adapter's name, absent naming the profile where
/// none is (the-host-binds-its-seams-in-one-file).
pub(crate) fn target_of<'a>(seams: &'a Seams, table: &TargetTable) -> SeamResult<FoundTarget<'a>> {
    match &table.definition {
        Some(definition) => seams
            .adapters
            .defined(&table.profile, definition)
            .map(FoundTarget::Made),
        None => seams
            .target(&table.profile)
            .map(FoundTarget::Bound)
            .ok_or_else(|| {
                SeamError::absent(
                    &Source::new(Seam::Target, BOUND),
                    format!("target profile {}", table.profile),
                )
            }),
    }
}

/// The installation `ask` names converged on its channel's head, in this
/// order: the installation found among those the policy declares at the
/// branch's landed head, with its target table and its target: the one
/// the binding's maker makes from the repository's definition of the
/// table's adapter where the policy carries one, what stops the maker the
/// answer (timber-meets-each-system-through-an-adapter), and otherwise
/// the one bound by the adapter's name
/// (the-host-binds-its-seams-in-one-file); the chain's head
/// (a-channels-head-is-read-from-its-chain); the head's move checked as
/// every move is, before the target is asked anything: its signer one the
/// channel's policy names for its kind, its move from where the claim
/// before it left the channel, for a bound channel its version one the
/// bound channel's chain held, and its version judged against the claims
/// each version requires and the channel's own
/// (a-channel-move-is-signed-by-whoever-makes-it,
/// a-reconciler-verifies-before-every-apply,
/// a-channel-is-its-component-and-its-name); the target's desired, which
/// must be that head (a-channel-moves-only-from-the-version-it-is-at),
/// and its current, where nothing is applied if it answers the head
/// already; and only then the drive store let go, since the target's apply
/// may wait on a person
/// (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person), the
/// verified version handed to the target, its report read after, and the
/// report claim made of it, the drive store opened again for it. A refusal at any step before
/// the report is the answer, nothing after it is asked, and the target
/// is asked nothing before the chain's head is read; what stops the
/// report claim is its part of the answer, the convergence answered as
/// made (absent-refused-and-unreadable-are-three-answers).
///
/// A refusal is recorded through the drive store as a refusal of the act
/// `apply`, naming the branch, the installation, its component, the channel
/// it follows and the version and index it was to apply where the apply
/// learned them, after the answer is made
/// ([`recorded`]; timbers-records-are-events-of-its-store-for-each-drive).
pub fn apply(seams: &Seams, history: &History, ask: &ApplyAsk) -> SeamResult<Applied> {
    let mut refusing = Refusing {
        branch: Some(ask.branch.clone()),
        revision: history.head(&ask.branch).ok(),
        component: ask.component.clone(),
        installation: Some(ask.installation.clone()),
        ..Refusing::of(Act::Apply, ask.at)
    };
    let answer = applying(seams, history, ask, &mut refusing);
    recorded(seams.drive_store.as_ref(), answer, refusing)
}

/// The apply `ask` names, unrecorded, `refusing` naming what it learned.
fn applying(
    seams: &Seams,
    history: &History,
    ask: &ApplyAsk,
    refusing: &mut Refusing,
) -> SeamResult<Applied> {
    // 1: the branch's head, landed
    // (the-policy-is-read-from-a-landed-revision), and the component it
    // declares (a-version-belongs-to-a-declared-component).
    let head = history.head(&ask.branch)?;
    let at_head = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let declared = declared(seams, &at_head)?;
    let component = chosen(&declared, ask.component.as_ref(), &head)?;
    refusing.component = Some(component.name.clone());

    // 2: the installation of that name in that component, its target
    // table, and its target: made from the repository's definition of the
    // table's adapter where the policy carries one
    // (timber-meets-each-system-through-an-adapter), else the one bound
    // by that name (the-host-binds-its-seams-in-one-file,
    // a-channel-is-its-component-and-its-name).
    let declared_installation = seams
        .policy
        .installations(at_head.revision())?
        .into_iter()
        .find(|e| e.name == ask.installation && e.channel.component_name() == component.name)
        .ok_or_else(|| {
            SeamError::absent(
                &policy(),
                format!(
                    "installation {} of {} at {head}",
                    ask.installation, component.name
                ),
            )
        })?;
    let table = declared_installation.target.ok_or_else(|| {
        SeamError::absent(
            &policy(),
            format!(
                "target of installation {} of {} at {head}",
                ask.installation, component.name
            ),
        )
    })?;
    let found = target_of(seams, &table)?;
    let target = found.target();
    let installation = Installation {
        name: declared_installation.name,
        channel: declared_installation.channel,
        waits: declared_installation.waits,
        settings: table.settings,
    };

    // 3: the chain's head, the target asked nothing where there is
    // none.
    refusing.channel = Some(installation.channel.name.clone());
    crate::carry::hand_roots(seams, history, &at_head)?;
    let head_move = head_of(seams, &installation.channel)?;
    let (version, index) = (
        head_move.promotion.to.version.clone(),
        head_move.promotion.to.index.clone(),
    );
    refusing.version = Some(version.clone());
    refusing.index = Some(index.clone());

    // 4: the head's move checked as every move is, before the target is
    // asked anything: its signer one the channel's policy at the landed
    // head names for its kind of move, a person's through the channel's
    // counted approvers, read from the policy seam and the drive store with no
    // service
    // (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it),
    // made in the run its kind asks, the
    // policy's in a run on the governed branch and a person's in none, the
    // move from where the claim before it moved the channel to, for a
    // bound channel the version one its bound channel's chain held, for
    // the policy's move and a person's of a channel bound to no other its
    // version's build record, and the version judged
    // against the claims each version requires and the channel's own, a
    // claim the move counted counting though its signer has since expired
    // (a-channel-move-is-signed-by-whoever-makes-it,
    // a-reconciler-verifies-before-every-apply,
    // a-channel-moves-only-from-the-version-it-is-at,
    // a-channel-is-its-component-and-its-name,
    // a-lapsed-signers-signature-is-made-and-expired).
    let listed = listed(seams, &at_head, &installation.channel.name, &component.name)?;
    let audience = Audience::Channel(installation.channel.clone());
    let required =
        policy_at(seams.policy.as_ref(), &at_head, &audience).map_err(|not| match not {
            SeamError::Absent(a) => SeamError::absent(&a.source, format!("{} at {head}", a.what)),
            other => other,
        })?;
    let (asker, made, waits) = if head_move.promotion.asker == Some(Asker::Person) {
        let counted = counted::counted(seams, history, &at_head, &installation.channel, &required)?;
        let (asker, made) = counted::signed(
            seams,
            &counted,
            &listed,
            &required,
            &head_move.envelope,
            &head_move.promotion,
            None,
        )?;
        (asker, made, counted.waits)
    } else {
        let (asker, made) = check::signed(
            seams,
            &listed,
            &required,
            &head_move.envelope,
            &head_move.promotion,
            None,
        )?;
        (asker, made, None)
    };
    check::ran(&ask.branch, asker, &made)?;
    check::moves_from(
        &installation.channel,
        head_move.before.as_ref(),
        &head_move.promotion,
    )?;
    check::held_by(seams.drive_store.as_ref(), &listed, &index)?;
    let moved = Moved {
        version: version.clone(),
        index: index.clone(),
    };
    let judging = check::Judging::read(
        seams,
        history,
        &check::Asked {
            branch: &ask.branch,
            at_head: &at_head,
            component,
            subject: &Subject::At(moved),
            counted: &head_move.promotion.policy.claims,
            at: head_move.promotion.at,
            acted: false,
        },
    )?;
    judging.built_for(seams, &ask.branch, &listed, &required, asker)?;
    judging
        .judge(
            seams,
            &check::for_cause(
                &required,
                head_move.promotion.cause.as_ref(),
                check::back(head_move.promotion.from.as_ref(), &head_move.promotion.to),
            ),
        )?
        .counted()?;
    // The store the head's record names, which the version was judged in,
    // its report is attached in and the target reads it in
    // (a-published-version-stays-where-it-was-published).
    let stored = stored::reopened(seams, &index, &judging.store)?;

    // 5: what the target says the installation should run, handed the
    // head, which it must answer
    // (a-channel-moves-only-from-the-version-it-is-at); and what it
    // runs, where nothing is applied if it runs the head already.
    let desired = target.desired(&installation, &|| Ok(index.clone()))?;
    if desired != index {
        return Err(SeamError::refused(
            &Source::new(Seam::Target, table.profile.as_str()),
            Why::Desired {
                channel: installation.channel.clone(),
                head: index,
                desired,
            },
            None,
        ));
    }

    // 6: each credential the target names for the installation, read once
    // from the installation's own store, before the target's tool starts;
    // where one is not read, nothing after is asked
    // (timber-gets-each-credential-through-secretspec,
    // an-apply-that-cannot-read-its-credential-changes-nothing).
    let names = target.credentials(&installation)?;
    let given = match names.as_slice() {
        [] => Given::none(),
        names => seams.credentials.read(&installation, names)?,
    };

    let current = target.current(&installation, &given);
    let already = current.as_ref() == Ok(&index);

    // 7: the version the move checked handed to the target, where it
    // runs it not already, the drive store let go first, since the
    // target's apply may wait on a person; its next act opens it again
    // (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).
    if !already {
        let verified = Verified::new(
            index.clone(),
            version.clone(),
            tag(component, &version),
            judging.store.clone(),
        );
        seams.drive_store.let_go();
        target.apply(&installation, &verified, &given)?;
    }

    // 8: what the target reports the installation runs after, and the
    // report claim the host makes of it
    // (timber-signs-only-what-its-own-party-observed).
    let running = target.report(&installation, &given);
    let reported = reported(
        seams,
        &Converged {
            history,
            at_head: &at_head,
            component,
            installation: &installation,
            profile: table.profile.as_str(),
            version: &version,
            index: &index,
            store: stored.store(),
            already,
            credentials: given.fingerprints(),
        },
        &running,
        ask,
    );
    let uncounted = match &reported {
        Ok(Report { signed: true, .. }) => {
            uncounted(seams, &at_head, &component.name, &installation.name, ask)
        }
        _ => None,
    };
    let report = reported.map(|report| report.claim);
    Ok(Applied {
        installation: installation.name.clone(),
        component: component.name.clone(),
        channel: installation.channel.name.clone(),
        version,
        index,
        asker,
        signer: made.signer,
        member: made.member,
        applied: !already,
        current,
        running,
        report,
        uncounted,
        waits,
    })
}

/// What an apply knew once the target converged, which its report
/// claim is made of.
struct Converged<'a> {
    history: &'a History,
    at_head: &'a Landed,
    component: &'a Component,
    installation: &'a Installation,
    profile: &'a str,
    version: &'a Version,
    index: &'a Digest,
    /// The store the index's record names, its report attached there.
    store: &'a dyn Store,
    already: bool,
    /// The fingerprint of each credential the apply handed its target.
    credentials: BTreeMap<CredentialName, Fingerprint>,
}

/// The report claim an apply answers, and whether this apply signed it, or
/// found it held already.
struct Report {
    claim: Digest,
    signed: bool,
}

/// `ask`'s identity, which signed this apply's report of `installation` of
/// `component`, where the policy at the landed head lets no signer of that
/// id claim one, so the report counts for nothing; the policy's own answer
/// where it cannot be read; none where the report counts
/// (a-report-signer-that-names-installations-counts-only-for-them,
/// absent-refused-and-unreadable-are-three-answers).
fn uncounted(
    seams: &Seams,
    at_head: &Landed,
    component: &ComponentName,
    installation: &InstallationName,
    ask: &ApplyAsk,
) -> Option<SeamResult<SignerId>> {
    match reporters(seams, at_head) {
        Ok(reporters) => (!reporters
            .iter()
            .any(|s| s.id == ask.signer && s.may_report(component, installation)))
        .then(|| Ok(ask.signer.clone())),
        Err(not) => Some(Err(not)),
    }
}

/// The report claim of an apply, signed as `ask`'s identity by the host's
/// signer and attached to the index applied, and its envelope's digest
/// (timber-signs-only-what-its-own-party-observed,
/// every-claim-names-its-revision-and-its-build,
/// an-attestation-is-kept-only-beside-its-digest). The target's own
/// answer in its place where its report is not one, and unreadable naming
/// both digests where it names another than the index applied, nothing
/// signed for either. Where the installation ran the head already, the
/// digest of its newest report where that names the head, nothing signed,
/// and its answer where it cannot be read. What stops the signer or the
/// store is the answer, in its own words
/// (absent-refused-and-unreadable-are-three-answers).
fn reported(
    seams: &Seams,
    c: &Converged<'_>,
    running: &SeamResult<Running>,
    ask: &ApplyAsk,
) -> SeamResult<Report> {
    let installation = &c.installation.name;
    let running = running.as_ref().map_err(SeamError::clone)?;
    if running.digest != *c.index {
        return Err(SeamError::unreadable(
            &Source::new(Seam::Target, c.profile),
            format!(
                "the report of {installation}, which names {} where {} was applied",
                running.digest, c.index
            ),
            None,
        ));
    }

    // Where nothing was applied: the newest report, among those that
    // count through the signers the policy lets report, answered where it
    // names the head already.
    // The drive store's report the store lacks beside its index, its attach
    // refused at the apply that made it, attached again, byte for byte, so
    // none is made twice (timber-records-a-report-before-it-attaches-it).
    if c.already {
        let reporters = reporters(seams, c.at_head)?;
        let reports = acted_reports(seams.drive_store.as_ref(), installation, &c.component.name)?;
        match newest_of(seams, &reporters, &reports) {
            Ok(counted) if counted.newest.report.index == *c.index => {
                let kept = reports
                    .attached
                    .iter()
                    .find(|r| r.envelope.digest() == counted.newest.claim);
                if let Some(kept) = kept {
                    if !c.store.claims_of(c.index)?.contains(&kept.envelope) {
                        c.store.attach(c.index, &kept.envelope)?;
                    }
                }
                return Ok(Report {
                    claim: counted.newest.claim,
                    signed: false,
                });
            }
            Ok(_) | Err(SeamError::Absent(_)) => {}
            Err(not) => return Err(not),
        }
    }

    // The revision the index names, which the claim names
    // (every-claim-names-its-revision-and-its-build,
    // an-artifacts-name-points-at-its-versions-index); for an index
    // published before indexes named one, the revision its version's tag
    // names, as a promotion finds it.
    let revision = match c.store.read(c.index)? {
        Held::Manifest(Manifest::Index(meta)) => match meta.revision() {
            Some(revision) => revision.clone(),
            None => tagged(c)?,
        },
        _ => {
            return Err(SeamError::unreadable(
                &Source::new(Seam::Store, BOUND),
                format!("{} as an index", c.index),
                Some(format!("{} holds no index", c.index)),
            ))
        }
    };
    let claim = Reported {
        installation: installation.clone(),
        component: c.component.name.clone(),
        channel: c.installation.channel.name.clone(),
        version: c.version.clone(),
        index: c.index.clone(),
        runs: running.digest.clone(),
        converged_at: running.converged_at.clone(),
        at: ask.at,
        credentials: c.credentials.clone(),
    }
    .claim(revision);
    let signer = seams
        .signers
        .first()
        .ok_or_else(|| SeamError::absent(&Source::new(Seam::Signer, BOUND), "signer bound"))?;
    let envelope = signer.sign(&claim, &ask.signer)?;
    // Recorded before it is attached: a drive store that cannot record it
    // leaves it unattached, its words the report's answer
    // (timber-records-a-report-before-it-attaches-it).
    seams
        .drive_store
        .record(&Record::Report(InstallationReport {
            installation: installation.clone(),
            component: c.component.name.clone(),
            channel: c.installation.channel.name.clone(),
            index: c.index.clone(),
            envelope: envelope.clone(),
        }))?;
    c.store.attach(c.index, &envelope)?;
    Ok(Report {
        claim: envelope.digest(),
        signed: true,
    })
}

/// The version's name in the shared history, the component's prefix
/// followed by the version, as its publish claimed it
/// (the-version-is-derived-and-claimed-before-anything-is-packed,
/// a-version-belongs-to-a-declared-component).
fn tag(component: &Component, version: &Version) -> String {
    format!("{}{}", component.prefix, version)
}

/// The revision the tag of `c`'s version names, reached from the
/// branch's landed head; absent naming the tag where none is
/// (every-claim-names-its-revision-and-its-build).
fn tagged(c: &Converged<'_>) -> SeamResult<Revision> {
    let tag = tag(c.component, c.version);
    c.history
        .tags(c.at_head, &c.component.prefix)?
        .into_iter()
        .find(|t| t.name == tag)
        .map(|t| t.revision)
        .ok_or_else(|| {
            SeamError::absent(
                &Source::history(LOCAL),
                format!("tag {tag} reached from {}", c.at_head.revision()),
            )
        })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn index() -> Digest {
        Digest::of(b"index")
    }

    /// A report's body as a host signed it, naming its installation under
    /// `key`.
    fn body(key: &str) -> serde_json::Value {
        let mut body = json!({
            "component": "lib",
            "channel": "stable",
            "version": "1.3.0",
            "index": index(),
            "runs": Digest::of(b"runs"),
            "converged_at": "2026-12-10T09:00:00Z",
            "at": 1_700_000_000,
        });
        body[key] = json!("srv");
        body
    }

    fn report_of(body: serde_json::Value) -> Claim {
        Claim {
            subject: index(),
            kind: ClaimKind::Report,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body,
        }
    }

    // Requirement: A report signed under the key of before reads as made
    #[test]
    fn reported_of_a_body_of_before_names_its_installation() {
        let before = report_of(body("environment")); // boom: allow environment
        let reported = Reported::of(&before).expect("a report of before reads as made");
        assert_eq!(reported.installation, InstallationName::new("srv"));
        assert_eq!(
            Reported::of(&report_of(body("installation"))),
            Some(reported)
        );
    }

    #[test]
    fn reported_writes_installation() {
        let reported = Reported::of(&report_of(body("installation"))).unwrap();
        let written = reported.claim(Revision::new("4f2a9c1")).body;
        assert_eq!(written["installation"], "srv", "{written}");
        assert!(written.get("environment").is_none(), "{written}"); // boom: allow environment
    }
}
