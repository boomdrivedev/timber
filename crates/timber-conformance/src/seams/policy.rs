//! The policy's group: the claims an audience requires, the channels and
//! the installations a policy declares, each with its setup or none
//! (an-installation-applied-in-ci-names-its-setup), at its address or none
//! (an-installations-address-is-declared-in-its-policy) and with its rules
//! for agents' acts (an-agents-act-passes-its-installations-rules), and its
//! components
//! (a-version-belongs-to-a-declared-component,
//! a-channel-is-its-component-and-its-name), each signer bound to the
//! claims it may make as a policy keeps it
//! (a-claim-counts-only-through-a-signer-the-policy-names), and the
//! declarations the policy answers
//! (`the-policy-seam-answers-the-repositorys-declarations`); and what a
//! member's signature over the policy is about, with the first policy
//! reached from a revision
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it);
//! and what starts a publish, at a revision and in the checkout
//! (a-publish-names-what-runs-it-as-an-apply-does);
//! and what the checkout alone declares for timber's workflow
//! (the-policy-is-read-from-a-landed-revision); and the tools it tells of
//! deploys; and a key that timber does
//! not know, refused in the policy in force and left out of an older
//! revision's
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).

use serde_json::json;
use std::collections::BTreeMap;

use timber_seams::{
    AccessTime, ActionCommit, AgentRules, AppliedBy, Approvers, AskedOf, Audience, BranchPattern,
    BuildTask, ChannelId, ChannelName, ChannelPattern, Check, ClaimKind, CodeBuild, Component,
    ComponentName, CredentialName, Declarations, DeclaredChannel, DeclaredInstallation, Ecosystem,
    HeldChannel, InstallationAddress, InstallationId, InstallationName, IntegrationName,
    NamedSigner, OutputName, Policy, PolicyDigests, PromotionPolicy, ReleaseBinding, Required,
    RequiredClaim, Revision, Seam, SeamError, SetupName, SignerId, SoakTime, StartedBy, Suite,
    TargetProfile, TargetTable, Team, ToolTold, UnknownKey, WorkflowPolicy,
};

use crate::seams::{absent, unreadable};
use crate::{ok, Rig, Scenario};

pub const GROUP: &str = "policy";

/// The root of a trusted root's file that a rig names beside the domain a
/// member is listed under.
pub const AUTHORITY: &str = "authority";

/// A policy, made new for each scenario.
pub trait PolicyRig: Rig {
    fn policy(&self) -> &dyn Policy;

    /// A landed revision at which the policy declares what each audience
    /// of `policies` requires, and nothing for any other audience but a
    /// channel one of them is bound to, which a profile that binds a
    /// channel only to one it declares
    /// (a-channel-is-its-component-and-its-name) declares requiring no
    /// claim.
    fn at(&self, policies: &[(Audience, Required)]) -> Revision;

    /// A landed revision at which the repository declares `components`
    /// (none: the one component of its own) and each of `channels`, in the
    /// component it names, moving as it says and requiring no claim.
    fn declaring(&self, components: &[ComponentName], channels: &[DeclaredChannel]) -> Revision;

    /// The channels the profile lists for a repository declaring
    /// `components` with no channel declared, which it lists beside the
    /// declared like any of them; none where it gives none
    /// (a-channel-is-its-component-and-its-name).
    fn given(&self, components: &[ComponentName]) -> Vec<DeclaredChannel>;

    /// The givens the profile holds off for a repository declaring
    /// `components` with no channel declared, each with how it would move
    /// and the line that switches it on, in the order the channels answer
    /// carries them; none where it holds none.
    fn held(&self, components: &[ComponentName]) -> Vec<HeldChannel>;

    /// A landed revision at which the repository, declaring no component,
    /// declares each of `installations` as written, and each channel one of
    /// them names that its profile does not give, moving by a promotion
    /// alone and requiring no claim.
    fn installations(&self, installations: &[Declares]) -> Revision;

    /// A landed revision at which the repository, declaring no component,
    /// declares each of `installations` as [`PolicyRig::installations`]
    /// does, and names `seen` as the installations `channel`'s followers
    /// see, in that order
    /// (a-follow-carries-where-the-publisher-runs-each-version).
    fn followed(
        &self,
        installations: &[Declares],
        channel: &ChannelName,
        seen: &[InstallationName],
    ) -> Revision;

    /// A landed revision at which the repository declares `declarations`:
    /// its components, each output's build task, its version rule and its
    /// projections (a-version-belongs-to-a-declared-component).
    fn declares(&self, declarations: &Declarations) -> Revision;

    /// A landed revision whose policy declares the channel `edge`, manual,
    /// and holds one key that timber does not know, which is close to one
    /// that it knows; and that key
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    fn unknown_key(&self) -> (Revision, UnknownKey);

    /// A landed revision that holds no policy.
    fn no_policy(&self) -> Revision;

    /// The policy made unreachable, every operation answering unreadable,
    /// and the words it answers with.
    fn unreachable(&self) -> String;

    /// A landed revision at which the policy names `member`'s root, which
    /// pins a trust domain, and beside it the root [`AUTHORITY`], a trusted
    /// root's file, and lists `member` as a member that may claim a
    /// promotion; beside it, what the rig wrote there: the policy's digest,
    /// and [`AUTHORITY`] alone among the roots, with its path and its
    /// file's digest
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    fn signed_at(&self, member: &NamedSigner) -> (Revision, PolicyDigests);

    /// A line of two landed revisions, oldest first: the first lists no
    /// member, the second lists `member` under its root as one that may
    /// claim a promotion and is the line's head.
    fn line(&self, member: &NamedSigner) -> (Revision, Revision);

    /// A landed revision whose policy lets `ci` claim a fetch and
    /// requires a fetch by `ci` of upstream packages, and every signer it
    /// names, in its order, as the policy answers each
    /// (timber-reads-public-packages-through-a-pull-through-cache).
    fn upstream_written(&self) -> (Revision, Vec<NamedSigner>);

    /// A landed revision whose policy lets `box` claim a fetch and writes
    /// no policy for upstream packages, and every signer it names, in its
    /// order, as the policy answers each.
    fn upstream_given(&self) -> (Revision, Vec<NamedSigner>);

    /// A landed revision at which the repository, declaring no component,
    /// lets `reporters` alone claim a report, each of the installations it
    /// names where it names some, and declares the
    /// installation `first` following `stable` and `second` coming after
    /// it and naming `soak_time`, so `second`'s channel requires a soak of
    /// `first` (a-canary-waits-for-the-first-installations-smoke-check-and-soak).
    fn soaking(
        &self,
        first: &InstallationName,
        second: &InstallationName,
        soak_time: &SoakTime,
        reporters: &[NamedSigner],
    ) -> Revision;

    /// A landed revision at which the repository names what starts a
    /// publish, and a build in AWS, as `release` does, and declares nothing
    /// else; every revision made before it answers as it did
    /// (a-publish-names-what-runs-it-as-an-apply-does).
    fn releases(&self, release: &ReleaseBinding) -> Revision;

    /// The checkout's policy, at no revision, declares `publish` as what
    /// starts a publish, `pattern`, `installation` as written and `action` as the commit of timber's
    /// action, so no landed revision declares any of them
    /// (the-policy-is-read-from-a-landed-revision).
    fn checkout_declares(
        &self,
        publish: &StartedBy,
        pattern: &ChannelPattern,
        installation: &Declares,
        action: &ActionCommit,
    );

    /// A landed revision, the checkout's too, at which the repository
    /// declares `component` alone, each of `installations` in it following
    /// `beta`, and `tool` told of deploys.
    fn telling(
        &self,
        component: &ComponentName,
        installations: &[InstallationName],
        tool: &ToolTold,
    ) -> Revision;
}

/// An installation as a repository declares it: its name, the channel it
/// names, the signers it waits on where it waits, none where it moves on
/// its own, its target, what runs its apply, none where it names none
/// (an-apply-runs-wherever-the-operator-binds-it), its setup in the order
/// of its install, none where it names none
/// (an-installation-applied-in-ci-names-its-setup), its address, none
/// where it names none (an-installations-address-is-declared-in-its-policy),
/// and the rules for agents' acts it writes, none where it writes none
/// (an-agents-act-passes-its-installations-rules).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declares {
    pub name: InstallationName,
    pub channel: ChannelName,
    pub waits_on: Option<Vec<Team>>,
    pub target: Option<TargetTable>,
    pub applied_by: Option<AppliedBy>,
    pub setup: Vec<SetupName>,
    pub address: Option<InstallationAddress>,
    pub agents: Option<AgentRules>,
}

impl Declares {
    /// The installation as the policy answers it: following the channel it
    /// names where it moves on its own, and where it waits the channel
    /// made for it, named for it, waiting on its signers
    /// (an-environment-that-waits-converges-only-by-a-promotion), what
    /// runs its apply, its setup and its address as declared, and its rules for
    /// agents' acts as written or, where it writes none, `manual` waiting
    /// on its signers, naming none where it moves on its own
    /// (an-agents-act-passes-its-installations-rules).
    pub fn answered(&self) -> DeclaredInstallation {
        let channel = match self.waits_on {
            Some(_) => ChannelName::new(self.name.as_str()),
            None => self.channel.clone(),
        };
        DeclaredInstallation {
            name: self.name.clone(),
            channel: ChannelId::new(None, channel),
            waits: self.waits_on.is_some(),
            approvers: self.waits_on.clone().unwrap_or_default(),
            target: self.target.clone(),
            applied_by: self.applied_by.clone(),
            setup: self.setup.clone(),
            address: self.address.clone(),
            agents: self.agents.clone().unwrap_or_else(|| AgentRules {
                policy: PromotionPolicy::Manual,
                approvers: self.waits_on.clone().unwrap_or_default(),
                access: None,
            }),
        }
    }
}

pub fn scenarios() -> Vec<Scenario<dyn PolicyRig>> {
    vec![
        Scenario {
            name: "the claims an audience requires",
            plays: None,
            cites: &[82, 116],
            run: the_claims_an_audience_requires,
        },
        Scenario {
            name: "acceptance names no channel",
            plays: None,
            cites: &[83],
            run: acceptance_names_no_channel,
        },
        Scenario {
            name: "no policy for an audience",
            plays: None,
            cites: &[82],
            run: no_policy_for_an_audience,
        },
        Scenario {
            name: "a policy that cannot be reached",
            plays: None,
            cites: &[58, 59],
            run: a_policy_that_cannot_be_reached,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "the channels a policy declares",
            plays: None,
            cites: &[131, 125, 37, 83],
            run: the_channels_a_policy_declares,
        },
        Scenario {
            name: "each way a channel moves",
            plays: None,
            cites: &[131, 37, 83],
            run: each_way_a_channel_moves,
        },
        Scenario {
            name: "one component has every channel",
            plays: None,
            cites: &[131, 125, 123],
            run: one_component_has_every_channel,
        },
        Scenario {
            name: "a policy declaring no channel",
            plays: None,
            cites: &[131],
            run: a_policy_declaring_no_channel,
        },
        Scenario {
            name: "the channels of a policy that cannot be reached",
            plays: None,
            cites: &[131, 58, 59],
            run: the_channels_of_a_policy_that_cannot_be_reached,
        },
        Scenario {
            name: "the givens held off",
            plays: None,
            cites: &[131],
            run: the_givens_held_off,
        },
        Scenario {
            name: "installations declared",
            plays: None,
            cites: &[136],
            run: installations_declared,
        },
        Scenario {
            name: "none declared",
            plays: None,
            cites: &[136],
            run: none_declared,
        },
        Scenario {
            name: "the declarations a policy answers",
            plays: None,
            cites: &[123],
            run: the_declarations_a_policy_answers,
        },
        Scenario {
            name: "no component declared",
            plays: None,
            cites: &[123],
            run: no_component_declared,
        },
        Scenario {
            name: "declarations that cannot be reached",
            plays: None,
            cites: &[123, 58, 59],
            run: declarations_that_cannot_be_reached,
        },
        Scenario {
            name: "a channel's promoters and approvers",
            plays: None,
            cites: &[82, 32, 33],
            run: a_channels_promoters_and_approvers,
        },
        Scenario {
            name: "what a signature of the policy is over",
            plays: None,
            cites: &[65, 143],
            run: what_a_signature_of_the_policy_is_over,
        },
        Scenario {
            name: "the first policy",
            plays: None,
            cites: &[65, 143],
            run: the_first_policy,
        },
        Scenario {
            name: "an upstream policy written",
            plays: None,
            cites: &[82, 116],
            run: an_upstream_policy_written,
        },
        Scenario {
            name: "no upstream policy written",
            plays: None,
            cites: &[82, 116],
            run: no_upstream_policy_written,
        },
        Scenario {
            name: "a channel's followers see its installations",
            plays: None,
            cites: &[131, 136],
            run: a_channels_followers_see_its_installations,
        },
        Scenario {
            name: "stable's suite and soak",
            plays: None,
            cites: &[9, 83, 131],
            run: stables_suite_and_soak,
        },
        Scenario {
            name: "a canary's soak",
            plays: None,
            cites: &[9, 83, 131],
            run: a_canarys_soak,
        },
        Scenario {
            name: "a canary's soak by the signers that count",
            plays: None,
            cites: &[9, 116],
            run: a_canarys_soak_by_the_signers_that_count,
        },
        Scenario {
            name: "each installation's rules for agents' acts",
            plays: None,
            cites: &[136],
            run: installations_rules_for_agents_acts,
        },
        Scenario {
            name: "each installation's setup",
            plays: None,
            cites: &[136],
            run: installations_setup,
        },
        Scenario {
            name: "what starts a publish",
            plays: None,
            cites: &[136],
            run: what_starts_a_publish,
        },
        Scenario {
            name: "the workflow's policy",
            plays: None,
            cites: &[136],
            run: the_workflows_policy,
        },
        Scenario {
            name: "the tools told of deploys",
            plays: None,
            cites: &[136],
            run: the_tools_told_of_deploys,
        },
        Scenario {
            name: "the signers a revision names",
            plays: None,
            cites: &[116, 58, 59],
            run: the_signers_a_revision_names,
        },
        Scenario {
            name: "a revision with an unknown key",
            plays: None,
            cites: &[65, 82, 131, 58],
            run: a_revision_with_an_unknown_key,
        },
        Scenario {
            name: "a revision with no unknown key",
            plays: None,
            cites: &[65, 82, 131],
            run: a_revision_with_no_unknown_key,
        },
        Scenario {
            name: "one key left out",
            plays: None,
            cites: &[65, 58],
            run: one_key_left_out,
        },
        Scenario {
            name: "the unknown keys of no policy",
            plays: None,
            cites: &[65, 58],
            run: the_unknown_keys_of_no_policy,
        },
    ]
}

/// The policy for `stable`, bound to `beta`, requiring a test of `e2e` on
/// `staging` by `qa` and a soak of `staging` for `48h` by `deployer`,
/// answers both in order, each with its suite or soak time, its
/// installation and its signers as written
/// (stable-moves-once-every-requirement-of-its-policy-holds,
/// a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
fn stables_suite_and_soak(rig: &dyn PolicyRig) {
    let staging = InstallationName::new("staging");
    let required = vec![
        RequiredClaim {
            kind: ClaimKind::Test,
            check: None,
            installation: Some(staging.clone()),
            suite: Some(Suite::new("e2e")),
            soak_time: None,
            signers: vec![named("qa", &[ClaimKind::Test], &[])],
            asked_of: AskedOf::Built,
        },
        RequiredClaim {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(staging),
            suite: None,
            soak_time: Some(SoakTime::parse("48h").expect("a soak time")),
            signers: vec![named("deployer", &[ClaimKind::Report], &[])],
            asked_of: AskedOf::Every,
        },
    ];
    let stable = Audience::Channel(ChannelId::new(None, ChannelName::new("stable")));
    let at = rig.at(&[(
        stable.clone(),
        Required::Channel {
            claims: required.clone(),
            promotes_from: Some(ChannelName::new("beta")),
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        },
    )]);
    let read = ok(rig.policy().policy_for(&at, &stable), "policy-for stable");
    assert_eq!(
        read.claims(),
        required.as_slice(),
        "the policy answered other requirements, suites, soak times, installations or signers than it declares"
    );
    assert_eq!(
        read.promotes_from(),
        Some(&ChannelName::new("beta")),
        "stable's policy names another binding"
    );
}

/// The policy for `eu`, made by an `after` of `us` that names a soak time
/// of `1h`, requires a soak of `us` for `1h` by the signers that may claim
/// a report, and the channels answer names that soak time on `eu`, which
/// moves on its requirements and not on its installations' reports alone
/// (a-canary-waits-for-the-first-installations-smoke-check-and-soak).
fn a_canarys_soak(rig: &dyn PolicyRig) {
    let (us, eu) = (InstallationName::new("us"), InstallationName::new("eu"));
    let hour = SoakTime::parse("1h").expect("a soak time");
    let reporters = vec![named("deployer", &[ClaimKind::Report], &[])];
    let at = rig.soaking(&us, &eu, &hour, &reporters);
    let channel = ChannelId::new(None, ChannelName::new("eu"));
    let read = ok(
        rig.policy()
            .policy_for(&at, &Audience::Channel(channel.clone())),
        "policy-for eu",
    );
    assert_eq!(
        read.claims(),
        [RequiredClaim {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(us.clone()),
            suite: None,
            soak_time: Some(hour.clone()),
            signers: reporters,
            asked_of: AskedOf::Every,
        }]
        .as_slice(),
        "eu's policy requires other than a soak of us for 1h by the signers that may claim a report"
    );
    let listed = ok(rig.policy().channels(&at), "channels").in_force;
    let made = listed
        .iter()
        .find(|c| c.channel == channel)
        .unwrap_or_else(|| panic!("the channels answer lists no eu: {listed:?}"));
    assert_eq!(
        (made.after.as_slice(), made.soak_time.as_ref()),
        ([us].as_slice(), Some(&hour)),
        "eu is listed coming after other installations or naming another soak time"
    );
    assert!(
        made.moves_on_requirements() && !made.moves_on_reports(),
        "eu, which soaks, is listed moving on its installations' reports: {made:?}"
    );
}

/// The policy for `eu`, made by an `after` of `us` that names a soak time
/// of `1h`, requires the soak of `us` by the report signers that name `us`
/// and those that name no installation, each answered with its list as
/// written, and not by one that names `eu` alone
/// (a-report-signer-that-names-installations-counts-only-for-them).
fn a_canarys_soak_by_the_signers_that_count(rig: &dyn PolicyRig) {
    let (us, eu) = (InstallationName::new("us"), InstallationName::new("eu"));
    let hour = SoakTime::parse("1h").expect("a soak time");
    let any = named("any", &[ClaimKind::Report], &[]);
    let naming = |id: &str, installation: &InstallationName| NamedSigner {
        installations: Some(vec![installation.to_string()]),
        ..named(id, &[ClaimKind::Report], &[])
    };
    let (job, mac) = (naming("job", &us), naming("mac", &eu));
    let at = rig.soaking(&us, &eu, &hour, &[any.clone(), job.clone(), mac]);
    let channel = ChannelId::new(None, ChannelName::new("eu"));
    let read = ok(
        rig.policy().policy_for(&at, &Audience::Channel(channel)),
        "policy-for eu",
    );
    assert_eq!(
        read.claims(),
        [RequiredClaim {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(us),
            suite: None,
            soak_time: Some(hour),
            signers: vec![any, job],
            asked_of: AskedOf::Every,
        }]
        .as_slice(),
        "eu's policy requires other than a soak of us for 1h by the signers that count for us"
    );
}

/// `id` named for `kinds`, and for a verdict the `checks`, by the names
/// the landing gives them
/// (a-claim-counts-only-through-a-signer-the-policy-names).
fn named(id: &str, kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: checks.iter().map(|c| Check::new(*c)).collect(),
        root: None,
        installations: None,
        machines: None,
    }
}

/// A provenance from the host of every artifact, and a verdict of `test`
/// from the landing of built artifacts alone
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
fn claims() -> Vec<RequiredClaim> {
    vec![
        RequiredClaim {
            kind: ClaimKind::Provenance,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![named("host", &[ClaimKind::Provenance], &[])],
            asked_of: AskedOf::Every,
        },
        RequiredClaim {
            kind: ClaimKind::Verdict,
            check: Some(Check::new("test")),
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![named("landing", &[ClaimKind::Verdict], &["test"])],
            asked_of: AskedOf::Built,
        },
    ]
}

fn the_claims_an_audience_requires(rig: &dyn PolicyRig) {
    let required = Required::Acceptance { claims: claims() };
    let at = rig.at(&[(Audience::Acceptance, required.clone())]);
    let read = ok(
        rig.policy().policy_for(&at, &Audience::Acceptance),
        "policy-for acceptance",
    );
    assert_eq!(
        read, required,
        "the policy answered other claims, signers or reaches than it declares"
    );
    let verdict = &read.claims()[1];
    assert_eq!(
        (
            verdict.signers[0].kinds.as_slice(),
            verdict.signers[0].checks.as_slice()
        ),
        (
            [ClaimKind::Verdict].as_slice(),
            [Check::new("test")].as_slice()
        ),
        "the verdict's signer is bound to other kinds or checks"
    );
}

fn acceptance_names_no_channel(rig: &dyn PolicyRig) {
    let (next, edge) = (
        ChannelId::new(None, ChannelName::new("next")),
        ChannelName::new("edge"),
    );
    let at = rig.at(&[
        (
            Audience::Acceptance,
            Required::Acceptance { claims: claims() },
        ),
        (
            Audience::Channel(next.clone()),
            Required::Channel {
                claims: claims(),
                promotes_from: Some(edge.clone()),
                promoted_by: vec![],
                approvers: Approvers::NoneNamed(vec![]),
            },
        ),
    ]);
    let policy = rig.policy();
    let acceptance = ok(
        policy.policy_for(&at, &Audience::Acceptance),
        "policy-for acceptance",
    );
    assert!(
        matches!(acceptance, Required::Acceptance { .. }),
        "the policy for acceptance answered {acceptance:?}"
    );
    assert_eq!(
        acceptance.promotes_from(),
        None,
        "acceptance names a channel"
    );
    let bound = ok(
        policy.policy_for(&at, &Audience::Channel(next)),
        "policy-for a bound channel",
    );
    assert_eq!(
        bound.promotes_from(),
        Some(&edge),
        "the bound channel's policy answered {bound:?}"
    );
}

fn no_policy_for_an_audience(rig: &dyn PolicyRig) {
    let at = rig.at(&[(
        Audience::Acceptance,
        Required::Acceptance { claims: claims() },
    )]);
    // The policy's absence names the audience alone; the revision beside
    // it is verify's to name. A channel, since a layout with no policy
    // written has the given.
    absent(
        rig.policy().policy_for(
            &at,
            &Audience::Channel(ChannelId::new(None, ChannelName::new("nightly"))),
        ),
        Seam::Policy,
        "nightly",
        "policy-for an audience with no policy",
    );
}

fn a_policy_that_cannot_be_reached(rig: &dyn PolicyRig) {
    let at = rig.at(&[(
        Audience::Acceptance,
        Required::Acceptance { claims: claims() },
    )]);
    let words = rig.unreachable();
    unreadable(
        rig.policy().policy_for(&at, &Audience::Acceptance),
        Seam::Policy,
        &words,
        "policy-for",
    );
}

/// `name` of `component`, or of none, of `policy`, bound to no channel,
/// coming after no installation and taking no prerelease.
fn declared(name: &str, component: Option<&str>, policy: PromotionPolicy) -> DeclaredChannel {
    DeclaredChannel {
        channel: ChannelId::new(component.map(ComponentName::new), ChannelName::new(name)),
        policy,
        promotes_from: None,
        after: vec![],
        soak_time: None,
        prereleases: false,
        followers_see: vec![],
    }
}

/// `declared`, bound to `to` of its own component.
fn bound(declared: DeclaredChannel, to: &str) -> DeclaredChannel {
    DeclaredChannel {
        promotes_from: Some(ChannelName::new(to)),
        ..declared
    }
}

/// `declared`, taking prereleases.
fn with_prereleases(declared: DeclaredChannel) -> DeclaredChannel {
    DeclaredChannel {
        prereleases: true,
        ..declared
    }
}

/// `declared` and what the rig's profile gives `components`, once each
/// by name and then component, as the channels answer them
/// (a-channel-is-its-component-and-its-name).
fn with_given(
    rig: &dyn PolicyRig,
    components: &[ComponentName],
    declared: &[DeclaredChannel],
) -> Vec<DeclaredChannel> {
    let mut all = rig.given(components);
    all.extend(declared.iter().cloned());
    all.sort_by(|a, b| a.channel.cmp(&b.channel));
    all
}

fn the_channels_a_policy_declares(rig: &dyn PolicyRig) {
    let components = [ComponentName::new("lib"), ComponentName::new("web")];
    let channels = [
        declared("edge", Some("lib"), PromotionPolicy::Manual),
        declared("nightly", Some("web"), PromotionPolicy::Auto),
        bound(
            declared("next", Some("lib"), PromotionPolicy::Manual),
            "edge",
        ),
    ];
    // Declared in another order than the answer's, which is by name.
    let at = rig.declaring(
        &components,
        &[
            channels[2].clone(),
            channels[0].clone(),
            channels[1].clone(),
        ],
    );
    let listed = ok(rig.policy().channels(&at), "channels").in_force;
    assert_eq!(
        listed,
        with_given(rig, &components, &channels),
        "the policy answered other channels, components or ways they move than it declares and gives, or not by name and then component"
    );
    let next = ok(
        rig.policy()
            .policy_for(&at, &Audience::Channel(channels[2].channel.clone())),
        "policy-for a bound channel",
    );
    assert_eq!(
        next.promotes_from(),
        Some(&ChannelName::new("edge")),
        "policy-for and channels disagree on the channel next is bound to"
    );
}

/// An auto channel and a manual one bound to no other, a manual and an
/// auto one bound to another, and a second auto channel bound to none
/// taking prereleases, each answered as declared, its policy and its
/// binding, and policy-for of each agreeing on its binding
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers,
/// a-channel-is-its-component-and-its-name).
fn each_way_a_channel_moves(rig: &dyn PolicyRig) {
    let channels = [
        declared("edge", None, PromotionPolicy::Auto),
        with_prereleases(declared("nightly", None, PromotionPolicy::Auto)),
        bound(declared("preview", None, PromotionPolicy::Auto), "edge"),
        declared("rc", None, PromotionPolicy::Manual),
        bound(declared("next", None, PromotionPolicy::Manual), "edge"),
    ];
    let at = rig.declaring(&[], &channels);
    let listed = ok(rig.policy().channels(&at), "channels").in_force;
    assert_eq!(
        listed,
        with_given(rig, &[], &channels),
        "the policy answered other ways a channel moves than it declares"
    );
    let prereleases = |name: &str| {
        listed
            .iter()
            .find(|c| c.channel.name.as_str() == name)
            .map(|c| (c.policy, c.prereleases))
    };
    assert_eq!(
        (
            prereleases("nightly"),
            prereleases("edge"),
            prereleases("preview")
        ),
        (
            Some((PromotionPolicy::Auto, true)),
            Some((PromotionPolicy::Auto, false)),
            Some((PromotionPolicy::Auto, false))
        ),
        "an auto channel's prereleases are not answered as declared"
    );
    for channel in &channels {
        let policy = ok(
            rig.policy()
                .policy_for(&at, &Audience::Channel(channel.channel.clone())),
            "policy-for a declared channel",
        );
        assert_eq!(
            policy.promotes_from().cloned(),
            channel.promotes_from.clone(),
            "policy-for and channels disagree on what {} is bound to",
            channel.channel
        );
    }
}

fn one_component_has_every_channel(rig: &dyn PolicyRig) {
    for components in [vec![], vec![ComponentName::new("lib")]] {
        let component = components.first().map(ComponentName::as_str);
        let channels = [
            declared("edge", component, PromotionPolicy::Manual),
            bound(declared("next", component, PromotionPolicy::Manual), "edge"),
        ];
        let at = rig.declaring(&components, &channels);
        let listed = ok(rig.policy().channels(&at), "channels").in_force;
        assert_eq!(
            listed,
            with_given(rig, &components, &channels),
            "a repository declaring {components:?} has a channel outside its one component"
        );
        assert!(
            listed
                .iter()
                .all(|c| c.channel.component.as_ref().map(ComponentName::as_str) == component),
            "a channel listed is of another component than {component:?}: {listed:?}"
        );
    }
}

fn a_policy_declaring_no_channel(rig: &dyn PolicyRig) {
    let at = rig.at(&[(
        Audience::Acceptance,
        Required::Acceptance { claims: claims() },
    )]);
    assert_eq!(
        ok(rig.policy().channels(&at), "channels").in_force,
        rig.given(&[]),
        "a policy declaring no channel answered other channels than its profile gives"
    );
}

fn the_channels_of_a_policy_that_cannot_be_reached(rig: &dyn PolicyRig) {
    let at = rig.at(&[(
        Audience::Acceptance,
        Required::Acceptance { claims: claims() },
    )]);
    let words = rig.unreachable();
    unreadable(rig.policy().channels(&at), Seam::Policy, &words, "channels");
}

/// As the policy file holds givens off, the channels answer carries,
/// apart from the channels in force, what the profile holds off, each
/// with how it would move and the line that switches it on, and no
/// channel is both (a-channel-is-its-component-and-its-name).
fn the_givens_held_off(rig: &dyn PolicyRig) {
    let components = [ComponentName::new("lib"), ComponentName::new("web")];
    let at = rig.declaring(
        &components,
        &[declared("edge", Some("lib"), PromotionPolicy::Manual)],
    );
    let answer = ok(rig.policy().channels(&at), "channels");
    assert_eq!(
        answer.held,
        rig.held(&components),
        "the policy held off other givens, ways they would move or lines than its profile holds off"
    );
    for held in &answer.held {
        assert!(
            !held.switch.is_empty(),
            "{} is held off with no line that switches it on",
            held.channel.channel
        );
        assert!(
            !answer
                .in_force
                .iter()
                .any(|c| c.channel == held.channel.channel),
            "{} is both held off and in force",
            held.channel.channel
        );
    }
}

/// The target `profile` with `settings`.
fn target(profile: &str, settings: serde_json::Value) -> Option<TargetTable> {
    Some(TargetTable {
        profile: TargetProfile::new(profile),
        settings,
        definition: None,
    })
}

/// A policy answers each installation it declares, by name, with the
/// channel it follows, the one made for it where it waits, whom it waits
/// on, its target's profile and settings as written, and what runs its
/// apply as declared, or none
/// (an-apply-runs-wherever-the-operator-binds-it).
fn installations_declared(rig: &dyn PolicyRig) {
    let cache = Declares {
        name: InstallationName::new("cache"),
        channel: ChannelName::new("beta"),
        waits_on: None,
        target: target(
            "pushed",
            json!({ "at": "a place of its own", "outputs": ["site", "docs"], "tries": 3 }),
        ),
        applied_by: Some(AppliedBy::Kind("timber/apply".into())),
        setup: vec![],
        address: Some(InstallationAddress::new("https://cache.acme.example")),
        agents: None,
    };
    let prod = Declares {
        name: InstallationName::new("prod"),
        channel: ChannelName::new("stable"),
        waits_on: Some(vec![Team::new("@release")]),
        target: target("pulled", json!({ "at": { "place": "another" } })),
        applied_by: None,
        setup: vec![],
        address: None,
        agents: None,
    };
    // Declared in another order than the answer's, which is by name.
    let at = rig.installations(&[prod.clone(), cache.clone()]);
    let answer = ok(rig.policy().installations(&at), "installations");
    assert_eq!(
        answer,
        [cache.answered(), prod.answered()],
        "the policy answered other installations, channels, waits, approvers, targets, what runs each apply or addresses than it declares, or not by name"
    );
}

/// A channel's followers see the installations the policy names for it,
/// in the order named, whichever channel each follows, and a channel that
/// names none is answered with none
/// (a-follow-carries-where-the-publisher-runs-each-version).
fn a_channels_followers_see_its_installations(rig: &dyn PolicyRig) {
    let declares = |name: &str, channel: &str| Declares {
        name: InstallationName::new(name),
        channel: ChannelName::new(channel),
        waits_on: None,
        target: None,
        applied_by: None,
        setup: vec![],
        address: None,
        agents: None,
    };
    let seen = [
        InstallationName::new("staging"),
        InstallationName::new("production"),
    ];
    let at = rig.followed(
        &[
            declares("production", "stable"),
            declares("staging", "beta"),
        ],
        &ChannelName::new("stable"),
        &seen,
    );
    let listed = ok(rig.policy().channels(&at), "channels").in_force;
    let seen_by = |name: &str| {
        listed
            .iter()
            .find(|c| c.channel == ChannelId::new(None, ChannelName::new(name)))
            .map(|c| c.followers_see.clone())
    };
    assert_eq!(
        (seen_by("stable"), seen_by("beta")),
        (Some(seen.to_vec()), Some(vec![])),
        "the policy answered stable's and beta's followers other installations than it names, or not in its order: {listed:?}"
    );
}

/// Each installation is answered with its rules for agents' acts: as
/// written where it writes them, and where it writes none `manual`,
/// waiting on its own approvers
/// (an-agents-act-passes-its-installations-rules).
fn installations_rules_for_agents_acts(rig: &dyn PolicyRig) {
    let declares = |name: &str, channel: &str, waits_on: Option<Vec<Team>>| Declares {
        name: InstallationName::new(name),
        channel: ChannelName::new(channel),
        waits_on,
        target: None,
        applied_by: None,
        setup: vec![],
        address: None,
        agents: None,
    };
    let cache = Declares {
        agents: Some(AgentRules {
            policy: PromotionPolicy::Auto,
            approvers: vec![],
            access: None,
        }),
        ..declares("cache", "beta", None)
    };
    let stage = Declares {
        agents: Some(AgentRules {
            policy: PromotionPolicy::Manual,
            approvers: vec![Team::new("@ops")],
            access: Some(AccessTime::new("30m")),
        }),
        ..declares("stage", "beta", None)
    };
    let prod = declares("prod", "stable", Some(vec![Team::new("@release")]));
    let at = rig.installations(&[cache.clone(), stage.clone(), prod.clone()]);
    let answer = ok(rig.policy().installations(&at), "installations");
    let rules: Vec<(&InstallationName, &AgentRules)> =
        answer.iter().map(|i| (&i.name, &i.agents)).collect();
    let manual_on_release = AgentRules {
        policy: PromotionPolicy::Manual,
        approvers: vec![Team::new("@release")],
        access: None,
    };
    assert_eq!(
        answer,
        [cache.answered(), prod.answered(), stage.answered()],
        "the policy answered other rules for agents' acts than each installation writes, or than manual on its approvers where it writes none: {rules:?}"
    );
    assert_eq!(
        answer[1].agents, manual_on_release,
        "prod, writing no rules, answered other rules for agents' acts than manual on @release: {rules:?}"
    );
}

/// Each installation is answered with its setup as declared, its names
/// in the order of their install, and none where it names none
/// (an-installation-applied-in-ci-names-its-setup).
fn installations_setup(rig: &dyn PolicyRig) {
    let in_ci = |name: &str, channel: &str, waits_on: Option<Vec<Team>>, setup: &[&str]| Declares {
        name: InstallationName::new(name),
        channel: ChannelName::new(channel),
        waits_on,
        target: None,
        applied_by: Some(AppliedBy::Ci("github-actions".into())),
        setup: setup.iter().map(|n| SetupName::new(*n)).collect(),
        address: None,
        agents: None,
    };
    let cache = in_ci("cache", "beta", None, &["proto"]);
    let stage = in_ci("stage", "beta", None, &["mise", "proto"]);
    let prod = in_ci("prod", "stable", Some(vec![Team::new("@release")]), &[]);
    let at = rig.installations(&[cache.clone(), stage.clone(), prod.clone()]);
    let answer = ok(rig.policy().installations(&at), "installations");
    let setups: Vec<(&InstallationName, &Vec<SetupName>)> =
        answer.iter().map(|i| (&i.name, &i.setup)).collect();
    assert_eq!(
        answer,
        [cache.answered(), prod.answered(), stage.answered()],
        "the policy answered other setups than each installation declares, or not in the order of their install: {setups:?}"
    );
}

/// What starts a publish is answered at the revision that declares it: each
/// of a CI service, a kind and a scheduler, a build in AWS with its project
/// and its region; and at the revision before, which declares none, the
/// policy answers none, not absent
/// (a-publish-names-what-runs-it-as-an-apply-does).
fn what_starts_a_publish(rig: &dyn PolicyRig) {
    let before = rig.at(&[(
        Audience::Acceptance,
        Required::Acceptance { claims: claims() },
    )]);
    let build = CodeBuild {
        project: "acme-pool-release".into(),
        region: "us-west-2".into(),
    };
    for (publish, codebuild) in [
        (StartedBy::Ci("codebuild".into()), Some(build)),
        (StartedBy::Ci("github-actions".into()), None),
        (StartedBy::Kind("timber/publish".into()), None),
        (StartedBy::Schedule("launchd".into()), None),
    ] {
        let release = ReleaseBinding {
            publish: Some(publish),
            codebuild,
        };
        let at = rig.releases(&release);
        assert_eq!(
            ok(rig.policy().release(&at), "release"),
            release,
            "the policy answered another start of a publish than the one declared"
        );
    }
    assert_eq!(
        ok(rig.policy().release(&before), "release"),
        ReleaseBinding::default(),
        "a revision that names nothing that starts a publish answered one"
    );
}

/// What the checkout alone declares for timber's workflow, what starts a
/// publish, a channel
/// pattern, an installation applied in CI and the commit of timber's
/// action, is the workflow's policy, and the landed revision declares no
/// start of a publish and no installation (the-policy-is-read-from-a-landed-revision).
fn the_workflows_policy(rig: &dyn PolicyRig) {
    let landed = rig.at(&[(
        Audience::Acceptance,
        Required::Acceptance { claims: claims() },
    )]);
    let pattern = ChannelPattern {
        component: None,
        name: "alpha/*".into(),
        branches: BranchPattern::new("bolt/*"),
    };
    let cache = Declares {
        name: InstallationName::new("cache"),
        channel: ChannelName::new("beta"),
        waits_on: None,
        target: None,
        applied_by: Some(AppliedBy::Ci("github-actions".into())),
        setup: vec![],
        address: None,
        agents: None,
    };
    let action = ActionCommit::new("ac1f56638787cfcb935fb41984584ae95ca201f5");
    let publish = StartedBy::Schedule("launchd".into());
    rig.checkout_declares(&publish, &pattern, &cache, &action);
    assert_eq!(
        ok(rig.policy().workflow(), "workflow"),
        WorkflowPolicy {
            publish: Some(publish),
            patterns: vec![pattern],
            installations: vec![cache.answered()],
            tools: vec![],
            action: Some(action),
            secrets: None,
        },
        "the workflow's policy is not what the checkout declares"
    );
    assert_eq!(
        ok(rig.policy().installations(&landed), "installations"),
        [],
        "the landed revision answered an installation the checkout alone declares"
    );
    assert_eq!(
        ok(rig.policy().release(&landed), "release"),
        ReleaseBinding::default(),
        "the landed revision answered a start of a publish the checkout alone declares"
    );
}

/// The one tool that a revision tells of deploys is answered as declared,
/// with the one installation of two that it is told of, there and for the
/// checkout; a revision that turns none on answers an empty list, not
/// absent.
fn the_tools_told_of_deploys(rig: &dyn PolicyRig) {
    let site = ComponentName::new("site");
    let [production, staging] = ["production", "staging"].map(InstallationName::new);
    let tool = ToolTold {
        integration: IntegrationName::new("releases"),
        adapter: TargetProfile::new("tracker"),
        credential: Some(CredentialName::of("TRACKER").expect("a credential's name")),
        definition: Some(json!({
            "program": ["tracker", "deploys", "add"],
            "credentials": "value",
            "credential": "TRACKER_TOKEN",
        })),
        settings: Default::default(),
        pass_env: Vec::new(),
        installations: vec![InstallationId {
            component: Some(site.clone()),
            name: production.clone(),
        }],
    };
    let none = rig.at(&[(
        Audience::Acceptance,
        Required::Acceptance { claims: claims() },
    )]);
    let at = rig.telling(&site, &[production, staging], &tool);
    assert_eq!(
        ok(rig.policy().tools_told(&at), "tools_told"),
        std::slice::from_ref(&tool),
        "the policy answered another tool than the one declared"
    );
    assert_eq!(
        ok(rig.policy().tools_told(&none), "tools_told"),
        [],
        "a revision that turns no integration on told a tool"
    );
    assert_eq!(
        ok(rig.policy().workflow(), "workflow").tools,
        [tool],
        "the workflow's policy is not told of the checkout's tool"
    );
}

/// A policy that declares no installation answers an empty list, not
/// absent.
fn none_declared(rig: &dyn PolicyRig) {
    let at = rig.at(&[(
        Audience::Acceptance,
        Required::Acceptance { claims: claims() },
    )]);
    assert_eq!(
        ok(rig.policy().installations(&at), "installations"),
        [],
        "a policy declaring no installation answered installations"
    );
}

/// `lib`, its output `library` over `lib/**` with the prefix `lib-v`
/// packed as `file`, and `app`, its output `server` over `app/**` with
/// the prefix `app-v` packed as `image` and made by the task `app:build`,
/// under the given rule.
fn lib_and_app() -> Declarations {
    let component = |name: &str, output: &str, ecosystem: &str| {
        (
            Component {
                name: ComponentName::new(name),
                outputs: vec![OutputName::new(output)],
                paths: vec![format!("{name}/**")],
                prefix: format!("{name}-v"),
            },
            (
                ComponentName::new(name),
                BTreeMap::from([(OutputName::new(output), Ecosystem::new(ecosystem))]),
            ),
        )
    };
    let (lib, lib_packed) = component("lib", "library", "file");
    let (app, app_packed) = component("app", "server", "image");
    Declarations {
        components: vec![lib, app],
        tasks: BTreeMap::from([(OutputName::new("server"), BuildTask::new("app:build"))]),
        projections: BTreeMap::from([lib_packed, app_packed]),
        ..Declarations::one_component()
    }
}

/// The declarations at a revision are the components it declares, each
/// with its outputs, paths and prefix, each output's task where one is
/// named, the rule and each output's ecosystem
/// (a-version-belongs-to-a-declared-component).
fn the_declarations_a_policy_answers(rig: &dyn PolicyRig) {
    let declared = lib_and_app();
    let at = rig.declares(&declared);
    assert_eq!(
        ok(rig.policy().declarations(&at), "declarations"),
        declared,
        "the policy answered other components, tasks, a rule or projections than it declares"
    );
}

/// A revision that declares no component declares the one component
/// `repository` over every path under the given rule
/// (a-version-belongs-to-a-declared-component).
fn no_component_declared(rig: &dyn PolicyRig) {
    let at = rig.at(&[(
        Audience::Acceptance,
        Required::Acceptance { claims: claims() },
    )]);
    let answer = ok(rig.policy().declarations(&at), "declarations");
    let one = Declarations::one_component();
    assert_eq!(
        (&answer.rule, &answer.components),
        (&one.rule, &one.components),
        "a revision declaring no component answered another component or rule"
    );
}

/// Declarations that cannot be reached are unreadable with the source's
/// words, never the one component
/// (absent-refused-and-unreadable-are-three-answers).
fn declarations_that_cannot_be_reached(rig: &dyn PolicyRig) {
    let at = rig.declares(&lib_and_app());
    let words = rig.unreachable();
    unreadable(
        rig.policy().declarations(&at),
        Seam::Policy,
        &words,
        "declarations",
    );
}

/// The ids of `signers`, ordered, so two profiles that list them in
/// another order answer alike.
fn ids(signers: &[NamedSigner]) -> Vec<&str> {
    let mut ids: Vec<&str> = signers.iter().map(|s| s.id.as_str()).collect();
    ids.sort_unstable();
    ids
}

/// The policy for a channel declared by hand names its promoters, who
/// may sign the policy's move of it, and who may sign a person's move:
/// the teams it names as its approvers, or, where it names none, each
/// member the policy lets claim a promotion, which it answers as no
/// approvers named; and no member is among the promoters
/// (a-channel-move-is-signed-by-whoever-makes-it,
/// a-yes-that-moves-a-channel-is-the-members-signed-ask).
fn a_channels_promoters_and_approvers(rig: &dyn PolicyRig) {
    let main = named("main", &[ClaimKind::Promotion], &[]);
    let desk = crate::fakes::member(
        &SignerId::new("desk"),
        &timber_fakes::person(
            "sha256:de5c417ad74080a0031b636b44cfc26fdd0065492d6cd3b033960c4414955cf7",
        ),
        &crate::fakes::root("acme"),
    );
    let promotion = RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![main.clone()],
        asked_of: AskedOf::Every,
    };
    let (rc, edge) = (
        ChannelId::new(None, ChannelName::new("rc")),
        ChannelId::new(None, ChannelName::new("edge")),
    );
    let at = rig.at(&[
        (
            Audience::Channel(rc.clone()),
            Required::Channel {
                claims: vec![promotion.clone()],
                promotes_from: None,
                promoted_by: vec![main.clone()],
                approvers: Approvers::Named(vec![Team::new("@release")]),
            },
        ),
        (
            Audience::Channel(edge.clone()),
            Required::Channel {
                claims: vec![promotion],
                promotes_from: None,
                promoted_by: vec![main.clone()],
                approvers: Approvers::NoneNamed(vec![desk]),
            },
        ),
    ]);
    let rc = ok(
        rig.policy().policy_for(&at, &Audience::Channel(rc)),
        "policy-for a channel naming its approvers",
    );
    assert_eq!(
        ids(rc.promoted_by()),
        ["main"],
        "rc's promoters are other signers than its policy names"
    );
    assert_eq!(
        rc.approvers().and_then(Approvers::named),
        Some(&[Team::new("@release")][..]),
        "rc names the team @release as its one approver"
    );
    let edge = ok(
        rig.policy().policy_for(&at, &Audience::Channel(edge)),
        "policy-for a channel naming no approvers",
    );
    let approvers = edge
        .approvers()
        .expect("a channel's policy answers its approvers");
    assert_eq!(
        approvers.named(),
        None,
        "edge names no approvers, and its policy answered some"
    );
    assert_eq!(
        ids(approvers.signers()),
        ["desk"],
        "a channel naming no approvers is signed for a person by each member the policy lets claim a promotion"
    );
    assert_eq!(
        ids(edge.promoted_by()),
        ["main"],
        "a member is among edge's promoters, or a promoter is missing"
    );
}

/// `desk`, the member `sha256:de5c…` of the domain that the root `acme`
/// pins, who may claim a promotion.
fn desk() -> NamedSigner {
    crate::fakes::member(
        &SignerId::new("desk"),
        &timber_fakes::person(
            "sha256:de5c417ad74080a0031b636b44cfc26fdd0065492d6cd3b033960c4414955cf7",
        ),
        &crate::fakes::root("acme"),
    )
}

/// What a signature over the policy at a revision listing `desk` under the
/// domain that `acme` pins, and naming [`AUTHORITY`]'s file, is about: the
/// policy's digest, which holds the pinned domain; [`AUTHORITY`] alone among
/// the roots, with its path and its file's digest; and `desk` among the
/// members that may claim a promotion (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
fn what_a_signature_of_the_policy_is_over(rig: &dyn PolicyRig) {
    let desk = desk();
    let (at, written) = rig.signed_at(&desk);
    let over = ok(
        rig.policy().signed_over(&at),
        "signed-over a revision listing a member",
    );
    assert_eq!(
        over.digests(),
        written,
        "a signature is over other digests than the policy and its roots at the revision"
    );
    assert_eq!(
        written
            .roots
            .iter()
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>(),
        [AUTHORITY],
        "a signature is over another root than the one named by a file"
    );
    assert_eq!(
        ids(&over.members),
        ["desk"],
        "desk is not among the members that may claim a promotion"
    );
}

/// A line whose first revision lists no member and whose second lists
/// `desk`: the first policy reached from the head is the second, and
/// from the first there is none, never absent.
fn the_first_policy(rig: &dyn PolicyRig) {
    let desk = desk();
    let (first, second) = rig.line(&desk);
    assert_eq!(
        ok(
            rig.policy().first_counted(&second),
            "first-counted from the line's head"
        ),
        Some(second),
        "the first policy reached from the head is not the revision that first lists a member"
    );
    assert_eq!(
        ok(
            rig.policy().first_counted(&first),
            "first-counted from a revision listing no member"
        ),
        None,
        "a first policy was answered from a line listing no member"
    );
}

/// The signers of `signers` that may claim a fetch, by id, in order.
fn fetchers(signers: &[NamedSigner]) -> Vec<SignerId> {
    signers
        .iter()
        .filter(|s| s.kinds.contains(&ClaimKind::Fetch))
        .map(|s| s.id.clone())
        .collect()
}

/// That `read` is the policy for upstream packages, marked given or not
/// as `given`, requiring a fetch alone by `by`, asked of the package's
/// artifact, and carrying `signers` (C.10).
fn an_upstream_policy(read: &Required, given: bool, by: &[&str], signers: &[NamedSigner]) {
    let Required::Upstream {
        claims,
        given: marked,
        signers: carried,
    } = read
    else {
        panic!("the policy for upstream packages answered {read:?}");
    };
    assert_eq!(
        *marked, given,
        "the policy for upstream packages is marked given {marked}"
    );
    let [fetch] = claims.as_slice() else {
        panic!("the policy for upstream packages requires {claims:?}, not one fetch");
    };
    assert_eq!(
        (fetch.kind, fetch.asked_of),
        (ClaimKind::Fetch, AskedOf::Every),
        "the policy for upstream packages requires {fetch:?}"
    );
    let named: Vec<&str> = fetch.signers.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(named, by, "the fetch is asked of other signers");
    assert_eq!(
        carried, signers,
        "the policy for upstream packages carries other signers than the policy names"
    );
}

/// A revision whose policy requires a fetch by `ci` of upstream packages
/// answers that fetch, asked of the package's artifact, not marked as
/// given, carrying the policy's signers
/// (timber-reads-public-packages-through-a-pull-through-cache, C.10).
fn an_upstream_policy_written(rig: &dyn PolicyRig) {
    let (at, signers) = rig.upstream_written();
    assert!(
        fetchers(&signers).contains(&SignerId::new("ci")),
        "the rig's policy lets ci claim no fetch"
    );
    let read = ok(
        rig.policy().policy_for(&at, &Audience::Upstream),
        "policy-for upstream packages",
    );
    an_upstream_policy(&read, false, &["ci"], &signers);
}

/// A revision whose policy writes no policy for upstream packages
/// answers the given: a fetch by each signer it lets claim one, marked as
/// given (timber-reads-public-packages-through-a-pull-through-cache,
/// C.10).
fn no_upstream_policy_written(rig: &dyn PolicyRig) {
    let (at, signers) = rig.upstream_given();
    let by = fetchers(&signers);
    assert!(
        by.contains(&SignerId::new("box")),
        "the rig's policy lets box claim no fetch"
    );
    let read = ok(
        rig.policy().policy_for(&at, &Audience::Upstream),
        "policy-for upstream packages",
    );
    let by: Vec<&str> = by.iter().map(SignerId::as_str).collect();
    an_upstream_policy(&read, true, &by, &signers);
}

/// Each of two revisions answers its own signers, the later naming the
/// second alone under another key; a signer that a claim names is the entry
/// that the claim carries; a revision whose policy names none answers an
/// empty list, never absent; and a policy that cannot be reached answers
/// unreadable (a-claim-counts-only-through-a-signer-the-policy-names,
/// each-check-of-a-move-works-out-the-acceptance).
fn the_signers_a_revision_names(rig: &dyn PolicyRig) {
    let mut both = claims();
    for (claim, id) in both.iter_mut().zip(["laptop", "main"]) {
        claim.signers[0].id = SignerId::new(id);
    }
    let mut later = vec![both[1].clone()];
    later[0].signers[0].verified_by = "main's new key".into();
    let named = |claims: &[RequiredClaim]| -> Vec<NamedSigner> {
        claims.iter().flat_map(|c| c.signers.clone()).collect()
    };
    let none = rig.at(&[]);
    let at = [&both, &later].map(|claims| {
        let claims = claims.clone();
        rig.at(&[(Audience::Acceptance, Required::Acceptance { claims })])
    });
    for (at, declared) in at.iter().zip([&both, &later]) {
        let answered = ok(rig.policy().signers(at), "signers");
        assert_eq!(
            answered,
            named(declared),
            "the policy answered other signers at {at} than its revision names"
        );
        let required = ok(
            rig.policy().policy_for(at, &Audience::Acceptance),
            "policy-for acceptance",
        );
        assert_eq!(
            named(required.claims()),
            answered,
            "a claim carries another entry of its signer than the policy answers at {at}"
        );
    }
    assert_eq!(
        ok(
            rig.policy().signers(&none),
            "signers of a policy naming none"
        ),
        [],
        "a policy that names no signer answered some"
    );
    let words = rig.unreachable();
    unreadable(
        rig.policy().signers(&at[0]),
        Seam::Policy,
        &words,
        "signers",
    );
}

/// `edge`, as the channels answer it.
fn edge() -> ChannelId {
    ChannelId::new(None, ChannelName::new("edge"))
}

/// A revision whose policy holds a key that timber does not know: every
/// plain answer of it is unreadable naming the key, and as of an older
/// revision the channels are listed and each other question answered
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
fn a_revision_with_an_unknown_key(rig: &dyn PolicyRig) {
    let (at, unknown) = rig.unknown_key();
    let policy = rig.policy();
    let answers = |policy: &dyn Policy| {
        [
            ("channels", policy.channels(&at).map(drop)),
            (
                "policy-for edge",
                policy.policy_for(&at, &Audience::Channel(edge())).map(drop),
            ),
            ("installations", policy.installations(&at).map(drop)),
            ("cache-kept", policy.cache_kept(&at).map(drop)),
            ("declarations", policy.declarations(&at).map(drop)),
            ("signers", policy.signers(&at).map(drop)),
            ("signed-over", policy.signed_over(&at).map(drop)),
            ("first-counted", policy.first_counted(&at).map(drop)),
            ("workflow-action", policy.workflow_action(&at).map(drop)),
            ("release", policy.release(&at).map(drop)),
        ]
    };
    for (asked, answer) in answers(policy) {
        match answer {
            Err(SeamError::Unreadable(u)) => {
                let said = u.said.unwrap_or_default();
                assert!(
                    said.contains(&unknown.key),
                    "{asked} of a policy that holds {} said {said:?}",
                    unknown.key
                );
            }
            other => panic!(
                "{asked} of a policy that holds {} answered {other:?}",
                unknown.key
            ),
        }
    }
    let older = policy.older();
    for (asked, answer) in answers(older.as_ref()) {
        ok(answer, &format!("{asked} as of an older revision"));
    }
    let listed = ok(older.channels(&at), "channels as of an older revision");
    assert!(
        listed.in_force.iter().any(|c| c.channel == edge()),
        "the channels as of an older revision lack edge: {listed:?}"
    );
}

/// A revision whose policy holds no key that timber does not know answers
/// the same in both ways.
fn a_revision_with_no_unknown_key(rig: &dyn PolicyRig) {
    let at = rig.declaring(&[], &[declared("edge", None, PromotionPolicy::Manual)]);
    let policy = rig.policy();
    let older = policy.older();
    let audience = Audience::Channel(edge());
    assert_eq!(older.channels(&at), policy.channels(&at));
    assert_eq!(
        older.policy_for(&at, &audience),
        policy.policy_for(&at, &audience)
    );
    assert_eq!(older.installations(&at), policy.installations(&at));
    assert_eq!(older.cache_kept(&at), policy.cache_kept(&at));
    assert_eq!(older.declarations(&at), policy.declarations(&at));
    assert_eq!(older.signers(&at), policy.signers(&at));
    assert_eq!(older.signed_over(&at), policy.signed_over(&at));
    assert_eq!(older.first_counted(&at), policy.first_counted(&at));
    assert_eq!(older.workflow_action(&at), policy.workflow_action(&at));
    assert_eq!(older.release(&at), policy.release(&at));
    ok(policy.channels(&at), "channels");
    assert_eq!(policy.unknown_keys(&at), Ok(vec![]));
}

/// The one key that the policy leaves out, with its revision, its table
/// and the closest known key, answered in both ways.
fn one_key_left_out(rig: &dyn PolicyRig) {
    let (at, unknown) = rig.unknown_key();
    let policy = rig.policy();
    assert_eq!(policy.unknown_keys(&at), Ok(vec![unknown.clone()]));
    assert_eq!(policy.older().unknown_keys(&at), Ok(vec![unknown]));
}

/// A revision that holds no policy leaves nothing out, and is not absent.
fn the_unknown_keys_of_no_policy(rig: &dyn PolicyRig) {
    let at = rig.no_policy();
    assert_eq!(rig.policy().unknown_keys(&at), Ok(vec![]));
    assert_eq!(rig.policy().older().unknown_keys(&at), Ok(vec![]));
}
