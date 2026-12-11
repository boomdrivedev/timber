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
    DeclaredInstallation, Digest, Envelope, InstallationAddress, InstallationName, Moves, Name,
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
/// for no move (offering-is-never-trusting). It is defined with the seam
/// because a ledger profile walks by it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Promotion {
    pub channel: ChannelName,
    pub component: ComponentName,
    pub to: Moved,
    pub from: Option<Moved>,
    pub predecessor: Option<Digest>,
    pub asked_by: SignerId,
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
/// or an apply. `Accept` is kept for the refusals the gate recorded before
/// timber signed no acceptance, and no act records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    Publish,
    Accept,
    Promote,
    Apply,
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
                    bound_to: declared.bound_to().map(|to| to.name),
                    after: match &declared.moves {
                        Moves::Bound { after, .. } => after.clone(),
                        Moves::EachPublish { .. } | Moves::Promotion => vec![],
                    },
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

/// What the keeper records beside the chains: a publish, a report, a
/// refusal or the policy a landing declares
/// (timbers-records-are-events-of-its-store-for-each-drive).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "record", rename_all = "snake_case")]
pub enum Record {
    Publish(Publish),
    Report(InstallationReport),
    Refusal(ActRefused),
    Policy(DeclaredPolicy),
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

    /// `record` held: a publish, a report, a refusal or a policy. One whose
    /// like the keeper holds already is answered held and kept once: a
    /// publish by its component and version, whatever link a later record
    /// of it carries, a report by its envelope's digest. A publish is held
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
    use super::*;
    use crate::{round_trip, DeclaredChannel, HeldChannel, Link, Signature, IN_TOTO};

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
            asked_by: SignerId::new("main"),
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

    #[test]
    fn a_promotions_body_reads_back_from_its_envelope() {
        let made = promotion();
        let claim = made.claim(Revision::new("77b0e3d"));
        assert_eq!(claim.subject, made.to.index);
        assert_eq!(claim.kind, ClaimKind::Promotion);
        assert_eq!(claim.build, None);
        let back = Claim::from_envelope(&sealed(&claim)).unwrap();
        assert_eq!(back.revision, Revision::new("77b0e3d"));
        assert_eq!(Promotion::of(&back), Some(made));

        let first = Promotion {
            from: None,
            predecessor: None,
            ..promotion()
        };
        let back = Claim::from_envelope(&sealed(&first.claim(Revision::new("77b0e3d")))).unwrap();
        assert_eq!(Promotion::of(&back), Some(first));
    }

    #[test]
    fn a_claim_that_is_no_promotion_reads_as_none() {
        let acceptance = Claim {
            kind: ClaimKind::Acceptance,
            ..promotion().claim(Revision::new("77b0e3d"))
        };
        let back = Claim::from_envelope(&sealed(&acceptance)).unwrap();
        assert_eq!(Promotion::of(&back), None);

        let other_body = Claim {
            body: serde_json::json!({ "channel": "stable" }),
            ..promotion().claim(Revision::new("77b0e3d"))
        };
        assert_eq!(Promotion::of(&other_body), None);

        let other_subject = Claim {
            subject: Digest::of(b"another index"),
            ..promotion().claim(Revision::new("77b0e3d"))
        };
        assert_eq!(Promotion::of(&other_subject), None);
    }

    /// The promotion claim's body as each kind of move writes it.
    mod claim {
        use serde_json::{json, Value};

        use super::*;

        fn read_back(made: &Promotion) -> Promotion {
            let claim = made.claim(Revision::new("77b0e3d"));
            Promotion::of(&Claim::from_envelope(&sealed(&claim)).unwrap()).unwrap()
        }

        fn written(made: &Promotion) -> Value {
            serde_json::to_value(made).unwrap()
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
            assert_eq!(read_back(&made), made);
            let body = written(&made);
            assert_eq!(body["asker"], "ci", "{body}");
            assert_eq!(
                body["cause"],
                json!({"publish": {
                    "revision": "4f2a9c1",
                    "index": Digest::of(b"0.2.0's index"),
                }}),
                "{body}"
            );
            round_trip(made);
        }

        #[test]
        fn the_policys_move_on_reports_reads_back_naming_both_digests_in_order() {
            let reports = vec![
                Digest::of(b"second's report"),
                Digest::of(b"first's report"),
            ];
            let made = Promotion {
                asker: Some(Asker::Ci),
                cause: Some(Cause::Reports(reports.clone())),
                ..promotion()
            };
            let back = read_back(&made);
            assert_eq!(back, made);
            assert_eq!(back.cause, Some(Cause::Reports(reports.clone())));
            assert_eq!(written(&made)["cause"], json!({ "reports": reports }));
            round_trip(made);
        }

        #[test]
        fn a_persons_move_reads_back_naming_person_and_no_cause() {
            let made = promotion();
            let back = read_back(&made);
            assert_eq!(back, made);
            assert_eq!(back.asker, Some(Asker::Person));
            assert_eq!(back.cause, None);
            let body = written(&made);
            assert_eq!(body["asker"], "person", "{body}");
            assert!(body.get("cause").is_none(), "{body}");
        }

        #[test]
        fn a_body_that_names_no_askers_kind_reads_and_writes_back_the_same() {
            let mut before = written(&promotion());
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
            assert_eq!(written(&read), before);
            let again = read.claim(Revision::new("77b0e3d"));
            assert_eq!(again.payload(), claim.payload());
        }

        #[test]
        fn an_acceptances_envelope_reads_as_no_promotion() {
            let acceptance = Claim {
                kind: ClaimKind::Acceptance,
                body: json!({}),
                ..promotion().claim(Revision::new("77b0e3d"))
            };
            let back = Claim::from_envelope(&sealed(&acceptance)).unwrap();
            assert_eq!(back.kind, ClaimKind::Acceptance);
            assert_eq!(Promotion::of(&back), None);
        }

        #[test]
        fn each_kind_and_cause_round_trips_through_json() {
            round_trip(Asker::Ci);
            round_trip(Asker::Person);
            round_trip(Cause::Reports(vec![]));
            round_trip(Cause::Publish {
                revision: Revision::new("4f2a9c1"),
                index: Digest::of(b"index"),
            });
            assert_eq!(serde_json::to_value(Asker::Ci).unwrap(), "ci");
            assert_eq!(Asker::Person.to_string(), "person");
        }
    }

    #[test]
    fn stables_name_in_the_store_carries_its_component_where_one_is_declared() {
        assert_eq!(
            channel_name(&ChannelId::new(None, ChannelName::new("stable"))),
            Name::new("channel/stable")
        );
        assert_eq!(
            channel_name(&ChannelId::new(
                Some(ComponentName::new("lib")),
                ChannelName::new("stable")
            )),
            Name::new("channel/lib/stable")
        );
    }

    #[test]
    fn a_cache_name_is_cache_and_the_build_identity() {
        assert_eq!(cache_name(&BuildId::new("b7e1")), Name::new("cache/b7e1"));
        assert!(cache_name(&BuildId::new("b7e1"))
            .as_str()
            .starts_with(CACHE));
        assert_eq!(cache_name(&BuildId::new("b7e1")).as_channel(), None);
    }

    #[test]
    fn a_channels_name_in_the_store_reads_back_to_the_channel() {
        for channel in [
            ChannelId::new(None, ChannelName::new("stable")),
            ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta")),
        ] {
            assert_eq!(channel_name(&channel).as_channel(), Some(channel));
        }
        for name in [
            "cache/x",
            "channel/",
            "channel/lib/",
            "channel//beta",
            "lib:beta",
        ] {
            assert_eq!(Name::new(name).as_channel(), None, "{name}");
        }
    }

    fn published() -> Publish {
        Publish {
            component: ComponentName::new("lib"),
            version: Version::new("0.2.0"),
            tag: "lib-v0.2.0".into(),
            revision: Revision::new("4f2a9c1"),
            branch: Branch::new("main"),
            index: Digest::of(b"0.2.0's index"),
            store: Source::new(crate::Seam::Store, "registry, ghcr.io/acme/app"),
            notes: Some(NotesFrom {
                last: Some("lib-v0.1.0".into()),
                commits: vec![Revision::new("4f2a9c1")],
            }),
            link: None,
        }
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

    fn policy(revision: &str) -> DeclaredPolicy {
        DeclaredPolicy {
            branch: Branch::new("main"),
            revision: Revision::new(revision),
            installations: vec![PolicyInstallation {
                component: ComponentName::new("lib"),
                installation: InstallationName::new("srv"),
                channel: ChannelName::new("beta"),
                applied_by: Some(AppliedBy::Kind("timber/apply".into())),
                address: None,
            }],
            channels: vec![PolicyChannel {
                component: ComponentName::new("lib"),
                channel: ChannelName::new("beta"),
                bound_to: None,
                after: vec![],
            }],
        }
    }

    #[test]
    fn a_declared_policy_is_made_from_the_policys_answers() {
        let channels = PolicyChannels {
            in_force: vec![
                DeclaredChannel {
                    channel: lib("beta"),
                    moves: Moves::EachPublish { prereleases: false },
                },
                DeclaredChannel {
                    channel: lib("eu"),
                    moves: Moves::Bound {
                        to: ChannelName::new("us"),
                        after: vec![InstallationName::new("us")],
                    },
                },
                DeclaredChannel {
                    channel: lib("prod"),
                    moves: Moves::Promotion,
                },
            ],
            held: vec![HeldChannel {
                channel: DeclaredChannel {
                    channel: lib("stable"),
                    moves: Moves::Bound {
                        to: ChannelName::new("beta"),
                        after: vec![],
                    },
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

    #[test]
    fn two_policies_of_two_revisions_declare_the_same() {
        let first = policy("4f2a9c1");
        let later = DeclaredPolicy {
            branch: Branch::new("release"),
            ..policy("7b0e3d9")
        };
        assert!(first.declares_the_same(&later));
        assert!(later.declares_the_same(&first));

        let other_runs = DeclaredPolicy {
            installations: vec![PolicyInstallation {
                applied_by: Some(AppliedBy::Ci("github-actions".into())),
                ..policy("4f2a9c1").installations[0].clone()
            }],
            ..policy("4f2a9c1")
        };
        assert!(!first.declares_the_same(&other_runs));

        let after = DeclaredPolicy {
            channels: vec![PolicyChannel {
                after: vec![InstallationName::new("us")],
                ..policy("4f2a9c1").channels[0].clone()
            }],
            ..policy("4f2a9c1")
        };
        assert!(!first.declares_the_same(&after));

        let at = |address: &str| DeclaredPolicy {
            installations: vec![PolicyInstallation {
                address: Some(InstallationAddress::new(address)),
                ..policy("4f2a9c1").installations[0].clone()
            }],
            ..policy("7b0e3d9")
        };
        let given = at("https://srv.acme.example");
        assert!(
            !first.declares_the_same(&given),
            "an address given where there was none"
        );
        assert!(!given.declares_the_same(&first));
        let moved = at("https://srv2.acme.example");
        assert!(!given.declares_the_same(&moved), "an address moved");
        assert!(given.declares_the_same(&at("https://srv.acme.example")));
    }

    #[test]
    fn each_record_and_answer_round_trips_through_json() {
        let report = sealed(&promotion().claim(Revision::new("77b0e3d")));
        let ci = DeclaredPolicy {
            installations: vec![PolicyInstallation {
                applied_by: Some(AppliedBy::Ci("github-actions".into())),
                ..policy("4f2a9c1").installations[0].clone()
            }],
            ..policy("4f2a9c1")
        };
        let written = serde_json::to_value(Record::Policy(ci.clone())).unwrap();
        assert_eq!(written["record"], "policy", "{written}");
        assert_eq!(
            written["installations"][0]["applied_by"],
            serde_json::json!({ "ci": "github-actions" }),
            "{written}"
        );
        round_trip(Record::Policy(ci));
        let none = DeclaredPolicy {
            installations: vec![PolicyInstallation {
                applied_by: None,
                ..policy("4f2a9c1").installations[0].clone()
            }],
            ..policy("4f2a9c1")
        };
        let written = serde_json::to_value(&none).unwrap();
        assert!(
            written["installations"][0].get("applied_by").is_none(),
            "{written}"
        );
        round_trip(Record::Policy(none));
        let at = DeclaredPolicy {
            installations: vec![PolicyInstallation {
                address: Some(InstallationAddress::new("https://srv.acme.example")),
                ..policy("4f2a9c1").installations[0].clone()
            }],
            ..policy("4f2a9c1")
        };
        let written = serde_json::to_value(Record::Policy(at.clone())).unwrap();
        assert_eq!(
            written["installations"][0]["address"],
            serde_json::json!("https://srv.acme.example"),
            "{written}"
        );
        round_trip(Record::Policy(at));
        let written = serde_json::to_value(Record::Policy(policy("4f2a9c1"))).unwrap();
        assert!(
            written["installations"][0].get("address").is_none(),
            "{written}"
        );
        round_trip(published());
        round_trip(Publish {
            notes: None,
            ..published()
        });
        let link = sealed(
            &Link {
                index: published().index,
                revision: published().revision,
                verdicts: vec![Digest::of(b"a verdict")],
            }
            .claim(),
        );
        let linked = Publish {
            link: Some(link.clone()),
            ..published()
        };
        let written = serde_json::to_value(&linked).unwrap();
        assert_eq!(
            serde_json::from_value::<Envelope>(written["link"].clone()).unwrap(),
            link,
            "{written}"
        );
        round_trip(linked.clone());
        round_trip(Record::Publish(linked));
        let written = serde_json::to_value(published()).unwrap();
        assert!(written.get("link").is_none(), "{written}");
        round_trip(NotesFrom {
            last: None,
            commits: vec![],
        });
        round_trip(Record::Publish(published()));
        round_trip(Record::Report(InstallationReport {
            installation: InstallationName::new("srv"),
            component: ComponentName::new("web"),
            channel: ChannelName::new("stable"),
            index: Digest::of(b"0.4.0's index"),
            envelope: report.clone(),
        }));
        for act in [Act::Publish, Act::Accept, Act::Promote, Act::Apply] {
            round_trip(act);
            round_trip(Record::Refusal(ActRefused {
                act,
                branch: Some(Branch::new("main")),
                revision: Some(Revision::new("4f2a9c1")),
                component: Some(ComponentName::new("lib")),
                version: Some(Version::new("0.2.0")),
                channel: Some(ChannelName::new("stable")),
                installation: Some(InstallationName::new("srv")),
                index: Some(Digest::of(b"0.2.0's index")),
                source: Source::new(crate::Seam::Policy, "file"),
                words: "refused: the artifact lacks `acceptance`".into(),
                at: 1_793_000_000,
            }));
        }
        round_trip(Record::Refusal(ActRefused {
            act: Act::Publish,
            branch: None,
            revision: None,
            component: None,
            version: None,
            channel: None,
            installation: None,
            index: None,
            source: Source::new(crate::Seam::Landing, "sluice"),
            words: "refused".into(),
            at: 0,
        }));
        round_trip(HeldReports {
            reports: vec![HeldReport {
                index: Digest::of(b"0.4.0's index"),
                envelope: report,
            }],
            read: Read::Kept {
                at: 1_793_000_000,
                said: "not connected".into(),
            },
        });
        round_trip(StoreSync::NoBackend);
        round_trip(StoreSync::Cloud(CloudSync {
            connected: true,
            waiting: 2,
            last_error: Some(SyncFailure {
                words: "connection reset".into(),
                at: 1_793_000_000,
            }),
            token_refusal: Some("the drive is not this host's".into()),
            push_refusal: Some(PushRefusal {
                event: "v1.ActRefused".into(),
                reason: "the store does not speak version 1".into(),
                since: 1_793_000_000,
            }),
        }));
        round_trip(StoreSync::Cloud(CloudSync {
            connected: false,
            waiting: 0,
            last_error: None,
            token_refusal: None,
            push_refusal: None,
        }));
    }

    #[test]
    fn every_type_round_trips_through_json() {
        round_trip(promotion());
        round_trip(Moved {
            version: Version::new("0.2.0"),
            index: Digest::of(b"index"),
        });
        round_trip(Satisfied {
            revision: Revision::new("4f2a9c1"),
            claims: vec![],
        });
        round_trip(Read::Source);
        round_trip(Read::Kept {
            at: 1_793_000_000,
            said: "fatal: '/srv/remote.git' does not appear to be a git repository\n".into(),
        });
        let claim = promotion().claim(Revision::new("77b0e3d"));
        round_trip(Chain {
            claims: vec![sealed(&claim)],
            read: Read::Source,
        });
        round_trip(Chain {
            claims: vec![],
            read: Read::Kept {
                at: 0,
                said: "connection refused".into(),
            },
        });
    }
}
