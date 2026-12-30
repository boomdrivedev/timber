//! The reading of a whole policy: each part of it that an apply reads,
//! judged at once, and each part that cannot be read refused naming it.
//! `timber check` runs it over a checkout before a merge, and
//! [`crate::apply`] runs it at the branch's landed head before it reads
//! anything else, so the two refuse the same policy in the same words.
//!
//! It judges [`Stated`], the answers of the policy seam, and never where
//! they were read: at a landed revision, for an apply
//! (the-policy-is-read-from-a-landed-revision), or in a checkout, which
//! governs nothing. The settings of a target are the target's alone to
//! read (timber-keeps-no-credential), so the reading asks each
//! installation's target the credentials its settings name, which opens
//! none and asks nothing of what the installation runs. A target is the
//! one the binding's maker makes from the repository's definition of its
//! adapter, and otherwise the one bound by the adapter's name
//! (timber-meets-each-system-through-an-adapter).

use std::collections::BTreeMap;

use timber_seams::{
    ActionCommit, Adapters, Audience, ChannelId, ChannelPattern, CiWords, ComponentName,
    Declarations, DeclaredInstallation, Installation, InstallationName, Policy, Required, Revision,
    Seam, SeamError, SeamResult, Seams, Secrets, Source, Target, TargetProfile, TargetTable,
    ToolTold,
};

use crate::actions::given_by_its_run;
use crate::place::{self, Placed};
use crate::BOUND;

/// What a policy states of each part an apply reads, each the policy
/// seam's answer or why it gave none. No part is optional, so whoever
/// makes one answers every part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stated {
    pub declarations: SeamResult<Declarations>,
    pub installations: SeamResult<Vec<DeclaredInstallation>>,
    /// The claims each version requires, absent where the policy writes
    /// none.
    pub acceptance: SeamResult<Required>,
    /// The policy of each channel that an installation follows, once
    /// each, in the installations' order.
    pub channels: Vec<SeamResult<Required>>,
    pub action: SeamResult<Option<ActionCommit>>,
    /// Where the repository's keys are, none where the policy writes no
    /// `[secrets]`.
    pub secrets: SeamResult<Option<Secrets>>,
    /// Each tool that is told of deploys, and of which.
    pub tools: SeamResult<Vec<ToolTold>>,
}

impl Stated {
    /// What `policy` states at `revision`, a landed revision
    /// (the-policy-is-read-from-a-landed-revision).
    pub fn at(policy: &dyn Policy, revision: &Revision) -> Stated {
        let installations = policy.installations(revision);
        Stated {
            declarations: policy.declarations(revision),
            acceptance: policy.policy_for(revision, &Audience::Acceptance),
            channels: followed(&installations)
                .into_iter()
                .map(|channel| policy.policy_for(revision, &Audience::Channel(channel)))
                .collect(),
            action: policy.workflow_action(revision),
            secrets: policy.secrets(revision),
            tools: policy.tools_told(revision),
            installations,
        }
    }
}

/// Each channel that one of `installations` follows, once each, in their
/// order; none where they could not be read.
pub fn followed(installations: &SeamResult<Vec<DeclaredInstallation>>) -> Vec<ChannelId> {
    let mut channels = Vec::new();
    for installation in installations.iter().flatten() {
        if !channels.contains(&installation.channel) {
            channels.push(installation.channel.clone());
        }
    }
    channels
}

/// The installation an apply asks for: its name, in the component named
/// or, with none named, in whichever declares it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AskedFor<'a> {
    pub component: Option<&'a ComponentName>,
    pub installation: &'a InstallationName,
}

impl AskedFor<'_> {
    fn is(&self, declared: &DeclaredInstallation) -> bool {
        declared.name == *self.installation
            && self
                .component
                .is_none_or(|component| declared.channel.component_name() == *component)
    }
}

/// Whom a policy is read for.
#[derive(Clone, Copy, Debug)]
pub enum ReadFor<'a> {
    /// An apply, of the one installation that it asks for.
    Apply(AskedFor<'a>),
    /// A check of the whole policy before a merge, with the channel patterns
    /// that the policy declares.
    Check(&'a [ChannelPattern]),
}

/// An installation's target as the reading finds it: made by the
/// binding's maker from the repository's definition of the table's
/// adapter where the policy carries one, or bound by the adapter's name.
pub enum FoundTarget<'a> {
    Made(Box<dyn Target>),
    Bound(&'a dyn Target),
}

impl FoundTarget<'_> {
    pub fn target(&self) -> &dyn Target {
        match self {
            FoundTarget::Made(made) => made.as_ref(),
            FoundTarget::Bound(bound) => *bound,
        }
    }
}

/// The targets an installation's is found among: those bound, by their
/// names, and the binding's maker of targets from the repository's
/// definitions.
#[derive(Clone, Copy)]
pub struct Targets<'a> {
    pub bound: &'a BTreeMap<TargetProfile, Box<dyn Target>>,
    pub adapters: &'a dyn Adapters,
}

impl<'a> Targets<'a> {
    /// The targets `seams` binds.
    pub fn bound_in(seams: &'a Seams) -> Targets<'a> {
        Targets {
            bound: &seams.targets,
            adapters: seams.adapters.as_ref(),
        }
    }

    /// The target of an installation whose target table is `table`: the
    /// one the binding's maker makes from the repository's definition of
    /// the table's adapter where the policy carries one, what stops the
    /// maker the answer (timber-meets-each-system-through-an-adapter), and
    /// otherwise the one bound by the adapter's name, absent naming the
    /// profile where none is (the-host-binds-its-seams-in-one-file).
    pub fn of(&self, table: &TargetTable) -> SeamResult<FoundTarget<'a>> {
        match &table.definition {
            Some(definition) => self
                .adapters
                .defined(&table.profile, definition)
                .map(FoundTarget::Made),
            None => self
                .bound
                .get(&table.profile)
                .map(|bound| FoundTarget::Bound(bound.as_ref()))
                .ok_or_else(|| {
                    SeamError::absent(
                        &Source::new(Seam::Target, BOUND),
                        format!("target profile {}", table.profile),
                    )
                }),
        }
    }

    /// Whether neither the repository nor the binding gives the adapter
    /// `table` names.
    fn lacks(&self, table: &TargetTable) -> bool {
        table.definition.is_none() && !self.bound.contains_key(&table.profile)
    }
}

/// A policy in which the reading refused nothing: its declarations, where
/// its keys are, each tool it tells of deploys, and each installation it
/// declares with its target.
pub struct Reading<'a> {
    pub declarations: Declarations,
    pub secrets: Option<Secrets>,
    pub tools: Vec<ToolTold>,
    pub installations: Vec<ReadInstallation<'a>>,
}

/// An installation the reading read, as the policy declares it; its target;
/// and `handed`, the installation as that target is handed it, its settings as
/// the target gives them ([`Target::settings_handed`]). The last two are none
/// where it names no target, or where it is another than the one asked for and
/// this host lacks its adapter.
pub struct ReadInstallation<'a> {
    pub declared: DeclaredInstallation,
    pub target: Option<FoundTarget<'a>>,
    pub handed: Option<Installation>,
}

impl<'a> ReadInstallation<'a> {
    fn found(declared: DeclaredInstallation, found: Option<Found<'a>>) -> ReadInstallation<'a> {
        let (target, handed) = found.map(|f| (f.target, f.installation)).unzip();
        ReadInstallation {
            declared,
            target,
            handed,
        }
    }
}

/// What `stated` declares, or each part of it that is refused, once each,
/// in this order: the declarations; the channels and installations; the
/// claims of acceptance, and then of each channel followed, one the policy
/// writes none for passed over; the workflow's action; where the keys are;
/// the tools told of deploys;
/// and each installation's target, in the installations' order, and that it
/// reads a key where the policy says nothing of where the keys are. A part
/// refused hides no other.
///
/// An installation that names no target is absent naming its target where
/// it names what runs its apply, or is the one asked for, and otherwise
/// passes, since nothing applies it. A target's settings are read by
/// asking it the credentials they name. For an apply, another
/// installation whose adapter neither the repository nor the binding gives
/// is passed over, since the host that applies it may define the adapter;
/// for a check, it is absent naming the adapter, since what cannot be judged
/// does not pass (a-gate-check-fails-what-it-cannot-read).
///
/// An installation whose target names a key, a credential that is not its
/// job's own token, is refused where the policy holds no `[secrets]`
/// (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42): for an
/// apply, the one asked for alone, since another's keys are none of that
/// apply's, and for a check, each, whatever runs it. It is read of the
/// policy alone: the address kept where an apply runs is that apply's to
/// ask.
///
/// A check refuses each preview that would go out over another channel's, or over
/// another installation ([`place::apart`]). An apply asks that of its own
/// installation alone, so one bad preview stops no other installation. `ci` is what the refusal says of the CI service it is of.
pub fn reading<'a>(
    stated: Stated,
    targets: Targets<'a>,
    of: ReadFor<'_>,
    ci: &CiWords,
) -> Result<Reading<'a>, Vec<SeamError>> {
    let asked = match of {
        ReadFor::Apply(asked) => Some(asked),
        ReadFor::Check(_) => None,
    };
    let mut refused = Refused::default();
    let declarations = refused.or(stated.declarations);
    let installations = refused.or(stated.installations);
    for claims in std::iter::once(stated.acceptance).chain(stated.channels) {
        if !matches!(claims, Err(SeamError::Absent(_))) {
            refused.or(claims);
        }
    }
    refused.or(stated.action);
    let secrets = refused.or(stated.secrets);
    let tools = refused.or(stated.tools);
    let names_no_store = matches!(secrets, Some(None));
    let installations: Vec<ReadInstallation<'a>> = installations
        .into_iter()
        .flatten()
        .map(|declared| {
            let is_asked = asked.is_some_and(|asked| asked.is(&declared));
            let another = asked.is_some() && !is_asked;
            let found = refused
                .or(target(&declared, targets, is_asked, another))
                .flatten();
            if names_no_store && !another && found.as_ref().is_some_and(|f| f.reads_a_key) {
                refused.or::<()>(Err(place::no_store(
                    &declared.channel,
                    &declared.name,
                    declared.applied_by.as_ref(),
                    ci,
                )));
            }
            ReadInstallation::found(declared, found)
        })
        .collect();
    if let ReadFor::Check(patterns) = of {
        let placed: Vec<Placed<'_>> = installations.iter().filter_map(Placed::of).collect();
        for preview in &placed {
            refused.or(place::apart(preview, None, &placed, patterns));
        }
    }
    match declarations {
        Some(declarations) if refused.0.is_empty() => Ok(Reading {
            declarations,
            secrets: secrets.flatten(),
            tools: tools.unwrap_or_default(),
            installations,
        }),
        _ => Err(refused.0),
    }
}

/// Each of `declared` whose adapter this host has, with its target, for an apply
/// of another installation.
pub(crate) fn others<'a, 'd>(
    declared: impl Iterator<Item = &'d DeclaredInstallation>,
    targets: Targets<'a>,
) -> SeamResult<Vec<ReadInstallation<'a>>> {
    declared
        .filter(|declared| declared.target.is_some())
        .map(|declared| {
            let found = target(declared, targets, false, true)?;
            Ok(ReadInstallation::found(declared.clone(), found))
        })
        .collect()
}

/// The answers refused, in order, each once.
#[derive(Default)]
struct Refused(Vec<SeamError>);

impl Refused {
    /// What `answer` answers, or none, its refusal kept.
    fn or<T>(&mut self, answer: SeamResult<T>) -> Option<T> {
        match answer {
            Ok(value) => Some(value),
            Err(not) => {
                if !self.0.contains(&not) {
                    self.0.push(not);
                }
                None
            }
        }
    }
}

/// An installation's target, and whether a credential that its settings
/// name is a key, and not its job's own token.
struct Found<'a> {
    target: FoundTarget<'a>,
    installation: Installation,
    reads_a_key: bool,
}

/// The target of `declared`, its settings read, as [`reading`] says:
/// `is_asked` where it is the one an apply asks for, and `another` where
/// an apply asks for another.
fn target<'a>(
    declared: &DeclaredInstallation,
    targets: Targets<'a>,
    is_asked: bool,
    another: bool,
) -> SeamResult<Option<Found<'a>>> {
    let Some(table) = &declared.target else {
        if is_asked || declared.applied_by.is_some() {
            return Err(SeamError::absent(
                &Source::new(Seam::Policy, BOUND),
                format!(
                    "target of installation {} of {}",
                    declared.name,
                    declared.channel.component_name()
                ),
            ));
        }
        return Ok(None);
    };
    if another && targets.lacks(table) {
        return Ok(None);
    }
    let target = targets.of(table)?;
    let applied_by = declared.applied_by.as_ref();
    let settings = target
        .target()
        .settings_handed(&table.settings, applied_by)?;
    let installation = Installation {
        name: declared.name.clone(),
        channel: declared.channel.clone(),
        waits: declared.waits,
        settings,
    };
    let credentials = target.target().credentials(&installation)?;
    let given = given_by_its_run(target.target(), &credentials, applied_by)?;
    Ok(Some(Found {
        target,
        installation,
        reads_a_key: !credentials.is_empty() && !given,
    }))
}
