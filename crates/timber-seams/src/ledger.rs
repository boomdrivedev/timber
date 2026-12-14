//! The keeper: where each channel's chain of promotion claims is held,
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

use crate::{
    AppliedBy, Branch, BuildId, ChannelId, ChannelName, Claim, ClaimKind, ComponentName,
    DeclaredInstallation, Digest, Envelope, InstallationAddress, InstallationName, Name,
    PolicyChannels, Read, RepositoryName, Revision, SeamResult, SignerId, Source, Version,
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
    /// The policy's move, which main's CI job makes, signed by one of the
    /// channel's promoters.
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
/// revision and the index its version resolved to, or the installations'
/// reports, by their envelopes' digests in the order read
/// (a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    Publish { revision: Revision, index: Digest },
    Reports(Vec<Digest>),
}

/// The body of every promotion claim: the channel and the component,
/// the version and index moved to, the version and index moved from or
/// none for the channel's first, the digest of the promotion it follows
/// or none, who asked and its kind, what the policy's move moved on, the
/// policy it was judged under, and when, in seconds since the Unix epoch
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
/// a-promotion-is-appended-only-after-its-predecessor-is-the-head,
/// a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
/// A body that names no asker's kind, such as one made before the kinds
/// were named, reads with none and no cause and is written back as it
/// was, so its claim keeps its digest; it is no host's move and counts
/// for no move (offering-is-never-trusting). A person's move names no one
/// who asked: its asker is the member its signature's certificate names,
/// and no field of the body is a name its asker fills
/// (the-asker-of-a-promotion-is-a-signer-the-gate-verified); a body made
/// before that names who asked reads and writes as it did. It is defined
/// with the seam because a ledger profile walks by it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Promotion {
    pub channel: ChannelName,
    pub component: ComponentName,
    pub to: Moved,
    pub from: Option<Moved>,
    pub predecessor: Option<Digest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_by: Option<SignerId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asker: Option<Asker>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<Cause>,
    pub policy: Satisfied,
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
    /// (every-claim-names-its-revision-and-its-build).
    pub fn claim(&self, revision: Revision) -> Claim {
        Claim {
            subject: self.to.index.clone(),
            kind: ClaimKind::Promotion,
            revision,
            build: None,
            body: serde_json::to_value(self).expect("a promotion is plain data"),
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
    pub claims: Vec<Envelope>,
    pub read: Read,
}

/// What a version's notes were rendered from: the last release tag as
/// the history spells it, and each commit's revision in the order the
/// history gives them
/// (a-versions-notes-are-rendered-by-the-version-rules-tool). Never the
/// notes' text or their digest, which are the store's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesFrom {
    pub last: Option<String>,
    pub commits: Vec<Revision>,
}

/// A publish of a version: the component, the version and its tag, the
/// revision and branch it was published from, the index's digest and the
/// store it was offered to, where the index names notes, what they were
/// rendered from, and its signed link to its landing, whole, the
/// envelope as attached beside the index
/// (every-publish-signs-a-link-to-its-landing,
/// timbers-records-are-events-of-its-store-for-each-drive). It holds no
/// artifact's bytes, no envelope but its link and no credential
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
    /// None for an index offered with no notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<NotesFrom>,
    /// None for a publish recorded before links, or rebuilt from an index
    /// that carries none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
    pub envelope: Envelope,
}

/// The act a refusal answered: a publish, a promotion, which is a
/// person's move or the policy's (a-channel-move-is-signed-by-whoever-makes-it),
/// an apply, or the record of a signed policy
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
/// `Accept` is kept for the refusals the gate recorded before timber
/// signed no acceptance, and no act records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    Publish,
    Accept,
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
/// hands it to the keeper: the branch and the revision, each installation
/// the policy declares and each channel in force, in the order the
/// policy answers them (timbers-records-are-events-of-its-store-for-each-drive).
/// It carries no target's settings and acts on nothing: an apply reads
/// the policy from the landed revision
/// (the-policy-is-read-from-a-landed-revision).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaredPolicy {
    pub branch: Branch,
    pub revision: Revision,
    pub installations: Vec<PolicyInstallation>,
    pub channels: Vec<PolicyChannel>,
}

/// An installation of a declared policy: its component, the channel it
/// follows, which is the one made for it where it waits or comes after
/// another, what runs its apply where the policy names it
/// (an-apply-runs-wherever-the-operator-binds-it), and its address where
/// the policy gives one, as written
/// (an-installations-address-is-declared-in-its-policy). An address
/// counts in what a policy declares, so a policy that moves one alone is
/// another policy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyInstallation {
    pub component: ComponentName,
    pub installation: InstallationName,
    pub channel: ChannelName,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied_by: Option<AppliedBy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<InstallationAddress>,
}

/// A channel in force of a declared policy: its component, the channel
/// of that component it is bound to or none, and the installations it
/// comes after, in the order the policy writes them
/// (a-channel-is-its-component-and-its-name).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyChannel {
    pub component: ComponentName,
    pub channel: ChannelName,
    pub bound_to: Option<ChannelName>,
    #[serde(default)]
    pub after: Vec<InstallationName>,
}

impl DeclaredPolicy {
    /// The policy that `revision` of `branch` declares, made from the
    /// policy seam's answers: each installation with its channel's
    /// component, and each channel in force with the channel it is bound
    /// to and the installations it comes after. A given held off is not
    /// in force and is left out.
    pub fn of(
        branch: Branch,
        revision: Revision,
        channels: &PolicyChannels,
        installations: &[DeclaredInstallation],
    ) -> DeclaredPolicy {
        DeclaredPolicy {
            branch,
            revision,
            installations: installations
                .iter()
                .map(|installation| PolicyInstallation {
                    component: installation.channel.component_name(),
                    installation: installation.name.clone(),
                    channel: installation.channel.name.clone(),
                    applied_by: installation.applied_by.clone(),
                    address: installation.address.clone(),
                })
                .collect(),
            channels: channels
                .in_force
                .iter()
                .map(|declared| PolicyChannel {
                    component: declared.channel.component_name(),
                    channel: declared.channel.name.clone(),
                    bound_to: declared.bound_to.clone(),
                    after: declared.after.clone(),
                })
                .collect(),
        }
    }

    /// Whether `other` declares the same installations and channels as
    /// this policy; the branch and the revision are not compared.
    pub fn declares_the_same(&self, other: &DeclaredPolicy) -> bool {
        self.installations == other.installations && self.channels == other.channels
    }

    /// Whether the policy declares no installation and no channel, which
    /// a keeper holding no policy takes as the one it holds.
    pub fn declares_nothing(&self) -> bool {
        self.installations.is_empty() && self.channels.is_empty()
    }
}

/// A member's signed policy as the keeper holds it: the branch whose
/// landed revision it is of, that revision, the digest of the policy file
/// there, which its claim is about, and its envelope as the member signed
/// it (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedPolicy {
    pub branch: Branch,
    pub revision: Revision,
    pub policy: Digest,
    pub envelope: Envelope,
}

/// The signed policies the keeper holds, in the order recorded, and how
/// they were read, as a chain says it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldSignedPolicies {
    pub signed: Vec<SignedPolicy>,
    pub read: Read,
}

/// What the keeper records beside the chains: a publish, a report, a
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

/// A report the keeper answers: the index it is about and its envelope as
/// signed, uncounted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldReport {
    pub index: Digest,
    pub envelope: Envelope,
}

/// An installation's reports in the order recorded, and how they were
/// read, as a chain says it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldReports {
    pub reports: Vec<HeldReport>,
    pub read: Read,
}

/// The sync of the store the keeper keeps, as weir's health gives it:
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
/// since the Unix epoch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncFailure {
    pub words: String,
    pub at: u64,
}

/// The cloud's refusal of a store's push: the event refused, as the
/// store's schema names it, the cloud's reason, and since when, in seconds
/// since the Unix epoch, so it says how long the events have waited.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushRefusal {
    pub event: String,
    pub reason: String,
    pub since: u64,
}

/// The keeper: a ledger never removes or reorders a claim, and answers
/// the same chain to every reader for as long as it holds it. A chain is
/// a channel's with its component, so two components' channels of one
/// name are two chains (a-channel-is-its-component-and-its-name). Beside
/// the chains it records each publish, report and refusal it is given and
/// answers them back, and answers the sync of the store that holds them
/// (timbers-records-are-events-of-its-store-for-each-drive).
pub trait Ledger {
    /// `promotion` held at the head of `channel`'s chain, answering its
    /// envelope's digest, when `predecessor` is the digest of the claim
    /// at the head, or `None` and the chain is empty; refused
    /// [`Why::NotHead`](crate::Why::NotHead) naming the claim at the head
    /// otherwise, and the chain is unchanged. Never held by a copy alone:
    /// where the source holding the ledger does not answer, unreadable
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
    /// policy. One whose like the keeper holds already is answered held and
    /// kept once: a publish by its component and version, whatever link a
    /// later record of it carries, a report and a signed policy by its
    /// envelope's digest. A publish is held
    /// with its link whole. A policy is written only where the repository's newest
    /// policy, read from the source, declares other installations or
    /// channels, holding none counting as a policy that declares neither;
    /// where the keeper does not read its store from the source, it writes
    /// the policy whatever it holds. A record is held whatever the store's
    /// sync, waiting on the host's copy until it goes
    /// (a-refused-push-waits-on-its-copy-and-is-shown); where the store
    /// cannot take it, unreadable with the store's words.
    fn record(&self, record: &Record) -> SeamResult<()>;

    /// The publishes the keeper holds of `component`, or of every
    /// component where none is given, in the order they were recorded,
    /// each as it was first recorded, with its link byte for byte or none;
    /// absent where it holds none, and unreadable naming a record that
    /// cannot be read, a link held under another digest among them, never
    /// absent.
    fn published(&self, component: Option<&ComponentName>) -> SeamResult<Vec<Publish>>;

    /// Every report the keeper holds of `installation` of `component`, each
    /// with the index it is about and its envelope as signed, uncounted, in
    /// the order they were recorded, and how they were read, as
    /// [`Ledger::chain`] says it: absent only where the source itself
    /// answers that it holds none, and as last read where the source does
    /// not answer.
    fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports>;

    /// Every refusal the keeper holds of the repository, in the order they
    /// were recorded, each as it was recorded; absent where it holds none,
    /// and unreadable naming a record that cannot be read, never absent.
    fn refusals(&self) -> SeamResult<Vec<ActRefused>>;

    /// Every policy the keeper holds of the repository, under the root it
    /// is bound for, in the order recorded, each as recorded; absent where
    /// it holds none, and unreadable naming a record that cannot be read,
    /// never absent. Where it never read its store from the source and
    /// cannot reach it, unreadable with the source's words.
    fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>>;

    /// Every signed policy the keeper holds of the repository, each once
    /// by its envelope's digest with its envelope as made, in the order
    /// recorded, and how they were read, as [`Ledger::chain`] says it:
    /// absent only where the source itself answers that it holds none, and
    /// as last read where the source does not answer
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    fn signed_policies(&self) -> SeamResult<HeldSignedPolicies>;

    /// The sync of the store the keeper keeps, read with no call to a
    /// remote.
    fn sync(&self) -> SeamResult<StoreSync>;

    /// How the keeper reads its store now, asked with no call to a
    /// remote: [`Read::Source`] where it reads from the source; else as
    /// last read, [`Read::Kept`] with the moment it last read from the
    /// source and the source's words; and unreadable with those words
    /// where it never read from the source
    /// (nothing-acts-on-a-chain-read-as-last-read). A publish, a report
    /// and a refusal answered meanwhile are as read so.
    fn read(&self) -> SeamResult<Read>;

    /// `roots`, oldest first, as the record of claimed versions names them,
    /// handed to the keeper: from now it reads each chain across them, and
    /// appends and records under the root it is bound for alone
    /// (a-root-left-refuses-every-write-of-history). A keeper of one root
    /// alone reads across nothing more.
    fn across(&self, roots: &[RepositoryName]) {
        let _ = roots;
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::{
        arbitrary, round_trip, DeclaredChannel, HeldChannel, PromotionPolicy, Signature, IN_TOTO,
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
            asked_by: Some(SignerId::new("main")),
            asker: Some(Asker::Person),
            cause: None,
            policy: Satisfied {
                revision: Revision::new("4f2a9c1"),
                claims: vec![Digest::of(b"verdict"), Digest::of(b"rebuild")],
            },
            at: 1_793_000_000,
        }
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
        /// A person's move names no one who asked and writes no
        /// `asked_by`, and a body made before that names who asked reads
        /// and writes as it did
        /// (the-asker-of-a-promotion-is-a-signer-the-gate-verified).
        #[test]
        fn every_promotion_reads_back_from_its_claim_and_no_other_claim_reads_as_one(
            made in arbitrary::promotion(),
            revision in arbitrary::revision(),
            other_kind in arbitrary::kind(),
            other_subject in arbitrary::digest(),
        ) {
            let claim = made.claim(revision.clone());
            prop_assert_eq!(&claim.subject, &made.to.index);
            prop_assert_eq!(claim.kind, ClaimKind::Promotion);
            prop_assert_eq!(&claim.build, &None);
            prop_assert_eq!(claim.body.get("asked_by").is_none(), made.asked_by.is_none());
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

        /// Each record the keeper is handed, a publish with its link whole,
        /// a report, a refusal or a policy, and each answer it gives, a
        /// chain, reports and the store's sync with how each was read,
        /// reads back from the JSON they cross the serving process's
        /// socket in (residents-speak-json-lines-over-a-unix-socket,
        /// timbers-records-are-events-of-its-store-for-each-drive).
        #[test]
        fn every_record_and_answer_of_the_keeper_reads_back_from_its_json(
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
            asker: Some(Asker::Ci),
            cause: Some(Cause::Publish {
                revision: Revision::new("4f2a9c1"),
                index: Digest::of(b"0.2.0's index"),
            }),
            ..promotion()
        };
        let claim = made.claim(Revision::new("77b0e3d"));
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

    #[test]
    fn a_body_that_names_no_askers_kind_reads_and_writes_back_the_same() {
        let mut before = serde_json::to_value(promotion()).unwrap();
        let fields = before.as_object_mut().unwrap();
        fields.remove("asker");
        fields.remove("cause");
        let claim = Claim {
            body: before.clone(),
            ..promotion().claim(Revision::new("77b0e3d"))
        };
        let read = Promotion::of(&Claim::from_envelope(&sealed(&claim)).unwrap())
            .expect("a body that names no asker's kind still reads");
        assert_eq!(read.asker, None);
        assert_eq!(read.cause, None);
        assert_eq!(serde_json::to_value(&read).unwrap(), before);
        let again = read.claim(Revision::new("77b0e3d"));
        assert_eq!(again.payload(), claim.payload());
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
            address: None,
        }
    }

    #[test]
    fn a_declared_policy_is_made_from_the_policys_answers() {
        let channels = PolicyChannels {
            in_force: vec![
                DeclaredChannel {
                    channel: lib("beta"),
                    policy: PromotionPolicy::Auto,
                    bound_to: None,
                    after: vec![],
                    prereleases: false,
                    followers_see: vec![],
                },
                DeclaredChannel {
                    channel: lib("eu"),
                    policy: PromotionPolicy::Auto,
                    bound_to: Some(ChannelName::new("us")),
                    after: vec![InstallationName::new("us")],
                    prereleases: false,
                    followers_see: vec![],
                },
                DeclaredChannel {
                    channel: lib("prod"),
                    policy: PromotionPolicy::Manual,
                    bound_to: None,
                    after: vec![],
                    prereleases: false,
                    followers_see: vec![],
                },
            ],
            held: vec![HeldChannel {
                channel: DeclaredChannel {
                    channel: lib("stable"),
                    policy: PromotionPolicy::Manual,
                    bound_to: Some(ChannelName::new("beta")),
                    after: vec![],
                    prereleases: false,
                    followers_see: vec![],
                },
                switch: "stable = {}".into(),
            }],
        };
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
            &channels,
            &installations,
        );
        let lib_ = ComponentName::new("lib");
        assert_eq!(made.branch, Branch::new("main"));
        assert_eq!(made.revision, Revision::new("4f2a9c1"));
        assert_eq!(
            made.installations,
            vec![
                PolicyInstallation {
                    component: lib_.clone(),
                    installation: InstallationName::new("srv"),
                    channel: ChannelName::new("beta"),
                    applied_by: Some(AppliedBy::Kind("timber/apply".into())),
                    address: Some(InstallationAddress::new("https://srv.acme.example")),
                },
                PolicyInstallation {
                    component: lib_.clone(),
                    installation: InstallationName::new("prod"),
                    channel: ChannelName::new("prod"),
                    applied_by: None,
                    address: None,
                },
            ]
        );
        assert_eq!(
            made.channels,
            vec![
                PolicyChannel {
                    component: lib_.clone(),
                    channel: ChannelName::new("beta"),
                    bound_to: None,
                    after: vec![],
                },
                PolicyChannel {
                    component: lib_.clone(),
                    channel: ChannelName::new("eu"),
                    bound_to: Some(ChannelName::new("us")),
                    after: vec![InstallationName::new("us")],
                },
                PolicyChannel {
                    component: lib_,
                    channel: ChannelName::new("prod"),
                    bound_to: None,
                    after: vec![],
                },
            ],
            "the held given `stable` is left out"
        );

        let undeclared = DeclaredPolicy::of(
            Branch::new("main"),
            Revision::new("4f2a9c1"),
            &PolicyChannels::default(),
            &[installation(
                "production",
                ChannelId::new(None, ChannelName::new("stable")),
                None,
            )],
        );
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
        )
        .declares_nothing());
    }

    /// A policy's installation writes its address as given under
    /// `address`, and one with none writes no `address` key, so a policy
    /// of before reads and writes back the same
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
                address: address.map(InstallationAddress::new),
            }],
            channels: vec![],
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
