//! The fake policy: what each audience requires, for every revision or
//! for one, the claims each version requires as acceptance's, and each
//! channel's own claims, its promoters and who may sign a person's move
//! of it, the approvers it names or, none named, the signers a test lets
//! claim a promotion (a-channel-move-is-signed-by-whoever-makes-it);
//! which channels are auto and which manual, which come after
//! installations, the givens it holds off, and the installations each
//! revision declares, as a test scripts it
//! (every-tools-policy-spells-a-gate-with-require-policy-and-approvers). A channel carries its
//! component (a-channel-is-its-component-and-its-name), and the fake
//! gives and holds off no channel a test did not script: the channels a
//! profile gives with nothing declared are that profile's. The keeping
//! time of cache entries is the givens' thirty days unless a test sets
//! one, for every revision or for one
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed). The
//! declarations are what a test sets, for every revision or for one, and
//! otherwise the one component `repository` under the given rule
//! (`the-policy-seam-answers-the-repositorys-declarations`). The trust
//! domains it pins are what a test sets, for every revision or for one,
//! and none otherwise
//! (a-policy-pins-its-trust-domain-by-its-first-entry).

use std::collections::BTreeMap;

use serde_json::json;
use timber_seams::{
    AskedOf, Audience, ChannelId, ClaimKind, ComponentName, Declarations, DeclaredChannel,
    DeclaredInstallation, HeldChannel, InstallationName, Keeping, NamedSigner, PinnedDomain,
    Policy, PolicyChannels, PromotionPolicy, Required, RequiredClaim, Revision, Seam, SeamError,
    SeamResult,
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
    Domains,
}

/// What each audience requires, at every revision and at one, the
/// channels marked auto, each with its prereleases, at every revision and
/// at one, the
/// installations each bound channel comes after and the signers that may
/// report them, the givens held off, each with how it would move and its
/// line, the installations each revision declares, by component and
/// then name, the days cache entries are kept, at every revision and at
/// one, the declarations, at every revision and at one, and the trust
/// domains pinned, at every revision and at one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PolicyState {
    every: BTreeMap<Audience, Required>,
    at: BTreeMap<(Revision, Audience), Required>,
    auto: BTreeMap<ChannelId, bool>,
    auto_at: BTreeMap<(Revision, ChannelId), bool>,
    after: BTreeMap<ChannelId, Vec<InstallationName>>,
    reporters: Vec<NamedSigner>,
    holds: BTreeMap<ChannelId, (DeclaredChannel, String)>,
    installations: BTreeMap<Revision, Declared>,
    keeps: Option<u32>,
    keeps_at: BTreeMap<Revision, u32>,
    declares: Option<Declarations>,
    declares_at_revision: BTreeMap<Revision, Declarations>,
    pins: BTreeMap<String, PinnedDomain>,
    pins_at: BTreeMap<Revision, BTreeMap<String, PinnedDomain>>,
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
    /// installation by `reporters`, in the order named
    /// (an-environment-that-waits-converges-only-by-a-promotion). A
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
        mut required: Required,
    ) {
        if let Required::Channel { claims, .. } = &mut required {
            claims.extend(installations.iter().map(|installation| RequiredClaim {
                kind: ClaimKind::Report,
                check: None,
                installation: Some(installation.clone()),
                signers: reporters.to_vec(),
                asked_of: AskedOf::Every,
            }));
        }
        let mut state = self.state();
        state.after.insert(channel.clone(), installations.to_vec());
        for reporter in reporters {
            if !state.reporters.iter().any(|r| r.id == reporter.id) {
                state.reporters.push(reporter.clone());
            }
        }
        state
            .every
            .insert(Audience::Channel(channel.clone()), required);
    }

    /// `held` held off at every revision, moving as it says once
    /// `switch`, the line that switches it on, is written; carried in the
    /// channels answer apart from the channels in force.
    pub fn holds(&self, held: DeclaredChannel, switch: impl Into<String>) {
        self.state()
            .holds
            .insert(held.channel.clone(), (held, switch.into()));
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

    /// The policy pins `domain` under the root `root` at every revision,
    /// over a pin of that root set before
    /// (a-policy-pins-its-trust-domain-by-its-first-entry).
    pub fn pins(&self, root: impl Into<String>, domain: timber_seams::Digest) {
        let root = root.into();
        self.state()
            .pins
            .insert(root.clone(), PinnedDomain { root, domain });
    }

    /// The policy at `revision` pins `domain` under the root `root`; a
    /// revision given a pin of its own answers its own pins alone, over
    /// those at every revision.
    pub fn pins_at(
        &self,
        revision: &Revision,
        root: impl Into<String>,
        domain: timber_seams::Digest,
    ) {
        let root = root.into();
        self.state()
            .pins_at
            .entry(revision.clone())
            .or_default()
            .insert(root.clone(), PinnedDomain { root, domain });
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

impl Policy for FakePolicy {
    fn policy_for(&self, revision: &Revision, audience: &Audience) -> SeamResult<Required> {
        let given = json!({ "revision": revision, "audience": audience });
        self.ask(PolicyOp::PolicyFor, given, of(audience), |s, source| {
            let scripted =
                s.at.get(&(revision.clone(), audience.clone()))
                    .or_else(|| s.every.get(audience))
                    .cloned();
            match (audience, scripted) {
                (Audience::Layout, scripted) if !s.reporters.is_empty() => {
                    Ok(with_reporters(scripted, &s.reporters))
                }
                (_, scripted) => scripted.ok_or_else(|| SeamError::absent(source, of(audience))),
            }
        })
    }

    /// A channel for each channel audience held at `revision` or at every
    /// revision, the revision's policy over every revision's, by name and
    /// then component, each in the component its identity carries
    /// (a-channel-is-its-component-and-its-name): bound where its policy
    /// names a binding, and then coming after the installations the test
    /// scripted it after; auto where the test marked it so or scripted its
    /// `after`, and manual otherwise; taking prereleases as marked. Its
    /// shape is answered as scripted, never checked. Apart from them,
    /// each given scripted held off, by name and then component, with how
    /// it would move and its line; an empty list where none is.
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
                        after,
                        prereleases: auto.copied().unwrap_or(false),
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
            Ok(PolicyChannels { in_force, held })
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

    /// The domains set at `revision`, or else at every revision, in order
    /// by the root's name; an empty list at a revision given none.
    fn domains(&self, revision: &Revision) -> SeamResult<Vec<PinnedDomain>> {
        let given = json!({ "revision": revision });
        self.ask(PolicyOp::Domains, given, "the pinned domains", |s, _| {
            Ok(s.pins_at
                .get(revision)
                .unwrap_or(&s.pins)
                .values()
                .cloned()
                .collect())
        })
    }
}
