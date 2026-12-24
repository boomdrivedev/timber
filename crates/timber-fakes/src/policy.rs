//! The fake policy: what each audience requires, for every revision or
//! for one, the claims each version requires as acceptance's, and each
//! channel's own claims, its promoters and who may sign a person's move
//! of it, the approvers it names or, none named, the signers a test lets
//! claim a promotion (a-channel-move-is-signed-by-whoever-makes-it);
//! which channels are auto and which manual, which come after
//! installations and the soak time each names, each required claim with
//! its suite and soak time as scripted, the installations each channel's
//! followers see at a revision, the givens it holds off, the channel
//! patterns it declares (each-bolt-moves-an-alpha-channel-of-its-own), and
//! the installations each revision declares, as a test scripts it
//! (every-tools-policy-spells-a-gate-with-require-policy-and-approvers). A channel carries its
//! component (a-channel-is-its-component-and-its-name), and the fake
//! gives and holds off no channel a test did not script: the channels a
//! profile gives with nothing declared are that profile's. The keeping
//! time of cache entries is the givens' thirty days unless a test sets
//! one, for every revision or for one
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed). The
//! declarations are what a test sets, for every revision or for one, and
//! otherwise the one component `repository` under the given rule
//! (`the-policy-seam-answers-the-repositorys-declarations`). What a
//! signature over the policy at a revision is about, its digests and its
//! members, and the first policy reached from a revision, are what a test
//! sets: the digest of no bytes, no root, no member and no first policy
//! where it sets none
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
//! The policy for upstream packages is what a test sets, and otherwise
//! the given, a fetch by each signer the test set, for every revision or
//! for one, that may claim one
//! (timber-reads-public-packages-through-a-pull-through-cache). What the
//! checkout declares for timber's workflow is what a test sets for the
//! checkout alone, and nothing where it sets none
//! (the-policy-is-read-from-a-landed-revision). The signers are what a
//! test sets, for every revision or for one, and otherwise each that the
//! policies held for the revision name.

use std::collections::BTreeMap;

use serde_json::json;
use timber_seams::{
    given_upstream, ActionCommit, AskedOf, Audience, ChannelId, ChannelPattern, ClaimKind,
    ComponentName, Declarations, DeclaredChannel, DeclaredInstallation, HeldChannel,
    InstallationName, Keeping, NamedSigner, Policy, PolicyChannels, PromotionPolicy, Required,
    RequiredClaim, Revision, Seam, SeamError, SeamResult, SignedOver, SoakTime, WorkflowPolicy,
};

/// The givens' keeping time, which the fake answers where a test sets
/// none
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
pub const GIVEN_KEEP_DAYS: u32 = 30;

use crate::Fake;

/// The fake policy's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyOp {
    PolicyFor,
    Channels,
    Installations,
    CacheKept,
    Declarations,
    Signers,
    SignedOver,
    FirstCounted,
    WorkflowAction,
    Workflow,
}

/// What each audience requires, at every revision and at one, the
/// channels marked auto, each with its prereleases, at every revision and
/// at one, the
/// installations each bound channel comes after and the signers that may
/// report them, the installations each channel's followers see at a
/// revision, the givens held off, each with how it would move and its
/// line, the channel patterns, the installations each revision declares, by component and
/// then name, the days cache entries are kept, at every revision and at
/// one, the declarations, at every revision and at one, what a signature
/// at each revision is about, the first policy, from every revision
/// and from one, the commit of timber's action the policy names for its
/// workflow at every revision, and what the checkout, no revision,
/// declares for timber's workflow.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PolicyState {
    every: BTreeMap<Audience, Required>,
    at: BTreeMap<(Revision, Audience), Required>,
    auto: BTreeMap<ChannelId, bool>,
    auto_at: BTreeMap<(Revision, ChannelId), bool>,
    after: BTreeMap<ChannelId, Vec<InstallationName>>,
    soaks: BTreeMap<ChannelId, SoakTime>,
    reporters: Vec<NamedSigner>,
    followers_see: BTreeMap<(Revision, ChannelId), Vec<InstallationName>>,
    holds: BTreeMap<ChannelId, (DeclaredChannel, String)>,
    patterns: BTreeMap<(String, Option<ComponentName>), ChannelPattern>,
    installations: BTreeMap<Revision, Declared>,
    keeps: Option<u32>,
    keeps_at: BTreeMap<Revision, u32>,
    declares: Option<Declarations>,
    declares_at_revision: BTreeMap<Revision, Declarations>,
    over: BTreeMap<Revision, SignedOver>,
    first: Option<Revision>,
    first_from: BTreeMap<Revision, Option<Revision>>,
    signers: Vec<NamedSigner>,
    signers_at: BTreeMap<Revision, Vec<NamedSigner>>,
    action: Option<ActionCommit>,
    workflow: WorkflowPolicy,
}

/// The installations one revision declares, by component and then name.
type Declared = BTreeMap<(Option<ComponentName>, InstallationName), DeclaredInstallation>;

/// A policy in memory.
pub type FakePolicy = Fake<PolicyState, PolicyOp>;

impl Default for FakePolicy {
    fn default() -> Self {
        Self::new()
    }
}

fn of(audience: &Audience) -> String {
    match audience {
        Audience::Acceptance => "a policy for acceptance".into(),
        Audience::Channel(channel) => format!("a policy for channel {channel}"),
        Audience::Layout => "a policy for a layout".into(),
        Audience::Upstream => "a policy for upstream packages".into(),
    }
}

impl FakePolicy {
    pub fn new() -> Self {
        Fake::with(Seam::Policy, PolicyState::default())
    }

    /// What `audience` requires at every revision: for acceptance, the
    /// claims each version requires; for a channel, its own claims, its
    /// promoters and its approvers, named or, none named, the signers the
    /// policy lets claim a promotion, answered as scripted.
    pub fn require(&self, audience: Audience, required: Required) {
        self.state().every.insert(audience, required);
    }

    /// What `audience` requires at `revision`, over what it requires at
    /// every revision (the-policy-is-read-from-a-landed-revision).
    pub fn require_at(&self, revision: &Revision, audience: Audience, required: Required) {
        self.state()
            .at
            .insert((revision.clone(), audience), required);
    }

    /// The policy names `signers` at every revision, each with what it may
    /// claim, from which the given for upstream packages takes each that
    /// may claim a fetch
    /// (timber-reads-public-packages-through-a-pull-through-cache). The
    /// signers answer gives them in place of those the policies held name.
    pub fn signers(&self, signers: &[NamedSigner]) {
        self.state().signers = signers.to_vec();
    }

    /// The policy names `signers` at `revision`, over those it names at
    /// every revision.
    pub fn signers_at(&self, revision: &Revision, signers: &[NamedSigner]) {
        self.state()
            .signers_at
            .insert(revision.clone(), signers.to_vec());
    }

    /// `channel`, where a policy is held for it, is auto at every
    /// revision, moved by the policy's move, taking prereleases too where
    /// `prereleases`; bound where its policy names a binding.
    pub fn auto(&self, channel: &ChannelId, prereleases: bool) {
        self.state().auto.insert(channel.clone(), prereleases);
    }

    /// `channel` is auto at `revision`, moved by the policy's move, taking
    /// prereleases too where `prereleases`.
    pub fn auto_at(&self, revision: &Revision, channel: &ChannelId, prereleases: bool) {
        self.state()
            .auto_at
            .insert((revision.clone(), channel.clone()), prereleases);
    }

    /// `channel` comes after `installations` at every revision, in the
    /// order named, as an installation's `after` makes it: listed auto,
    /// bound to the channel `required` binds it to and coming after them,
    /// and its
    /// policy `required` with, after its own claims, a report of each
    /// installation by those of `reporters` that may claim one of it, in
    /// the order named
    /// (an-environment-that-waits-converges-only-by-a-promotion,
    /// a-report-signer-that-names-installations-counts-only-for-them). A
    /// binding is answered as scripted, never checked, and a channel
    /// `required` binds to none is listed as its policy says, coming
    /// after none. As the policy file's profile lets claim a report the
    /// signers it lists with `report` among their kinds, and names them
    /// in each report an `after` requires
    /// (a-claim-counts-only-through-a-signer-the-policy-names), the
    /// policy for a layout lists `reporters` with what each may claim,
    /// beside the signers a test scripted it.
    pub fn after(
        &self,
        channel: &ChannelId,
        installations: &[InstallationName],
        reporters: &[NamedSigner],
        required: Required,
    ) {
        self.made_after(channel, installations, None, reporters, required);
    }

    /// `channel` comes after `installations` as [`FakePolicy::after`]
    /// scripts it, its installation naming `soak_time`: each report its
    /// policy requires is a soak for that time, and the channels answer
    /// names the soak time on it, so it moves on its requirements
    /// (a-canary-waits-for-the-first-installations-smoke-check-and-soak).
    pub fn after_soaking(
        &self,
        channel: &ChannelId,
        installations: &[InstallationName],
        soak_time: &SoakTime,
        reporters: &[NamedSigner],
        required: Required,
    ) {
        self.made_after(
            channel,
            installations,
            Some(soak_time.clone()),
            reporters,
            required,
        );
    }

    fn made_after(
        &self,
        channel: &ChannelId,
        installations: &[InstallationName],
        soak_time: Option<SoakTime>,
        reporters: &[NamedSigner],
        mut required: Required,
    ) {
        if let Required::Channel { claims, .. } = &mut required {
            claims.extend(installations.iter().map(|installation| {
                RequiredClaim {
                    kind: ClaimKind::Report,
                    check: None,
                    installation: Some(installation.clone()),
                    suite: None,
                    soak_time: soak_time.clone(),
                    signers: reporters
                        .iter()
                        .filter(|r| r.may_report(&channel.component_name(), installation))
                        .cloned()
                        .collect(),
                    asked_of: AskedOf::Every,
                }
            }));
        }
        let mut state = self.state();
        state.after.insert(channel.clone(), installations.to_vec());
        match soak_time {
            Some(soak_time) => state.soaks.insert(channel.clone(), soak_time),
            None => state.soaks.remove(channel),
        };
        for reporter in reporters {
            if !state.reporters.iter().any(|r| r.id == reporter.id) {
                state.reporters.push(reporter.clone());
            }
        }
        state
            .every
            .insert(Audience::Channel(channel.clone()), required);
    }

    /// `channel`'s followers see `installations` at `revision`, in the
    /// order named, answered as scripted, never checked
    /// (a-follow-carries-where-the-publisher-runs-each-version).
    pub fn followers_see_at(
        &self,
        revision: &Revision,
        channel: &ChannelId,
        installations: &[InstallationName],
    ) {
        self.state()
            .followers_see
            .insert((revision.clone(), channel.clone()), installations.to_vec());
    }

    /// `held` held off at every revision, moving as it says once
    /// `switch`, the line that switches it on, is written; carried in the
    /// channels answer apart from the channels in force.
    pub fn holds(&self, held: DeclaredChannel, switch: impl Into<String>) {
        self.state()
            .holds
            .insert(held.channel.clone(), (held, switch.into()));
    }

    /// `pattern` declared at every revision, carried in the channels
    /// answer apart from the channels in force and held, by name and then
    /// component, over one of that name and component set before
    /// (each-bolt-moves-an-alpha-channel-of-its-own).
    pub fn pattern(&self, pattern: ChannelPattern) {
        self.state()
            .patterns
            .insert((pattern.name.clone(), pattern.component.clone()), pattern);
    }

    /// The policy at `revision` declares `installation`, in the
    /// component its channel carries
    /// (a-channel-is-its-component-and-its-name), over one of that
    /// component and name set before.
    pub fn declares_at(&self, revision: &Revision, installation: DeclaredInstallation) {
        let key = (
            installation.channel.component.clone(),
            installation.name.clone(),
        );
        self.state()
            .installations
            .entry(revision.clone())
            .or_default()
            .insert(key, installation);
    }

    /// Cache entries kept `days` at every revision, answered written
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    pub fn keeps(&self, days: u32) {
        self.state().keeps = Some(days);
    }

    /// Cache entries kept `days` at `revision`, over the time at every
    /// revision, answered written
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    pub fn keeps_at(&self, revision: &Revision, days: u32) {
        self.state().keeps_at.insert(revision.clone(), days);
    }

    /// The repository declares `declarations` at every revision
    /// (a-version-belongs-to-a-declared-component).
    pub fn declares(&self, declarations: Declarations) {
        self.state().declares = Some(declarations);
    }

    /// The repository declares `declarations` at `revision`, over what
    /// it declares at every revision
    /// (a-version-belongs-to-a-declared-component).
    pub fn declares_at_revision(&self, revision: &Revision, declarations: Declarations) {
        self.state()
            .declares_at_revision
            .insert(revision.clone(), declarations);
    }

    /// A signature over the policy at `revision` is about `over`: its
    /// digests and the members it lets claim a promotion
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    pub fn signs_over(&self, revision: &Revision, over: SignedOver) {
        self.state().over.insert(revision.clone(), over);
    }

    /// `first` is the first policy reached from every revision
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    pub fn first_policy(&self, first: &Revision) {
        self.state().first = Some(first.clone());
    }

    /// `first` is the first policy reached from `from`, none where it is
    /// none, over the first policy reached from every revision.
    pub fn first_policy_from(&self, from: &Revision, first: Option<Revision>) {
        self.state().first_from.insert(from.clone(), first);
    }

    /// The policy names `action` as timber's action's commit for its
    /// workflow at every revision
    /// (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build).
    pub fn names_action(&self, action: &ActionCommit) {
        self.state().action = Some(action.clone());
    }

    /// What the checkout's policy declares for timber's workflow, changed
    /// by `change` from what a test set before, nothing at first; no
    /// revision declares any of it
    /// (the-policy-is-read-from-a-landed-revision).
    pub fn in_checkout(&self, change: impl FnOnce(&mut WorkflowPolicy)) {
        change(&mut self.state().workflow);
    }
}

/// The policy for a layout `scripted`, or one requiring nothing where
/// none is, listing each of `reporters` it does not list already.
fn with_reporters(scripted: Option<Required>, reporters: &[NamedSigner]) -> Required {
    let mut required = scripted.unwrap_or(Required::Layout {
        claims: vec![],
        given: false,
        signers: vec![],
    });
    if let Required::Layout { signers, .. } = &mut required {
        for reporter in reporters {
            if !signers.iter().any(|s| s.id == reporter.id) {
                signers.push(reporter.clone());
            }
        }
    }
    required
}

/// Each signer the policies held for `revision` name, one each, with all
/// they let it claim: those each audience's claims, promoters, approvers
/// and layout name, by audience, the revision's policy over every
/// revision's, and then the reporters scripted.
fn named_at(s: &PolicyState, revision: &Revision) -> Vec<NamedSigner> {
    let mut held: BTreeMap<&Audience, &Required> = s.every.iter().collect();
    held.extend(
        s.at.iter()
            .filter(|((at, _), _)| at == revision)
            .map(|((_, audience), required)| (audience, required)),
    );
    let mut signers: Vec<NamedSigner> = Vec::new();
    let named = held.into_values().flat_map(|required| {
        let of_layout: &[NamedSigner] = match required {
            Required::Layout { signers, .. } => signers,
            _ => &[],
        };
        required
            .claims()
            .iter()
            .flat_map(|c| &c.signers)
            .chain(required.promoted_by())
            .chain(required.approvers().map_or(&[][..], |a| a.signers()))
            .chain(of_layout)
    });
    for named in named.chain(&s.reporters) {
        let Some(signer) = signers.iter_mut().find(|h| h.id == named.id) else {
            signers.push(named.clone());
            continue;
        };
        for kind in &named.kinds {
            if !signer.kinds.contains(kind) {
                signer.kinds.push(*kind);
            }
        }
        for check in &named.checks {
            if !signer.checks.contains(check) {
                signer.checks.push(check.clone());
            }
        }
    }
    signers
}

impl Policy for FakePolicy {
    fn policy_for(&self, revision: &Revision, audience: &Audience) -> SeamResult<Required> {
        let given = json!({ "revision": revision, "audience": audience });
        let what = format!("{} at {revision}", of(audience));
        self.ask(PolicyOp::PolicyFor, given, what, |s, source| {
            let scripted =
                s.at.get(&(revision.clone(), audience.clone()))
                    .or_else(|| s.every.get(audience))
                    .cloned();
            match (audience, scripted) {
                (Audience::Layout, scripted) if !s.reporters.is_empty() => {
                    Ok(with_reporters(scripted, &s.reporters))
                }
                (Audience::Upstream, None) => Ok(given_upstream(
                    s.signers_at.get(revision).unwrap_or(&s.signers),
                )),
                (_, scripted) => scripted.ok_or_else(|| SeamError::absent(source, of(audience))),
            }
        })
    }

    /// A channel for each channel audience held at `revision` or at every
    /// revision, the revision's policy over every revision's, by name and
    /// then component, each in the component its identity carries
    /// (a-channel-is-its-component-and-its-name): bound where its policy
    /// names a binding, and then coming after the installations the test
    /// scripted it after, with the soak time scripted for them; auto where
    /// the test marked it so or scripted its
    /// `after`, and manual otherwise; taking prereleases as marked; its
    /// followers seeing the installations scripted for it at `revision`,
    /// none where none are. Its shape is answered as scripted, never
    /// checked. Apart from them,
    /// each given scripted held off, by name and then component, with how
    /// it would move and its line; an empty list where none is; and each
    /// pattern scripted, by name and then component.
    fn channels(&self, revision: &Revision) -> SeamResult<PolicyChannels> {
        let given = json!({ "revision": revision });
        self.ask(PolicyOp::Channels, given, "the channels", |s, _| {
            let mut scripted: BTreeMap<&ChannelId, &Required> = BTreeMap::new();
            for (audience, required) in &s.every {
                if let Audience::Channel(channel) = audience {
                    scripted.insert(channel, required);
                }
            }
            for ((at, audience), required) in &s.at {
                if let (true, Audience::Channel(channel)) = (at == revision, audience) {
                    scripted.insert(channel, required);
                }
            }
            let in_force = scripted
                .into_iter()
                .map(|(channel, required)| {
                    let auto = s
                        .auto_at
                        .get(&(revision.clone(), channel.clone()))
                        .or_else(|| s.auto.get(channel));
                    let after = match required.bound_to() {
                        Some(_) => s.after.get(channel).cloned().unwrap_or_default(),
                        None => vec![],
                    };
                    let policy = if auto.is_some() || !after.is_empty() {
                        PromotionPolicy::Auto
                    } else {
                        PromotionPolicy::Manual
                    };
                    DeclaredChannel {
                        channel: channel.clone(),
                        policy,
                        bound_to: required.bound_to().cloned(),
                        soak_time: s.soaks.get(channel).filter(|_| !after.is_empty()).cloned(),
                        after,
                        prereleases: auto.copied().unwrap_or(false),
                        followers_see: s
                            .followers_see
                            .get(&(revision.clone(), channel.clone()))
                            .cloned()
                            .unwrap_or_default(),
                    }
                })
                .collect();
            let held = s
                .holds
                .iter()
                .map(|(_, (held, switch))| HeldChannel {
                    channel: held.clone(),
                    switch: switch.clone(),
                })
                .collect();
            Ok(PolicyChannels {
                in_force,
                held,
                patterns: s.patterns.values().cloned().collect(),
            })
        })
    }

    /// The installations the test declared at `revision`, by component and
    /// then name, as set; an empty list at a revision given none.
    fn installations(&self, revision: &Revision) -> SeamResult<Vec<DeclaredInstallation>> {
        let given = json!({ "revision": revision });
        self.ask(
            PolicyOp::Installations,
            given,
            "the installations",
            |s, _| {
                Ok(s.installations
                    .get(revision)
                    .map(|declared| declared.values().cloned().collect())
                    .unwrap_or_default())
            },
        )
    }

    /// The time set at `revision`, or at every revision, written;
    /// otherwise the givens' thirty days, given
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn cache_kept(&self, revision: &Revision) -> SeamResult<Keeping> {
        let given = json!({ "revision": revision });
        self.ask(PolicyOp::CacheKept, given, "the keeping time", |s, _| {
            Ok(match s.keeps_at.get(revision).copied().or(s.keeps) {
                Some(days) => Keeping { days, given: false },
                None => Keeping {
                    days: GIVEN_KEEP_DAYS,
                    given: true,
                },
            })
        })
    }

    fn declarations(&self, revision: &Revision) -> SeamResult<Declarations> {
        let given = json!({ "revision": revision });
        self.ask(
            PolicyOp::Declarations,
            given,
            format!("the declarations at {revision}"),
            |s, _| {
                Ok(s.declares_at_revision
                    .get(revision)
                    .or(s.declares.as_ref())
                    .cloned()
                    .unwrap_or_else(Declarations::one_component))
            },
        )
    }

    /// The signers the test set at `revision`, or at every revision;
    /// otherwise each that the policies held for it name ([`named_at`]).
    fn signers(&self, revision: &Revision) -> SeamResult<Vec<NamedSigner>> {
        let given = json!({ "revision": revision });
        self.ask(
            PolicyOp::Signers,
            given,
            format!("the signers at {revision}"),
            |s, _| {
                Ok(match s.signers_at.get(revision) {
                    Some(signers) => signers.clone(),
                    None if !s.signers.is_empty() => s.signers.clone(),
                    None => named_at(s, revision),
                })
            },
        )
    }

    /// What the test set at `revision`; the digest of no bytes, no root
    /// and no member where it set none.
    fn signed_over(&self, revision: &Revision) -> SeamResult<SignedOver> {
        let given = json!({ "revision": revision });
        self.ask(
            PolicyOp::SignedOver,
            given,
            format!("what a signature at {revision} is over"),
            |s, _| {
                Ok(s.over
                    .get(revision)
                    .cloned()
                    .unwrap_or_else(SignedOver::nothing))
            },
        )
    }

    /// The first policy the test set from `revision`, or from every
    /// revision; none where it set none.
    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        let given = json!({ "revision": revision });
        self.ask(
            PolicyOp::FirstCounted,
            given,
            format!("the first policy reached from {revision}"),
            |s, _| {
                Ok(match s.first_from.get(revision) {
                    Some(first) => first.clone(),
                    None => s.first.clone(),
                })
            },
        )
    }

    fn workflow_action(&self, revision: &Revision) -> SeamResult<Option<ActionCommit>> {
        let given = json!({ "revision": revision });
        self.ask(
            PolicyOp::WorkflowAction,
            given,
            format!("the commit of timber's action at {revision}"),
            |s, _| Ok(s.action.clone()),
        )
    }

    /// What the test set for the checkout, and none of what it set at a
    /// revision; no pattern, no installation and no commit where it set
    /// none.
    fn workflow(&self) -> SeamResult<WorkflowPolicy> {
        self.ask(
            PolicyOp::Workflow,
            json!({}),
            "the workflow's policy in the checkout",
            |s, _| Ok(s.workflow.clone()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Fault, Times};
    use timber_seams::{AgentRules, Approvers, ChannelName, Digest, RootFile, SignerId};

    fn chuck() -> NamedSigner {
        NamedSigner {
            id: SignerId::new("chuck"),
            verified_by: "mbr_7Q2@acme".into(),
            kinds: vec![ClaimKind::Promotion],
            checks: vec![],
            root: None,
            installations: None,
        }
    }

    /// What a test sets for a revision is answered as set, the calls
    /// naming the revision; another revision is answered the digest of
    /// no bytes, no root and no member.
    #[test]
    fn the_digests_set_for_a_revision_are_answered_as_set() {
        let policy = FakePolicy::new();
        let b = Revision::new("b");
        let over = SignedOver {
            policy: Digest::of(b"policy"),
            roots: vec![RootFile {
                name: "acme".into(),
                path: ".config/timber/roots/acme.json".into(),
                digest: Digest::of(b"acme"),
            }],
            members: vec![chuck()],
        };
        policy.signs_over(&b, over.clone());
        assert_eq!(policy.signed_over(&b).unwrap(), over);
        assert_eq!(
            policy.signed_over(&Revision::new("a")).unwrap(),
            SignedOver::nothing()
        );
        let calls = policy.calls();
        assert_eq!(calls[0].op, PolicyOp::SignedOver);
        assert_eq!(calls[0].given, json!({ "revision": "b" }));
    }

    /// The first policy a test sets is answered, from one revision over
    /// every revision, none where none is set; and a test scripts it
    /// unreadable.
    #[test]
    fn the_first_policy_set_is_answered() {
        let policy = FakePolicy::new();
        let (a, b, c) = (Revision::new("a"), Revision::new("b"), Revision::new("c"));
        assert_eq!(policy.first_counted(&c).unwrap(), None);
        policy.first_policy(&b);
        policy.first_policy_from(&a, None);
        assert_eq!(policy.first_counted(&c).unwrap(), Some(b));
        assert_eq!(policy.first_counted(&a).unwrap(), None);
        policy.fault(
            PolicyOp::FirstCounted,
            Fault::Unreadable("not read".into()),
            Times::Once,
        );
        assert!(matches!(
            policy.first_counted(&c),
            Err(SeamError::Unreadable(_))
        ));
        assert_eq!(policy.calls()[1].op, PolicyOp::FirstCounted);
    }

    /// An installation declared at a revision, and a pattern declared at
    /// every revision, are none of the checkout's: the workflow's policy
    /// is empty, and is not absent.
    #[test]
    fn the_workflows_policy_holds_nothing_declared_at_a_revision() {
        let policy = FakePolicy::new();
        let at = Revision::new("a");
        policy.declares_at(
            &at,
            DeclaredInstallation {
                name: InstallationName::new("cache"),
                channel: ChannelId::new(None, ChannelName::new("beta")),
                waits: false,
                approvers: vec![],
                target: None,
                applied_by: None,
                setup: vec![],
                address: None,
                agents: AgentRules::default(),
            },
        );
        policy.pattern(ChannelPattern {
            component: None,
            name: "alpha/*".into(),
            branches: timber_seams::BranchPattern::new("bolt/*"),
        });
        assert_eq!(policy.installations(&at).unwrap().len(), 1);
        assert_eq!(policy.workflow(), Ok(WorkflowPolicy::default()));
    }

    /// The commit a test sets for the checkout is answered, and the one
    /// ask recorded names no revision.
    #[test]
    fn the_workflows_policy_carries_the_commit_set_for_the_checkout() {
        let policy = FakePolicy::new();
        let set = WorkflowPolicy {
            action: Some(ActionCommit::new(
                "ac1f56638787cfcb935fb41984584ae95ca201f5",
            )),
            ..WorkflowPolicy::default()
        };
        policy.in_checkout(|checkout| *checkout = set.clone());
        assert_eq!(policy.workflow(), Ok(set));
        let calls = policy.calls();
        assert_eq!(calls.len(), 1, "{calls:?}");
        assert_eq!(calls[0].op, PolicyOp::Workflow);
        assert_eq!(calls[0].given, json!({}));
    }

    /// A fault a test scripts is the answer.
    #[test]
    fn the_workflows_policy_is_unreadable_where_a_test_scripts_it() {
        let policy = FakePolicy::new();
        policy.fault(
            PolicyOp::Workflow,
            Fault::Unreadable("not read".into()),
            Times::Once,
        );
        assert!(matches!(policy.workflow(), Err(SeamError::Unreadable(_))));
        assert_eq!(policy.workflow(), Ok(WorkflowPolicy::default()));
    }

    /// `id`, who may claim each of `kinds`.
    fn listed(id: &str, kinds: &[ClaimKind]) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: format!("{id}'s key"),
            kinds: kinds.to_vec(),
            ..chuck()
        }
    }

    /// The signers set at a revision are its answer, and those set at
    /// every revision any other's, each call recorded with its revision;
    /// and a test scripts the answer unreadable.
    #[test]
    fn signers_set_at_a_revision_stand_over_those_set_at_every_one() {
        let policy = FakePolicy::new();
        let (laptop, main) = (
            listed("laptop", &[ClaimKind::Provenance]),
            listed("main", &[ClaimKind::Promotion]),
        );
        let (at, other) = (Revision::new("7b0e3d9"), Revision::new("4f2a9c1"));
        policy.signers(&[laptop.clone(), main.clone()]);
        policy.signers_at(&at, std::slice::from_ref(&main));
        assert_eq!(Policy::signers(&policy, &at), Ok(vec![main.clone()]));
        assert_eq!(Policy::signers(&policy, &other), Ok(vec![laptop, main]));
        let calls = policy.calls();
        assert_eq!(calls[0].op, PolicyOp::Signers);
        assert_eq!(calls[0].given, json!({ "revision": "7b0e3d9" }));
        policy.fault(
            PolicyOp::Signers,
            Fault::Unreadable("not read".into()),
            Times::Once,
        );
        assert!(matches!(
            Policy::signers(&policy, &at),
            Err(SeamError::Unreadable(_))
        ));
    }

    /// With no signers set, `host`, whom acceptance names for a provenance
    /// and `beta` as a promoter, is answered once with both kinds.
    #[test]
    fn with_none_set_the_signers_are_those_the_policies_name() {
        let policy = FakePolicy::new();
        let at = Revision::new("4f2a9c1");
        policy.require(
            Audience::Acceptance,
            Required::Acceptance {
                claims: vec![RequiredClaim {
                    kind: ClaimKind::Provenance,
                    check: None,
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: vec![listed("host", &[ClaimKind::Provenance])],
                    asked_of: AskedOf::Every,
                }],
            },
        );
        policy.require_at(
            &at,
            Audience::Channel(ChannelId::new(None, ChannelName::new("beta"))),
            Required::Channel {
                claims: vec![],
                bound_to: None,
                promoted_by: vec![listed("host", &[ClaimKind::Promotion])],
                approvers: Approvers::NoneNamed(vec![]),
            },
        );
        assert_eq!(
            Policy::signers(&policy, &at),
            Ok(vec![listed(
                "host",
                &[ClaimKind::Provenance, ClaimKind::Promotion]
            )])
        );
        assert_eq!(
            Policy::signers(&FakePolicy::new(), &at),
            Ok(vec![]),
            "a policy that names no signer"
        );
    }
}
