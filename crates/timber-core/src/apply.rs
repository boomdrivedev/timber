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
//! The whole policy is read first, as `timber check` reads it
//! ([`crate::reading`]), so a policy with a part it cannot read stops
//! every apply of it, in the words the check gives. The installation, its
//! channel and its target are learned through the
//! policy seam alone, at the governed branch's landed head
//! (the-policy-is-read-from-a-landed-revision), its newest landing as the
//! landing answers it and not the checkout's own branch
//! ([`crate::release::newest_landed`]), or, where its remote does not answer
//! and a person is told so before they type their yes, the newest one known
//! here ([`crate::release::newest_known`]); the channel's head
//! through the drive store alone, read from its chain and never from the
//! channel's name in the store (a-channels-head-is-read-from-its-chain);
//! the target through the binding's maker where the policy carries the
//! repository's definition of the adapter the installation's `target`
//! table names (timber-meets-each-system-through-an-adapter), and
//! otherwise through the one bound by that name
//! (the-host-binds-its-seams-in-one-file). For another branch than the
//! default one, only the branch's own preview is applied, and the default
//! branch's policy says where it is ([`Governed`]). The
//! target is handed the installation with its own settings as the policy
//! answered them, and reads them itself (timber-keeps-no-credential,
//! the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy):
//! each setting that the target says names outputs as the policy gives it
//! at the revision whose gate judged the version's landing, and each other
//! at the head ([`crate::output_settings`]). A version that lacks an output
//! so named is applied to nothing.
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
//!
//! Once the version is judged, apply tells each tool that the policy turned
//! on for the installation of its deploy: `started` just before the target
//! is handed the version, `succeeded` once it signed and recorded the
//! report, whether or not the store then takes it
//! (timber-records-a-report-before-it-attaches-it), and `failed` where it
//! ends any other way, with the step and how it ended in timber's own words,
//! and none of the answer's (Failure). Before the judging it tells nothing,
//! since the version's name is only a claim until then, and where the
//! installation ran the version already and its report is recorded there was
//! no deploy to tell of. After `succeeded` it tells each tool that a program
//! of the repository's own tells that the version before is `inactive`
//! ([`replaced`]). No tool changes the deploy, the answer or the report
//! (a-forges-entry-of-a-deploy-decides-nothing).
//!
//! [`apply_asking`] is the same apply with a question before its version is
//! put live. Every check above is made first, so what would be refused is
//! refused with no question; then what changes is shown ([`crate::shown`])
//! and the drive store let go while the person answers. After a yes the
//! branch, the channel's chain and the newest report are read again, and the
//! head's move is checked again as it was before the question, the channel's
//! counted approvers included; one that counts no more is refused. Where
//! one moved, the whole apply starts again, and it asks again where what it
//! would show, or the move or the policy under it, is another.
//!
//! A command makes no apply by [`apply`] alone: it goes through
//! [`crate::runs`], which holds each to a start and records its begin and its
//! end, and takes these steps as far as [`How`] says
//! (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Serialize, Serializer};
use timber_seams::moment;
use timber_seams::{
    Act, AppliedBy, Asker, Audience, Before, Branch, Cause, ChannelId, ChannelName, ChannelPattern,
    Component, ComponentName, CredentialName, DeclaredChannel, DeclaredInstallation, Deploy,
    Digest, Envelope, Fingerprint, Given, Held, Installation, InstallationId, InstallationName,
    InstallationReport, Manifest, Moved, Record, Required, Revision, Running, Seam, SeamError,
    SeamResult, Seams, Secrets, SignerId, Source, Step, Store, Target, TargetTable, ToolTold,
    UnknownKey, Verified, Version, Why,
};
use timber_verify::checking::Versions;

use crate::actions::given_by_its_run;
use crate::check::{self, Chained, Signed, Subject};
use crate::counted::Waits;
use crate::heads;
use crate::issues;
use crate::moves::Moves;
use crate::names;
use crate::output_settings::{self, Revisions};
use crate::place::Placed;
use crate::promotion::{head_move, held, listed, HeadMove};
use crate::reading::others;
use crate::release::{AsOf, NewestKnown};
use crate::runs::{Host, Under};
use crate::shown::{Agreed, ApplyShown, Checked, Yes};
use crate::standing::Stands;
use crate::telling::Told;
use crate::{
    acted_reports, also, answer_json, chosen, newest_of, policy_at, reading, recorded, reporters,
    AskedFor, Governed, History, Landed, ReadFor, ReadInstallation, Refusing, Reported, Targets,
    BOUND, LOCAL,
};
use crate::{place, proof, stored};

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
/// is, by their principal's id (a-reconciler-verifies-before-every-apply); whether the
/// target was asked to apply it, which it is not where the installation
/// ran it already; what `current` answered before, and what the target's
/// report says it `running` after, each its digest or its own answer, an
/// unread one with its reason; the `report` claim's digest, or the
/// answer given in its place; where the drive store holds that report and the
/// version's store took no copy of it, `unattached`, why
/// (timber-records-a-report-before-it-attaches-it); where this apply signed
/// that report and it does not count, `uncounted`, the host's signer, which the policy lets
/// claim no report of the installation, or the policy's own answer where it
/// cannot say; and, for a person's move, the change of the
/// channel's approvers that waits, where one does
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it),
/// and how the move stands, for good at the ledger's entry it names.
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
    pub member: Option<Digest>,
    pub applied: bool,
    #[serde(serialize_with = "one_answer")]
    pub current: SeamResult<Digest>,
    #[serde(serialize_with = "one_answer")]
    pub running: SeamResult<Running>,
    #[serde(serialize_with = "one_answer")]
    pub report: SeamResult<Digest>,
    #[serde(
        serialize_with = "crate::promotion::one_refusal_where_any",
        skip_serializing_if = "Option::is_none"
    )]
    pub unattached: Option<SeamError>,
    #[serde(
        serialize_with = "one_answer_where_any",
        skip_serializing_if = "Option::is_none"
    )]
    pub uncounted: Option<SeamResult<SignerId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waits: Option<Waits>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stands: Option<Stands>,
    /// Each key that a policy below the head was read without: the counted
    /// one of a person's move, the one at the version's judging revision,
    /// and the one at the revision the move names.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknown_keys: Vec<UnknownKey>,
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

/// The move at the head of `channel`'s chain as the drive store holds it
/// now, and that chain, oldest first, the head its last; absent naming the
/// channel where the drive store holds none, and unreadable naming the chain, with the
/// drive store's words, where the drive store answered it as last read
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// a-channels-head-is-read-from-its-chain).
fn head_of(seams: &Seams, channel_id: &ChannelId) -> SeamResult<(HeadMove, Vec<Envelope>)> {
    let chain = held(seams.drive_store.as_ref(), channel_id)?;
    let head = head_move(channel_id, &chain)?.ok_or_else(|| {
        SeamError::absent(&drive_store(), format!("head of the chain of {channel_id}"))
    })?;
    Ok((head, chain))
}

/// The installation `ask` names converged on its channel's head, in this
/// order: the whole policy at the branch's landed head read as `timber
/// check` reads it ([`reading`]), the first part it refuses the answer in
/// the same words, another installation's among them; the installation
/// found among those it declares, with the target the reading found for
/// it; the chain's head
/// (a-channels-head-is-read-from-its-chain); the head's move checked as
/// every move is, before the target is asked anything: its signer one the
/// channel's policy names for its kind, its move from where the claim
/// before it left the channel, for a bound channel its version one the
/// bound channel's chain held, and its version judged against the claims
/// each version requires and the channel's own
/// (a-channel-move-is-signed-by-whoever-makes-it,
/// a-reconciler-verifies-before-every-apply,
/// a-channel-is-its-component-and-its-name); the settings that name
/// outputs read at the revision whose gate judged that version's landing
/// ([`output_settings`]); the target's desired, which must be that head
/// (a-channel-moves-only-from-the-version-it-is-at); the address of its
/// keys' place, as the policy at the landed head gives it, which must be the
/// one kept where this runs
/// (a-repository-names-once-where-its-deploys-keys-are); its current,
/// where nothing is applied if it answers the head already; the file of
/// each output those settings name found in the version's index, absent
/// naming the first it lacks; and only then the drive store let go, since
/// the target's apply may wait on a person
/// (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person), the
/// verified version handed to the target with what was signed for it
/// ([`crate::proof`]), its report read after, and the
/// report claim made of it, the drive store opened again for it. A refusal at any step before
/// the report is the answer, nothing after it is asked, and the target
/// is asked nothing of what it runs before the chain's head is read, but
/// the credentials its settings name, which the reading asks and which
/// opens none; what stops the
/// report claim is its part of the answer, the convergence answered as
/// made (absent-refused-and-unreadable-are-three-answers).
///
/// A refusal is recorded through the drive store as a refusal of the act
/// `apply`, naming the branch, the installation, its component, the channel
/// it follows and the version and index it was to apply where the apply
/// learned them, after the answer is made
/// ([`recorded`]; timbers-records-are-events-of-its-store-for-each-drive).
pub fn apply(seams: &Seams, history: &History, ask: &ApplyAsk) -> SeamResult<Applied> {
    match rounds(seams, history, ask, How::Whole, None)? {
        Came::Answered(Answered::Applied(applied)) => Ok(*applied),
        _ => unreachable!("a whole apply that asks nothing is applied or not"),
    }
}

/// What an apply that asks came to: made, or declined at what it showed,
/// with nothing changed, told or recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answered {
    Applied(Box<Applied>),
    Declined(Box<ApplyShown>),
}

/// The question of [`apply_asking`]: given what the apply would do, the
/// moment of a yes, in seconds since the Unix epoch, or none for a no.
pub type Question<'q> = dyn FnMut(&ApplyShown) -> Option<u64> + 'q;

/// [`apply`], with `question` asked once every check passed and before the
/// target is handed the version, and asked again where what it was shown
/// moved while it waited, so an apply makes exactly what a yes was given to.
/// An apply that is refused, and one whose installation runs the version
/// already, asks nothing. The report is made as of the yes. Where the
/// landing's remote does not answer, a yes that is [`Yes::Typed`] is asked for
/// over the policy as last read, which what is shown says; one given before is
/// answered as [`apply`] answers, unreadable. `as_of` is then as of when the
/// policy is known that the answer is by, a refusal and an absence among them,
/// and none where the policy is the newest landing's.
pub fn apply_asking(
    seams: &Seams,
    history: &History,
    ask: &ApplyAsk,
    yes: Yes,
    as_of: &mut Option<AsOf>,
    question: &mut Question<'_>,
) -> SeamResult<Answered> {
    let mut asking = Asking::new(yes, as_of, question);
    match rounds(seams, history, ask, How::Whole, Some(&mut asking))? {
        Came::Answered(answered) => Ok(answered),
        _ => unreachable!("a whole apply is applied, declined or not"),
    }
}

/// How far the steps of an apply go.
#[derive(Clone, Copy)]
pub(crate) enum How<'a> {
    /// All of them, each record its own.
    Whole,
    /// Up to the installation and its channel, as the landed policy declares
    /// them.
    Found,
    /// Up to the person's yes: every check that needs no key, and then the
    /// question. No key is read, the target is not asked what it runs, no
    /// tool is told and nothing is recorded. Absent with no question where the
    /// installation does not follow this channel, which its start names.
    Asked(&'a ChannelName),
    /// Of an installation that runs its channel's version by the store: its
    /// report attached where the registry lacks it, and a target that keeps
    /// the version's moves handed them once this says that no run of the
    /// installation goes on. Nothing is signed or applied, and no tool is told.
    /// The target's programs run on this computer.
    Kept(&'a dyn Fn() -> SeamResult<()>, &'a dyn Host),
    /// All of them under a start, whose run's end is recorded with the report
    /// or the refusal, and which ends itself an hour after its begin.
    Run(&'a Under<'a>),
}

impl How<'_> {
    /// Whether the apply is a deploy that its tools are told of.
    fn tells(&self) -> bool {
        matches!(self, How::Whole | How::Run(_))
    }
}

/// What the steps of an apply came to.
pub(crate) enum Came {
    Answered(Answered),
    /// The component and the channel of the installation ([`How::Found`]).
    Found(ComponentName, ChannelName),
    /// The index that the person said yes to ([`How::Asked`]).
    Agreed(Digest),
    /// The channel names this version, and the target runs another or none
    /// ([`How::Kept`]).
    Another(Version, SeamResult<Digest>),
}

/// A question, and what the last yes was given to.
pub(crate) struct Asking<'a, 'q> {
    yes: Yes,
    /// As of when the policy of the last round is known.
    as_of: &'a mut Option<AsOf>,
    question: &'a mut Question<'q>,
    agreed: Option<Agreed>,
}

impl<'a, 'q> Asking<'a, 'q> {
    /// How the yes is given.
    pub(crate) fn yes(&self) -> Yes {
        self.yes
    }

    pub(crate) fn new(
        yes: Yes,
        as_of: &'a mut Option<AsOf>,
        question: &'a mut Question<'q>,
    ) -> Self {
        Asking {
            yes,
            as_of,
            question,
            agreed: None,
        }
    }
}

/// What one round of an apply came to: its end, or, where what was shown
/// moved before a yes given at that moment, a new round.
pub(crate) enum Round {
    Ended(Came),
    Moved(u64),
}

/// `ask` applied as far as `how` says, each round from the branch's head on,
/// until one ends; a refusal of a round is the answer, recorded, under a start
/// with the run's end. One met before a question is recorded by the run that
/// meets it again.
pub(crate) fn rounds(
    seams: &Seams,
    history: &History,
    ask: &ApplyAsk,
    how: How<'_>,
    mut asking: Option<&mut Asking<'_, '_>>,
) -> SeamResult<Came> {
    let mut ask = ask.clone();
    loop {
        let mut refusing = Refusing {
            branch: Some(ask.branch.clone()),
            revision: history.head(&ask.branch).ok(),
            component: ask.component.clone(),
            installation: Some(ask.installation.clone()),
            ..Refusing::of(Act::Apply, ask.at)
        };
        let asking = asking.as_deref_mut();
        let answer = applying(seams, history, &ask, how, &mut refusing, asking);
        let answer = match how {
            How::Run(under) => under.ended(seams, answer, refusing),
            How::Asked(_) => answer,
            How::Whole | How::Found | How::Kept(..) => recorded(seams, answer, refusing),
        };
        match answer? {
            Round::Ended(came) => return Ok(came),
            Round::Moved(at) => ask.at = at,
        }
    }
}

/// The first of what the reading `refused` of the policy at `head`, as an
/// apply answers it: the reading's own words of a part the policy lacks
/// name no revision, so `head` is named beside them.
fn first_of(refused: Vec<SeamError>, head: &Revision) -> SeamError {
    match refused.into_iter().next() {
        Some(SeamError::Absent(a)) if a.source == policy() => {
            SeamError::absent(&a.source, format!("{} at {head}", a.what))
        }
        Some(not) => not,
        None => unreachable!("a reading that refuses a policy names what it refused"),
    }
}

/// The move at the head of an installation's channel, checked for who made
/// it: before the target is asked anything, and again once a person said yes
/// to what an apply shows, since an approver can be taken off while they
/// answer.
struct MovedBy<'a> {
    seams: &'a Seams,
    history: &'a History,
    at_head: &'a Landed,
    listed: &'a DeclaredChannel,
    required: &'a Required,
    component: &'a ComponentName,
    head: &'a HeadMove,
}

impl MovedBy<'_> {
    /// What tells the move, each thing it rests on read anew.
    fn moves(&self) -> Moves<'_> {
        Moves::of(
            self.seams,
            self.history,
            self.at_head,
            self.listed,
            self.required,
        )
    }

    /// The move told through `moves` as every gate tells it
    /// ([`Moves::for_good`]): a person's applied only once it counts for
    /// good, the signed policy that brought its signer too
    /// (a-release-moves-only-on-a-yes-that-counts-for-good).
    fn told(&self, moves: &Moves<'_>) -> SeamResult<Signed> {
        let promotion = &self.head.promotion;
        moves
            .for_good(&self.head.envelope, promotion)
            .map_err(|not| match promotion.asker {
                Asker::Person => not,
                Asker::Ci => self.anew(not),
            })
    }

    /// `not`, the refusal of the policy's move for who signed it, with the
    /// command by which another promoter moves the channel anew, to the
    /// version it is at too.
    fn anew(&self, not: SeamError) -> SeamError {
        let SeamError::Refused(mut refused) = not else {
            return not;
        };
        let promotion = &self.head.promotion;
        let mut command = "timber follow".to_string();
        if matches!(promotion.cause, None | Some(Cause::Publish { .. })) {
            command.push_str(&format!(" {}", promotion.to.version));
        }
        command.push_str(&format!(" --component {}", self.component));
        let branch = self.at_head.branch();
        if branch.as_str() != "main" {
            command.push_str(&format!(" --branch {branch}"));
        }
        let words = format!(
            "`{command}`, run by another signer that the policy lists for promotions, moves {} \
             to {} anew",
            promotion.channel, promotion.to.version,
        );
        refused.said = Some(match refused.said {
            Some(said) => format!("{said}; {words}"),
            None => words,
        });
        SeamError::Refused(refused)
    }
}

/// Refused where `asked`, the installation of the apply, is a preview that would
/// go out over another ([`place::apart`]): among those that the default branch's
/// policy declares, which `read` holds where the apply goes by that branch.
fn apart(
    seams: &Seams,
    governed: &Governed,
    at_head: &Landed,
    asked: Placed<'_>,
    read: &[ReadInstallation<'_>],
) -> SeamResult<()> {
    let own = &asked.declared.channel;
    if let Some((declared, patterns)) = governed.placed_among() {
        let is_asked = |it: &&DeclaredInstallation| {
            it.name == asked.declared.name && it.channel.component == own.component
        };
        let Some(mains) = declared.iter().find(is_asked) else {
            return Ok(());
        };
        if let Some(pattern) = patterns.iter().find(|p| p.followed() == mains.channel) {
            let landings = seams.landing.newest()?.landings;
            place::of_one_slug(pattern, own, landings.iter().map(|l| &l.branch))?;
        }
        let preview = Placed {
            declared: mains,
            ..asked
        };
        let others = others(
            declared.iter().filter(|it| !is_asked(it)),
            Targets::bound_in(seams),
        )?;
        let others: Vec<Placed<'_>> = others.iter().filter_map(Placed::of).collect();
        return place::apart(&preview, Some(own), &others, patterns);
    }
    // Every channel that a pattern makes holds a `/`, and the pattern itself is
    // no channel, so its apply finds no version.
    if ChannelPattern::names(own) || !own.name.as_str().contains('/') {
        return Ok(());
    }
    let patterns = seams.policy.channels(at_head.revision())?.patterns;
    let others: Vec<Placed<'_>> = read.iter().filter_map(Placed::of).collect();
    place::apart(&asked, Some(own), &others, &patterns)
}

/// The name of each credential that the policy which places the installations gives
/// one of them, or a tool that is told of a deploy: `read` those of the default
/// branch, which `governed` holds where the apply goes by another. One of an
/// installation whose adapter this host lacks is not among them, since the adapter
/// alone reads its settings.
fn keys_named(
    seams: &Seams,
    governed: &Governed,
    read: &[ReadInstallation<'_>],
    tools: &[ToolTold],
) -> SeamResult<BTreeSet<CredentialName>> {
    let placed = match governed.placed_among() {
        Some((declared, _)) => others(declared.iter(), Targets::bound_in(seams))?,
        None => Vec::new(),
    };
    let mut names: BTreeSet<CredentialName> = tools
        .iter()
        .filter_map(|tool| tool.credential.clone())
        .collect();
    for each in read.iter().chain(&placed).filter_map(Placed::of) {
        names.extend(each.target.credentials(each.handed)?);
    }
    Ok(names)
}

/// The apply `ask` names, unrecorded, `refusing` naming what it learned.
fn applying(
    seams: &Seams,
    history: &History,
    ask: &ApplyAsk,
    how: How<'_>,
    refusing: &mut Refusing,
    mut asking: Option<&mut Asking<'_, '_>>,
) -> SeamResult<Round> {
    // 1: the branch's newest landing, as the landing answers it from its
    // source, since the checkout's own branch can be behind another clone's
    // (the-policy-is-read-from-a-landed-revision).
    let yes = asking.as_ref().map_or(Yes::Given, |asking| asking.yes);
    let NewestKnown {
        landed: at_head,
        as_of,
    } = yes.newest(seams, history, &ask.branch)?;
    if let Some(asking) = &mut asking {
        asking.as_of.clone_from(&as_of);
    }
    let head = at_head.revision().clone();
    refusing.revision = Some(head.clone());

    // What the branch may reach: any other installation than its own preview is
    // refused here, before anything of it is read. Another branch's than the
    // default one is placed by the default branch's policy: its target, its
    // address and its keys (the-policy-is-read-from-a-landed-revision).
    let governed = Governed::of_an_apply(seams, &ask.branch)?;
    governed.installation(ask.component.as_ref(), &ask.installation)?;
    let placed_at = governed.placed_at(&at_head);

    // 2: the whole policy at that head read as `timber check` reads it,
    // its first refusal the answer, before the installation is looked for
    // or anything else is asked. A target is asked the credentials its
    // settings name, which opens none, and nothing of what it runs.
    let mut read = reading(
        governed.stated(seams.policy.as_ref(), &at_head),
        Targets::bound_in(seams),
        ReadFor::Apply(AskedFor {
            component: ask.component.as_ref(),
            installation: &ask.installation,
        }),
        &seams.ci,
    )
    .map_err(|refused| first_of(refused, placed_at.revision()))?;

    // The component asked for, one it declares
    // (a-version-belongs-to-a-declared-component), and the installation of
    // that name in it with its target, as the reading found them, so the
    // policy and the maker are asked once
    // (a-channel-is-its-component-and-its-name).
    let component = chosen(&read.declarations, ask.component.as_ref(), &head)?;
    refusing.component = Some(component.name.clone());
    let ReadInstallation {
        declared: declared_installation,
        target: found,
        handed,
    } = read
        .installations
        .iter()
        .position(|e| {
            e.declared.name == ask.installation
                && e.declared.channel.component_name() == component.name
        })
        .map(|at| read.installations.remove(at))
        .ok_or_else(|| {
            SeamError::absent(
                &policy(),
                format!(
                    "installation {} of {} at {head}",
                    ask.installation, component.name
                ),
            )
        })?;
    // No preview is put out in a CI job, by a branch or by the default one, and
    // no program of a bolt's is started there.
    let follows = &declared_installation.channel;
    let is_a_preview = governed.is_a_preview(seams.policy.as_ref(), &at_head, follows)?;
    if is_a_preview {
        let sign_ins = read.secrets.as_ref().map_or(&[][..], Secrets::sign_in);
        if let Some(shown) = seams.kept.job(sign_ins) {
            let branch = (!governed.is_the_default()).then_some(&ask.branch);
            let name = &declared_installation.name;
            return Err(place::in_a_job(follows, name, branch, &shown));
        }
    }
    // A preview that would go over another channel's, or over another
    // installation, is refused before its channel is read, a key opened or
    // anything run (each-bolt-moves-an-alpha-channel-of-its-own).
    if let (Some(found), Some(handed)) = (&found, &handed) {
        let asked = Placed {
            declared: &declared_installation,
            target: found.target(),
            handed,
        };
        apart(seams, &governed, &at_head, asked, &read.installations)?;
    }
    crate::carry::hand_known_roots(seams, history, &at_head)?;
    if let How::Found = how {
        let channel = declared_installation.channel.name;
        return Ok(Round::Ended(Came::Found(component.name.clone(), channel)));
    }
    if let How::Run(under) = how {
        under.is_of(&declared_installation.channel.name, &head)?;
    }
    if let How::Asked(channel) = how {
        if declared_installation.channel.name != *channel {
            let what = format!("channel {channel} of {} at {head}", ask.installation);
            return Err(SeamError::absent(&policy(), what));
        }
    }
    let applied_by = declared_installation.applied_by;
    let (Some(table), Some(found), Some(installation)) =
        (declared_installation.target, found, handed)
    else {
        unreachable!("the reading answers the installation asked for with its target or refuses it")
    };
    let target = found.target();
    let address = declared_installation.address;

    // 3: the chain's head, the target asked nothing where there is
    // none.
    refusing.channel = Some(installation.channel.name.clone());
    let (head_move, chain) = head_of(seams, &installation.channel)?;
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
    // counted only once it counts for good in the ledger, made in the run its
    // kind asks, the policy's in a run on the governed branch and a person's in none, the
    // move from where the claim before it moved the channel to, for a
    // bound channel the version one its bound channel's chain held, for
    // the policy's move and a person's of a channel bound to no other its
    // version's build record, and the version judged
    // against the claims each version requires, read at the judging
    // revision of its landed revision, so an acceptance that lands after
    // the move stops no apply, and the channel's own at the head; a claim
    // the move counted counts through its signer's entry at the revision
    // the move names, though the head lists that signer no longer or
    // under another key, or its identity has since expired, and a result
    // of a required check though a failure followed it
    // (a-channel-move-is-signed-by-whoever-makes-it,
    // each-check-of-a-move-works-out-the-acceptance,
    // a-reconciler-verifies-before-every-apply,
    // a-channel-moves-only-from-the-version-it-is-at,
    // a-channel-is-its-component-and-its-name,
    // a-lapsed-signers-signature-is-made-and-expired).
    let channel = installation.channel.clone();
    let policy_read = || -> SeamResult<(DeclaredChannel, Required)> {
        let listed = listed(seams, &at_head, &channel.name, &component.name)?;
        let audience = Audience::Channel(channel.clone());
        let required =
            policy_at(seams.policy.as_ref(), &at_head, &audience).map_err(|not| match not {
                SeamError::Absent(a) => {
                    SeamError::absent(&a.source, format!("{} at {head}", a.what))
                }
                other => other,
            })?;
        Ok((listed, required))
    };
    let (listed, required) = policy_read()?;
    let moved_by = MovedBy {
        seams,
        history,
        at_head: &at_head,
        listed: &listed,
        required: &required,
        component: &component.name,
        head: &head_move,
    };
    let moves = moved_by.moves();
    let signed = moved_by.told(&moves)?;
    let (waits, mut unknown_keys) = match signed.asker {
        Asker::Person => (moves.approvers()?.waits.clone(), moves.unknown_keys()),
        Asker::Ci => (None, Vec::new()),
    };
    let Signed {
        asker,
        made,
        stands,
    } = signed;
    let moved = Subject::At(Moved {
        version: version.clone(),
        index: index.clone(),
    });
    let of_the_head = check::Asked {
        branch: &ask.branch,
        at_head: &at_head,
        component,
        subject: &moved,
        counted: Some(&head_move.promotion.policy),
        at: head_move.promotion.at,
        acted: false,
    };
    let gathered = check::Gathered::of(seams, history, &of_the_head);
    let judged_by = |gathered: &check::Gathered<'_>,
                     (listed, required): (&DeclaredChannel, &Required),
                     asker: Asker,
                     made: &timber_seams::Made| {
        check::head(
            &gathered.checking(),
            &check::Head {
                at_head: &at_head,
                listed,
                required,
                asker,
                envelope: &head_move.envelope,
                made,
                promotion: &head_move.promotion,
                revision: &head_move.revision,
                before: head_move.before.as_ref(),
                found: &|| gathered.found(),
            },
        )
    };
    let counted = judged_by(&gathered, (&listed, &required), asker, &made)?;
    // The same check of the head, each thing it rests on read again, the
    // channel's policy among it: what a person's yes waited beside may have
    // changed any of it.
    let again = || {
        let (listed, required) = policy_read()?;
        let moved_by = MovedBy {
            listed: &listed,
            required: &required,
            ..moved_by
        };
        let signed = moved_by.told(&moved_by.moves())?;
        let gathered = check::Gathered::of(seams, history, &of_the_head);
        judged_by(&gathered, (&listed, &required), signed.asker, &signed.made).map(drop)
    };
    also(&mut unknown_keys, counted.judging.unknown_keys);
    // The store the head's record names, which the version was judged in,
    // its report is attached in and the target reads it in
    // (a-published-version-stays-where-it-was-published).
    let located = gathered.located()?;
    let judged_in = located.stored.name.clone();
    let tag = tag(component, &version);
    // The issues that the version's commits name, handed over with it. What
    // cannot be read stops no apply: each target and tool judges it.
    let issues = issues::of(seams, history, located, &component.name, &tag);
    // What a bolt wrote is told apart by its version too, since a person can move
    // a channel of the default branch's to one.
    let is_a_bolts = semver::Version::parse(version.as_str())
        .is_ok_and(|version| check::of_a_bolt(&version).is_some());
    let withheld = (is_a_preview || is_a_bolts)
        .then(|| keys_named(seams, &governed, &read.installations, &read.tools))
        .transpose()?;
    let head_claim = head_move.envelope.digest();
    let judged = Judged {
        seams,
        history,
        ask,
        how,
        head: &head_claim,
        again: &again,
        chain: &chain,
        at_head: &at_head,
        governed: &governed,
        as_of: as_of.as_ref(),
        component,
        table: &table,
        applied_by: applied_by.as_ref(),
        secrets: read.secrets.as_ref(),
        target,
        gathered: &gathered,
        withheld,
        verified: Verified::new(index.clone(), version.clone(), tag, judged_in).with_issues(issues),
    };

    // From here on the version may be named, so each way that the steps
    // after end is told to the tools that are on for the installation; none
    // of them reaches the answer.
    let mut told = Told::of(
        seams,
        &read.tools,
        judged.secrets,
        installation.clone(),
        judged.applied_by,
        judged.withheld.as_ref(),
        Deploy {
            installation: InstallationId::of(&installation.channel, &installation.name),
            channel: installation.channel.name.clone(),
            number: head_move.number,
            address,
            version: judged.verified.clone(),
        },
    );
    let converged = converge(&judged, installation, &mut told, asking);
    match &converged {
        // No deploy started, so there is none to tell of.
        _ if !how.tells() => {}
        Err(Unmade::Stopped(stopped)) => told.failed(stopped.step, &stopped.not),
        Err(_) => {}
        Ok(Converged {
            recorded: Some(own),
            installation,
            ..
        }) => {
            told.succeeded();
            told.replaced(|| replaced(&judged, installation, own));
        }
        Ok(Converged { already: false, .. }) => told.unreported(),
        Ok(Converged { already: true, .. }) => {}
    }
    let Converged {
        installation,
        already,
        current,
        running,
        recorded: _,
        reported,
    } = match converged {
        Ok(converged) => converged,
        Err(Unmade::Stopped(stopped)) => return Err(stopped.not),
        Err(Unmade::Declined(shown)) => {
            return Ok(Round::Ended(Came::Answered(Answered::Declined(shown))))
        }
        Err(Unmade::Moved(at)) => return Ok(Round::Moved(at)),
        Err(Unmade::Agreed) => return Ok(Round::Ended(Came::Agreed(index))),
        Err(Unmade::Another(runs)) => {
            return Ok(Round::Ended(Came::Another(version, runs)));
        }
    };

    let uncounted = match &reported {
        Ok(Report { signed: true, .. }) => {
            uncounted(seams, &at_head, &component.name, &installation.name, ask)
        }
        _ => None,
    };
    let (report, unattached) = match reported {
        Ok(report) => (Ok(report.claim), report.unattached),
        Err(not) => (Err(not), None),
    };
    let applied = Applied {
        installation: installation.name,
        component: component.name.clone(),
        channel: installation.channel.name,
        version,
        index,
        asker,
        signer: made.signer,
        member: made.member.map(|member| member.principal),
        applied: !already,
        current,
        running,
        report,
        unattached,
        uncounted,
        waits,
        stands,
        unknown_keys,
    };
    Ok(Round::Ended(Came::Answered(Answered::Applied(Box::new(
        applied,
    )))))
}

/// An apply whose head's move and version are judged: what the steps after
/// read.
struct Judged<'a> {
    seams: &'a Seams,
    history: &'a History,
    ask: &'a ApplyAsk,
    how: How<'a>,
    /// The claim of the move at the channel's head.
    head: &'a Digest,
    /// The whole check of that move, made again.
    again: &'a dyn Fn() -> SeamResult<()>,
    /// The channel's chain that the head was read from, oldest first.
    chain: &'a [Envelope],
    at_head: &'a Landed,
    /// What the branch may reach, and where that is placed.
    governed: &'a Governed,
    /// As of when the policy there is known, where the remote does not answer.
    as_of: Option<&'a AsOf>,
    component: &'a Component,
    table: &'a TargetTable,
    applied_by: Option<&'a AppliedBy>,
    secrets: Option<&'a Secrets>,
    target: &'a dyn Target,
    gathered: &'a check::Gathered<'a>,
    /// For a version that a bolt wrote, each credential that the policy names,
    /// which its programs may not see; none for the default branch's own.
    withheld: Option<BTreeSet<CredentialName>>,
    verified: Verified,
}

/// What the steps after the judging came to: the installation as the target
/// was handed it, whether it ran the version already, what the target
/// answered before and after, the report made of it, and the digest of the
/// one that this apply recorded, which stands where its attach then fails.
struct Converged {
    installation: Installation,
    already: bool,
    current: SeamResult<Digest>,
    running: SeamResult<Running>,
    recorded: Option<Digest>,
    reported: SeamResult<Report>,
}

/// The step that ended an apply after its version was judged, and its
/// answer, which is the apply's.
struct Stopped {
    step: Step,
    not: SeamError,
}

/// Why an apply whose version was judged put nothing live, or did not end:
/// a step stopped it, the person said no to what it showed, what it
/// showed moved before the yes given at that moment, the yes was all that was
/// asked for, or the target runs another version than the store says.
enum Unmade {
    Stopped(Stopped),
    Declined(Box<ApplyShown>),
    Moved(u64),
    Agreed,
    Another(SeamResult<Digest>),
}

impl From<Stopped> for Unmade {
    fn from(stopped: Stopped) -> Unmade {
        Unmade::Stopped(stopped)
    }
}

/// The target of an apply that started, told that it ended when this is dropped,
/// whichever step ends it.
struct Started<'a>(&'a dyn Target);

impl Drop for Started<'_> {
    fn drop(&mut self) {
        self.0.ended();
    }
}

/// An answer that ends the apply at `step`.
fn at(step: Step) -> impl Fn(SeamError) -> Stopped {
    move |not| Stopped { step, not }
}

impl Judged<'_> {
    /// Unreadable naming the hour once a run under a start is over it.
    fn in_time(&self) -> SeamResult<()> {
        match self.how {
            How::Run(under) => under.in_time(),
            _ => Ok(()),
        }
    }

    /// The folder of the version's own made, where the apply's computer makes one.
    fn stands(&self) -> SeamResult<()> {
        match self.how {
            How::Run(under) => under.stands(),
            How::Kept(_, host) => host.stands(),
            How::Whole | How::Found | How::Asked(_) => Ok(()),
        }
    }

    /// `not`, beside the hour once a run under a start is over it.
    fn beside_the_hour(&self, not: SeamError) -> SeamError {
        match self.how {
            How::Run(under) => under.beside_the_hour(not),
            _ => not,
        }
    }
}

/// Whether the drive store holds a report of `installation`, one that counts
/// or not.
fn has_run(judged: &Judged<'_>, installation: &Installation) -> Result<bool, Stopped> {
    let drive_store = judged.seams.drive_store.as_ref();
    match drive_store.reports(&installation.name, &judged.component.name) {
        Ok(_) => Ok(true),
        Err(SeamError::Absent(_)) => Ok(false),
        Err(not) => Err(at(Step::Desired)(not)),
    }
}

/// The steps of an apply after its version is judged, `told` told that the
/// deploy starts just before the target is handed the version. Where the
/// apply asks, the person is asked before that and after every check. How
/// they end is the caller's to tell.
fn converge(
    judged: &Judged<'_>,
    installation: Installation,
    told: &mut Told<'_>,
    asking: Option<&mut Asking<'_, '_>>,
) -> Result<Converged, Unmade> {
    let Judged {
        seams,
        target,
        table,
        gathered,
        verified,
        ..
    } = judged;
    let index = verified.index();

    // The store that the index's record names, opened again for the version's
    // files, the target and the report.
    let stored = stored::reopened(seams, index, verified.store()).map_err(at(Step::Store))?;

    // 5: the settings that name outputs, as the target says which do,
    // read at the revision whose gate judged the version's landing, where
    // it declares the installation with the same target; from here on the
    // target is handed no other table
    // (the-policy-is-read-from-a-landed-revision).
    let handed = output_settings::read(
        &Revisions {
            policy: seams.policy.as_ref(),
            head: judged.governed.placed_at(judged.at_head),
            judging: &gathered.judging().map_err(at(Step::Settings))?,
        },
        *target,
        installation,
        &table.profile,
    )
    .map_err(at(Step::Settings))?;
    let installation = &handed.installation;

    // 6: what the target says the installation should run, handed the
    // head, which it must answer
    // (a-channel-moves-only-from-the-version-it-is-at); and what it
    // runs, where nothing is applied if it runs the head already.
    let desired = target
        .desired(installation, &|| Ok(index.clone()))
        .map_err(at(Step::Desired))?;
    if desired != *index {
        return Err(at(Step::Desired)(SeamError::refused(
            &Source::new(Seam::Target, table.profile.as_str()),
            Why::Desired {
                channel: installation.channel.clone(),
                head: index.clone(),
                desired,
            },
            None,
        ))
        .into());
    }

    // A question before any start is asked by what needs no key
    // (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).
    if let How::Asked(_) = judged.how {
        let held = gathered.index(index).map_err(at(Step::Files))?;
        handed
            .held(&held, verified.store())
            .map_err(at(Step::Files))?;
        if let Some(asking) = asking {
            let runs = has_run(judged, installation)?;
            agreed(judged, installation, runs, asking)?;
        }
        return Err(Unmade::Agreed);
    }

    // 7: the credentials the target names for the installation, each read
    // once, before the target's tool starts; where one is not read, nothing
    // after is asked
    // (an-apply-that-cannot-read-its-credential-changes-nothing). Those
    // that the target says its run gives, as a release's in a job, are the
    // job's own token
    // (a-github-release-target-runs-gh-with-a-token-read-at-use). Any other
    // is a key, read from the installation's own place once its address,
    // which the policy gives at the landed head and at no other revision, is
    // held to the one kept where this runs
    // (a-repository-names-once-where-its-deploys-keys-are,
    // timber-gets-each-credential-through-secretspec).
    let names = target.credentials(installation).map_err(at(Step::Keys))?;
    if let How::Run(under) = judged.how {
        under.runs_its_programs();
    }
    let given = if names.is_empty() {
        Ok(Given::none())
    } else {
        given_by_its_run(*target, &names, judged.applied_by).and_then(|given| {
            if given {
                return seams.credentials.job_token(installation, &names);
            }
            let place = place::checked(seams, judged.secrets, installation, judged.applied_by)?;
            seams.credentials.read(installation, &place, &names)
        })
    }
    .map_err(|not| judged.beside_the_hour(not))
    .map_err(at(Step::Keys))?;
    let given = match &judged.withheld {
        Some(names) => given.for_a_bolts_version(names.clone()),
        None => given,
    };

    // The version is judged, so the target may take its own files up to read
    // what runs. What it makes for that goes away with this apply. The folder in
    // which a bolt's version stands is made here too, after the begin of a run, so
    // that one that can't be made ends the run with why.
    judged.stands().map_err(at(Step::Apply))?;
    let _started = Started(*target);
    target
        .starts(installation, verified, &given)
        .map_err(at(Step::Apply))?;
    let current = target.current(installation, &given);
    let already = current.as_ref() == Ok(index);
    if matches!(judged.how, How::Kept(..)) && !already {
        return Err(match current {
            Ok(_) | Err(SeamError::Absent(_)) => Unmade::Another(current),
            // A target that does not say what it runs cannot be read, and that
            // is no refusal of the version.
            Err(SeamError::Refused(refused)) => at(Step::Apply)(SeamError::unreadable(
                &refused.source,
                format!("what {} runs", installation.name),
                refused.said,
            ))
            .into(),
            Err(not) => at(Step::Apply)(not).into(),
        });
    }

    let mut acted_at = judged.ask.at;
    let every_move = || proof::every_move(&installation.channel, judged.chain);

    // 8: the version the move checked handed to the target, where it
    // runs it not already and holds the file of each output the settings
    // name, the drive store let go first, since the target's apply may
    // wait on a person; its next act opens it again
    // (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).
    if !already {
        let held = gathered.index(index).map_err(at(Step::Files))?;
        handed
            .held(&held, verified.store())
            .map_err(at(Step::Files))?;
        // What was signed for the version, gathered once for the target and
        // each tool, whole in memory before the drive store is let go. A
        // part that cannot be read stops no apply: each of them judges it.
        let taken = target.last_taken(installation, &given);
        let proof = proof::gathered(
            stored.store(),
            (index, &held),
            &installation.channel,
            judged.chain,
            proof::Since {
                runs: current.as_ref().ok(),
                taken: taken.as_ref().map(Option::as_ref),
            },
        );
        let moves = every_move().map_err(at(Step::Apply))?;
        let verified = verified.clone().with_proof(proof).with_moves(moves);
        told.carries(&verified);
        if let Some(asking) = asking {
            // Under a start, what was asked before it is asked no more.
            let runs = match judged.how {
                How::Run(_) => has_run(judged, installation)?,
                _ => !matches!(current, Err(SeamError::Absent(_))),
            };
            acted_at = agreed(judged, installation, runs, asking)?;
        }
        judged.in_time().map_err(at(Step::Apply))?;
        told.started();
        seams.drive_store.let_go();
        if let How::Run(under) = judged.how {
            under.hands(verified.version());
        }
        let made = target.apply(installation, &verified, &given);
        if let (How::Run(under), Ok(_)) = (judged.how, &made) {
            under.takes();
        }
        // A program that the hour ended is told of by the hour, beside its own
        // words.
        made.map_err(|not| judged.beside_the_hour(not))
            .and_then(|_| judged.in_time())
            .map_err(at(Step::Apply))?;
    }

    // Where it runs it already, a target that keeps the version's moves beside
    // it is handed them and the proof once more, since the channel may have
    // moved away and back with no apply between. It is no deploy: nobody is
    // asked and no tool is told, and what stops it stands in the report's
    // place.
    let kept = if already {
        target.keeps_moves(installation).and_then(|keeps| {
            if !keeps {
                return Ok(());
            }
            let held = gathered.index(index)?;
            let proof = proof::gathered(
                stored.store(),
                (index, &held),
                &installation.channel,
                judged.chain,
                proof::Since {
                    runs: Some(index),
                    taken: Ok(None),
                },
            );
            let verified = verified.clone().with_proof(proof);
            let verified = verified.with_moves(every_move()?);
            if let How::Kept(still, _) = judged.how {
                still()?;
            }
            seams.drive_store.let_go();
            target.keep_moves(installation, &verified, &given)
        })
    } else {
        Ok(())
    };

    // 9: what the target reports the installation runs after, and the
    // report claim the host makes of it
    // (timber-signs-only-what-its-own-party-observed).
    let running = kept.and_then(|()| target.report(installation, &given));
    if let (How::Run(under), Ok(running)) = (judged.how, &running) {
        if running.digest == *index {
            under.runs(index);
        }
    }
    let mut recorded = None;
    let reported = reported(
        &Observed {
            judged,
            store: stored.store(),
            installation,
            already,
            at: acted_at,
            credentials: given.fingerprints(),
        },
        &running,
        &mut recorded,
    );
    // So too a program that the hour ended after the target's apply. A report
    // that is held stands.
    let reported = match &recorded {
        Some(_) => reported,
        None => reported.map_err(|not| judged.beside_the_hour(not)),
    };
    Ok(Converged {
        installation: handed.installation,
        already,
        current,
        running,
        recorded,
        reported,
    })
}

/// The moment of the person's yes to putting `judged`'s version live on
/// `installation`, which `runs` nothing only where the target says so: the ask's
/// own where they said yes to the same in an earlier round. The drive store
/// is let go while they answer
/// (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person), and the
/// head's move is checked whole again after their yes.
fn agreed(
    judged: &Judged<'_>,
    installation: &Installation,
    runs: bool,
    asking: &mut Asking<'_, '_>,
) -> Result<u64, Unmade> {
    let checked = Checked {
        seams: judged.seams,
        history: judged.history,
        branch: &judged.ask.branch,
        at_head: judged.at_head,
        governed: judged.governed,
        as_of: judged.as_of,
        yes: asking.yes,
        component: judged.component,
        channel: &installation.channel,
        installation: &installation.name,
        head: judged.head,
        version: judged.verified.version(),
        index: judged.verified.index(),
        gathered: judged.gathered,
        runs,
    };
    let now = checked.asked().map_err(at(Step::Desired))?;
    if asking.agreed.as_ref() == Some(&now) {
        return Ok(judged.ask.at);
    }
    judged.seams.drive_store.let_go();
    let Some(yes) = (asking.question)(&now.shown) else {
        return Err(Unmade::Declined(Box::new(now.shown)));
    };
    let moved = checked.moved(&now).map_err(at(Step::Desired))?;
    asking.agreed = Some(now);
    if moved {
        return Err(Unmade::Moved(yes));
    }
    // The head's move counts still, its counted approvers among what is read
    // again (each-apply-checks-the-whole-move-it-runs).
    (judged.again)().map_err(at(Step::Desired))?;
    Ok(yes)
}

/// What an apply knew once the target converged, which its report
/// claim is made of.
struct Observed<'a, 'j> {
    judged: &'a Judged<'j>,
    /// The store the index's record names, the report attached there.
    store: &'a dyn Store,
    installation: &'a Installation,
    already: bool,
    /// The moment of the act: the ask's, or that of the person's yes.
    at: u64,
    /// The fingerprint of each key the apply handed its target.
    credentials: BTreeMap<CredentialName, Fingerprint>,
}

/// The report claim an apply answers, which the drive store holds; whether
/// this apply signed it, or found it held already; and why the version's store
/// holds no copy of it, where it took none.
struct Report {
    claim: Digest,
    signed: bool,
    unattached: Option<SeamError>,
}

/// `report`, which the drive store holds, attached to `index` in `store`: none
/// where it is there, and otherwise why it is not, such as a refusal or a store that
/// is silent, which undoes nothing of the report: an apply of the same version
/// attaches it, and timber starts none for that (timber-records-a-report-before-it-attaches-it).
fn copied(store: &dyn Store, index: &Digest, report: &Envelope) -> Option<SeamError> {
    store.attach(index, report).err()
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

/// The version that this apply replaced on `installation`: the one that the
/// newest counted report recorded before `own`, this apply's, names, among
/// those of the same channel. None where there is none, and none where it is
/// the version applied. A move that never ran has no report, so it is no
/// version before. Its issues are read as the applied version's are, and are
/// the answer in their place where they cannot be
/// (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys).
fn replaced(
    judged: &Judged<'_>,
    installation: &Installation,
    own: &Digest,
) -> SeamResult<Option<Before>> {
    let Judged {
        seams,
        history,
        ask,
        at_head,
        component,
        ref verified,
        ..
    } = *judged;
    let reporters = reporters(seams, at_head)?;
    let mut reports = acted_reports(
        &Chained(seams.drive_store.as_ref()),
        &installation.name,
        &component.name,
    )?;
    let attached = &mut reports.attached;
    if let Some(at) = attached.iter().rposition(|r| r.envelope.digest() == *own) {
        attached.truncate(at);
    }
    attached.retain(|r| r.report.channel == installation.channel.name);
    let before = match newest_of(seams, &reporters, &reports, None) {
        Ok(counted) => counted.newest.report,
        Err(SeamError::Absent(_)) => return Ok(None),
        Err(not) => return Err(not),
    };
    if before.index == *verified.index() {
        return Ok(None);
    }
    let moved = Subject::At(Moved {
        version: before.version.clone(),
        index: before.index.clone(),
    });
    let gathered = check::Gathered::of(
        seams,
        history,
        &check::Asked {
            branch: &ask.branch,
            at_head,
            component,
            subject: &moved,
            counted: None,
            at: ask.at,
            acted: false,
        },
    );
    let tag = tag(component, &before.version);
    let issues = gathered
        .located()
        .and_then(|located| issues::of(seams, history, located, &component.name, &tag));
    Ok(Some(Before {
        version: before.version,
        index: before.index,
        tag,
        issues,
    }))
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
/// (absent-refused-and-unreadable-are-three-answers), but that a store which
/// takes no copy of a report that the drive store holds leaves the report
/// the answer, and why beside it ([`copied`]). `recorded` is set to
/// its digest once the drive store holds the report that this apply signed,
/// which counts from then on, whatever its attach answers.
fn reported(
    c: &Observed<'_, '_>,
    running: &SeamResult<Running>,
    recorded: &mut Option<Digest>,
) -> SeamResult<Report> {
    let Judged {
        seams,
        ask,
        component,
        verified,
        ..
    } = c.judged;
    let store = c.store;
    let index = verified.index();
    let installation = &c.installation.name;
    let running = running.as_ref().map_err(SeamError::clone)?;
    if running.digest != *index {
        return Err(SeamError::unreadable(
            &Source::new(Seam::Target, c.judged.table.profile.as_str()),
            format!(
                "the report of {installation}, which names {} where {} was applied",
                running.digest, index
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
        let reporters = reporters(seams, c.judged.at_head)?;
        let mut reports = acted_reports(
            &Chained(seams.drive_store.as_ref()),
            installation,
            &component.name,
        )?;
        let channel = &c.installation.channel.name;
        c.judged.governed.of_its_place(&mut reports, channel);
        // No target answers a roster, so the installation is no
        // machine's instance (126).
        let counted = match newest_of(seams, &reporters, &reports, None) {
            Ok(counted) if counted.newest.report.index == *index => Some(counted.newest.claim),
            Ok(_) | Err(SeamError::Absent(_)) => None,
            Err(not) => return Err(not),
        };
        // With no run, none is signed: the newest that names the head stands,
        // also where no signer that the policy names made it.
        let newest = match (&counted, c.judged.how) {
            (Some(claim), _) => reports
                .attached
                .iter()
                .find(|r| r.envelope.digest() == *claim),
            (None, How::Kept(..)) => {
                let mut attached = reports.attached.iter();
                let newest = attached.rfind(|r| r.report.index == *index);
                Some(newest.ok_or_else(|| {
                    SeamError::absent(
                        &drive_store(),
                        format!("report of {installation} that names {index}"),
                    )
                })?)
            }
            (None, _) => None,
        };
        let unattached = match newest {
            Some(kept) => match store.claims_of(index) {
                Ok(claims) if claims.contains(&kept.envelope) => None,
                Ok(_) => copied(store, index, &kept.envelope),
                Err(not) => Some(not),
            },
            None => None,
        };
        let claim = counted.or_else(|| newest.map(|kept| kept.envelope.digest()));
        if let Some(claim) = claim {
            return Ok(Report {
                claim,
                signed: false,
                unattached,
            });
        }
    }
    c.judged.in_time()?;

    // The revision the index names, which the claim names
    // (every-claim-names-its-revision-and-its-build,
    // an-artifacts-name-points-at-its-versions-index); for an index
    // that names none, the revision its version's tag
    // names, as a promotion finds it.
    let revision = match store.read(index)? {
        Held::Manifest(Manifest::Index(meta)) => match meta.revision() {
            Some(revision) => revision.clone(),
            None => tagged(c.judged)?,
        },
        _ => {
            return Err(SeamError::unreadable(
                &Source::new(Seam::Store, BOUND),
                format!("{} as an index", index),
                Some(format!("{} holds no index", index)),
            ))
        }
    };
    let converged_at = moment::in_utc(&running.converged_at).ok_or_else(|| {
        SeamError::unreadable(
            &Source::new(Seam::Target, BOUND),
            format!("the time that installation {installation} converged"),
            Some(format!(
                "the target says {:?}, which is no RFC 3339 time; one is written as \
                 2026-11-06T18:04:11Z",
                running.converged_at
            )),
        )
    })?;
    let claim = Reported {
        installation: installation.clone(),
        component: component.name.clone(),
        channel: c.installation.channel.name.clone(),
        version: verified.version().clone(),
        index: index.clone(),
        runs: running.digest.clone(),
        converged_at,
        at: c.at,
        credentials: c.credentials.clone(),
    }
    .claim(revision);
    let envelope = names::sign(
        seams,
        claim,
        &names::origin(seams, &ask.branch)?,
        Some(&component.name),
        &ask.signer,
    )?;
    // Recorded before it is attached: a drive store that cannot record it
    // leaves it unattached, its words the report's answer
    // (timber-records-a-report-before-it-attaches-it).
    let report = InstallationReport {
        installation: installation.clone(),
        component: component.name.clone(),
        channel: c.installation.channel.name.clone(),
        index: index.clone(),
        envelope: envelope.clone(),
    };
    // Under a start the report and its run's end are one record.
    match c.judged.how {
        How::Run(under) => under.converged(seams, index, Some(report))?,
        _ => seams.drive_store.record(&Record::Report(report))?,
    }
    heads::after(seams);
    *recorded = Some(envelope.digest());
    let unattached = copied(store, index, &envelope);
    Ok(Report {
        claim: envelope.digest(),
        signed: true,
        unattached,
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
fn tagged(judged: &Judged<'_>) -> SeamResult<Revision> {
    let tag = judged.verified.tag();
    judged
        .history
        .tagged(judged.at_head, &judged.component.prefix, tag)?
        .ok_or_else(|| {
            SeamError::absent(
                &Source::history(LOCAL),
                format!("tag {tag} reached from {}", judged.at_head.revision()),
            )
        })
}
