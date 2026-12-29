// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///The longest temporary access that an approver's yes may grant: a whole number from 1 and `s`, `m` or `h`, for seconds, minutes or hours. The policy file's reader refuses more than one hour, and so does the drive.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Access(pub ::std::string::String);
impl ::std::ops::Deref for Access {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Access> for ::std::string::String {
    fn from(value: Access) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Access {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///An apply of an installation was started by timber's rule of when, by the cloud or by timber's command line: the index it converges the installation on, its try and when the try's wait ends, its id, the start that it replaces, and the member's ask where it carries one.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ApplyStarted")]
pub struct ApplyStarted {
    ///The member's ask to try again that this start carries, by its id, or null where it carries none: a UUID version 7, hyphenated and in lower case.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub asked: ::std::option::Option<::std::string::String>,
    ///When the start was made.
    pub at: ::std::string::String,
    ///Which of the two that run timber's rule of when made the start: the cloud, or timber's command line.
    pub by: ApplyStartedBy,
    ///The channel whose head the start converges the installation on: the channel the installation follows, or, for a pattern such as `alpha/*`, the channel of the pattern that moved, such as `alpha/<bolt>`, and never the pattern.
    pub channel: Channel,
    pub component: Component,
    ///The start's id, which a later start that replaces it names.
    pub id: Start,
    ///The digest of the index the start converges the installation on: its channel's head when the start was made.
    pub index: Digest,
    pub installation: Installation,
    ///The start that this start replaces, by its id, or null where it replaces none. It is a start's id, as `start` is written.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub replaces: ::std::option::Option<::std::string::String>,
    pub repository: Repository,
    ///The start's try: 1 for a first start and the first after a report of the installation, and one more than the installation's last start otherwise.
    #[serde(rename = "try")]
    pub try_: i64,
    ///When the try's wait ends.
    pub wait_until: ::std::string::String,
}
///Which of the two that run timber's rule of when made the start: the cloud, or timber's command line.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ApplyStartedBy {
    #[serde(rename = "cloud")]
    Cloud,
    #[serde(rename = "command-line")]
    CommandLine,
}
///Bytes as base64, as RFC 4648 writes it, with its padding.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Base64(pub ::std::string::String);
impl ::std::ops::Deref for Base64 {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Base64> for ::std::string::String {
    fn from(value: Base64) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Base64 {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A channel, by its name under its component.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Channel(pub ::std::string::String);
impl ::std::ops::Deref for Channel {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Channel> for ::std::string::String {
    fn from(value: Channel) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Channel {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///timber closed a channel because the branch whose merges moved it was deleted: the channel, that branch and when. A close is the last act on the channel's chain, and the deleted branch's run carries no publish.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ChannelClosed")]
pub struct ChannelClosed {
    ///When timber closed the channel.
    pub at: ::std::string::String,
    ///The branch whose merges moved the channel and whose deletion closed it.
    pub branch: ::std::string::String,
    ///The channel timber closed.
    pub channel: Channel,
    pub component: Component,
    pub repository: Repository,
}
///A commit, by its full id: 40 or 64 lowercase hexadecimal digits.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Commit(pub ::std::string::String);
impl ::std::ops::Deref for Commit {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Commit> for ::std::string::String {
    fn from(value: Commit) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Commit {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The component a version belongs to: the one its repository declares, or `repository` for a repository's one undeclared component.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Component(pub ::std::string::String);
impl ::std::ops::Deref for Component {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Component> for ::std::string::String {
    fn from(value: Component) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Component {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The policy a landed revision declares, recorded by its publish where it differs from the repository's newest, in the policy file's own keys: each installation with the channel it follows, what runs its apply, its address where the policy gives one and its rules for agents' acts, and each channel in force with the channel it promotes from, the installations it comes after, the installations its followers see and its gate: its promotion policy, the claims a move into it requires, among them a check, which a signed run at the version's own revision meets, where a verdict is a claim of a provenance, a test of a suite on an installation and a report of an installation that soaks for its soak time, and its approvers; and, where the approvers of a channel differ from those of the policy that counts for it, each change that waits for an approver's signature and timber's statement that an approver signs.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Declared")]
pub struct Declared {
    ///When the policy was recorded.
    pub at: ::std::string::String,
    ///The branch that landed the revision.
    pub branch: ::std::string::String,
    ///Each channel in force, in the order the policy answers them; never a given held off.
    pub channels: ::std::vec::Vec<DeclaredChannelsItem>,
    ///Each installation the policy declares, in the order the policy answers them.
    pub installations: ::std::vec::Vec<DeclaredInstallationsItem>,
    pub repository: Repository,
    ///The landed revision that declares the policy.
    pub revision: Revision,
    ///The bytes of timber's `policy_change` statement over the revision, the in-toto statement that an approver signs, as timber writes it, as base64: one for the policy, since one revision gives one statement; written with `waits`. timber does not write it yet, so its absence says nothing.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub statement: ::std::option::Option<Base64>,
    ///Each change that waits: each channel whose approvers differ from those of the policy that counts for it, in the order the policy answers its channels. timber does not write it yet, so its absence says nothing.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub waits: ::std::vec::Vec<DeclaredWaitsItem>,
    ///Each version the policy withdraws, in the order the policy writes them, with its reason: a version that stays published and that no channel moves to. timber does not write it yet, so its absence says nothing.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub withdrawn: ::std::vec::Vec<DeclaredWithdrawnItem>,
}
///`DeclaredChannelsItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeclaredChannelsItem {
    ///The installations of the channel's component it comes after, in the order the policy writes them; empty where it comes after none.
    pub after: ::std::vec::Vec<Installation>,
    ///The gate's approvers: each team of the account that the channel's file names, as `@<name>`, in the order the policy names them; empty or left out where it names none, so that each member that may claim a promotion may approve a manual channel.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub approvers: ::std::vec::Vec<Team>,
    pub channel: Channel,
    pub component: Component,
    ///The installations of the channel's component that its followers see, in the order the policy writes `followers_see`; left out where they see none.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub followers_see: ::std::vec::Vec<Installation>,
    ///The gate's promotion policy: auto, a channel the policy's move moves once the claims it requires are there, or manual, one that waits for a person's move signed by an approver; left out where the policy gives the channel none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub policy: ::std::option::Option<DeclaredChannelsItemPolicy>,
    ///The channel of the same component this one promotes from, as the policy writes `promotes_from`; left out where it writes none, for a channel that moves on each publish or by a promotion alone.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub promotes_from: ::std::option::Option<Channel>,
    ///The gate's required checks: each claim a move into the channel requires, the claims each version requires first and then the channel's own, in the order a check judges them, each tagged by its kind and carrying its signers and only the fields its kind takes; empty or left out where it requires none.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub require: ::std::vec::Vec<DeclaredChannelsItemRequireItem>,
}
///The gate's promotion policy: auto, a channel the policy's move moves once the claims it requires are there, or manual, one that waits for a person's move signed by an approver; left out where the policy gives the channel none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum DeclaredChannelsItemPolicy {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manual")]
    Manual,
}
///A claim a move requires, by timber's name for its kind.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "kind")]
pub enum DeclaredChannelsItemRequireItem {
    ///A provenance: that a build produced the version from a revision.
    #[serde(rename = "provenance")]
    Provenance { signers: Signers },
    ///A verdict: that checks passed on the version's build.
    #[serde(rename = "verdict")]
    Verdict {
        ///The check a verdict is for, by the name the landing gives it; left out where the claim names none.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        check: ::std::option::Option<::std::string::String>,
        signers: Signers,
    },
    ///A check: that a check passed at the version's own revision. A signed run of that revision by one of the signers meets it, whenever it was made, and it is asked of the version once, where a verdict is a claim of a provenance, asked of each artifact.
    #[serde(rename = "check")]
    Check {
        ///The check, by the name the policy gives it: a task by its project and its name, such as `cli:test-e2e`.
        check: ::std::string::String,
        signers: Signers,
    },
    ///A test: that a suite ran on the version and passed, on an installation where it names one.
    #[serde(rename = "test")]
    Test {
        ///The installation the suite passed on; left out where the claim names none.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        installation: ::std::option::Option<Installation>,
        signers: Signers,
        ///The suite the test is of, by the name the policy gives it; left out where the claim names none.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        suite: ::std::option::Option<::std::string::String>,
    },
    ///A review: that a reviewer approved the version.
    #[serde(rename = "review")]
    Review { signers: Signers },
    ///A rebuild: that a verifier rebuilt the version and its digests matched.
    #[serde(rename = "rebuild")]
    Rebuild { signers: Signers },
    ///A promotion: that a channel moved to the version.
    #[serde(rename = "promotion")]
    Promotion { signers: Signers },
    ///A layout policy: the publisher's policy for layouts, about the version's index.
    #[serde(rename = "layout_policy")]
    LayoutPolicy { signers: Signers },
    ///A report: that an installation runs the version, and with a soak time that it ran it, or a later one, for that time with no failed apply and no move back.
    #[serde(rename = "report")]
    Report {
        ///The installation the report is of.
        installation: Installation,
        signers: Signers,
        ///How long the installation soaks the version, where the report is a soak; left out where it is none.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        soak_time: ::std::option::Option<SoakTime>,
    },
    ///A link: the publisher's link to the version's landing, about its index.
    #[serde(rename = "link")]
    Link { signers: Signers },
}
///`DeclaredInstallationsItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeclaredInstallationsItem {
    ///The one https URL where the installation answers, as the policy writes `address`; left out where the policy gives none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub address: ::std::option::Option<::std::string::String>,
    ///The installation's rules for an agent's act through a connection that names it, as the policy answers them.
    pub agents: DeclaredInstallationsItemAgents,
    ///The channel the installation follows: the one made for it where it waits or comes after another.
    pub channel: Channel,
    ///The component of the channel the installation follows.
    pub component: Component,
    pub installation: Installation,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub runs: ::std::option::Option<DeclaredInstallationsItemRuns>,
}
///The installation's rules for an agent's act through a connection that names it, as the policy answers them.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "policy")]
pub enum DeclaredInstallationsItemAgents {
    ///Auto: an act goes at once, with no approver's yes.
    #[serde(rename = "auto")]
    Auto {
        ///The teams whose members may say yes to an act, in the order the policy names them; empty where none is named.
        approvers: ::std::vec::Vec<Team>,
    },
    ///Manual: an act waits for an approver's yes, which may grant temporary access.
    #[serde(rename = "manual")]
    Manual {
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        access: ::std::option::Option<Access>,
        ///The teams whose members may say yes to an act, in the order the policy names them; empty where none is named.
        approvers: ::std::vec::Vec<Team>,
    },
}
///How the installation's apply is run and by what, the policy file's `runs` as it writes it: a table whose key says how, exactly one of `ci`, `kind`, `schedule` and `preview`, and whose value says by what, a plain name that a profile answers to, which the policy file's reader holds it to; left out where the policy writes none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeclaredInstallationsItemRuns {
    ///The repository's CI, by its service, such as `github-actions`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ci: ::std::option::Option<::std::string::String>,
    ///The kind that a host of the drive that can take it runs, such as `timber/apply`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kind: ::std::option::Option<::std::string::String>,
    ///The machine the installation's CI job runs on, such as `macos-15`; it stands beside `ci` alone, and is left out where the policy names none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub machine: ::std::option::Option<::std::string::String>,
    ///What runs the installation as a preview on a host that a member picks, by the name that its profile answers to.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub preview: ::std::option::Option<::std::string::String>,
    ///The scheduler that runs the apply on its own clock, such as `dagu`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub schedule: ::std::option::Option<::std::string::String>,
}
///`DeclaredWaitsItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeclaredWaitsItem {
    ///The teams that the change adds to the channel's approvers, in the order the policy names them; empty where it adds none.
    pub adds: ::std::vec::Vec<Team>,
    pub channel: Channel,
    pub component: Component,
    ///The revision whose policy counts for the channel, the one an approver's signature moves it from.
    pub counted: Revision,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub domain: ::std::option::Option<DeclaredWaitsItemDomain>,
    ///Who may sign the change: the counted policy's approvers of the channel, in the order it names them; empty where it names none, so that each member that may claim a promotion may sign.
    pub may_sign: ::std::vec::Vec<Team>,
    ///The teams that the change removes from the channel's approvers, in the order the counted policy names them; empty where it removes none.
    pub removes: ::std::vec::Vec<Team>,
}
///The trust domain that the approvers' keys belong to, where the change moves it; left out where the domain stays.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeclaredWaitsItemDomain {
    ///The digest of the domain's first entry in the counted policy, or null where it pins none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub from: ::std::option::Option<::std::string::String>,
    ///The digest of the domain's first entry in the change, or null where it pins none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub to: ::std::option::Option<::std::string::String>,
}
///`DeclaredWithdrawnItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeclaredWithdrawnItem {
    pub component: Component,
    ///Why the version is withdrawn, as the policy writes it: 1 to 1,000 characters, one of them not white space.
    pub reason: ::std::string::String,
    pub version: Version,
}
///A digest, `sha256:` and 64 lowercase hexadecimal digits.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Digest(pub ::std::string::String);
impl ::std::ops::Deref for Digest {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Digest> for ::std::string::String {
    fn from(value: Digest) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Digest {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A signed record's envelope whole, as signed: the base64 of the bytes of a DSSE envelope's JSON, whose SHA-256 is its digest. Each signature in it carries timber's two members beside `keyid` and `sig`: `signer`, and `material` where Sigstore's verification material proves the signature. A key's envelope and a workflow's have this one form.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Envelope(pub ::std::string::String);
impl ::std::ops::Deref for Envelope {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Envelope> for ::std::string::String {
    fn from(value: Envelope) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Envelope {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///An installation, by the name its policy declares.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Installation(pub ::std::string::String);
impl ::std::ops::Deref for Installation {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Installation> for ::std::string::String {
    fn from(value: Installation) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Installation {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A signed policy offered, by its id: a UUID version 7, hyphenated and in lower case, which the page or timber's command line makes when it offers the signature.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Offer(pub ::std::string::String);
impl ::std::ops::Deref for Offer {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Offer> for ::std::string::String {
    fn from(value: Offer) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Offer {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The repository's timber workflow signed the record of a landing that changed its policy: the claim whole, in the envelope timber wrote for it, about the policy file's digest, naming the landed revision and each root file with its digest. The workflow's run of that landing signs it. A policy that a host saw and nobody signed is `Declared`, and a member's approval of a policy is `PolicySigned`. Neither the event nor its claim holds the text of a file.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PolicyLanded")]
pub struct PolicyLanded {
    ///The branch the policy landed on.
    pub branch: ::std::string::String,
    ///The digest of the claim's envelope.
    pub digest: Digest,
    pub envelope: Envelope,
    ///The digest of the policy file at the revision, the claim's subject.
    pub policy: Digest,
    pub repository: Repository,
    ///The landed revision whose policy the record is of.
    pub revision: Revision,
}
///timber held a member's signed policy at a landed revision: the claim whole, in the envelope timber wrote for it, about the policy file's digest, naming each root file with its digest; the offer it holds, or none where the member signed with timber's own command; and each channel whose counted policy it moves.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PolicySigned")]
pub struct PolicySigned {
    ///The branch whose landed revision the policy was read at.
    pub branch: ::std::string::String,
    ///Each channel whose counted policy the signed policy moves, those whose counted approvers include its signer, in the order the policy answers them.
    pub channels: ::std::vec::Vec<PolicySignedChannelsItem>,
    ///The digest of the signed policy's envelope.
    pub digest: Digest,
    pub envelope: Envelope,
    ///The signed policy offered that timber holds, or null where no offer was made, as when a member signs with timber's own command. It is an offer's id, as `offer` is written.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub offer: ::std::option::Option<::std::string::String>,
    ///The digest of the policy file at the revision, the claim's subject.
    pub policy: Digest,
    pub repository: Repository,
    ///The landed revision the signed policy is of.
    pub revision: Revision,
}
///`PolicySignedChannelsItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PolicySignedChannelsItem {
    pub channel: Channel,
    pub component: Component,
}
///The gate appended a promotion to a channel's chain: the promotion's claim whole, as signed, at the head of the chain.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Promoted")]
pub struct Promoted {
    pub channel: Channel,
    pub component: Component,
    ///The digest of the promotion's envelope.
    pub digest: Digest,
    pub envelope: Envelope,
    ///The digest of the index the channel moved to.
    pub index: Digest,
    ///The digest of the promotion's claim it follows, or null for the chain's first.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub predecessor: ::std::option::Option<::std::string::String>,
    pub repository: Repository,
}
///A version of a component was published: its name moved to its index in the store the host binds. It carries the publish's signed link to its landing whole, where the publish signed one, each output of the version, and the version's notes with their text and their digest.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Published")]
pub struct Published {
    ///When the version was published.
    pub at: ::std::string::String,
    ///The branch the revision landed on.
    pub branch: ::std::string::String,
    pub component: Component,
    ///The digest of the version's index.
    pub index: Digest,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub link: ::std::option::Option<PublishedLink>,
    ///The version's notes, where its index names notes, or null: what they were rendered from, their text as timber rendered it at the offer, or its first part where the whole is longer than the store keeps, and the digest of the whole. Notes of any length are published: timber refuses no version for them.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub notes: ::std::option::Option<PublishedNotes>,
    ///Each output of the version, in the order its index names them; empty where the version has none.
    pub outputs: ::std::vec::Vec<PublishedOutputsItem>,
    pub repository: Repository,
    ///The landed revision the version was published from.
    pub revision: Revision,
    ///The store the index was offered to, as the host's bindings name it.
    pub store: ::std::string::String,
    ///The tag the version was claimed under in the history.
    pub tag: ::std::string::String,
    pub version: Version,
}
///The publish's signed link to its landing, whole; left out where the publish signed none, as one rebuilt from an index that carries none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PublishedLink {
    ///The digest of the link's envelope.
    pub digest: Digest,
    ///The link's envelope whole, as signed and attached beside the index.
    pub envelope: Envelope,
}
///The version's notes, where its index names notes, or null: what they were rendered from, their text as timber rendered it at the offer, or its first part where the whole is longer than the store keeps, and the digest of the whole. Notes of any length are published: timber refuses no version for them.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PublishedNotes {
    ///Each commit the notes were rendered from, in the order the history gives them.
    pub commits: ::std::vec::Vec<Revision>,
    ///True where `text` is only the first part of the notes; left out, and never false, where `text` is the whole.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cut: ::std::option::Option<bool>,
    ///The digest of the whole notes, cut here or not: of the notes' artifact, as the version's index names it.
    pub digest: Digest,
    ///The last release tag, as the history spells it, or null where there is none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub last: ::std::option::Option<::std::string::String>,
    ///The notes, as timber rendered them at the offer, from the same bytes as the notes' artifact: whole where they hold at most 65,536 characters, counted as UTF-16 code units, and otherwise their first part, as many whole lines as fit, cut after a line's end and never inside a line. It is empty only where `cut` is true and the first line alone is longer than that.
    pub text: ::std::string::String,
}
///`PublishedOutputsItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PublishedOutputsItem {
    ///Where the output is got, where its projection has an address: a file's `https` URL, or an image's reference on its registry; left out where the output is got through timber on a person's machine, as an npm or Cargo package is.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub address: ::std::option::Option<::std::string::String>,
    ///The digest of the output's artifact, as the version's index names it.
    pub digest: Digest,
    ///The artifact's name in its ecosystem, as the version's index says it.
    pub name: ::std::string::String,
    ///The artifact's ecosystem, as the version's index says it, such as `file`, `npm`, `cargo` or `image`.
    pub projection: ::std::string::String,
}
///An act was refused: a publish, a promotion, an apply or the record of a signed policy, with the refusing source's words verbatim, and the signed policy offered that it refuses, where it refuses one.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Refused")]
pub struct Refused {
    ///The act refused: a publish, a promotion, an apply or the record of a signed policy.
    pub act: RefusedAct,
    ///When the act was refused.
    pub at: ::std::string::String,
    ///The branch the act was asked of, or null where it names none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub branch: ::std::option::Option<::std::string::String>,
    ///The channel the act was about, or null where it names none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub channel: ::std::option::Option<::std::string::String>,
    ///The component the act was about, or null where it names none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub component: ::std::option::Option<::std::string::String>,
    ///The digest of the index the act was about, or null where it names none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub index: ::std::option::Option<::std::string::String>,
    ///The installation the act was about, or null where it names none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub installation: ::std::option::Option<::std::string::String>,
    ///The signed policy offered that the refusal answers, or null where it refuses no offer. It is an offer's id, as `offer` is written.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub offer: ::std::option::Option<::std::string::String>,
    pub repository: Repository,
    ///The landed revision the act was of, or null where it names none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub revision: ::std::option::Option<::std::string::String>,
    ///The source that refused.
    pub source: Source,
    ///The version the act was about, or null where it names none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub version: ::std::option::Option<::std::string::String>,
    ///The refusal as timber answered it, with the refusing source's own words verbatim.
    pub words: ::std::string::String,
}
///The act refused: a publish, a promotion, an apply or the record of a signed policy.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RefusedAct {
    #[serde(rename = "publish")]
    Publish,
    #[serde(rename = "promote")]
    Promote,
    #[serde(rename = "apply")]
    Apply,
    #[serde(rename = "policy")]
    Policy,
}
///An apply signed a report of what an installation runs: the report's claim whole, as signed, about the index it converged on.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Reported")]
pub struct Reported {
    ///The channel the installation follows.
    pub channel: Channel,
    pub component: Component,
    ///The digest of the report's envelope.
    pub digest: Digest,
    pub envelope: Envelope,
    ///The digest of the index the report is about.
    pub index: Digest,
    pub installation: Installation,
    pub repository: Repository,
}
///The repository, as timber names it: the owner and the name of its landing's remote, lowercased, `<owner>/<name>`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Repository(pub ::std::string::String);
impl ::std::ops::Deref for Repository {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Repository> for ::std::string::String {
    fn from(value: Repository) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Repository {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A commit, as git names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Revision(pub ::std::string::String);
impl ::std::ops::Deref for Revision {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Revision> for ::std::string::String {
    fn from(value: Revision) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Revision {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///timber on a host carried one signed run of sluice into this store, unchanged, so that timber's CI jobs read it here and check its signature with no store of sluice's: the repository, the commit that the run ran on, and the run's envelope whole, as its signer wrote it, with the envelope's digest. The run is an in-toto Test Result, and the checks that ran, their outcomes, the system and the signer stand inside the envelope alone, since nobody signed a copy beside it. timber carries a run that passed and one that failed, and the event says neither.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RunCarried")]
pub struct RunCarried {
    ///The SHA-256 of the bytes that `envelope` holds, by which a host finds a run that another host carried, and a move names a run that it counted.
    pub digest: Digest,
    pub envelope: Envelope,
    pub repository: Repository,
    ///The commit that the run ran on, the combination that its Test Result's `configuration` names: for a landing's result the commit that the landing tested, and for a check that ran later the landed revision.
    pub revision: Commit,
}
///A member offered their signature of a change of approvers that waits, for timber to hold or refuse: timber's `policy_change` statement over a landed revision, as the policy gave it, and the `sshsig` that the member's key made over its DSSE encoding. It names no member: timber reads who signed from the key, through the account's ledger.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SignedPolicyOffered")]
pub struct SignedPolicyOffered {
    ///When the signature was offered.
    pub at: ::std::string::String,
    ///The branch that landed the revision.
    pub branch: ::std::string::String,
    ///The offer's id, which timber's hold or refusal of it names.
    pub id: Offer,
    pub repository: Repository,
    ///The landed revision whose policy the statement is about.
    pub revision: Revision,
    ///The member's signature, made with their key itself: an `sshsig` in `timber-claim` over the DSSE encoding of the payload type `application/vnd.in-toto+json` and the statement.
    pub signature: Sshsig,
    ///The bytes of the statement signed, byte for byte as the policy gave them, as base64.
    pub statement: Base64,
}
///The signers that may make the claim, by the names the policy gives them; empty where none may.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Signers(pub ::std::vec::Vec<::std::string::String>);
impl ::std::ops::Deref for Signers {
    type Target = ::std::vec::Vec<::std::string::String>;
    fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<Signers> for ::std::vec::Vec<::std::string::String> {
    fn from(value: Signers) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for Signers {
    fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
        Self(value)
    }
}
///A soak's time, as the policy writes `soak_time`: a whole number from 1 and `s`, `m`, `h`, `d` or `w`, for seconds, minutes, hours, days or weeks, the time its installation runs the version, or a later one, with no failed apply and no move back.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct SoakTime(pub ::std::string::String);
impl ::std::ops::Deref for SoakTime {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SoakTime> for ::std::string::String {
    fn from(value: SoakTime) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for SoakTime {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The seam and the profile bound to it that answered, or the history, the trust domain or the host where no seam did.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Source {
    ///The profile bound to the seam, in the words its source names it by.
    pub profile: ::std::string::String,
    ///The seam, among them `drive_store`, the drive's store of timber's events; or `domain`, the trust domain, `history` or `host`.
    pub seam: SourceSeam,
}
///The seam, among them `drive_store`, the drive's store of timber's events; or `domain`, the trust domain, `history` or `host`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum SourceSeam {
    #[serde(rename = "store")]
    Store,
    #[serde(rename = "build")]
    Build,
    #[serde(rename = "landing")]
    Landing,
    #[serde(rename = "signer")]
    Signer,
    #[serde(rename = "policy")]
    Policy,
    #[serde(rename = "projection")]
    Projection,
    #[serde(rename = "target")]
    Target,
    #[serde(rename = "drive_store")]
    DriveStore,
    #[serde(rename = "domain")]
    Domain,
    #[serde(rename = "history")]
    History,
    #[serde(rename = "host")]
    Host,
}
///A member's signature: an armored `sshsig`, as `ssh-keygen -Y sign` writes it, each line of base64 at most 76 characters, at most 4,096 characters in all.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Sshsig(pub ::std::string::String);
impl ::std::ops::Deref for Sshsig {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Sshsig> for ::std::string::String {
    fn from(value: Sshsig) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Sshsig {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A start of an installation's apply, by its id: a UUID version 7, hyphenated and in lower case, which the start's writer makes before it pushes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Start(pub ::std::string::String);
impl ::std::ops::Deref for Start {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Start> for ::std::string::String {
    fn from(value: Start) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Start {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A team of the account, written `@<name>`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Team(pub ::std::string::String);
impl ::std::ops::Deref for Team {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Team> for ::std::string::String {
    fn from(value: Team) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Team {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A version of a component, as timber derived it from the history.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Version(pub ::std::string::String);
impl ::std::ops::Deref for Version {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Version> for ::std::string::String {
    fn from(value: Version) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Version {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::livestore_schema::SchemaType for Access {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ApplyStartedBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["cloud", "command-line"])
    }
}
impl ::livestore_schema::SchemaType for Base64 {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Channel {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Commit {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Component {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for DeclaredChannelsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "after",
                <::std::vec::Vec<
                    Installation,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "approvers",
                <::std::vec::Vec<Team> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("channel", <Channel as ::livestore_schema::SchemaType>::schema()),
            ("component", <Component as ::livestore_schema::SchemaType>::schema()),
            (
                "followers_see",
                <::std::vec::Vec<
                    Installation,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "policy",
                <::std::option::Option<
                    DeclaredChannelsItemPolicy,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "promotes_from",
                <::std::option::Option<
                    Channel,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "require",
                <::std::vec::Vec<
                    DeclaredChannelsItemRequireItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredChannelsItemPolicy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["auto", "manual"])
    }
}
impl ::livestore_schema::SchemaType for DeclaredChannelsItemRequireItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("provenance")),
                ("signers", <Signers as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("verdict")),
                (
                    "check",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("signers", <Signers as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("check")),
                (
                    "check",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("signers", <Signers as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("test")),
                (
                    "installation",
                    <::std::option::Option<
                        Installation,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("signers", <Signers as ::livestore_schema::SchemaType>::schema()),
                (
                    "suite",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("review")),
                ("signers", <Signers as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("rebuild")),
                ("signers", <Signers as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("promotion")),
                ("signers", <Signers as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("layout_policy")),
                ("signers", <Signers as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("report")),
                (
                    "installation",
                    <Installation as ::livestore_schema::SchemaType>::schema(),
                ),
                ("signers", <Signers as ::livestore_schema::SchemaType>::schema()),
                (
                    "soak_time",
                    <::std::option::Option<
                        SoakTime,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("kind", ::livestore_schema::value_schema::literal("link")),
                ("signers", <Signers as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredInstallationsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "address",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "agents",
                <DeclaredInstallationsItemAgents as ::livestore_schema::SchemaType>::schema(),
            ),
            ("channel", <Channel as ::livestore_schema::SchemaType>::schema()),
            ("component", <Component as ::livestore_schema::SchemaType>::schema()),
            ("installation", <Installation as ::livestore_schema::SchemaType>::schema()),
            (
                "runs",
                <::std::option::Option<
                    DeclaredInstallationsItemRuns,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredInstallationsItemAgents {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("policy", ::livestore_schema::value_schema::literal("auto")),
                (
                    "approvers",
                    <::std::vec::Vec<Team> as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("policy", ::livestore_schema::value_schema::literal("manual")),
                (
                    "access",
                    <::std::option::Option<
                        Access,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "approvers",
                    <::std::vec::Vec<Team> as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredInstallationsItemRuns {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "ci",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "kind",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "machine",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "preview",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "schedule",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredWaitsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "adds",
                <::std::vec::Vec<Team> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("channel", <Channel as ::livestore_schema::SchemaType>::schema()),
            ("component", <Component as ::livestore_schema::SchemaType>::schema()),
            ("counted", <Revision as ::livestore_schema::SchemaType>::schema()),
            (
                "domain",
                <::std::option::Option<
                    DeclaredWaitsItemDomain,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "may_sign",
                <::std::vec::Vec<Team> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "removes",
                <::std::vec::Vec<Team> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredWaitsItemDomain {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "from",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "to",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredWithdrawnItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("component", <Component as ::livestore_schema::SchemaType>::schema()),
            (
                "reason",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("version", <Version as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Digest {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Envelope {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Installation {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Offer {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PolicySignedChannelsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("channel", <Channel as ::livestore_schema::SchemaType>::schema()),
            ("component", <Component as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for PublishedLink {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("digest", <Digest as ::livestore_schema::SchemaType>::schema()),
            ("envelope", <Envelope as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for PublishedNotes {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "commits",
                <::std::vec::Vec<Revision> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "cut",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("digest", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "last",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("text", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for PublishedOutputsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "address",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("digest", <Digest as ::livestore_schema::SchemaType>::schema()),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "projection",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for RefusedAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "publish",
            "promote",
            "apply",
            "policy",
        ])
    }
}
impl ::livestore_schema::SchemaType for Repository {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Revision {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Signers {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::vec::Vec<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for SoakTime {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Source {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "profile",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("seam", <SourceSeam as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for SourceSeam {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "store",
            "build",
            "landing",
            "signer",
            "policy",
            "projection",
            "target",
            "drive_store",
            "domain",
            "history",
            "host",
        ])
    }
}
impl ::livestore_schema::SchemaType for Sshsig {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Start {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Team {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Version {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What timber's events share: the repository each names, a component, a version, a commit as git names it and one by its full id, a digest, a channel, an installation, a required claim's signers, a soak's time, a team that approves, the longest access that an approver's yes may grant, a signed record's envelope, the source that answered, a signed policy offered by its id, a start by its id, the bytes of a statement as base64, and a member's armored `sshsig`.\",\n  \"$defs\": {\n    \"repository\": {\n      \"description\": \"The repository, as timber names it: the owner and the name of its landing's remote, lowercased, `<owner>/<name>`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^/A-Z]+/[^/A-Z]+$\"\n    },\n    \"component\": {\n      \"description\": \"The component a version belongs to: the one its repository declares, or `repository` for a repository's one undeclared component.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"version\": {\n      \"description\": \"A version of a component, as timber derived it from the history.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"A commit, as git names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"commit\": {\n      \"description\": \"A commit, by its full id: 40 or 64 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"digest\": {\n      \"description\": \"A digest, `sha256:` and 64 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"channel\": {\n      \"description\": \"A channel, by its name under its component.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"installation\": {\n      \"description\": \"An installation, by the name its policy declares.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"signers\": {\n      \"description\": \"The signers that may make the claim, by the names the policy gives them; empty where none may.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"string\",\n        \"minLength\": 1\n      }\n    },\n    \"soak_time\": {\n      \"description\": \"A soak's time, as the policy writes `soak_time`: a whole number from 1 and `s`, `m`, `h`, `d` or `w`, for seconds, minutes, hours, days or weeks, the time its installation runs the version, or a later one, with no failed apply and no move back.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[1-9][0-9]*[smhdw]$\"\n    },\n    \"team\": {\n      \"description\": \"A team of the account, written `@<name>`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^@[^@\\\\s]+$\"\n    },\n    \"access\": {\n      \"description\": \"The longest temporary access that an approver's yes may grant: a whole number from 1 and `s`, `m` or `h`, for seconds, minutes or hours. The policy file's reader refuses more than one hour, and so does the drive.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[1-9][0-9]*[smh]$\"\n    },\n    \"envelope\": {\n      \"description\": \"A signed record's envelope whole, as signed: the base64 of the bytes of a DSSE envelope's JSON, whose SHA-256 is its digest. Each signature in it carries timber's two members beside `keyid` and `sig`: `signer`, and `material` where Sigstore's verification material proves the signature. A key's envelope and a workflow's have this one form.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n    },\n    \"source\": {\n      \"description\": \"The seam and the profile bound to it that answered, or the history, the trust domain or the host where no seam did.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"seam\", \"profile\"],\n      \"properties\": {\n        \"seam\": {\n          \"description\": \"The seam, among them `drive_store`, the drive's store of timber's events; or `domain`, the trust domain, `history` or `host`.\",\n          \"type\": \"string\",\n          \"enum\": [\n            \"store\",\n            \"build\",\n            \"landing\",\n            \"signer\",\n            \"policy\",\n            \"projection\",\n            \"target\",\n            \"drive_store\",\n            \"domain\",\n            \"history\",\n            \"host\"\n          ]\n        },\n        \"profile\": {\n          \"description\": \"The profile bound to the seam, in the words its source names it by.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"offer\": {\n      \"description\": \"A signed policy offered, by its id: a UUID version 7, hyphenated and in lower case, which the page or timber's command line makes when it offers the signature.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"start\": {\n      \"description\": \"A start of an installation's apply, by its id: a UUID version 7, hyphenated and in lower case, which the start's writer makes before it pushes.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"base64\": {\n      \"description\": \"Bytes as base64, as RFC 4648 writes it, with its padding.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n    },\n    \"sshsig\": {\n      \"description\": \"A member's signature: an armored `sshsig`, as `ssh-keygen -Y sign` writes it, each line of base64 at most 76 characters, at most 4,096 characters in all.\",\n      \"type\": \"string\",\n      \"maxLength\": 4096,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n(?:[A-Za-z0-9+/=]{1,76}\\n)+-----END SSH SIGNATURE-----\\n?$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "ApplyStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A start\",\n  \"description\": \"An apply of an installation was started by timber's rule of when, by the cloud or by timber's command line: the index it converges the installation on, its try and when the try's wait ends, its id, the start that it replaces, and the member's ask where it carries one.\",\n  \"x-permission\": \"timber.start\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"id\",\n    \"repository\",\n    \"component\",\n    \"installation\",\n    \"channel\",\n    \"index\",\n    \"try\",\n    \"wait_until\",\n    \"at\",\n    \"by\",\n    \"replaces\",\n    \"asked\"\n  ],\n  \"properties\": {\n    \"id\": {\n      \"description\": \"The start's id, which a later start that replaces it names.\",\n      \"$ref\": \"shared.schema.json#/$defs/start\"\n    },\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"component\": {\n      \"$ref\": \"shared.schema.json#/$defs/component\"\n    },\n    \"installation\": {\n      \"$ref\": \"shared.schema.json#/$defs/installation\"\n    },\n    \"channel\": {\n      \"description\": \"The channel whose head the start converges the installation on: the channel the installation follows, or, for a pattern such as `alpha/*`, the channel of the pattern that moved, such as `alpha/<bolt>`, and never the pattern.\",\n      \"$ref\": \"shared.schema.json#/$defs/channel\"\n    },\n    \"index\": {\n      \"description\": \"The digest of the index the start converges the installation on: its channel's head when the start was made.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"try\": {\n      \"description\": \"The start's try: 1 for a first start and the first after a report of the installation, and one more than the installation's last start otherwise.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"wait_until\": {\n      \"description\": \"When the try's wait ends.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"at\": {\n      \"description\": \"When the start was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"by\": {\n      \"description\": \"Which of the two that run timber's rule of when made the start: the cloud, or timber's command line.\",\n      \"type\": \"string\",\n      \"enum\": [\"cloud\", \"command-line\"]\n    },\n    \"replaces\": {\n      \"description\": \"The start that this start replaces, by its id, or null where it replaces none. It is a start's id, as `start` is written.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"asked\": {\n      \"description\": \"The member's ask to try again that this start carries, by its id, or null where it carries none: a UUID version 7, hyphenated and in lower case.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"id\": \"019b3e2a-5c00-7d10-8a21-3b4c5d6e7f80\",\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"channel\": \"beta\",\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"try\": 1,\n      \"wait_until\": \"2026-12-07T09:45:00Z\",\n      \"at\": \"2026-12-07T09:30:00Z\",\n      \"by\": \"cloud\",\n      \"replaces\": null,\n      \"asked\": null\n    },\n    {\n      \"id\": \"019b3e2b-1e40-7f22-9b33-4c5d6e7f8091\",\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"channel\": \"beta\",\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"try\": 2,\n      \"wait_until\": \"2026-12-07T10:15:00Z\",\n      \"at\": \"2026-12-07T09:45:00Z\",\n      \"by\": \"command-line\",\n      \"replaces\": \"019b3e2a-5c00-7d10-8a21-3b4c5d6e7f80\",\n      \"asked\": null\n    },\n    {\n      \"id\": \"019b3e31-0b00-7e66-b377-8091a2b3c4d5\",\n      \"repository\": \"acme/site\",\n      \"component\": \"site\",\n      \"installation\": \"preview\",\n      \"channel\": \"alpha/flume-reads-its-store\",\n      \"index\": \"sha256:7c9e1b3d5f7a9c1e3b5d7f9a1c3e5b7d9f1a3c5e7b9d1f3a5c7e9b1d3f5a7c9e\",\n      \"try\": 1,\n      \"wait_until\": \"2026-12-16T09:45:00Z\",\n      \"at\": \"2026-12-16T09:30:00Z\",\n      \"by\": \"cloud\",\n      \"replaces\": null,\n      \"asked\": \"019b3e31-0a80-7c44-a155-6e7f8091a2b3\"\n    }\n  ]\n}\n",
        ),
        (
            "ChannelClosed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A closed channel\",\n  \"description\": \"timber closed a channel because the branch whose merges moved it was deleted: the channel, that branch and when. A close is the last act on the channel's chain, and the deleted branch's run carries no publish.\",\n  \"x-permission\": \"timber.promote\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"component\", \"channel\", \"branch\", \"at\"],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"component\": {\n      \"$ref\": \"shared.schema.json#/$defs/component\"\n    },\n    \"channel\": {\n      \"description\": \"The channel timber closed.\",\n      \"$ref\": \"shared.schema.json#/$defs/channel\"\n    },\n    \"branch\": {\n      \"description\": \"The branch whose merges moved the channel and whose deletion closed it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When timber closed the channel.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/site\",\n      \"component\": \"site\",\n      \"channel\": \"alpha/flume-reads-its-store\",\n      \"branch\": \"bolt/flume-reads-its-store\",\n      \"at\": \"2026-12-16T10:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Declared",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A policy a landing declares\",\n  \"description\": \"The policy a landed revision declares, recorded by its publish where it differs from the repository's newest, in the policy file's own keys: each installation with the channel it follows, what runs its apply, its address where the policy gives one and its rules for agents' acts, and each channel in force with the channel it promotes from, the installations it comes after, the installations its followers see and its gate: its promotion policy, the claims a move into it requires, among them a check, which a signed run at the version's own revision meets, where a verdict is a claim of a provenance, a test of a suite on an installation and a report of an installation that soaks for its soak time, and its approvers; and, where the approvers of a channel differ from those of the policy that counts for it, each change that waits for an approver's signature and timber's statement that an approver signs.\",\n  \"x-permission\": \"timber.publish\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"branch\", \"revision\", \"installations\", \"channels\", \"at\"],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The branch that landed the revision.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision that declares the policy.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"installations\": {\n      \"description\": \"Each installation the policy declares, in the order the policy answers them.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"component\", \"installation\", \"channel\", \"agents\"],\n        \"properties\": {\n          \"component\": {\n            \"description\": \"The component of the channel the installation follows.\",\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"installation\": {\n            \"$ref\": \"shared.schema.json#/$defs/installation\"\n          },\n          \"channel\": {\n            \"description\": \"The channel the installation follows: the one made for it where it waits or comes after another.\",\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          },\n          \"runs\": {\n            \"description\": \"How the installation's apply is run and by what, the policy file's `runs` as it writes it: a table whose key says how, exactly one of `ci`, `kind`, `schedule` and `preview`, and whose value says by what, a plain name that a profile answers to, which the policy file's reader holds it to; left out where the policy writes none.\",\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"properties\": {\n              \"ci\": {\n                \"description\": \"The repository's CI, by its service, such as `github-actions`.\",\n                \"type\": \"string\",\n                \"minLength\": 1\n              },\n              \"kind\": {\n                \"description\": \"The kind that a host of the drive that can take it runs, such as `timber/apply`.\",\n                \"type\": \"string\",\n                \"minLength\": 1\n              },\n              \"schedule\": {\n                \"description\": \"The scheduler that runs the apply on its own clock, such as `dagu`.\",\n                \"type\": \"string\",\n                \"minLength\": 1\n              },\n              \"preview\": {\n                \"description\": \"What runs the installation as a preview on a host that a member picks, by the name that its profile answers to.\",\n                \"type\": \"string\",\n                \"minLength\": 1\n              },\n              \"machine\": {\n                \"description\": \"The machine the installation's CI job runs on, such as `macos-15`; it stands beside `ci` alone, and is left out where the policy names none.\",\n                \"type\": \"string\",\n                \"pattern\": \"^\\\\S+$\"\n              }\n            }\n          },\n          \"address\": {\n            \"description\": \"The one https URL where the installation answers, as the policy writes `address`; left out where the policy gives none.\",\n            \"type\": \"string\",\n            \"pattern\": \"^https://\\\\S+$\"\n          },\n          \"agents\": {\n            \"description\": \"The installation's rules for an agent's act through a connection that names it, as the policy answers them.\",\n            \"oneOf\": [\n              {\n                \"description\": \"Auto: an act goes at once, with no approver's yes.\",\n                \"type\": \"object\",\n                \"additionalProperties\": false,\n                \"required\": [\"policy\", \"approvers\"],\n                \"properties\": {\n                  \"policy\": {\n                    \"const\": \"auto\"\n                  },\n                  \"approvers\": {\n                    \"description\": \"The teams whose members may say yes to an act, in the order the policy names them; empty where none is named.\",\n                    \"type\": \"array\",\n                    \"items\": {\n                      \"$ref\": \"shared.schema.json#/$defs/team\"\n                    }\n                  }\n                }\n              },\n              {\n                \"description\": \"Manual: an act waits for an approver's yes, which may grant temporary access.\",\n                \"type\": \"object\",\n                \"additionalProperties\": false,\n                \"required\": [\"policy\", \"approvers\"],\n                \"properties\": {\n                  \"policy\": {\n                    \"const\": \"manual\"\n                  },\n                  \"approvers\": {\n                    \"description\": \"The teams whose members may say yes to an act, in the order the policy names them; empty where none is named.\",\n                    \"type\": \"array\",\n                    \"items\": {\n                      \"$ref\": \"shared.schema.json#/$defs/team\"\n                    }\n                  },\n                  \"access\": {\n                    \"$ref\": \"shared.schema.json#/$defs/access\"\n                  }\n                }\n              }\n            ]\n          }\n        }\n      }\n    },\n    \"channels\": {\n      \"description\": \"Each channel in force, in the order the policy answers them; never a given held off.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"component\", \"channel\", \"after\"],\n        \"properties\": {\n          \"component\": {\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"channel\": {\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          },\n          \"promotes_from\": {\n            \"description\": \"The channel of the same component this one promotes from, as the policy writes `promotes_from`; left out where it writes none, for a channel that moves on each publish or by a promotion alone.\",\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          },\n          \"after\": {\n            \"description\": \"The installations of the channel's component it comes after, in the order the policy writes them; empty where it comes after none.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"$ref\": \"shared.schema.json#/$defs/installation\"\n            }\n          },\n          \"followers_see\": {\n            \"description\": \"The installations of the channel's component that its followers see, in the order the policy writes `followers_see`; left out where they see none.\",\n            \"type\": \"array\",\n            \"minItems\": 1,\n            \"items\": {\n              \"$ref\": \"shared.schema.json#/$defs/installation\"\n            }\n          },\n          \"policy\": {\n            \"description\": \"The gate's promotion policy: auto, a channel the policy's move moves once the claims it requires are there, or manual, one that waits for a person's move signed by an approver; left out where the policy gives the channel none.\",\n            \"type\": \"string\",\n            \"enum\": [\"auto\", \"manual\"]\n          },\n          \"require\": {\n            \"description\": \"The gate's required checks: each claim a move into the channel requires, the claims each version requires first and then the channel's own, in the order a check judges them, each tagged by its kind and carrying its signers and only the fields its kind takes; empty or left out where it requires none.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"description\": \"A claim a move requires, by timber's name for its kind.\",\n              \"oneOf\": [\n                {\n                  \"description\": \"A provenance: that a build produced the version from a revision.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\"kind\", \"signers\"],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"provenance\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A verdict: that checks passed on the version's build.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\"kind\", \"signers\"],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"verdict\"\n                    },\n                    \"check\": {\n                      \"description\": \"The check a verdict is for, by the name the landing gives it; left out where the claim names none.\",\n                      \"type\": \"string\",\n                      \"minLength\": 1\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A check: that a check passed at the version's own revision. A signed run of that revision by one of the signers meets it, whenever it was made, and it is asked of the version once, where a verdict is a claim of a provenance, asked of each artifact.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\"kind\", \"check\", \"signers\"],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"check\"\n                    },\n                    \"check\": {\n                      \"description\": \"The check, by the name the policy gives it: a task by its project and its name, such as `cli:test-e2e`.\",\n                      \"type\": \"string\",\n                      \"minLength\": 1\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A test: that a suite ran on the version and passed, on an installation where it names one.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\"kind\", \"signers\"],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"test\"\n                    },\n                    \"suite\": {\n                      \"description\": \"The suite the test is of, by the name the policy gives it; left out where the claim names none.\",\n                      \"type\": \"string\",\n                      \"minLength\": 1\n                    },\n                    \"installation\": {\n                      \"description\": \"The installation the suite passed on; left out where the claim names none.\",\n                      \"$ref\": \"shared.schema.json#/$defs/installation\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A review: that a reviewer approved the version.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\"kind\", \"signers\"],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"review\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A rebuild: that a verifier rebuilt the version and its digests matched.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\"kind\", \"signers\"],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"rebuild\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A promotion: that a channel moved to the version.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\"kind\", \"signers\"],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"promotion\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A layout policy: the publisher's policy for layouts, about the version's index.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\"kind\", \"signers\"],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"layout_policy\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A report: that an installation runs the version, and with a soak time that it ran it, or a later one, for that time with no failed apply and no move back.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\"kind\", \"installation\", \"signers\"],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"report\"\n                    },\n                    \"installation\": {\n                      \"description\": \"The installation the report is of.\",\n                      \"$ref\": \"shared.schema.json#/$defs/installation\"\n                    },\n                    \"soak_time\": {\n                      \"description\": \"How long the installation soaks the version, where the report is a soak; left out where it is none.\",\n                      \"$ref\": \"shared.schema.json#/$defs/soak_time\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A link: the publisher's link to the version's landing, about its index.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\"kind\", \"signers\"],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"link\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                }\n              ]\n            }\n          },\n          \"approvers\": {\n            \"description\": \"The gate's approvers: each team of the account that the channel's file names, as `@<name>`, in the order the policy names them; empty or left out where it names none, so that each member that may claim a promotion may approve a manual channel.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"$ref\": \"shared.schema.json#/$defs/team\"\n            }\n          }\n        }\n      }\n    },\n    \"waits\": {\n      \"description\": \"Each change that waits: each channel whose approvers differ from those of the policy that counts for it, in the order the policy answers its channels. timber does not write it yet, so its absence says nothing.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"component\", \"channel\", \"counted\", \"adds\", \"removes\", \"may_sign\"],\n        \"properties\": {\n          \"component\": {\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"channel\": {\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          },\n          \"counted\": {\n            \"description\": \"The revision whose policy counts for the channel, the one an approver's signature moves it from.\",\n            \"$ref\": \"shared.schema.json#/$defs/revision\"\n          },\n          \"adds\": {\n            \"description\": \"The teams that the change adds to the channel's approvers, in the order the policy names them; empty where it adds none.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"$ref\": \"shared.schema.json#/$defs/team\"\n            }\n          },\n          \"removes\": {\n            \"description\": \"The teams that the change removes from the channel's approvers, in the order the counted policy names them; empty where it removes none.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"$ref\": \"shared.schema.json#/$defs/team\"\n            }\n          },\n          \"domain\": {\n            \"description\": \"The trust domain that the approvers' keys belong to, where the change moves it; left out where the domain stays.\",\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"from\", \"to\"],\n            \"properties\": {\n              \"from\": {\n                \"description\": \"The digest of the domain's first entry in the counted policy, or null where it pins none.\",\n                \"type\": [\"string\", \"null\"],\n                \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n              },\n              \"to\": {\n                \"description\": \"The digest of the domain's first entry in the change, or null where it pins none.\",\n                \"type\": [\"string\", \"null\"],\n                \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n              }\n            }\n          },\n          \"may_sign\": {\n            \"description\": \"Who may sign the change: the counted policy's approvers of the channel, in the order it names them; empty where it names none, so that each member that may claim a promotion may sign.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"$ref\": \"shared.schema.json#/$defs/team\"\n            }\n          }\n        }\n      }\n    },\n    \"withdrawn\": {\n      \"description\": \"Each version the policy withdraws, in the order the policy writes them, with its reason: a version that stays published and that no channel moves to. timber does not write it yet, so its absence says nothing.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"component\", \"version\", \"reason\"],\n        \"properties\": {\n          \"component\": {\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"version\": {\n            \"$ref\": \"shared.schema.json#/$defs/version\"\n          },\n          \"reason\": {\n            \"description\": \"Why the version is withdrawn, as the policy writes it: 1 to 1,000 characters, one of them not white space.\",\n            \"type\": \"string\",\n            \"minLength\": 1,\n            \"maxLength\": 1000,\n            \"pattern\": \"\\\\S\"\n          }\n        }\n      }\n    },\n    \"statement\": {\n      \"description\": \"The bytes of timber's `policy_change` statement over the revision, the in-toto statement that an approver signs, as timber writes it, as base64: one for the policy, since one revision gives one statement; written with `waits`. timber does not write it yet, so its absence says nothing.\",\n      \"$ref\": \"shared.schema.json#/$defs/base64\"\n    },\n    \"at\": {\n      \"description\": \"When the policy was recorded.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"branch\": \"main\",\n      \"revision\": \"9c3e1b7a5d2f4e6a8b0c1d3e5f7a9b2c4d6e8f0a\",\n      \"installations\": [\n        {\n          \"component\": \"repository\",\n          \"installation\": \"staging\",\n          \"channel\": \"beta\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"address\": \"https://staging.acme.example\",\n          \"agents\": {\n            \"policy\": \"auto\",\n            \"approvers\": []\n          }\n        },\n        {\n          \"component\": \"repository\",\n          \"installation\": \"production\",\n          \"channel\": \"stable\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"address\": \"https://acme.example\",\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": [\"@release\"],\n            \"access\": \"1h\"\n          }\n        }\n      ],\n      \"channels\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"beta\",\n          \"after\": [],\n          \"policy\": \"auto\",\n          \"require\": [\n            {\n              \"kind\": \"verdict\",\n              \"check\": \"test\",\n              \"signers\": [\"landing\"]\n            }\n          ],\n          \"approvers\": []\n        },\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\",\n          \"promotes_from\": \"beta\",\n          \"after\": [],\n          \"followers_see\": [\"production\"],\n          \"policy\": \"manual\",\n          \"require\": [\n            {\n              \"kind\": \"test\",\n              \"suite\": \"e2e\",\n              \"installation\": \"staging\",\n              \"signers\": [\"qa\"]\n            },\n            {\n              \"kind\": \"report\",\n              \"installation\": \"staging\",\n              \"soak_time\": \"48h\",\n              \"signers\": [\"deployer\"]\n            }\n          ],\n          \"approvers\": [\"@release\"]\n        }\n      ],\n      \"at\": \"2026-12-15T10:12:30Z\"\n    },\n    {\n      \"repository\": \"acme/web\",\n      \"branch\": \"main\",\n      \"revision\": \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b2d4f6a8c\",\n      \"installations\": [\n        {\n          \"component\": \"repository\",\n          \"installation\": \"us\",\n          \"channel\": \"stable\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": [\"@ops\"],\n            \"access\": \"30m\"\n          }\n        },\n        {\n          \"component\": \"repository\",\n          \"installation\": \"eu\",\n          \"channel\": \"eu\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        }\n      ],\n      \"channels\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\",\n          \"after\": []\n        },\n        {\n          \"component\": \"repository\",\n          \"channel\": \"eu\",\n          \"promotes_from\": \"stable\",\n          \"after\": [\"us\"],\n          \"policy\": \"auto\",\n          \"require\": [\n            {\n              \"kind\": \"test\",\n              \"suite\": \"smoke\",\n              \"installation\": \"us\",\n              \"signers\": [\"deployer\"]\n            },\n            {\n              \"kind\": \"report\",\n              \"installation\": \"us\",\n              \"soak_time\": \"1h\",\n              \"signers\": [\"deployer\"]\n            }\n          ],\n          \"approvers\": []\n        }\n      ],\n      \"at\": \"2026-12-15T10:40:05Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"branch\": \"main\",\n      \"revision\": \"5e7a9c1b3d5f7a9c1e3b5d7f9a1c3e5b7d9f1a3c\",\n      \"installations\": [\n        {\n          \"component\": \"repository\",\n          \"installation\": \"staging\",\n          \"channel\": \"beta\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"address\": \"https://staging.acme.example\",\n          \"agents\": {\n            \"policy\": \"auto\",\n            \"approvers\": []\n          }\n        },\n        {\n          \"component\": \"repository\",\n          \"installation\": \"production\",\n          \"channel\": \"stable\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"address\": \"https://acme.example\",\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": [\"@release\"],\n            \"access\": \"1h\"\n          }\n        }\n      ],\n      \"channels\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"beta\",\n          \"after\": [],\n          \"policy\": \"auto\",\n          \"require\": [\n            {\n              \"kind\": \"verdict\",\n              \"check\": \"test\",\n              \"signers\": [\"landing\"]\n            }\n          ],\n          \"approvers\": []\n        },\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\",\n          \"promotes_from\": \"beta\",\n          \"after\": [],\n          \"policy\": \"manual\",\n          \"require\": [\n            {\n              \"kind\": \"test\",\n              \"suite\": \"e2e\",\n              \"installation\": \"staging\",\n              \"signers\": [\"qa\"]\n            },\n            {\n              \"kind\": \"report\",\n              \"installation\": \"staging\",\n              \"soak_time\": \"48h\",\n              \"signers\": [\"deployer\"]\n            }\n          ],\n          \"approvers\": [\"@ops\"]\n        }\n      ],\n      \"waits\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\",\n          \"counted\": \"9c3e1b7a5d2f4e6a8b0c1d3e5f7a9b2c4d6e8f0a\",\n          \"adds\": [\"@ops\"],\n          \"removes\": [\"@release\"],\n          \"may_sign\": [\"@release\"]\n        }\n      ],\n      \"statement\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJzdWJqZWN0IjpbeyJkaWdlc3QiOnsic2hhMjU2IjoiNjBjMDA4MzdmMzExYjQxNDc4YTNiYWM5MjUzYTRiN2QzYzFjMTAyZjA1MjkwNmIxZDBkZDA1MzJiMjIxYjU1NCJ9fV0sInByZWRpY2F0ZVR5cGUiOiJodHRwczovL3RpbWJlci5kZXYvY2xhaW0vcG9saWN5X2NoYW5nZS92MSIsInByZWRpY2F0ZSI6eyJyZXBvc2l0b3J5IjoiaHR0cHM6Ly9naXRodWIuY29tL2FjbWUvYXBwIiwicmV2aXNpb24iOiI1ZTdhOWMxYjNkNWY3YTljMWUzYjVkN2Y5YTFjM2U1YjdkOWYxYTNjIiwicm9vdHMiOlt7Im5hbWUiOiJhY21lIiwicGF0aCI6Ii5jb25maWcvdGltYmVyL3Jvb3RzL2FjbWUuanNvbiIsImRpZ2VzdCI6InNoYTI1NjphMjU5Y2E5NTc2ZTQ2NTkwNjllOTM1Mzk2ZWNhYzkwMjFkMGYzODI4YjA3OTEyNjc5NWJhMzYyYWFiY2NjYjM3In1dfX0=\",\n      \"at\": \"2026-12-15T11:02:10Z\"\n    },\n    {\n      \"repository\": \"acme/web\",\n      \"branch\": \"main\",\n      \"revision\": \"8d0f2a4c6e8b0d2f4a6c8e0b2d4f6a8c0e2b4d6f\",\n      \"installations\": [\n        {\n          \"component\": \"repository\",\n          \"installation\": \"us\",\n          \"channel\": \"stable\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": [\"@ops\"],\n            \"access\": \"30m\"\n          }\n        },\n        {\n          \"component\": \"repository\",\n          \"installation\": \"eu\",\n          \"channel\": \"eu\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        }\n      ],\n      \"channels\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\",\n          \"after\": []\n        },\n        {\n          \"component\": \"repository\",\n          \"channel\": \"eu\",\n          \"promotes_from\": \"stable\",\n          \"after\": [\"us\"],\n          \"policy\": \"auto\",\n          \"require\": [\n            {\n              \"kind\": \"test\",\n              \"suite\": \"smoke\",\n              \"installation\": \"us\",\n              \"signers\": [\"deployer\"]\n            },\n            {\n              \"kind\": \"report\",\n              \"installation\": \"us\",\n              \"soak_time\": \"1h\",\n              \"signers\": [\"deployer\"]\n            }\n          ],\n          \"approvers\": []\n        }\n      ],\n      \"waits\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"eu\",\n          \"counted\": \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b2d4f6a8c\",\n          \"adds\": [],\n          \"removes\": [],\n          \"domain\": {\n            \"from\": \"sha256:4c1f6a8e2b0d9c7a5e3f1b8d6c4a2e0f9b7d5c3a1e8f6b4d2c0a9e7f5b3d1c8a\",\n            \"to\": \"sha256:9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d9e8d7c6b5a4f3e2d1c0b9a8f\"\n          },\n          \"may_sign\": []\n        }\n      ],\n      \"statement\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJzdWJqZWN0IjpbeyJkaWdlc3QiOnsic2hhMjU2IjoiN2ZiZWM5ODJkNTAwOWJkYzk5MDZkNTc3MDUwMzEwMDU3MWRiNTQ3YjYyNjhkNzA1MWM1OTY5YjVjZTg4ZTg2OSJ9fV0sInByZWRpY2F0ZVR5cGUiOiJodHRwczovL3RpbWJlci5kZXYvY2xhaW0vcG9saWN5X2NoYW5nZS92MSIsInByZWRpY2F0ZSI6eyJyZXBvc2l0b3J5IjoiaHR0cHM6Ly9naXRodWIuY29tL2FjbWUvd2ViIiwicmV2aXNpb24iOiI4ZDBmMmE0YzZlOGIwZDJmNGE2YzhlMGIyZDRmNmE4YzBlMmI0ZDZmIiwicm9vdHMiOlt7Im5hbWUiOiJhY21lIiwicGF0aCI6Ii5jb25maWcvdGltYmVyL3Jvb3RzL2FjbWUuanNvbiIsImRpZ2VzdCI6InNoYTI1NjphMjU5Y2E5NTc2ZTQ2NTkwNjllOTM1Mzk2ZWNhYzkwMjFkMGYzODI4YjA3OTEyNjc5NWJhMzYyYWFiY2NjYjM3In1dfX0=\",\n      \"at\": \"2026-12-15T11:20:45Z\"\n    },\n    {\n      \"repository\": \"acme/tool\",\n      \"branch\": \"main\",\n      \"revision\": \"3a5c7e9b1d3f5a7c9e1b3d5f7a9c1e3b5d7f9a1c\",\n      \"installations\": [\n        {\n          \"component\": \"tool\",\n          \"installation\": \"release\",\n          \"channel\": \"stable\",\n          \"runs\": {\n            \"ci\": \"github-actions\",\n            \"machine\": \"macos-15\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        }\n      ],\n      \"channels\": [\n        {\n          \"component\": \"tool\",\n          \"channel\": \"beta\",\n          \"after\": []\n        },\n        {\n          \"component\": \"tool\",\n          \"channel\": \"stable\",\n          \"promotes_from\": \"beta\",\n          \"after\": [],\n          \"policy\": \"manual\",\n          \"approvers\": []\n        }\n      ],\n      \"withdrawn\": [\n        {\n          \"component\": \"tool\",\n          \"version\": \"1.0.0\",\n          \"reason\": \"Published as 1.0.0 by mistake.\"\n        },\n        {\n          \"component\": \"tool\",\n          \"version\": \"1.0.1\",\n          \"reason\": \"Published as 1.0.1 by mistake.\"\n        }\n      ],\n      \"at\": \"2026-12-16T08:40:12Z\"\n    },\n    {\n      \"repository\": \"acme/cli\",\n      \"branch\": \"main\",\n      \"revision\": \"4f1c9ae2b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c9\",\n      \"installations\": [],\n      \"channels\": [\n        {\n          \"component\": \"cli\",\n          \"channel\": \"beta\",\n          \"after\": []\n        },\n        {\n          \"component\": \"cli\",\n          \"channel\": \"stable\",\n          \"promotes_from\": \"beta\",\n          \"after\": [],\n          \"policy\": \"auto\",\n          \"require\": [\n            {\n              \"kind\": \"check\",\n              \"check\": \"cli:test-tools\",\n              \"signers\": [\"forge\"]\n            },\n            {\n              \"kind\": \"check\",\n              \"check\": \"cli:test-e2e\",\n              \"signers\": [\"forge\"]\n            }\n          ],\n          \"approvers\": []\n        }\n      ],\n      \"at\": \"2026-12-22T09:14:20Z\"\n    },\n    {\n      \"repository\": \"acme/site\",\n      \"branch\": \"main\",\n      \"revision\": \"6a8c0e2f4b6d8f0a2c4e6b8d0f2a4c6e8b0d2f4a\",\n      \"installations\": [\n        {\n          \"component\": \"site\",\n          \"installation\": \"preview\",\n          \"channel\": \"alpha/*\",\n          \"runs\": {\n            \"preview\": \"sluice\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        },\n        {\n          \"component\": \"site\",\n          \"installation\": \"mirror\",\n          \"channel\": \"beta\",\n          \"runs\": {\n            \"kind\": \"timber/apply\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        },\n        {\n          \"component\": \"site\",\n          \"installation\": \"archive\",\n          \"channel\": \"beta\",\n          \"runs\": {\n            \"schedule\": \"dagu\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        },\n        {\n          \"component\": \"site\",\n          \"installation\": \"desk\",\n          \"channel\": \"beta\",\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        }\n      ],\n      \"channels\": [\n        {\n          \"component\": \"site\",\n          \"channel\": \"beta\",\n          \"after\": [],\n          \"policy\": \"auto\",\n          \"require\": [],\n          \"approvers\": []\n        }\n      ],\n      \"at\": \"2026-12-23T08:12:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PolicyLanded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A policy's landing\",\n  \"description\": \"The repository's timber workflow signed the record of a landing that changed its policy: the claim whole, in the envelope timber wrote for it, about the policy file's digest, naming the landed revision and each root file with its digest. The workflow's run of that landing signs it. A policy that a host saw and nobody signed is `Declared`, and a member's approval of a policy is `PolicySigned`. Neither the event nor its claim holds the text of a file.\",\n  \"x-permission\": \"timber.record\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"branch\", \"revision\", \"policy\", \"digest\", \"envelope\"],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The branch the policy landed on.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision whose policy the record is of.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"policy\": {\n      \"description\": \"The digest of the policy file at the revision, the claim's subject.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"digest\": {\n      \"description\": \"The digest of the claim's envelope.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"envelope\": {\n      \"$ref\": \"shared.schema.json#/$defs/envelope\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"branch\": \"main\",\n      \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n      \"policy\": \"sha256:2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae\",\n      \"digest\": \"sha256:ecd6030f39b2b9b5eabd853c65b377edd867140b53f9a81e18f8943f88b18330\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaU1tTXlObUkwTm1JMk9HWm1Zelk0Wm1ZNU9XSTBOVE5qTVdRek1EUXhNelF4TXpReU1tUTNNRFkwT0ROaVptRXdaams0WVRWbE9EZzJNalkyWlRkaFpTSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjRzlzYVdONVgyeGhibVJwYm1jdmRqRWlMQ0p3Y21Wa2FXTmhkR1VpT25zaWNtVndiM05wZEc5eWVTSTZJbWgwZEhCek9pOHZaMmwwYUhWaUxtTnZiUzloWTIxbEwyRndjQ0lzSW5KbGRtbHphVzl1SWpvaU5HWXlZVGxqTVdVd1lqZGtNMkUxWmpaak9HVTVaREJoTVdJeVl6TmtOR1UxWmpaaE4ySTRZeUlzSW5KdmIzUnpJanBiWFgxOSIsInBheWxvYWRUeXBlIjoiYXBwbGljYXRpb24vdm5kLmluLXRvdG8ranNvbiIsInNpZ25hdHVyZXMiOlt7ImtleWlkIjoiU0hBMjU2OmVraTUxbzN4RDNNRnYrZDd2a2JuMFZGMTZhd3d6WWFrM2pYSllJeWpaT3MiLCJzaWciOiJMUzB0TFMxQ1JVZEpUaUJUVTBnZ1UwbEhUa0ZVVlZKRkxTMHRMUzBLVlRGT1NWVXdiRWhCUVVGQlFWRkJRVUZFVFVGQlFVRk1Zek5PYjB4WFZtdE5hbFV4VFZSclFVRkJRV2R6U21WNVEzWktaa0pZYzJGMVVVRXhWVUk1Vmk5Wk4yZ3lXUXBhVmt0alJXRldhWFJMT1RJNFFXaDNaMEZCUVVGTlpFZHNkRmx0Vm5sTVYwNXpXVmRzZEVGQlFVRkJRVUZCUVVGYWVtRkhSVEZOVkVsQlFVRkNWRUZCUVVGRE0wNTZDbUZETVd4YVJFa3hUbFJGTlVGQlFVRlJURnBYVmxCYWNsRTBSRXRLUzJaVlVubFRVMlV4Y2xSS2VYbzBhMnhwVmpGU1FVSlNhek0wTmxocVNYaE1lWEY1YTBSbU1VY0tiRUZwVlZwVE1VZGhRMjEyZFdSa2RIaEtVRXRIUlc1eFN6QXdTa05FWkhkblBRb3RMUzB0TFVWT1JDQlRVMGdnVTBsSFRrRlVWVkpGTFMwdExTMEsiLCJzaWduZXIiOiJjaSJ9XX0=\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"branch\": \"main\",\n      \"revision\": \"6a8c0e2f4b6d8f0a2c4e6b8d0f2a4c6e8b0d2f4a\",\n      \"policy\": \"sha256:fcde2b2edba56bf408601fb721fe9b5c338d10ee429ea04fae5511b68fbf8fb9\",\n      \"digest\": \"sha256:668b2a5e773ae910fc66af5f7bced44fb0bdc81728b91333559c798a48aebd9e\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaVptTmtaVEppTW1Wa1ltRTFObUptTkRBNE5qQXhabUkzTWpGbVpUbGlOV016TXpoa01UQmxaVFF5T1dWaE1EUm1ZV1UxTlRFeFlqWTRabUptT0daaU9TSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjRzlzYVdONVgyeGhibVJwYm1jdmRqRWlMQ0p3Y21Wa2FXTmhkR1VpT25zaWNtVndiM05wZEc5eWVTSTZJbWgwZEhCek9pOHZaMmwwYUhWaUxtTnZiUzloWTIxbEwyRndjQ0lzSW5KbGRtbHphVzl1SWpvaU5tRTRZekJsTW1ZMFlqWmtPR1l3WVRKak5HVTJZamhrTUdZeVlUUmpObVU0WWpCa01tWTBZU0lzSW5KdmIzUnpJanBiWFgxOSIsInBheWxvYWRUeXBlIjoiYXBwbGljYXRpb24vdm5kLmluLXRvdG8ranNvbiIsInNpZ25hdHVyZXMiOlt7ImtleWlkIjoiU0hBMjU2OmVraTUxbzN4RDNNRnYrZDd2a2JuMFZGMTZhd3d6WWFrM2pYSllJeWpaT3MiLCJzaWciOiJMUzB0TFMxQ1JVZEpUaUJUVTBnZ1UwbEhUa0ZVVlZKRkxTMHRMUzBLVlRGT1NWVXdiRWhCUVVGQlFWRkJRVUZFVFVGQlFVRk1Zek5PYjB4WFZtdE5hbFV4VFZSclFVRkJRV2R6U21WNVEzWktaa0pZYzJGMVVVRXhWVUk1Vmk5Wk4yZ3lXUXBhVmt0alJXRldhWFJMT1RJNFFXaDNaMEZCUVVGTlpFZHNkRmx0Vm5sTVYwNXpXVmRzZEVGQlFVRkJRVUZCUVVGYWVtRkhSVEZOVkVsQlFVRkNWRUZCUVVGRE0wNTZDbUZETVd4YVJFa3hUbFJGTlVGQlFVRlJUVXBPTVZsUFFYTnlOamRsVkVWTk1VdEljVVpUWlZsaloyTk5jSE13VW1SMVpYQlpkblp0VWtkSGRqSlZRbmRxUzIxVWVYTUtjbkZaWjBSSVVqbExSakZwUkdJeGVUbGFPSGxWVDI4dlRUY3ZTRlI2WWtGclBRb3RMUzB0TFVWT1JDQlRVMGdnVTBsSFRrRlVWVkpGTFMwdExTMEsiLCJzaWduZXIiOiJjaSJ9XX0=\"\n    }\n  ]\n}\n",
        ),
        (
            "PolicySigned",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A signed policy\",\n  \"description\": \"timber held a member's signed policy at a landed revision: the claim whole, in the envelope timber wrote for it, about the policy file's digest, naming each root file with its digest; the offer it holds, or none where the member signed with timber's own command; and each channel whose counted policy it moves.\",\n  \"x-permission\": \"timber.promote\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"repository\",\n    \"branch\",\n    \"revision\",\n    \"policy\",\n    \"digest\",\n    \"envelope\",\n    \"offer\",\n    \"channels\"\n  ],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The branch whose landed revision the policy was read at.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision the signed policy is of.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"policy\": {\n      \"description\": \"The digest of the policy file at the revision, the claim's subject.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"digest\": {\n      \"description\": \"The digest of the signed policy's envelope.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"envelope\": {\n      \"$ref\": \"shared.schema.json#/$defs/envelope\"\n    },\n    \"offer\": {\n      \"description\": \"The signed policy offered that timber holds, or null where no offer was made, as when a member signs with timber's own command. It is an offer's id, as `offer` is written.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"channels\": {\n      \"description\": \"Each channel whose counted policy the signed policy moves, those whose counted approvers include its signer, in the order the policy answers them.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"component\", \"channel\"],\n        \"properties\": {\n          \"component\": {\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"channel\": {\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"branch\": \"main\",\n      \"revision\": \"5e7a9c1b3d5f7a9c1e3b5d7f9a1c3e5b7d9f1a3c\",\n      \"policy\": \"sha256:60c00837f311b41478a3bac9253a4b7d3c1c102f052906b1d0dd0532b221b554\",\n      \"digest\": \"sha256:ab540a827578ad401105b62f2574c1f62c8d22bc55239197cb045ec68eff1193\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaU5qQmpNREE0TXpkbU16RXhZalF4TkRjNFlUTmlZV001TWpVellUUmlOMlF6WXpGak1UQXlaakExTWprd05tSXhaREJrWkRBMU16SmlNakl4WWpVMU5DSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjRzlzYVdONVgyTm9ZVzVuWlM5Mk1TSXNJbkJ5WldScFkyRjBaU0k2ZXlKeVpYQnZjMmwwYjNKNUlqb2lhSFIwY0hNNkx5OW5hWFJvZFdJdVkyOXRMMkZqYldVdllYQndJaXdpY21WMmFYTnBiMjRpT2lJMVpUZGhPV014WWpOa05XWTNZVGxqTVdVellqVmtOMlk1WVRGak0yVTFZamRrT1dZeFlUTmpJaXdpY205dmRITWlPbHQ3SW01aGJXVWlPaUpoWTIxbElpd2ljR0YwYUNJNklpNWpiMjVtYVdjdmRHbHRZbVZ5TDNKdmIzUnpMMkZqYldVdWFuTnZiaUlzSW1ScFoyVnpkQ0k2SW5Ob1lUSTFOanBoTWpVNVkyRTVOVGMyWlRRMk5Ua3dOamxsT1RNMU16azJaV05oWXprd01qRmtNR1l6T0RJNFlqQTNPVEV5TmpjNU5XSmhNell5WVdGaVkyTmpZak0zSW4xZGZYMD0iLCJwYXlsb2FkVHlwZSI6ImFwcGxpY2F0aW9uL3ZuZC5pbi10b3RvK2pzb24iLCJzaWduYXR1cmVzIjpbeyJrZXlpZCI6IlNIQTI1Njpla2k1MW8zeEQzTUZ2K2Q3dmtibjBWRjE2YXd3ellhazNqWEpZSXlqWk9zIiwic2lnIjoiTFMwdExTMUNSVWRKVGlCVFUwZ2dVMGxIVGtGVVZWSkZMUzB0TFMwS1ZURk9TVlV3YkVoQlFVRkJRVkZCUVVGRVRVRkJRVUZNWXpOT2IweFhWbXROYWxVeFRWUnJRVUZCUVdkelNtVjVRM1pLWmtKWWMyRjFVVUV4VlVJNVZpOVpOMmd5V1FwYVZrdGpSV0ZXYVhSTE9USTRRV2gzWjBGQlFVRk5aRWRzZEZsdFZubE1WMDV6V1Zkc2RFRkJRVUZCUVVGQlFVRmFlbUZIUlRGTlZFbEJRVUZDVkVGQlFVRkRNMDU2Q21GRE1XeGFSRWt4VGxSRk5VRkJRVUZSUlVOS1lrNTBkelUzYjFaVGFtcHBNMEYwTUd4UVRGaE1hSEJCT1hkSmFFUlhUREk0VGtSaFpuZFZibFpNWmtSc2VqQjJiMHNLTHpkcVZqWmliRzkyYldGdUwwNUJORTVRTW5obWIyUllZbWhuYjJJcmJtYzBQUW90TFMwdExVVk9SQ0JUVTBnZ1UwbEhUa0ZVVlZKRkxTMHRMUzBLIiwic2lnbmVyIjoiYXBwcm92ZXIifV19\",\n      \"offer\": \"019b2a4c-6e80-7a12-8b34-5c6d7e8f9a0b\",\n      \"channels\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "Promoted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A promotion\",\n  \"description\": \"The gate appended a promotion to a channel's chain: the promotion's claim whole, as signed, at the head of the chain.\",\n  \"x-permission\": \"timber.promote\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"component\", \"channel\", \"index\", \"digest\", \"predecessor\", \"envelope\"],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"component\": {\n      \"$ref\": \"shared.schema.json#/$defs/component\"\n    },\n    \"channel\": {\n      \"$ref\": \"shared.schema.json#/$defs/channel\"\n    },\n    \"index\": {\n      \"description\": \"The digest of the index the channel moved to.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"digest\": {\n      \"description\": \"The digest of the promotion's envelope.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"predecessor\": {\n      \"description\": \"The digest of the promotion's claim it follows, or null for the chain's first.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"envelope\": {\n      \"$ref\": \"shared.schema.json#/$defs/envelope\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"lib\",\n      \"channel\": \"stable\",\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"digest\": \"sha256:0cc1fdcbf2410b973f1d283ce1b2c2ef422785f33705648bc17ebec352f24bc1\",\n      \"predecessor\": \"sha256:0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaU5HUTVOamRoTXpBeE1URmlaakk1WmpCbFltRXdNV00wTkRoaU16YzFZekUyTWpsaU1tWmxaREF4WTJSbVkyTXpZV1ZrT1RGbU1XSTFOMlExWkdRMVpTSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjSEp2Ylc5MGFXOXVMM1l4SWl3aWNISmxaR2xqWVhSbElqcDdJbkpsY0c5emFYUnZjbmtpT2lKb2RIUndjem92TDJkcGRHaDFZaTVqYjIwdllXTnRaUzloY0hBaUxDSmpiMjF3YjI1bGJuUWlPaUpzYVdJaUxDSnlaWFpwYzJsdmJpSTZJalJtTW1FNVl6RmxNR0kzWkROaE5XWTJZemhsT1dRd1lURmlNbU16WkRSbE5XWTJZVGRpT0dNaUxDSmphR0Z1Ym1Wc0lqb2ljM1JoWW14bElpd2labkp2YlNJNmV5SjJaWEp6YVc5dUlqb2lNQzR4TGpBaUxDSnBibVJsZUNJNkluTm9ZVEkxTmpvM1l6bGxNV0l6WkRWbU4yRTVZekZsTTJJMVpEZG1PV0V4WXpObE5XSTNaRGxtTVdFell6VmxOMkk1WkRGbU0yRTFZemRsT1dJeFpETm1OV0UzWXpsbEluMHNJblJ2SWpwN0luWmxjbk5wYjI0aU9pSXdMakl1TUNJc0ltbHVaR1Y0SWpvaWMyaGhNalUyT2pSa09UWTNZVE13TVRFeFltWXlPV1l3WldKaE1ERmpORFE0WWpNM05XTXhOakk1WWpKbVpXUXdNV05rWm1Oak0yRmxaRGt4WmpGaU5UZGtOV1JrTldVaWZTd2ljSEpsWkdWalpYTnpiM0lpT2lKemFHRXlOVFk2TUdZeFpUSmtNMk0wWWpWaE5qazNPRGczT1RaaE5XSTBZek5rTW1VeFpqQXdaakZsTW1Rell6UmlOV0UyT1RjNE9EYzVObUUxWWpSak0yUXlaVEZtTUNJc0ltRnphMlZ5SWpvaVkya2lMQ0pqWVhWelpTSTZleUp3ZFdKc2FYTm9JanA3SW5KbGRtbHphVzl1SWpvaU5HWXlZVGxqTVdVd1lqZGtNMkUxWmpaak9HVTVaREJoTVdJeVl6TmtOR1UxWmpaaE4ySTRZeUlzSW1sdVpHVjRJam9pYzJoaE1qVTJPalJrT1RZM1lUTXdNVEV4WW1ZeU9XWXdaV0poTURGak5EUTRZak0zTldNeE5qSTVZakptWldRd01XTmtabU5qTTJGbFpEa3haakZpTlRka05XUmtOV1VpZlgwc0luQnZiR2xqZVNJNmV5SnlaWFpwYzJsdmJpSTZJalJtTW1FNVl6RmxNR0kzWkROaE5XWTJZemhsT1dRd1lURmlNbU16WkRSbE5XWTJZVGRpT0dNaUxDSmpiR0ZwYlhNaU9sdGRmU3dpWlhobFkzVjBiM0lpT25zaWJtRnRaU0k2SW1odmMzUWlMQ0pqYjI1bWFXNWxaQ0k2Wm1Gc2MyVjlMQ0poZENJNklqSXdNall0TVRJdE1EZFVNVEE2TURBNk1EQmFJbjE5IiwicGF5bG9hZFR5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIiwic2lnbmF0dXJlcyI6W3sia2V5aWQiOiJTSEEyNTY6ZWtpNTFvM3hEM01GditkN3ZrYm4wVkYxNmF3d3pZYWszalhKWUl5alpPcyIsInNpZyI6IkxTMHRMUzFDUlVkSlRpQlRVMGdnVTBsSFRrRlVWVkpGTFMwdExTMEtWVEZPU1ZVd2JFaEJRVUZCUVZGQlFVRkVUVUZCUVVGTVl6Tk9iMHhYVm10TmFsVXhUVlJyUVVGQlFXZHpTbVY1UTNaS1prSlljMkYxVVVFeFZVSTVWaTlaTjJneVdRcGFWa3RqUldGV2FYUkxPVEk0UVdoM1owRkJRVUZOWkVkc2RGbHRWbmxNVjA1eldWZHNkRUZCUVVGQlFVRkJRVUZhZW1GSFJURk5WRWxCUVVGQ1ZFRkJRVUZETTA1NkNtRkRNV3hhUkVreFRsUkZOVUZCUVVGUlRGWm1XRmQ1VDB0c05GVXpkRGcyUW1sTVlsbFpZV0l2WkV0SU5VWmllRlpZY1ZrNE5uaElhalF5YUhrMFEyWnJaRFJYUzI4S1ZuaGFZMmxqWjB0M2VXNHhNRXhzYWpKbmMwaHVaVEpNUWxGbFFYRjVSRUZuUFFvdExTMHRMVVZPUkNCVFUwZ2dVMGxIVGtGVVZWSkZMUzB0TFMwSyIsInNpZ25lciI6ImNpIn1dfQ==\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"repository\",\n      \"channel\": \"beta\",\n      \"index\": \"sha256:5c4b3a2f1e0d9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d9e8d7c6b5a4f\",\n      \"digest\": \"sha256:7c22391de584ca48103d9a52a10ddf828f8bd8fbb324b45592526d8df7c0a4da\",\n      \"predecessor\": null,\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaU5XTTBZak5oTW1ZeFpUQmtPV1U0WkRkak5tSTFZVFJtTTJVeVpERmpNR0k1WVRobU4yVTJaRFZqTkdJellUSm1NV1V3WkRsbE9HUTNZelppTldFMFppSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjSEp2Ylc5MGFXOXVMM1l4SWl3aWNISmxaR2xqWVhSbElqcDdJbkpsY0c5emFYUnZjbmtpT2lKb2RIUndjem92TDJkcGRHaDFZaTVqYjIwdllXTnRaUzloY0hBaUxDSmpiMjF3YjI1bGJuUWlPaUp5WlhCdmMybDBiM0o1SWl3aWNtVjJhWE5wYjI0aU9pSTNOMkl3WlROa09XRXhZekppTTJRMFpUVm1ObUUzWWpoak9XUXdaVEZtTW1FellqUmpOV1EySWl3aVkyaGhibTVsYkNJNkltSmxkR0VpTENKbWNtOXRJanB1ZFd4c0xDSjBieUk2ZXlKMlpYSnphVzl1SWpvaU1TNHdMakFpTENKcGJtUmxlQ0k2SW5Ob1lUSTFOam8xWXpSaU0yRXlaakZsTUdRNVpUaGtOMk0yWWpWaE5HWXpaVEprTVdNd1lqbGhPR1kzWlRaa05XTTBZak5oTW1ZeFpUQmtPV1U0WkRkak5tSTFZVFJtSW4wc0luQnlaV1JsWTJWemMyOXlJanB1ZFd4c0xDSmhjMnRsY2lJNkltTnBJaXdpWTJGMWMyVWlPbnNpY0hWaWJHbHphQ0k2ZXlKeVpYWnBjMmx2YmlJNklqYzNZakJsTTJRNVlURmpNbUl6WkRSbE5XWTJZVGRpT0dNNVpEQmxNV1l5WVROaU5HTTFaRFlpTENKcGJtUmxlQ0k2SW5Ob1lUSTFOam8xWXpSaU0yRXlaakZsTUdRNVpUaGtOMk0yWWpWaE5HWXpaVEprTVdNd1lqbGhPR1kzWlRaa05XTTBZak5oTW1ZeFpUQmtPV1U0WkRkak5tSTFZVFJtSW4xOUxDSndiMnhwWTNraU9uc2ljbVYyYVhOcGIyNGlPaUkzTjJJd1pUTmtPV0V4WXpKaU0yUTBaVFZtTm1FM1lqaGpPV1F3WlRGbU1tRXpZalJqTldRMklpd2lZMnhoYVcxeklqcGJYWDBzSW1WNFpXTjFkRzl5SWpwN0ltNWhiV1VpT2lKb2IzTjBJaXdpWTI5dVptbHVaV1FpT21aaGJITmxmU3dpWVhRaU9pSXlNREkyTFRFeUxUQTNWREV3T2pBMU9qQXdXaUo5ZlE9PSIsInBheWxvYWRUeXBlIjoiYXBwbGljYXRpb24vdm5kLmluLXRvdG8ranNvbiIsInNpZ25hdHVyZXMiOlt7ImtleWlkIjoiU0hBMjU2OmVraTUxbzN4RDNNRnYrZDd2a2JuMFZGMTZhd3d6WWFrM2pYSllJeWpaT3MiLCJzaWciOiJMUzB0TFMxQ1JVZEpUaUJUVTBnZ1UwbEhUa0ZVVlZKRkxTMHRMUzBLVlRGT1NWVXdiRWhCUVVGQlFWRkJRVUZFVFVGQlFVRk1Zek5PYjB4WFZtdE5hbFV4VFZSclFVRkJRV2R6U21WNVEzWktaa0pZYzJGMVVVRXhWVUk1Vmk5Wk4yZ3lXUXBhVmt0alJXRldhWFJMT1RJNFFXaDNaMEZCUVVGTlpFZHNkRmx0Vm5sTVYwNXpXVmRzZEVGQlFVRkJRVUZCUVVGYWVtRkhSVEZOVkVsQlFVRkNWRUZCUVVGRE0wNTZDbUZETVd4YVJFa3hUbFJGTlVGQlFVRlJUVGcwYW1SaGJYTjFUR2QzTkZCaE1WWm5SamR0ZDFCYWNrZFNjRGhqY2xocGRrdGFXa3B3T0hCT09HRXhjRGd6VFhaVWJXUUtWRU14T0RSWVRGQldXSEpzYzA5NGNXTmFhV1EyUkhkc01HSmtjMFEzYTBGWlBRb3RMUzB0TFVWT1JDQlRVMGdnVTBsSFRrRlVWVkpGTFMwdExTMEsiLCJzaWduZXIiOiJjaSJ9XX0=\"\n    }\n  ]\n}\n",
        ),
        (
            "Published",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A publish\",\n  \"description\": \"A version of a component was published: its name moved to its index in the store the host binds. It carries the publish's signed link to its landing whole, where the publish signed one, each output of the version, and the version's notes with their text and their digest.\",\n  \"x-permission\": \"timber.publish\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"repository\",\n    \"component\",\n    \"version\",\n    \"tag\",\n    \"revision\",\n    \"branch\",\n    \"index\",\n    \"store\",\n    \"notes\",\n    \"outputs\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"component\": {\n      \"$ref\": \"shared.schema.json#/$defs/component\"\n    },\n    \"version\": {\n      \"$ref\": \"shared.schema.json#/$defs/version\"\n    },\n    \"tag\": {\n      \"description\": \"The tag the version was claimed under in the history.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision the version was published from.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"branch\": {\n      \"description\": \"The branch the revision landed on.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"index\": {\n      \"description\": \"The digest of the version's index.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"store\": {\n      \"description\": \"The store the index was offered to, as the host's bindings name it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"notes\": {\n      \"description\": \"The version's notes, where its index names notes, or null: what they were rendered from, their text as timber rendered it at the offer, or its first part where the whole is longer than the store keeps, and the digest of the whole. Notes of any length are published: timber refuses no version for them.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"last\", \"commits\", \"text\", \"digest\"],\n      \"properties\": {\n        \"last\": {\n          \"description\": \"The last release tag, as the history spells it, or null where there is none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"commits\": {\n          \"description\": \"Each commit the notes were rendered from, in the order the history gives them.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"shared.schema.json#/$defs/revision\"\n          }\n        },\n        \"text\": {\n          \"description\": \"The notes, as timber rendered them at the offer, from the same bytes as the notes' artifact: whole where they hold at most 65,536 characters, counted as UTF-16 code units, and otherwise their first part, as many whole lines as fit, cut after a line's end and never inside a line. It is empty only where `cut` is true and the first line alone is longer than that.\",\n          \"type\": \"string\",\n          \"maxLength\": 65536\n        },\n        \"cut\": {\n          \"description\": \"True where `text` is only the first part of the notes; left out, and never false, where `text` is the whole.\",\n          \"type\": \"boolean\"\n        },\n        \"digest\": {\n          \"description\": \"The digest of the whole notes, cut here or not: of the notes' artifact, as the version's index names it.\",\n          \"$ref\": \"shared.schema.json#/$defs/digest\"\n        }\n      }\n    },\n    \"outputs\": {\n      \"description\": \"Each output of the version, in the order its index names them; empty where the version has none.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"name\", \"digest\", \"projection\"],\n        \"properties\": {\n          \"name\": {\n            \"description\": \"The artifact's name in its ecosystem, as the version's index says it.\",\n            \"type\": \"string\",\n            \"minLength\": 1\n          },\n          \"digest\": {\n            \"description\": \"The digest of the output's artifact, as the version's index names it.\",\n            \"$ref\": \"shared.schema.json#/$defs/digest\"\n          },\n          \"projection\": {\n            \"description\": \"The artifact's ecosystem, as the version's index says it, such as `file`, `npm`, `cargo` or `image`.\",\n            \"type\": \"string\",\n            \"minLength\": 1\n          },\n          \"address\": {\n            \"description\": \"Where the output is got, where its projection has an address: a file's `https` URL, or an image's reference on its registry; left out where the output is got through timber on a person's machine, as an npm or Cargo package is.\",\n            \"type\": \"string\",\n            \"pattern\": \"^\\\\S+$\"\n          }\n        }\n      }\n    },\n    \"link\": {\n      \"description\": \"The publish's signed link to its landing, whole; left out where the publish signed none, as one rebuilt from an index that carries none.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"digest\", \"envelope\"],\n      \"properties\": {\n        \"digest\": {\n          \"description\": \"The digest of the link's envelope.\",\n          \"$ref\": \"shared.schema.json#/$defs/digest\"\n        },\n        \"envelope\": {\n          \"description\": \"The link's envelope whole, as signed and attached beside the index.\",\n          \"$ref\": \"shared.schema.json#/$defs/envelope\"\n        }\n      }\n    },\n    \"at\": {\n      \"description\": \"When the version was published.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"lib\",\n      \"version\": \"0.2.0\",\n      \"tag\": \"lib-v0.2.0\",\n      \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n      \"branch\": \"main\",\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"store\": \"registry, registry.acme.example\",\n      \"notes\": {\n        \"last\": \"lib-v0.1.0\",\n        \"commits\": [\"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\"],\n        \"text\": \"## 0.2.0\\n\\n- The client retries a refused read.\\n\",\n        \"digest\": \"sha256:ab5aa97074c454a0632057e704220d9a6678fbf773a0a5806fc09b8173b07309\"\n      },\n      \"outputs\": [\n        {\n          \"name\": \"lib.tar.gz\",\n          \"digest\": \"sha256:0670952083bcbf8c27a02a8caf7f139a0ee7446df129e68c2ac739bbc9b6580f\",\n          \"projection\": \"file\",\n          \"address\": \"https://registry.acme.example/acme/app/lib/0.2.0/lib.tar.gz\"\n        },\n        {\n          \"name\": \"acme-lib\",\n          \"digest\": \"sha256:18903cba8e3542b1a9b4924e12789158a887194561a4fce68f4aa18267a0ea1d\",\n          \"projection\": \"npm\"\n        },\n        {\n          \"name\": \"lib-image\",\n          \"digest\": \"sha256:18f768e2fcac5095922c7bd4157ddfc02ef3242c1f5087ad2ff8b6fcdf979330\",\n          \"projection\": \"image\",\n          \"address\": \"registry.acme.example/acme/app/lib@sha256:18f768e2fcac5095922c7bd4157ddfc02ef3242c1f5087ad2ff8b6fcdf979330\"\n        }\n      ],\n      \"link\": {\n        \"digest\": \"sha256:aa88b95f37fb6a46d344ec0570bbf0aa6d4da5200992878b500cde7ae5b29d8a\",\n        \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaU5HUTVOamRoTXpBeE1URmlaakk1WmpCbFltRXdNV00wTkRoaU16YzFZekUyTWpsaU1tWmxaREF4WTJSbVkyTXpZV1ZrT1RGbU1XSTFOMlExWkdRMVpTSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMMmx1TFhSdmRHOHVhVzh2WVhSMFpYTjBZWFJwYjI0dmJHbHVheTkyTUM0eklpd2ljSEpsWkdsallYUmxJanA3SW01aGJXVWlPaUp3ZFdKc2FYTm9JaXdpY21Wd2IzTnBkRzl5ZVNJNkltaDBkSEJ6T2k4dloybDBhSFZpTG1OdmJTOWhZMjFsTDJGd2NDSXNJbU52YlhCdmJtVnVkQ0k2SW14cFlpSXNJbkpsZG1semFXOXVJam9pTkdZeVlUbGpNV1V3WWpka00yRTFaalpqT0dVNVpEQmhNV0l5WXpOa05HVTFaalpoTjJJNFl5SXNJbTFoZEdWeWFXRnNjeUk2VzExOWZRPT0iLCJwYXlsb2FkVHlwZSI6ImFwcGxpY2F0aW9uL3ZuZC5pbi10b3RvK2pzb24iLCJzaWduYXR1cmVzIjpbeyJrZXlpZCI6IlNIQTI1Njpla2k1MW8zeEQzTUZ2K2Q3dmtibjBWRjE2YXd3ellhazNqWEpZSXlqWk9zIiwic2lnIjoiTFMwdExTMUNSVWRKVGlCVFUwZ2dVMGxIVGtGVVZWSkZMUzB0TFMwS1ZURk9TVlV3YkVoQlFVRkJRVkZCUVVGRVRVRkJRVUZNWXpOT2IweFhWbXROYWxVeFRWUnJRVUZCUVdkelNtVjVRM1pLWmtKWWMyRjFVVUV4VlVJNVZpOVpOMmd5V1FwYVZrdGpSV0ZXYVhSTE9USTRRV2gzWjBGQlFVRk5aRWRzZEZsdFZubE1WMDV6V1Zkc2RFRkJRVUZCUVVGQlFVRmFlbUZIUlRGTlZFbEJRVUZDVkVGQlFVRkRNMDU2Q21GRE1XeGFSRWt4VGxSRk5VRkJRVUZSU1RKWlJsWnNWRlZQV1RSRVdEbHdkMEZFVVZWaVFYZFFjVWh4YzFGbE1DdFVhbmxTYTBVMk1HUm9hM1E1TDNKM1RrTmFRMllLYjFOa00wbHVZVXhXU0hZMGNrWnFWRTQyT0VkUlZYTjZZV1paZEVwaFpVRTRQUW90TFMwdExVVk9SQ0JUVTBnZ1UwbEhUa0ZVVlZKRkxTMHRMUzBLIiwic2lnbmVyIjoiY2kifV19\"\n      },\n      \"at\": \"2026-12-07T09:25:07Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"repository\",\n      \"version\": \"1.0.0\",\n      \"tag\": \"v1.0.0\",\n      \"revision\": \"77b0e3d9a1c2b3d4e5f6a7b8c9d0e1f2a3b4c5d6\",\n      \"branch\": \"main\",\n      \"index\": \"sha256:5c4b3a2f1e0d9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d9e8d7c6b5a4f\",\n      \"store\": \"layout, /srv/timber\",\n      \"notes\": null,\n      \"outputs\": [],\n      \"at\": \"2026-12-07T09:31:44Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"repository\",\n      \"version\": \"2.0.0\",\n      \"tag\": \"v2.0.0\",\n      \"revision\": \"9c1e3b5d7f9a1c3e5b7d9f1a3c5e7b9d1f3a5c7e\",\n      \"branch\": \"main\",\n      \"index\": \"sha256:1e3b5d7f9a1c3e5b7d9f1a3c5e7b9d1f3a5c7e9b1d3f5a7c9e1b3d5f7a9c1e3b\",\n      \"store\": \"layout, /srv/timber\",\n      \"notes\": {\n        \"last\": \"v1.0.0\",\n        \"commits\": [\"9c1e3b5d7f9a1c3e5b7d9f1a3c5e7b9d1f3a5c7e\"],\n        \"text\": \"## 2.0.0\\n\\n- The first command runs with no setup.\\n\",\n        \"cut\": true,\n        \"digest\": \"sha256:17082927a53dd35ae94c7f7c1b5cc198e4de82cee80907b4decf3535f1e0be59\"\n      },\n      \"outputs\": [],\n      \"at\": \"2026-12-20T09:12:30Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Refused",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A refusal\",\n  \"description\": \"An act was refused: a publish, a promotion, an apply or the record of a signed policy, with the refusing source's words verbatim, and the signed policy offered that it refuses, where it refuses one.\",\n  \"x-permission\": \"timber.refuse\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"repository\",\n    \"act\",\n    \"branch\",\n    \"revision\",\n    \"component\",\n    \"version\",\n    \"channel\",\n    \"installation\",\n    \"index\",\n    \"source\",\n    \"words\",\n    \"offer\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"act\": {\n      \"description\": \"The act refused: a publish, a promotion, an apply or the record of a signed policy.\",\n      \"type\": \"string\",\n      \"enum\": [\"publish\", \"promote\", \"apply\", \"policy\"]\n    },\n    \"branch\": {\n      \"description\": \"The branch the act was asked of, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision the act was of, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"component\": {\n      \"description\": \"The component the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"version\": {\n      \"description\": \"The version the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"channel\": {\n      \"description\": \"The channel the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"installation\": {\n      \"description\": \"The installation the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"index\": {\n      \"description\": \"The digest of the index the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"source\": {\n      \"description\": \"The source that refused.\",\n      \"$ref\": \"shared.schema.json#/$defs/source\"\n    },\n    \"words\": {\n      \"description\": \"The refusal as timber answered it, with the refusing source's own words verbatim.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"offer\": {\n      \"description\": \"The signed policy offered that the refusal answers, or null where it refuses no offer. It is an offer's id, as `offer` is written.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"at\": {\n      \"description\": \"When the act was refused.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"act\": \"policy\",\n      \"branch\": \"main\",\n      \"revision\": \"5e7a9c1b3d5f7a9c1e3b5d7f9a1c3e5b7d9f1a3c\",\n      \"component\": null,\n      \"version\": null,\n      \"channel\": null,\n      \"installation\": null,\n      \"index\": null,\n      \"source\": {\n        \"seam\": \"signer\",\n        \"profile\": \"ledger\"\n      },\n      \"words\": \"refused: the signed policy counts for no channel, since its signer is no counted approver; @release may sign this change\",\n      \"offer\": \"019b2a4c-6e80-7a12-8b34-5c6d7e8f9a0b\",\n      \"at\": \"2026-12-15T11:06:20Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"act\": \"promote\",\n      \"branch\": \"main\",\n      \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n      \"component\": \"lib\",\n      \"version\": \"0.2.0\",\n      \"channel\": \"stable\",\n      \"installation\": null,\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"source\": {\n        \"seam\": \"policy\",\n        \"profile\": \"file\"\n      },\n      \"words\": \"refused: the version 0.2.0 lacks the claim `test` that the channel stable requires\",\n      \"offer\": null,\n      \"at\": \"2026-12-07T09:41:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Reported",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A report\",\n  \"description\": \"An apply signed a report of what an installation runs: the report's claim whole, as signed, about the index it converged on.\",\n  \"x-permission\": \"timber.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"component\", \"installation\", \"channel\", \"index\", \"digest\", \"envelope\"],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"component\": {\n      \"$ref\": \"shared.schema.json#/$defs/component\"\n    },\n    \"installation\": {\n      \"$ref\": \"shared.schema.json#/$defs/installation\"\n    },\n    \"channel\": {\n      \"description\": \"The channel the installation follows.\",\n      \"$ref\": \"shared.schema.json#/$defs/channel\"\n    },\n    \"index\": {\n      \"description\": \"The digest of the index the report is about.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"digest\": {\n      \"description\": \"The digest of the report's envelope.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"envelope\": {\n      \"$ref\": \"shared.schema.json#/$defs/envelope\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"production\",\n      \"channel\": \"stable\",\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"digest\": \"sha256:839980ea6f37acd551dde3bfaeb440e1f5e1f1faf9c6c62a9022d319f64e1368\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaU5HUTVOamRoTXpBeE1URmlaakk1WmpCbFltRXdNV00wTkRoaU16YzFZekUyTWpsaU1tWmxaREF4WTJSbVkyTXpZV1ZrT1RGbU1XSTFOMlExWkdRMVpTSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjbVZ3YjNKMEwzWXhJaXdpY0hKbFpHbGpZWFJsSWpwN0luSmxjRzl6YVhSdmNua2lPaUpvZEhSd2N6b3ZMMmRwZEdoMVlpNWpiMjB2WVdOdFpTOWhjSEFpTENKamIyMXdiMjVsYm5RaU9pSnpjbllpTENKeVpYWnBjMmx2YmlJNklqUm1NbUU1WXpGbE1HSTNaRE5oTldZMll6aGxPV1F3WVRGaU1tTXpaRFJsTldZMllUZGlPR01pTENKcGJuTjBZV3hzWVhScGIyNGlPaUp3Y205a2RXTjBhVzl1SWl3aVkyaGhibTVsYkNJNkluTjBZV0pzWlNJc0luWmxjbk5wYjI0aU9pSXdMakl1TUNJc0ltbHVaR1Y0SWpvaWMyaGhNalUyT2pSa09UWTNZVE13TVRFeFltWXlPV1l3WldKaE1ERmpORFE0WWpNM05XTXhOakk1WWpKbVpXUXdNV05rWm1Oak0yRmxaRGt4WmpGaU5UZGtOV1JrTldVaUxDSmxlR1ZqZFhSdmNpSTZleUp1WVcxbElqb2lhRzl6ZENJc0ltTnZibVpwYm1Wa0lqcG1ZV3h6Wlgwc0ltRjBJam9pTWpBeU5pMHhNaTB3TjFReE1Eb3hNRG93TUZvaWZYMD0iLCJwYXlsb2FkVHlwZSI6ImFwcGxpY2F0aW9uL3ZuZC5pbi10b3RvK2pzb24iLCJzaWduYXR1cmVzIjpbeyJrZXlpZCI6IlNIQTI1Njpla2k1MW8zeEQzTUZ2K2Q3dmtibjBWRjE2YXd3ellhazNqWEpZSXlqWk9zIiwic2lnIjoiTFMwdExTMUNSVWRKVGlCVFUwZ2dVMGxIVGtGVVZWSkZMUzB0TFMwS1ZURk9TVlV3YkVoQlFVRkJRVkZCUVVGRVRVRkJRVUZNWXpOT2IweFhWbXROYWxVeFRWUnJRVUZCUVdkelNtVjVRM1pLWmtKWWMyRjFVVUV4VlVJNVZpOVpOMmd5V1FwYVZrdGpSV0ZXYVhSTE9USTRRV2gzWjBGQlFVRk5aRWRzZEZsdFZubE1WMDV6V1Zkc2RFRkJRVUZCUVVGQlFVRmFlbUZIUlRGTlZFbEJRVUZDVkVGQlFVRkRNMDU2Q21GRE1XeGFSRWt4VGxSRk5VRkJRVUZSUkNzMk9GUlhjVGxsUW1sRlYxWXlXRmxGZVdaeVpsVkVWMnhUTjNoWGNYcEhjakpTWlRScEx6SjZhVFJVY0VKRlJVTjFWazRLYm5wMVREWTFOMk50ZWpaNllrMXZlVGxQUkRsNWEyWjZTSGQ0UlZWb1RXYzBQUW90TFMwdExVVk9SQ0JUVTBnZ1UwbEhUa0ZVVlZKRkxTMHRMUzBLIiwic2lnbmVyIjoiZGVwbG95ZXIifV19\"\n    }\n  ]\n}\n",
        ),
        (
            "RunCarried",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A carried run\",\n  \"description\": \"timber on a host carried one signed run of sluice into this store, unchanged, so that timber's CI jobs read it here and check its signature with no store of sluice's: the repository, the commit that the run ran on, and the run's envelope whole, as its signer wrote it, with the envelope's digest. The run is an in-toto Test Result, and the checks that ran, their outcomes, the system and the signer stand inside the envelope alone, since nobody signed a copy beside it. timber carries a run that passed and one that failed, and the event says neither.\",\n  \"x-permission\": \"timber.carry\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"revision\", \"digest\", \"envelope\"],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"revision\": {\n      \"description\": \"The commit that the run ran on, the combination that its Test Result's `configuration` names: for a landing's result the commit that the landing tested, and for a check that ran later the landed revision.\",\n      \"$ref\": \"shared.schema.json#/$defs/commit\"\n    },\n    \"digest\": {\n      \"description\": \"The SHA-256 of the bytes that `envelope` holds, by which a host finds a run that another host carried, and a move names a run that it counted.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"envelope\": {\n      \"$ref\": \"shared.schema.json#/$defs/envelope\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/cli\",\n      \"revision\": \"4f1c9ae2b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c9\",\n      \"digest\": \"sha256:64a7123062f16e2e993baa084e26dacee168c8ce06af29126977d66f9b0f3021\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKdVlXMWxJam9pWTJ4cE9uUmxjM1F0WlRKbFFHRmhjbU5vTmpRdFpHRnlkMmx1SWl3aVpHbG5aWE4wSWpwN0luTm9ZVEkxTmlJNklqWXlNbVZrWlRrMk9XWmhaVFl3TURVeU4yUXhZekJoWW1JNE1UZGtOalV5Wkdaak1qRm1OekU1WVdZeVlqZzJNalUwTTJOa05qTmlOVGM1WTJZeVltTWlmWDFkTENKd2NtVmthV05oZEdWVWVYQmxJam9pYUhSMGNITTZMeTlwYmkxMGIzUnZMbWx2TDJGMGRHVnpkR0YwYVc5dUwzUmxjM1F0Y21WemRXeDBMM1l3TGpFaUxDSndjbVZrYVdOaGRHVWlPbnNpY21WemRXeDBJam9pVUVGVFUwVkVJaXdpWTI5dVptbG5kWEpoZEdsdmJpSTZXM3NpYm1GdFpTSTZJbU52YldKcGJtRjBhVzl1SWl3aVpHbG5aWE4wSWpwN0ltZHBkRU52YlcxcGRDSTZJalJtTVdNNVlXVXlZamRrTTJFMVpqWmpPR1U1WkRCaE1XSXlZek5rTkdVMVpqWmhOMkk0WXpraWZYMHNleUp1WVcxbElqb2laWGhsWTNWMGIzSWlMQ0poYm01dmRHRjBhVzl1Y3lJNmV5SmxlR1ZqZFhSdmNpSTZJbkJ5YjJObGMzTWlMQ0pqYjI1bWFXNWxaQ0k2Wm1Gc2MyVXNJbk41YzNSbGJTSTZJbUZoY21Ob05qUXRaR0Z5ZDJsdUlpd2lZbkpoYm1Ob0lqb2liV0ZwYmlJc0ltRjBJam9pTWpBeU5pMHhNaTB5TWxRd09UbzBNVG93TjFvaWZYMWRMQ0p3WVhOelpXUlVaWE4wY3lJNld5SmpiR2s2ZEdWemRDMWxNbVZBWVdGeVkyZzJOQzFrWVhKM2FXNGlYU3dpWm1GcGJHVmtWR1Z6ZEhNaU9sdGRmWDA9IiwicGF5bG9hZFR5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIiwic2lnbmF0dXJlcyI6W3sia2V5aWQiOiJTSEEyNTY6ZWtpNTFvM3hEM01GditkN3ZrYm4wVkYxNmF3d3pZYWszalhKWUl5alpPcyIsInNpZyI6IkxTMHRMUzFDUlVkSlRpQlRVMGdnVTBsSFRrRlVWVkpGTFMwdExTMEtWVEZPU1ZVd2JFaEJRVUZCUVZGQlFVRkVUVUZCUVVGTVl6Tk9iMHhYVm10TmFsVXhUVlJyUVVGQlFXZHpTbVY1UTNaS1prSlljMkYxVVVFeFZVSTVWaTlaTjJneVdRcGFWa3RqUldGV2FYUkxPVEk0UVdoM1owRkJRVUZMWXpKNE1XRlhUbXhNV0VveFltZEJRVUZCUVVGQlFVRkhZekpvYUU1VVJYbEJRVUZCVlhkQlFVRkJkSHBqTW1kMENscFhVWGxPVkZWNFQxRkJRVUZGUTFvd2FVNUljVWRDVTI4dldUQnljVWRrWldOSmJFTktXWGRFZDB4RGRteE1TR0phYmpST2FIWTVTRU14VGtnNVNGVm9TRWc0TVRFS1ZXdHBiMGczWVV4UVpFTklVVWs0TUVGTWRtODJTa053Ums1WWVqaEVDaTB0TFMwdFJVNUVJRk5UU0NCVFNVZE9RVlJWVWtVdExTMHRMUW89Iiwic2lnbmVyIjoiZm9yZ2UifV19\"\n    },\n    {\n      \"repository\": \"acme/cli\",\n      \"revision\": \"b8e2d4f6a1c3957e0d2b4c6a8f1e3d5b7c9a0e2f\",\n      \"digest\": \"sha256:c956ddb98f440084d72eb6ad14dac89ed130cd55fee4a40c4b4887e6b25d564d\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKdVlXMWxJam9pWTJ4cE9tSjFhV3hrUUhnNE5sODJOQzFzYVc1MWVDSXNJbVJwWjJWemRDSTZleUp6YUdFeU5UWWlPaUkwT1dRNU1qTmtZV1V5TVROaFltSXdNV1JrWTJVM05UazBPREJoWmpZd1l6Wm1NRFl5TXpJM1pEVmlZak5oTnpSa1pEZGlaREEzTW1GbE5ESTNaV0UzSW4xOUxIc2libUZ0WlNJNkltTnNhVHAwWlhOMFFIZzRObDgyTkMxc2FXNTFlQ0lzSW1ScFoyVnpkQ0k2ZXlKemFHRXlOVFlpT2lKaU1tSmlaVGM0TlRnNVlqRTRPRFk1Tm1FellUWTNPR1pqWTJJME9UYzVZelZrTjJNMllXSXdOemc1TWpFMFlUUXhaalZsTmpFeFpqZGpPVGN4WlRrMUluMTlYU3dpY0hKbFpHbGpZWFJsVkhsd1pTSTZJbWgwZEhCek9pOHZhVzR0ZEc5MGJ5NXBieTloZEhSbGMzUmhkR2x2Ymk5MFpYTjBMWEpsYzNWc2RDOTJNQzR4SWl3aWNISmxaR2xqWVhSbElqcDdJbkpsYzNWc2RDSTZJbEJCVTFORlJDSXNJbU52Ym1acFozVnlZWFJwYjI0aU9sdDdJbTVoYldVaU9pSmpiMjFpYVc1aGRHbHZiaUlzSW1ScFoyVnpkQ0k2ZXlKbmFYUkRiMjF0YVhRaU9pSmlPR1V5WkRSbU5tRXhZek01TlRkbE1HUXlZalJqTm1FNFpqRmxNMlExWWpkak9XRXdaVEptSW4xOUxIc2libUZ0WlNJNkltVjRaV04xZEc5eUlpd2lZVzV1YjNSaGRHbHZibk1pT25zaVpYaGxZM1YwYjNJaU9pSndjbTlqWlhOeklpd2lZMjl1Wm1sdVpXUWlPbVpoYkhObExDSnplWE4wWlcwaU9pSjRPRFpmTmpRdGJHbHVkWGdpTENKaWNtRnVZMmdpT2lKdFlXbHVJaXdpWVhRaU9pSXlNREkyTFRFeUxUSXlWREE1T2pReE9qQTNXaUo5ZlYwc0luQmhjM05sWkZSbGMzUnpJanBiSW1Oc2FUcGlkV2xzWkVCNE9EWmZOalF0YkdsdWRYZ2lMQ0pqYkdrNmRHVnpkRUI0T0RaZk5qUXRiR2x1ZFhnaVhTd2labUZwYkdWa1ZHVnpkSE1pT2x0ZGZYMD0iLCJwYXlsb2FkVHlwZSI6ImFwcGxpY2F0aW9uL3ZuZC5pbi10b3RvK2pzb24iLCJzaWduYXR1cmVzIjpbeyJrZXlpZCI6IiIsInNpZyI6IkxTMHRMUzFDUlVkSlRpQlRVMGdnVTBsSFRrRlVWVkpGTFMwdExTMEtWVEZPU1ZVd2JFaEJRVUZCUVZGQlFVRkVUVUZCUVVGTVl6Tk9iMHhYVm10TmFsVXhUVlJyUVVGQlFXZHpTbVY1UTNaS1prSlljMkYxVVVFeFZVSTVWaTlaTjJneVdRcGFWa3RqUldGV2FYUkxPVEk0UVdoM1owRkJRVUZMWXpKNE1XRlhUbXhNV0VveFltZEJRVUZCUVVGQlFVRkhZekpvYUU1VVJYbEJRVUZCVlhkQlFVRkJkSHBqTW1kMENscFhVWGxPVkZWNFQxRkJRVUZGUkRkMlVsQklVM2hrUVZjelFWUjJZVzV4WlU5Q01Vd3phVXQ2Y0UxTFRHTjRlV1JZU1ZwNmQyUnZORk5KT0VvcmNESnlMMHhoYTNZS2FHUTRhRVZrVlVzNGNqZFlUbFpZT1dWc1RtNDVXRGR4UnpCVFQwMUtDaTB0TFMwdFJVNUVJRk5UU0NCVFNVZE9RVlJWVWtVdExTMHRMUW89Iiwic2lnbmVyIjoicG9vbCIsIm1hdGVyaWFsIjp7ImNlcnRpZmljYXRlIjp7InJhd0J5dGVzIjoiWVc0Z1pYaGhiWEJzWlNCalpYSjBhV1pwWTJGMFpRPT0ifSwidGltZXN0YW1wVmVyaWZpY2F0aW9uRGF0YSI6eyJyZmMzMTYxVGltZXN0YW1wcyI6W3sic2lnbmVkVGltZXN0YW1wIjoiWVc0Z1pYaGhiWEJzWlNCMGFXMWxjM1JoYlhBPSJ9XX19fV19\"\n    }\n  ]\n}\n",
        ),
        (
            "SignedPolicyOffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A signed policy offered\",\n  \"description\": \"A member offered their signature of a change of approvers that waits, for timber to hold or refuse: timber's `policy_change` statement over a landed revision, as the policy gave it, and the `sshsig` that the member's key made over its DSSE encoding. It names no member: timber reads who signed from the key, through the account's ledger.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"id\", \"repository\", \"branch\", \"revision\", \"statement\", \"signature\", \"at\"],\n  \"properties\": {\n    \"id\": {\n      \"description\": \"The offer's id, which timber's hold or refusal of it names.\",\n      \"$ref\": \"shared.schema.json#/$defs/offer\"\n    },\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The branch that landed the revision.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision whose policy the statement is about.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"statement\": {\n      \"description\": \"The bytes of the statement signed, byte for byte as the policy gave them, as base64.\",\n      \"$ref\": \"shared.schema.json#/$defs/base64\"\n    },\n    \"signature\": {\n      \"description\": \"The member's signature, made with their key itself: an `sshsig` in `timber-claim` over the DSSE encoding of the payload type `application/vnd.in-toto+json` and the statement.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the signature was offered.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"id\": \"019b2a4c-6e80-7a12-8b34-5c6d7e8f9a0b\",\n      \"repository\": \"acme/app\",\n      \"branch\": \"main\",\n      \"revision\": \"5e7a9c1b3d5f7a9c1e3b5d7f9a1c3e5b7d9f1a3c\",\n      \"statement\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJzdWJqZWN0IjpbeyJkaWdlc3QiOnsic2hhMjU2IjoiNjBjMDA4MzdmMzExYjQxNDc4YTNiYWM5MjUzYTRiN2QzYzFjMTAyZjA1MjkwNmIxZDBkZDA1MzJiMjIxYjU1NCJ9fV0sInByZWRpY2F0ZVR5cGUiOiJodHRwczovL3RpbWJlci5kZXYvY2xhaW0vcG9saWN5X2NoYW5nZS92MSIsInByZWRpY2F0ZSI6eyJyZXBvc2l0b3J5IjoiaHR0cHM6Ly9naXRodWIuY29tL2FjbWUvYXBwIiwicmV2aXNpb24iOiI1ZTdhOWMxYjNkNWY3YTljMWUzYjVkN2Y5YTFjM2U1YjdkOWYxYTNjIiwicm9vdHMiOlt7Im5hbWUiOiJhY21lIiwicGF0aCI6Ii5jb25maWcvdGltYmVyL3Jvb3RzL2FjbWUuanNvbiIsImRpZ2VzdCI6InNoYTI1NjphMjU5Y2E5NTc2ZTQ2NTkwNjllOTM1Mzk2ZWNhYzkwMjFkMGYzODI4YjA3OTEyNjc5NWJhMzYyYWFiY2NjYjM3In1dfX0=\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgsJeyCvJfBXsauQA1UB9V/Y7h2Y\\nZVKcEaVitK928AhwgAAAAMdGltYmVyLWNsYWltAAAAAAAAAAZzaGE1MTIAAABTAAAAC3Nz\\naC1lZDI1NTE5AAAAQECJbNtw57oVSjji3At0lPLXLhpA9wIhDWL28NDafwUnVLfDlz0voK\\n/7jV6blovman/NA4NP2xfodXbhgob+ng4=\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-15T11:05:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
