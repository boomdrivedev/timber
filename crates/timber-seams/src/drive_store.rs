//! The drive store: where each channel's chain of promotion claims is held,
//! and each publish, report and refusal of the repository is recorded
//! (timbers-records-are-events-of-its-store-for-each-drive,
//! the-ledger-is-a-signed-chain-held-behind-a-seam); and what crosses it:
//! the body every promotion claim holds
//! (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head), the
//! name a channel takes in the store, each record and how it is answered,
//! how a chain or a report was read, from the source holding it or as the
//! host last read it where that source does not answer
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target), and the
//! sync of the store that holds them
//! (a-refused-push-waits-on-its-copy-and-is-shown).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::{Root, Tree};
use crate::keys::Place;
use crate::{
    AgentRules, AppliedBy, Approvers, Branch, BuildId, ChannelId, ChannelName, Check, Claim,
    ClaimKind, ComponentName, DeclaredInstallation, Digest, Ecosystem, EcosystemName, Envelope,
    Executor, IndexMeta, InstallationAddress, InstallationId, InstallationName, Name,
    PolicyChannels, PromotionPolicy, Read, RepositoryName, Required, RequiredClaim, Revision,
    SeamResult, SignerId, SoakTime, Source, StartedBy, Suite, Team, Version, NOTES,
};

/// A version and the index its name resolved to, which a promotion
/// moves a channel to or from
/// (every-act-resolves-a-name-to-a-digest-first,
/// a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moved {
    pub version: Version,
    pub index: Digest,
}

/// The revision a channel's policy was read at, and the digests of the
/// envelopes that satisfied it
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
/// the-policy-is-read-from-a-landed-revision).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Satisfied {
    pub revision: Revision,
    pub claims: Vec<Digest>,
}

/// The kind of move a promotion is, which says the list of the
/// channel's policy its signer counts through
/// (a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause,
/// a-channel-move-is-signed-by-whoever-makes-it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Asker {
    /// The policy's move, signed by one of the channel's promoters, an
    /// executor that the policy trusts by its signer. The name is the
    /// kind's, which signed claims hold, and names no machine
    /// (a-channels-policy-says-which-executors-it-trusts).
    Ci,
    /// A move a person asks for, signed by one of the channel's approvers.
    Person,
}

impl Asker {
    pub fn name(self) -> &'static str {
        match self {
            Asker::Ci => "ci",
            Asker::Person => "person",
        }
    }
}

impl std::fmt::Display for Asker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// What the policy's move moved on: the publish it follows, by its
/// revision and the index its version resolved to; the installations'
/// reports, by their envelopes' digests in the order read; or the claims
/// that met the channel's requirements, by their envelopes' digests, the
/// bound channel's promotion to the version first and then each claim
/// that met a requirement of the channel's own in the policy's order
/// (a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause,
/// stable-moves-once-every-requirement-of-its-policy-holds).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    Publish { revision: Revision, index: Digest },
    Reports(Vec<Digest>),
    Requirements(Vec<Digest>),
}

/// The body of every promotion claim: the channel and the component,
/// the version and index moved to, the version and index moved from or
/// none for the channel's first, the digest of the promotion it follows
/// or none, who asked and its kind, what the policy's move moved on, the
/// executor that made the policy's move, the policy it was judged under, and when, in seconds since the Unix epoch
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
/// a-promotion-is-appended-only-after-its-predecessor-is-the-head,
/// a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
/// It names no one who asked: the asker of a person's move is the member its
/// signature's certificate names, that of the policy's move the signer that
/// made it, and no field of the body is a name its asker fills
/// (the-asker-of-a-promotion-is-a-signer-the-gate-verified). A person's move
/// states no executor, and one that states none reads as an open executor's
/// ([`Executor`]). It is defined with the seam because a drive store's
/// profile walks by it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Promotion {
    pub channel: ChannelName,
    pub component: ComponentName,
    pub to: Moved,
    pub from: Option<Moved>,
    pub predecessor: Option<Digest>,
    pub asker: Asker,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<Cause>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executor: Option<Executor>,
    pub policy: Satisfied,
    #[serde(deserialize_with = "crate::moment::seconds")]
    pub at: u64,
}

impl Promotion {
    /// The promotion `claim` holds, or `None` for a claim of another
    /// kind, one whose body is not a promotion's, or one about another
    /// digest than the index it moves to.
    pub fn of(claim: &Claim) -> Option<Promotion> {
        if claim.kind != ClaimKind::Promotion {
            return None;
        }
        let promotion: Promotion = serde_json::from_value(claim.body.clone()).ok()?;
        (promotion.to.index == claim.subject).then_some(promotion)
    }

    /// The claim about the index moved to, made for `revision`, the
    /// revision that version's tag names, with no build identity, which
    /// a promotion has none of
    /// (every-claim-names-its-revision-and-its-build), its moment as RFC 3339
    /// text in UTC (a-recorded-time-is-rfc-3339-in-a-field-named-at).
    pub fn claim(&self, revision: Revision) -> Claim {
        Claim {
            subject: self.to.index.clone(),
            kind: ClaimKind::Promotion,
            revision,
            build: None,
            body: crate::moment::timed(self, "at", self.at),
        }
    }
}

/// The name `channel` takes in the store, `channel/` and the channel as
/// it is spelled, `channel/<name>` where no component is declared and
/// `channel/<component>/<name>` where one is, which no version's name,
/// a component's prefix and a version, nor a cache entry's, `cache/`
/// and a build identity, can be
/// (every-act-resolves-a-name-to-a-digest-first,
/// a-channel-is-its-component-and-its-name).
pub fn channel_name(channel: &ChannelId) -> Name {
    Name::new(format!("{CHANNEL}{}", channel.spelled()))
}

/// What every channel's name in the store begins with
/// (a-channel-is-its-component-and-its-name).
pub const CHANNEL: &str = "channel/";

/// What every cache entry's name in the store begins with, and no other
/// name does (a-channels-store-name-is-made-by-the-seams-one-function).
pub const CACHE: &str = "cache/";

/// The store's name for the cache entry of `build`, `cache/` and the
/// build identity, the one spelling the core and every store profile
/// call, as [`channel_name`] is a channel's
/// (a-channels-store-name-is-made-by-the-seams-one-function).
pub fn cache_name(build: &BuildId) -> Name {
    Name::new(format!("{CACHE}{build}"))
}

/// The store's name for the cache entry of `build` at `digest`: the name
/// [`cache_name`] gives the build, then `-` and the first 32 characters
/// of the digest, so two runs of one build that made different bytes keep
/// an entry each
/// (a-registry-keeps-names-artifacts-and-cache-entries-in-spaces-of-their-own).
pub fn cache_name_at(build: &BuildId, digest: &Digest) -> Name {
    let hex = digest.hex();
    let digest = hex.get(..32).unwrap_or(hex);
    Name::new(format!("{CACHE}{build}-{digest}"))
}

/// What every signed result's name in the store begins with: a place of its
/// own under `cache/`, which no build's entry is listed from.
pub const RUNS: &str = "cache/runs/";

/// The store's name for the signed result whose bytes have `digest`:
/// `cache/runs/sha256-` and the digest's 64 hex digits, the one spelling
/// that the core and every store profile call
/// (a-channels-store-name-is-made-by-the-seams-one-function).
pub fn result_name(digest: &Digest) -> Name {
    Name::new(format!("{RUNS}sha256-{}", digest.hex()))
}

impl Name {
    /// [`channel_name`] read back: after `channel/`, the component up to
    /// the first `/` and the channel's name after it, or the channel's
    /// name alone with no component where no `/` follows; none for a name
    /// outside `channel/` or with a part empty.
    pub fn as_channel(&self) -> Option<ChannelId> {
        let rest = self.as_str().strip_prefix(CHANNEL)?;
        let (component, name) = match rest.split_once('/') {
            Some((component, name)) => (Some(component), name),
            None => (None, rest),
        };
        if name.is_empty() || component.is_some_and(str::is_empty) {
            return None;
        }
        Some(ChannelId::new(
            component.map(ComponentName::new),
            ChannelName::new(name),
        ))
    }
}

/// A channel's promotion claims in order from the first, and how they
/// were read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chain {
    #[serde(with = "crate::envelope::text")]
    pub claims: Vec<Envelope>,
    pub read: Read,
}

/// What a version's notes were rendered from: the last release tag as
/// the history spells it, and each commit's revision in the order the
/// history gives them
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesFrom {
    pub last: Option<String>,
    pub commits: Vec<Revision>,
}

/// The most characters of a version's notes that a publish's record keeps,
/// counted as UTF-16 code units.
pub const MOST_NOTES: usize = 65_536;

/// A version's notes as the record of its publish keeps them: what they were
/// rendered from; their text as rendered at the offer, or its first part,
/// which `cut` says; and the digest of the notes' artifact, as the version's
/// index names it, which names the whole notes, cut or not
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionNotes {
    #[serde(flatten)]
    pub from: NotesFrom,
    pub text: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut: bool,
    pub digest: Digest,
}

impl VersionNotes {
    /// The notes with as many whole lines of their text as [`MOST_NOTES`]
    /// takes: the whole where it fits, and otherwise its first part, cut
    /// after a line's end and never inside a line, so none where the first
    /// line alone is longer. No version is refused for the length of its
    /// notes.
    pub fn kept(mut self) -> VersionNotes {
        let (mut units, mut end) = (0, 0);
        for line in self.text.split_inclusive('\n') {
            units += line.encode_utf16().count();
            if units > MOST_NOTES {
                self.text.truncate(end);
                self.cut = true;
                return self;
            }
            end += line.len();
        }
        self
    }
}

/// An output of a published version, as the version's index names it: the
/// artifact's name in its ecosystem, its digest, and that ecosystem.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionOutput {
    pub name: EcosystemName,
    pub digest: Digest,
    pub projection: Ecosystem,
}

impl VersionOutput {
    /// Each output of the version whose index is `meta`, in the order it
    /// names them; its notes, which it names as an artifact too, are none.
    pub fn all_of(meta: &IndexMeta) -> Vec<VersionOutput> {
        meta.artifacts()
            .iter()
            .filter(|artifact| artifact.meta.ecosystem().as_str() != NOTES)
            .map(|artifact| VersionOutput {
                name: artifact.meta.name().clone(),
                digest: artifact.digest.clone(),
                projection: artifact.meta.ecosystem().clone(),
            })
            .collect()
    }
}

/// A publish of a version: the component, the version and its tag, the
/// revision and branch it was published from, the index's digest and the
/// store it was offered to, each output the index names, the notes where it
/// names any, and its signed link to its landing, whole, the
/// envelope as attached beside the index
/// (every-publish-signs-a-link-to-its-landing,
/// timbers-records-are-events-of-its-store-for-each-drive). It holds no
/// artifact's bytes but its notes' text, no envelope but its link and no credential
/// (timber-keeps-no-credential). A publish is held once by its component
/// and version, whatever link a later record of it carries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Publish {
    pub component: ComponentName,
    pub version: Version,
    pub tag: String,
    pub revision: Revision,
    pub branch: Branch,
    pub index: Digest,
    pub store: Source,
    pub outputs: Vec<VersionOutput>,
    /// None for an index that names no notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<VersionNotes>,
    /// None for a publish rebuilt from an index that carries none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::envelope::text"
    )]
    pub link: Option<Envelope>,
}

/// A report an apply signed: the installation, its component and the
/// channel it follows, the index the report is about, and the report's
/// envelope as signed
/// (status-reads-what-an-environment-runs-from-its-reports).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallationReport {
    pub installation: InstallationName,
    pub component: ComponentName,
    pub channel: ChannelName,
    pub index: Digest,
    #[serde(with = "crate::envelope::text")]
    pub envelope: Envelope,
}

/// The act a refusal answered: a publish, a promotion, which is a
/// person's move or the policy's (a-channel-move-is-signed-by-whoever-makes-it),
/// an apply, or the record of a signed policy
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    Publish,
    Promote,
    Apply,
    Policy,
}

/// A refusal an act answered: the act, the branch, revision, component,
/// version, channel, installation and index where the act names them, the
/// refusing source, its answer's words with the source's own verbatim,
/// and the moment, in seconds since the Unix epoch
/// (absent-refused-and-unreadable-are-three-answers).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActRefused {
    pub act: Act,
    pub branch: Option<Branch>,
    pub revision: Option<Revision>,
    pub component: Option<ComponentName>,
    pub version: Option<Version>,
    pub channel: Option<ChannelName>,
    pub installation: Option<InstallationName>,
    pub index: Option<Digest>,
    pub source: Source,
    pub words: String,
    pub at: u64,
}

/// The policy a landed revision declares, as the publish of the landing
/// hands it to the drive store: the branch and the revision, each installation
/// the policy declares and each channel in force, in the order the
/// policy answers them (timbers-records-are-events-of-its-store-for-each-drive),
/// what starts the repository's publish
/// (a-publish-names-what-runs-it-as-an-apply-does), and each change of the policy that waits for an approver's signature, the
/// channels' first and then the installations'
/// (a-changed-policy-counts-once-an-approver-signs-it). It carries no
/// target's settings and acts on nothing: an apply reads the policy from the
/// landed revision (the-policy-is-read-from-a-landed-revision).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaredPolicy {
    pub branch: Branch,
    pub revision: Revision,
    pub installations: Vec<PolicyInstallation>,
    pub channels: Vec<PolicyChannel>,
    /// What starts the repository's publish, as `[publish]` names it. None
    /// is not said: the policy names nothing, or an older timber, which did
    /// not write it, made the record, and the two read alike. So no reader
    /// takes it to say that nothing starts a publish, and none starts one
    /// by it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publish: Option<StartedBy>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waits: Vec<WaitingChange>,
}

/// A change of the policy that waits for an approver's signature: the one
/// channel or installation of `component` that it is of, the revision whose
/// policy counts for it, each line that waits, and the teams that may sign
/// it, the counted policy's approvers of the channel, or of the channel that
/// the installation follows, none where it names none
/// (a-changed-policy-counts-once-an-approver-signs-it). A line that several
/// use, such as a signer, stands in the change of each.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingChange {
    pub component: ComponentName,
    #[serde(flatten)]
    pub of: ChangeOf,
    pub counted: Revision,
    pub changes: Vec<WaitingLine>,
    pub may_sign: Vec<Team>,
}

/// What a waiting change is of: a channel or an installation, exactly one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeOf {
    Channel(ChannelName),
    Installation(InstallationName),
}

/// A line of the policy file that waits: where it stands, from the file's
/// top, one name an entry as the file writes them, the deepest key whose
/// value differs, and its values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingLine {
    pub key: Vec<String>,
    #[serde(flatten)]
    pub values: LineValues,
}

/// A line's value in the counted policy, `from`, and in the landed one,
/// `to`, so at least one stands: each the file's own value as JSON, a list
/// or a table whole and never null, or the digest of a file that the policy
/// names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LineValues {
    Changed { from: Value, to: Value },
    Gone { from: Value },
    New { to: Value },
}

/// An installation of a declared policy: its component, the channel it
/// follows, which is the one made for it where it waits or comes after
/// another, what runs its apply where the policy names it
/// (an-apply-runs-wherever-the-operator-binds-it), the machine that its CI
/// job runs on where `runs` names one beside `ci`
/// (the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies),
/// which the policy file's reader does not take yet, its address where
/// the policy gives one, as written
/// (an-installations-address-is-declared-in-its-policy), and its rules for
/// an agent's act through a connection that names it, as the policy answers
/// them (an-agents-act-passes-its-installations-rules). Each counts in what
/// a policy declares, so a policy that moves one alone is another policy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyInstallation {
    pub component: ComponentName,
    pub installation: InstallationName,
    pub channel: ChannelName,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied_by: Option<AppliedBy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<InstallationAddress>,
    pub agents: AgentRules,
}

/// A channel in force of a declared policy: its component, the channel
/// of that component it promotes from or none, the installations it comes
/// after and those its followers see, each in the order the policy writes
/// them (a-channel-is-its-component-and-its-name), and its gate in the gate's
/// words (a-stores-gate-records-use-the-gates-words): `policy`, whether
/// the policy's move moves it or it waits for a person's; `require`, each
/// claim a move into it requires, the claims each version requires first
/// and then its own, in the order a check judges them; and `approvers`,
/// each team of the account its policy names, `@<name>`, none where it
/// names none (every-gate-names-its-approvers-as-members). Its gate counts
/// in what a policy declares.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyChannel {
    pub component: ComponentName,
    pub channel: ChannelName,
    pub promotes_from: Option<ChannelName>,
    #[serde(default)]
    pub after: Vec<InstallationName>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub followers_see: Vec<InstallationName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<PromotionPolicy>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub require: Vec<PolicyClaim>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub approvers: Vec<Team>,
}

/// A claim a declared policy's channel requires, as the drive store records
/// it: its kind, the check it is for where it is a verdict or a check, the
/// installation it is a report of or a test ran on, the suite a test is of,
/// the soak time of a soak, and the signers that may make it by the names
/// the policy gives them. Who verifies a
/// signer, and the artifacts a claim is asked of, are the landed policy's
/// and are left out (a-stores-gate-records-use-the-gates-words).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyClaim {
    pub kind: ClaimKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<Check>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installation: Option<InstallationName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suite: Option<Suite>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soak_time: Option<SoakTime>,
    pub signers: Vec<SignerId>,
}

impl PolicyClaim {
    /// `claim` as recorded: each part it names, and each signer by its name.
    pub fn of(claim: &RequiredClaim) -> PolicyClaim {
        PolicyClaim {
            kind: claim.kind,
            check: claim.check.clone(),
            installation: claim.installation.clone(),
            suite: claim.suite.clone(),
            soak_time: claim.soak_time.clone(),
            signers: claim.signers.iter().map(|s| s.id.clone()).collect(),
        }
    }
}

impl DeclaredPolicy {
    /// The policy that `revision` of `branch` declares, made from the
    /// policy seam's answers: each installation with its channel's
    /// component, and each channel in force with the channel it promotes
    /// from, the installations it comes after and its gate: its promotion
    /// policy, `acceptance`, the claims each version requires, and then
    /// the claims of its own policy, which `policy_for` answers, and each
    /// team its policy names as its approvers
    /// (a-stores-gate-records-use-the-gates-words); and `publish`, what the
    /// policy names to start its publish. It names no change that
    /// waits, since timber does not compare the landed policy with the
    /// counted one yet. A given held off is not in force and is left out. The first answer of `policy_for` that
    /// is no policy is the answer.
    pub fn of(
        branch: Branch,
        revision: Revision,
        channels: &PolicyChannels,
        installations: &[DeclaredInstallation],
        acceptance: &[RequiredClaim],
        publish: Option<StartedBy>,
        policy_for: impl Fn(&ChannelId) -> SeamResult<Required>,
    ) -> SeamResult<DeclaredPolicy> {
        let channels = channels
            .in_force
            .iter()
            .map(|declared| {
                let required = policy_for(&declared.channel)?;
                Ok(PolicyChannel {
                    component: declared.channel.component_name(),
                    channel: declared.channel.name.clone(),
                    promotes_from: declared.promotes_from.clone(),
                    after: declared.after.clone(),
                    followers_see: declared.followers_see.clone(),
                    policy: Some(declared.policy),
                    require: acceptance
                        .iter()
                        .chain(required.claims())
                        .map(PolicyClaim::of)
                        .collect(),
                    approvers: required
                        .approvers()
                        .and_then(Approvers::named)
                        .unwrap_or_default()
                        .to_vec(),
                })
            })
            .collect::<SeamResult<_>>()?;
        Ok(DeclaredPolicy {
            branch,
            revision,
            installations: installations
                .iter()
                .map(|installation| PolicyInstallation {
                    component: installation.channel.component_name(),
                    installation: installation.name.clone(),
                    channel: installation.channel.name.clone(),
                    applied_by: installation.applied_by.clone(),
                    machine: None,
                    address: installation.address.clone(),
                    agents: installation.agents.clone(),
                })
                .collect(),
            channels,
            publish,
            waits: vec![],
        })
    }

    /// Whether `other` declares the same installations and channels as
    /// this policy, names the same start of a publish, and the same changes wait; the branch and the revision
    /// are not compared.
    pub fn declares_the_same(&self, other: &DeclaredPolicy) -> bool {
        self.installations == other.installations
            && self.channels == other.channels
            && self.publish == other.publish
            && self.waits == other.waits
    }

    /// Whether the policy declares no installation and no channel, names
    /// nothing that starts a publish, and no change waits, which a drive store
    /// takes as the one it holds of a branch that has none.
    pub fn declares_nothing(&self) -> bool {
        self.installations.is_empty()
            && self.channels.is_empty()
            && self.publish.is_none()
            && self.waits.is_empty()
    }
}

/// A member's signed policy as the drive store holds it: the branch whose
/// landed revision it is of, that revision, the digest of the policy file
/// there, which its claim is about, its envelope as the member signed
/// it, and each channel and each installation whose counted policy it moves,
/// in the order the policy answers them (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedPolicy {
    pub branch: Branch,
    pub revision: Revision,
    pub policy: Digest,
    #[serde(with = "crate::envelope::text")]
    pub envelope: Envelope,
    pub channels: Vec<ChannelId>,
    pub installations: Vec<InstallationId>,
}

/// The signed policies the drive store holds, in the order recorded, and how
/// they were read, as a chain says it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldSignedPolicies {
    pub signed: Vec<SignedPolicy>,
    pub read: Read,
}

/// What the drive store records beside the chains: a publish, a report, a
/// refusal, the policy a landing declares, or a member's signed policy
/// (timbers-records-are-events-of-its-store-for-each-drive).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "record", rename_all = "snake_case")]
pub enum Record {
    Publish(Publish),
    Report(InstallationReport),
    Refusal(ActRefused),
    Policy(DeclaredPolicy),
    SignedPolicy(SignedPolicy),
}

/// A report the drive store answers: the index it is about and its envelope as
/// signed, uncounted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldReport {
    pub index: Digest,
    #[serde(with = "crate::envelope::text")]
    pub envelope: Envelope,
}

/// An installation's reports in the order recorded, and how they were
/// read, as a chain says it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldReports {
    pub reports: Vec<HeldReport>,
    pub read: Read,
}

/// The sync of the store the drive store keeps, as weir's health gives it:
/// none where the store has no backend, and nothing of it leaves the
/// host; else its sync with its object in the cloud
/// (a-refused-push-waits-on-its-copy-and-is-shown).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "sync", rename_all = "snake_case")]
pub enum StoreSync {
    NoBackend,
    Cloud(CloudSync),
}

/// A store's sync with its object in the cloud: whether it is connected,
/// how many of its events wait to go, its last failure, the cloud's
/// refusal of its token, and the cloud's refusal of its push, which names
/// the event and the reason and never an argument.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSync {
    pub connected: bool,
    pub waiting: u64,
    pub last_error: Option<SyncFailure>,
    pub token_refusal: Option<String>,
    pub push_refusal: Option<PushRefusal>,
}

/// One failure of a store's sync: its own words, and when, in seconds
/// since the Unix epoch and `failed_at` in its JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncFailure {
    pub words: String,
    #[serde(rename = "failed_at", with = "crate::utc_text")]
    pub at: u64,
}

/// The cloud's refusal of a store's push: the event refused, as the
/// store's schema names it, the cloud's reason, and since when, in seconds
/// since the Unix epoch and `refused_at` in its JSON, so it says how long
/// the events have waited.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushRefusal {
    pub event: String,
    pub reason: String,
    #[serde(rename = "refused_at", with = "crate::utc_text")]
    pub since: u64,
}

/// Where the drive store holds an envelope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Placed {
    /// The event that holds the envelope, by the number the store's object
    /// gave it, or the store's own where the store has no backend.
    At(Place),
    /// The envelope is held in the store `store` of the drive `drive`, and
    /// its event waits for the store's object, so it has no number yet.
    NoneYet { store: String, drive: String },
}

/// What a drive store that is not taught to answer `what` answers.
fn untaught(what: String) -> crate::SeamError {
    crate::SeamError::unreadable(
        &Source::new(crate::Seam::DriveStore, "untaught"),
        what,
        Some("this drive store does not answer it".into()),
    )
}

/// The drive store: it never removes or reorders a claim, and answers
/// the same chain to every reader for as long as it holds it. A chain is
/// a channel's with its component, so two components' channels of one
/// name are two chains (a-channel-is-its-component-and-its-name). Beside
/// the chains it records each publish, report and refusal it is given and
/// answers them back, and answers the sync of the store that holds them
/// (timbers-records-are-events-of-its-store-for-each-drive).
pub trait DriveStore {
    /// `promotion` held at the head of `channel`'s chain, answering its
    /// envelope's digest, when `predecessor` is the digest of the claim
    /// at the head, or `None` and the chain is empty; refused
    /// [`Why::NotHead`](crate::Why::NotHead) naming the claim at the head
    /// otherwise, and the chain is unchanged. Never held by a copy alone:
    /// where the source holding the chain does not answer, unreadable
    /// with its words.
    fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest>;

    /// Every promotion claim of `channel` in order from the first; absent
    /// only where the source itself answers that it holds none, and
    /// refused [`Why::Fork`](crate::Why::Fork) naming the claims when two
    /// name one predecessor, never answered by choosing one
    /// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
    /// Where the source does not answer, the chain as this host last read
    /// it, [`Read::Kept`] saying when and with the source's words, a
    /// channel last read holding none answered as a chain of no claims so
    /// read, never absent
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain>;

    /// `record` held: a publish, a report, a refusal, a policy or a signed
    /// policy. One whose like the drive store holds already is answered held and
    /// kept once: a publish by its component and version, whatever link a
    /// later record of it carries, a report and a signed policy by its
    /// envelope's digest. A publish is held
    /// with its link whole. A policy is written only where the newest policy of
    /// its own branch, read from the source, declares otherwise
    /// ([`DeclaredPolicy::declares_the_same`]), a branch holding none counting
    /// as one whose policy declares nothing, whatever another branch holds;
    /// where the drive store does not read its store from the source, it writes
    /// the policy whatever it holds. A record is held whatever the store's
    /// sync, waiting on the host's copy until it goes
    /// (a-refused-push-waits-on-its-copy-and-is-shown); where the store
    /// cannot take it, unreadable with the store's words.
    fn record(&self, record: &Record) -> SeamResult<()>;

    /// `record` of an apply held as [`DriveStore::record`] holds one, and
    /// where it stands then: in the store's one order, or waiting for the
    /// cloud. An end is held with the report or the refusal of its run, that
    /// one first, both or neither. One recorded again is another event: the
    /// rule of when alone says which counts
    /// (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).
    /// A drive store that is not taught it is unreadable, so no apply runs by
    /// it.
    fn record_apply(&self, record: &crate::ApplyRecord) -> SeamResult<crate::Stood> {
        Err(untaught(record.what()))
    }

    /// Each event that timber's rule of when reads of the repository, under
    /// each root that it was handed ([`DriveStore::across`]), in the store's one order: of
    /// the installation `of` alone, or of each where none is given, and how
    /// they were read, as [`DriveStore::chain`] says it. An event whose name
    /// the drive store does not know is among them, wherever it is of, since
    /// a reader stops at it
    /// (each-event-is-critical-unless-its-schema-marks-it-skippable). None is
    /// answered as no events.
    fn apply_events(&self, of: Option<&crate::AppliedTo>) -> SeamResult<crate::ApplyEvents> {
        Err(untaught(match of {
            Some(of) => format!("the events of {of}"),
            None => "the events of each installation".into(),
        }))
    }

    /// The publishes the drive store holds of `component`, or of every
    /// component where none is given, in the order they were recorded,
    /// each as it was first recorded, with its link byte for byte or none;
    /// absent where it holds none, and unreadable naming a record that
    /// cannot be read, a link held under another digest among them, never
    /// absent.
    fn published(&self, component: Option<&ComponentName>) -> SeamResult<Vec<Publish>>;

    /// Every report the drive store holds of `installation` of `component`, each
    /// with the index it is about and its envelope as signed, uncounted, in
    /// the order they were recorded, and how they were read, as
    /// [`DriveStore::chain`] says it: absent only where the source itself
    /// answers that it holds none, and as last read where the source does
    /// not answer.
    fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports>;

    /// Every refusal the drive store holds of the repository, in the order they
    /// were recorded, each as it was recorded; absent where it holds none,
    /// and unreadable naming a record that cannot be read, never absent.
    fn refusals(&self) -> SeamResult<Vec<ActRefused>>;

    /// Each address that the links and moves the drive store holds of
    /// `repository` name, made by [`crate::Taken::of`] from its records in the order recorded: of the
    /// repository it is bound for, across its roots, and of another
    /// repository of its drive, from that one's records alone. A drive store
    /// that is not taught it is unreadable, so nothing counts by it.
    fn taken(&self, repository: &RepositoryName) -> SeamResult<crate::Taken> {
        Err(untaught(format!(
            "the addresses that its claims of {repository} name"
        )))
    }

    /// Every policy the drive store holds of the repository, under the root it
    /// is bound for, in the order recorded, each as recorded; absent where
    /// it holds none, and unreadable naming a record that cannot be read,
    /// never absent. Where it never read its store from the source and
    /// cannot reach it, unreadable with the source's words.
    fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>>;

    /// Every signed policy the drive store holds of the repository, each once
    /// by its envelope's digest with its envelope as made, in the order
    /// recorded, and how they were read, as [`DriveStore::chain`] says it:
    /// absent only where the source itself answers that it holds none, and
    /// as last read where the source does not answer
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    fn signed_policies(&self) -> SeamResult<HeldSignedPolicies>;

    /// Where the drive store holds the envelope whose digest is `envelope`:
    /// the place of the first event that holds it, given only while the
    /// store is read from its source; held with no place yet while its
    /// event waits for the store's object; and absent where no event of the
    /// store holds it
    /// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
    fn place(&self, envelope: &Digest) -> SeamResult<Placed>;

    /// The sync of the store the drive store keeps, read with no call to a
    /// remote.
    fn sync(&self) -> SeamResult<StoreSync>;

    /// The tree of the store the drive store keeps: the store's name, its
    /// drive, the number of events in its log and the root of the tree
    /// over their leaves in the family's one form, read from the store as
    /// its source holds it; absent naming the store where its log holds no
    /// event
    /// (a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments).
    /// A store's head is written from it
    /// (each-store-writes-its-signed-head-into-the-ledger).
    fn tree(&self) -> SeamResult<Tree>;

    /// The root of that store's own tree at each of `sizes`, in their
    /// order: the root over its first events up to the size, and none for a
    /// size past its log. A head of the ledger holds an act only where its
    /// root is the store's own at its size
    /// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<Root>>>;

    /// How the drive store reads its store now, asked with no call to a
    /// remote: [`Read::Source`] where it reads from the source; else as
    /// last read, [`Read::Kept`] with the moment it last read from the
    /// source and the source's words; and unreadable with those words
    /// where it never read from the source
    /// (nothing-acts-on-a-chain-read-as-last-read). A publish, a report
    /// and a refusal answered meanwhile are as read so.
    fn read(&self) -> SeamResult<Read>;

    /// `roots`, oldest first, as the record of claimed versions names them,
    /// handed to the drive store: from now it reads each chain across them, and
    /// appends and records under the root it is bound for alone
    /// (a-root-left-refuses-every-write-of-history). A drive store of one root
    /// alone reads across nothing more.
    fn across(&self, roots: &[RepositoryName]) {
        let _ = roots;
    }

    /// The store, and any connection to what leads it, let go before the
    /// command waits on a person, as a target's apply may when it asks
    /// the person at the terminal; the next act opens the drive store's
    /// way again as its first did, so nothing is held through the wait
    /// and nothing held is lost
    /// (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).
    /// A drive store that holds nothing lets go of nothing.
    fn let_go(&self) {}
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::{
        arbitrary, round_trip, AgentRules, AskedOf, DeclaredChannel, HeldChannel, NamedSigner,
        Root, SeamError, Signature, IN_TOTO,
    };

    fn promotion() -> Promotion {
        Promotion {
            channel: ChannelName::new("stable"),
            component: ComponentName::new("lib"),
            to: Moved {
                version: Version::new("0.2.0"),
                index: Digest::of(b"0.2.0's index"),
            },
            from: Some(Moved {
                version: Version::new("0.1.0"),
                index: Digest::of(b"0.1.0's index"),
            }),
            predecessor: Some(Digest::of(b"the claim before")),
            asker: Asker::Person,
            cause: None,
            executor: None,
            policy: Satisfied {
                revision: Revision::new("4f2a9c1"),
                claims: vec![Digest::of(b"verdict"), Digest::of(b"rebuild")],
            },
            at: 1_793_000_000,
        }
    }

    /// `claim` with its repository, which every one that is signed names.
    fn named(claim: Claim) -> Claim {
        claim.naming(&crate::Origin::NONE, None)
    }

    fn sealed(claim: &Claim) -> Envelope {
        Envelope::signed(
            IN_TOTO,
            claim.payload(),
            Signature {
                signer: SignerId::new("main"),
                keyid: String::new(),
                sig: vec![1, 2, 3],
                material: None,
            },
        )
    }

    proptest! {
        /// Every promotion, whoever asked and whatever it moved on, reads
        /// back from the claim about the index it moves to, made for the
        /// revision given and naming no build; and no claim of another
        /// kind, or about another digest, reads as one
        /// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
        /// a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
        #[test]
        fn every_promotion_reads_back_from_its_claim_and_no_other_claim_reads_as_one(
            made in arbitrary::promotion(),
            revision in arbitrary::revision(),
            other_kind in arbitrary::kind(),
            other_subject in arbitrary::digest(),
        ) {
            let claim = named(made.claim(revision.clone()));
            prop_assert_eq!(&claim.subject, &made.to.index);
            prop_assert_eq!(claim.kind, ClaimKind::Promotion);
            prop_assert_eq!(&claim.build, &None);
            let back = Claim::from_envelope(&sealed(&claim)).unwrap();
            prop_assert_eq!(&back.revision, &revision);
            prop_assert_eq!(Promotion::of(&back), Some(made.clone()));
            if other_kind != ClaimKind::Promotion {
                prop_assert_eq!(Promotion::of(&Claim { kind: other_kind, ..back.clone() }), None);
            }
            if other_subject != made.to.index {
                prop_assert_eq!(Promotion::of(&Claim { subject: other_subject, ..back }), None);
            }
        }

        /// Each record the drive store is handed, a publish with its link whole,
        /// a report, a refusal or a policy, and each answer it gives, a
        /// chain, reports and the store's sync with how each was read,
        /// reads back from the JSON they cross the serving process's
        /// socket in (residents-speak-json-lines-over-a-unix-socket,
        /// timbers-records-are-events-of-its-store-for-each-drive).
        #[test]
        fn every_record_and_answer_of_the_drive_store_reads_back_from_its_json(
            record in arbitrary::record(),
            chain in arbitrary::chain(),
            reports in arbitrary::held_reports(),
            sync in arbitrary::sync(),
            signed in arbitrary::held_signed_policies(),
        ) {
            round_trip(record);
            round_trip(chain);
            round_trip(reports);
            round_trip(sync);
            round_trip(signed);
        }
    }

    #[test]
    fn the_policys_move_on_a_publish_reads_back_naming_ci_its_revision_and_index() {
        let made = Promotion {
            asker: Asker::Ci,
            cause: Some(Cause::Publish {
                revision: Revision::new("4f2a9c1"),
                index: Digest::of(b"0.2.0's index"),
            }),
            ..promotion()
        };
        let claim = named(made.claim(Revision::new("77b0e3d")));
        let back = Promotion::of(&Claim::from_envelope(&sealed(&claim)).unwrap());
        assert_eq!(back, Some(made.clone()));
        let body = serde_json::to_value(&made).unwrap();
        assert_eq!(body["asker"], "ci", "{body}");
        assert_eq!(
            body["cause"],
            json!({"publish": {
                "revision": "4f2a9c1",
                "index": Digest::of(b"0.2.0's index"),
            }}),
            "{body}"
        );
    }

    /// The policy's move on requirements reads back naming `ci` and the
    /// claims that met them, a promotion, a test and a report, by their
    /// digests in the order made.
    #[test]
    fn the_policys_move_on_requirements_reads_back_naming_ci_and_each_claim() {
        let claims = vec![
            Digest::of(b"beta's promotion to 1.4.1"),
            Digest::of(b"e2e passed on staging"),
            Digest::of(b"staging's report of 1.4.1"),
        ];
        let made = Promotion {
            asker: Asker::Ci,
            cause: Some(Cause::Requirements(claims.clone())),
            ..promotion()
        };
        let claim = named(made.claim(Revision::new("77b0e3d")));
        let back = Promotion::of(&Claim::from_envelope(&sealed(&claim)).unwrap());
        assert_eq!(back, Some(made.clone()));
        let body = serde_json::to_value(&made).unwrap();
        assert_eq!(body["asker"], "ci", "{body}");
        assert_eq!(body["cause"], json!({ "requirements": claims }), "{body}");
    }

    #[test]
    fn a_body_that_names_no_askers_kind_is_no_promotion() {
        let mut claim = named(promotion().claim(Revision::new("77b0e3d")));
        claim.body.as_object_mut().unwrap().remove("asker");
        let read = Claim::from_envelope(&sealed(&claim)).unwrap();
        assert_eq!(Promotion::of(&read), None);
    }

    /// The policy's move states its executor in the one form, and reads back
    /// with it (a-channels-policy-says-which-executors-it-trusts).
    #[test]
    fn a_ci_promotion_reads_back_with_its_executor() {
        let made = Promotion {
            asker: Asker::Ci,
            executor: Some(Executor::open(&SignerId::new("studio"))),
            ..promotion()
        };
        let claim = named(made.claim(Revision::new("77b0e3d")));
        assert_eq!(
            claim.body["executor"],
            json!({ "name": "studio", "confined": false })
        );
        let back = Promotion::of(&Claim::from_envelope(&sealed(&claim)).unwrap());
        assert_eq!(back, Some(made));
    }

    /// One that states none reads as stating none; and a member that timber
    /// does not know beside the two is passed over.
    #[test]
    fn a_promotion_may_state_no_executor() {
        let made = Promotion {
            asker: Asker::Ci,
            ..promotion()
        };
        let claim = named(made.claim(Revision::new("77b0e3d")));
        assert_eq!(claim.body.get("executor"), None, "{}", claim.body);
        let read = Promotion::of(&Claim::from_envelope(&sealed(&claim)).unwrap()).unwrap();
        assert_eq!(read.executor, None);

        let mut later = claim;
        later.body["executor"] = json!({ "name": "studio", "confined": false, "later": 1 });
        let read = Promotion::of(&later).expect("a member not known changes nothing");
        assert_eq!(
            read.executor,
            Some(Executor::open(&SignerId::new("studio")))
        );
    }

    fn lib(name: &str) -> ChannelId {
        ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new(name))
    }

    fn installation(
        name: &str,
        channel: ChannelId,
        applied_by: Option<AppliedBy>,
    ) -> DeclaredInstallation {
        DeclaredInstallation {
            name: InstallationName::new(name),
            channel,
            waits: false,
            approvers: vec![],
            target: None,
            applied_by,
            setup: vec![],
            address: None,
            agents: AgentRules::default(),
        }
    }

    fn listed(id: &str, verified_by: &str, kinds: &[ClaimKind], root: Option<&str>) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: verified_by.into(),
            kinds: kinds.to_vec(),
            checks: vec![],
            root: root.map(|name| Root {
                name: name.into(),
                domain: Digest::of(b"first entry"),
            }),
            installations: None,
            machines: None,
        }
    }

    fn chuck() -> NamedSigner {
        listed(
            "chuck",
            "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f@acme",
            &[ClaimKind::Promotion],
            Some("acme"),
        )
    }

    fn required(
        kind: ClaimKind,
        check: Option<&str>,
        installation: Option<&str>,
        by: &str,
    ) -> RequiredClaim {
        RequiredClaim {
            kind,
            check: check.map(Check::new),
            installation: installation.map(InstallationName::new),
            suite: None,
            soak_time: None,
            signers: vec![listed(by, "ssh-ed25519 AAAAC3Nza", &[kind], None)],
            asked_of: AskedOf::Every,
        }
    }

    fn recorded(
        kind: ClaimKind,
        check: Option<&str>,
        installation: Option<&str>,
        by: &str,
    ) -> PolicyClaim {
        PolicyClaim {
            kind,
            check: check.map(Check::new),
            installation: installation.map(InstallationName::new),
            suite: None,
            soak_time: None,
            signers: vec![SignerId::new(by)],
        }
    }

    fn test_by_landing() -> RequiredClaim {
        required(ClaimKind::Verdict, Some("test"), None, "landing")
    }

    fn gate(claims: Vec<RequiredClaim>, approvers: Approvers) -> Required {
        Required::Channel {
            claims,
            promotes_from: None,
            promoted_by: vec![],
            approvers,
        }
    }

    /// The policy for each channel of [`in_force`], as the policy seam
    /// answers it: `stable` requires a review from `qa` and names the team
    /// `@release`,
    /// `eu` requires a report of `us` from `deployer`, and every other
    /// names no claim and no approver.
    fn policy_for(channel: &ChannelId) -> SeamResult<Required> {
        Ok(match channel.name.as_str() {
            "stable" => gate(
                vec![required(ClaimKind::Review, None, None, "qa")],
                Approvers::Named(vec![Team::new("@release")]),
            ),
            "eu" => gate(
                vec![required(ClaimKind::Report, None, Some("us"), "deployer")],
                Approvers::NoneNamed(vec![chuck()]),
            ),
            _ => gate(vec![], Approvers::NoneNamed(vec![chuck()])),
        })
    }

    fn declared(
        name: &str,
        policy: PromotionPolicy,
        promotes_from: Option<&str>,
    ) -> DeclaredChannel {
        DeclaredChannel {
            channel: lib(name),
            policy,
            promotes_from: promotes_from.map(ChannelName::new),
            after: vec![],
            soak_time: None,
            prereleases: false,
            followers_see: vec![],
        }
    }

    /// `beta` auto, `edge` manual naming no approver, `eu` after `us`,
    /// `prod` manual and `stable` manual bound to `beta`, in force, and
    /// the given `nightly` held off.
    fn in_force() -> PolicyChannels {
        PolicyChannels {
            in_force: vec![
                declared("beta", PromotionPolicy::Auto, None),
                declared("edge", PromotionPolicy::Manual, None),
                DeclaredChannel {
                    after: vec![InstallationName::new("us")],
                    ..declared("eu", PromotionPolicy::Auto, Some("us"))
                },
                declared("prod", PromotionPolicy::Manual, None),
                declared("stable", PromotionPolicy::Manual, Some("beta")),
            ],
            held: vec![HeldChannel {
                channel: declared("nightly", PromotionPolicy::Auto, Some("beta")),
                switch: "nightly = {}".into(),
            }],
            patterns: vec![],
        }
    }

    fn made(
        revision: &str,
        channels: &PolicyChannels,
        policy_for: impl Fn(&ChannelId) -> SeamResult<Required>,
    ) -> SeamResult<DeclaredPolicy> {
        DeclaredPolicy::of(
            Branch::new("main"),
            Revision::new(revision),
            channels,
            &[],
            &[test_by_landing()],
            None,
            policy_for,
        )
    }

    #[test]
    fn a_declared_policy_is_made_from_the_policys_answers() {
        let installations = [
            DeclaredInstallation {
                address: Some(InstallationAddress::new("https://srv.acme.example")),
                ..installation(
                    "srv",
                    lib("beta"),
                    Some(AppliedBy::Kind("timber/apply".into())),
                )
            },
            installation("prod", lib("prod"), None),
        ];
        let made = DeclaredPolicy::of(
            Branch::new("main"),
            Revision::new("4f2a9c1"),
            &in_force(),
            &installations,
            &[test_by_landing()],
            Some(StartedBy::Kind("timber/publish".into())),
            policy_for,
        )
        .unwrap();
        let lib_ = ComponentName::new("lib");
        assert_eq!(made.branch, Branch::new("main"));
        assert_eq!(made.revision, Revision::new("4f2a9c1"));
        assert_eq!(made.publish, Some(StartedBy::Kind("timber/publish".into())));
        assert_eq!(
            made.installations,
            vec![
                PolicyInstallation {
                    component: lib_.clone(),
                    installation: InstallationName::new("srv"),
                    channel: ChannelName::new("beta"),
                    applied_by: Some(AppliedBy::Kind("timber/apply".into())),
                    machine: None,
                    address: Some(InstallationAddress::new("https://srv.acme.example")),
                    agents: AgentRules::default(),
                },
                PolicyInstallation {
                    component: lib_.clone(),
                    installation: InstallationName::new("prod"),
                    channel: ChannelName::new("prod"),
                    applied_by: None,
                    machine: None,
                    address: None,
                    agents: AgentRules::default(),
                },
            ]
        );
        let verdict = || recorded(ClaimKind::Verdict, Some("test"), None, "landing");
        let channel = |name: &str, policy, promotes_from: Option<&str>| PolicyChannel {
            component: lib_.clone(),
            channel: ChannelName::new(name),
            promotes_from: promotes_from.map(ChannelName::new),
            after: vec![],
            followers_see: vec![],
            policy: Some(policy),
            require: vec![verdict()],
            approvers: vec![],
        };
        assert_eq!(
            made.channels,
            vec![
                channel("beta", PromotionPolicy::Auto, None),
                channel("edge", PromotionPolicy::Manual, None),
                PolicyChannel {
                    after: vec![InstallationName::new("us")],
                    require: vec![
                        verdict(),
                        recorded(ClaimKind::Report, None, Some("us"), "deployer"),
                    ],
                    ..channel("eu", PromotionPolicy::Auto, Some("us"))
                },
                channel("prod", PromotionPolicy::Manual, None),
                PolicyChannel {
                    require: vec![verdict(), recorded(ClaimKind::Review, None, None, "qa")],
                    approvers: vec![Team::new("@release")],
                    ..channel("stable", PromotionPolicy::Manual, Some("beta"))
                },
            ],
            "the held given `nightly` is left out"
        );

        let nothing_required = |_: &ChannelId| Ok(gate(vec![], Approvers::NoneNamed(vec![])));
        let undeclared = DeclaredPolicy::of(
            Branch::new("main"),
            Revision::new("4f2a9c1"),
            &PolicyChannels::default(),
            &[installation(
                "production",
                ChannelId::new(None, ChannelName::new("stable")),
                None,
            )],
            &[],
            None,
            nothing_required,
        )
        .unwrap();
        assert_eq!(
            undeclared.installations[0].component,
            ComponentName::new("repository")
        );
        assert!(!undeclared.declares_nothing());
        assert!(DeclaredPolicy::of(
            Branch::new("main"),
            Revision::new("4f2a9c1"),
            &PolicyChannels::default(),
            &[],
            &[],
            None,
            nothing_required,
        )
        .unwrap()
        .declares_nothing());
    }

    /// What starts a publish is written in the file's own form and reads
    /// back, and counts in what a policy declares; a policy that names none
    /// writes no key, and a record with no key reads as not said
    /// (a-publish-names-what-runs-it-as-an-apply-does).
    #[test]
    fn what_starts_a_publish_is_written_and_counts_in_what_a_policy_declares() {
        let none = made("4f2a9c1", &PolicyChannels::default(), policy_for).unwrap();
        assert!(none.declares_nothing());
        let written = serde_json::to_value(&none).unwrap();
        assert!(written.get("publish").is_none(), "{written}");
        let read: DeclaredPolicy = serde_json::from_value(written).unwrap();
        assert_eq!(read.publish, None);

        for (publish, form) in [
            (
                StartedBy::Ci("github-actions".into()),
                json!({ "ci": "github-actions" }),
            ),
            (
                StartedBy::Kind("timber/publish".into()),
                json!({ "kind": "timber/publish" }),
            ),
            (
                StartedBy::Schedule("launchd".into()),
                json!({ "schedule": "launchd" }),
            ),
        ] {
            let named = DeclaredPolicy {
                publish: Some(publish),
                ..none.clone()
            };
            assert!(!named.declares_nothing(), "{named:?}");
            assert!(!named.declares_the_same(&none), "{named:?}");
            assert!(!none.declares_the_same(&named), "{named:?}");
            assert_eq!(serde_json::to_value(&named).unwrap()["publish"], form);
            round_trip(Record::Policy(named));
        }
    }

    /// A channel's policy that is unreadable or absent is the answer, and
    /// no policy is made.
    #[test]
    fn a_declared_policy_answers_a_channels_policy_that_cannot_be_read() {
        let source = Source::new(crate::Seam::Policy, "policy file");
        let bad = SeamError::unreadable(
            &source,
            "policy for channel stable of lib",
            Some("bad table".into()),
        );
        let unreadable = |channel: &ChannelId| match channel.name.as_str() {
            "stable" => Err(bad.clone()),
            _ => policy_for(channel),
        };
        assert_eq!(made("4f2a9c1", &in_force(), unreadable), Err(bad.clone()));

        let gone = SeamError::absent(&source, "policy for channel edge of lib");
        let absent = |channel: &ChannelId| match channel.name.as_str() {
            "edge" => Err(gone.clone()),
            "stable" => Err(bad.clone()),
            _ => policy_for(channel),
        };
        assert_eq!(
            made("4f2a9c1", &in_force(), absent),
            Err(gone),
            "the first answer that is no policy is the answer"
        );
    }

    /// Two revisions that declare the same channels with the same gates
    /// declare the same policy; one whose `stable` is made auto, names
    /// another team or requires another claim does not
    /// (a-stores-gate-records-use-the-gates-words).
    #[test]
    fn two_policies_of_two_revisions_declare_the_same() {
        let first = made("4f2a9c1", &in_force(), policy_for).unwrap();
        let again = made("7b0e3d9", &in_force(), policy_for).unwrap();
        assert!(first.declares_the_same(&again));

        let mut auto = in_force();
        auto.in_force[4].policy = PromotionPolicy::Auto;
        let made_auto = made("7b0e3d9", &auto, policy_for).unwrap();

        let with_approver = made("7b0e3d9", &in_force(), |channel: &ChannelId| match channel
            .name
            .as_str()
        {
            "stable" => Ok(gate(
                vec![required(ClaimKind::Review, None, None, "qa")],
                Approvers::Named(vec![Team::new("@release"), Team::new("@ops")]),
            )),
            _ => policy_for(channel),
        })
        .unwrap();
        assert_eq!(
            with_approver.channels[4].approvers,
            vec![Team::new("@release"), Team::new("@ops")]
        );

        let with_claim = made("7b0e3d9", &in_force(), |channel: &ChannelId| match channel
            .name
            .as_str()
        {
            "stable" => Ok(gate(
                vec![
                    required(ClaimKind::Review, None, None, "qa"),
                    required(ClaimKind::Rebuild, None, None, "verifier"),
                ],
                Approvers::Named(vec![Team::new("@release")]),
            )),
            _ => policy_for(channel),
        })
        .unwrap();

        for other in [&made_auto, &with_approver, &with_claim] {
            assert!(!first.declares_the_same(other), "{other:?}");
        }
    }

    /// A channel's gate is written in the gate's words and reads back the
    /// same, and a channel's JSON that names none of them reads as no
    /// promotion policy, no claim and no approver
    /// (a-stores-gate-records-use-the-gates-words).
    #[test]
    fn each_record_and_answer_round_trips_through_json() {
        let policy = made("4f2a9c1", &in_force(), policy_for).unwrap();
        let written = serde_json::to_value(Record::Policy(policy.clone())).unwrap();
        let stable = &written["channels"][4];
        assert_eq!(stable["policy"], json!("manual"), "{written}");
        assert_eq!(
            stable["require"],
            json!([
                {"kind": "verdict", "check": "test", "signers": ["landing"]},
                {"kind": "review", "signers": ["qa"]},
            ]),
            "{written}"
        );
        assert_eq!(stable["approvers"], json!(["@release"]), "{written}");
        let beta = &written["channels"][0];
        assert_eq!(beta["policy"], json!("auto"), "{written}");
        assert!(beta.get("approvers").is_none(), "{written}");
        round_trip(Record::Policy(policy));

        let ungated: PolicyChannel = serde_json::from_value(json!({
            "component": "lib",
            "channel": "stable",
            "promotes_from": "beta",
            "after": [],
        }))
        .unwrap();
        assert_eq!(ungated.policy, None);
        assert!(ungated.require.is_empty());
        assert!(ungated.approvers.is_empty());
    }

    /// A policy's installation writes its address as given under
    /// `address`, and one with none writes no `address` key
    /// (an-installations-address-is-declared-in-its-policy).
    #[test]
    fn a_policys_installation_writes_its_address_or_no_key() {
        let at = |address: Option<&str>| DeclaredPolicy {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            installations: vec![PolicyInstallation {
                component: ComponentName::new("lib"),
                installation: InstallationName::new("srv"),
                channel: ChannelName::new("beta"),
                applied_by: None,
                machine: None,
                address: address.map(InstallationAddress::new),
                agents: AgentRules::default(),
            }],
            channels: vec![],
            publish: None,
            waits: vec![],
        };
        let written =
            serde_json::to_value(Record::Policy(at(Some("https://srv.acme.example")))).unwrap();
        assert_eq!(
            written["installations"][0]["address"],
            json!("https://srv.acme.example"),
            "{written}"
        );
        let written = serde_json::to_value(Record::Policy(at(None))).unwrap();
        assert!(
            written["installations"][0].get("address").is_none(),
            "{written}"
        );
    }
}
