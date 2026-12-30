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
///A run of an installation's apply ended under the start that it names, with timber's answer. An end counts only for the run whose begin counts, and only before that start lapsed. A converged run pushes its report, `v1.Reported`, and its end together, the report first. A refused one pushes its `v1.Refused` too, beside its end. An event whose installation is another than its start's counts for nothing.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ApplyFinished")]
pub struct ApplyFinished {
    ///timber's answer, by the tag `type`: `converged`, the installation runs the index; `refused`, its apply was refused; `unreadable`, a source could not be read; or `absent`, a source lacks what the apply needs.
    pub answer: ApplyFinishedAnswer,
    ///When the run ended.
    pub at: ::std::string::String,
    pub component: Component,
    pub installation: Installation,
    pub repository: Repository,
    ///The run, by its id, as its begin has it.
    pub run: Run,
    ///The start that the run ran, by its id: the one start that this end ends.
    pub start: Start,
}
///timber's answer, by the tag `type`: `converged`, the installation runs the index; `refused`, its apply was refused; `unreadable`, a source could not be read; or `absent`, a source lacks what the apply needs.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum ApplyFinishedAnswer {
    #[serde(rename = "converged")]
    Converged {
        ///The digest of the index that the run put there.
        index: Digest,
    },
    #[serde(rename = "refused")]
    Refused {
        ///The source that refused.
        source: Source,
        ///That source's own words, verbatim.
        words: ::std::string::String,
    },
    #[serde(rename = "unreadable")]
    Unreadable {
        ///The source that could not be read.
        source: Source,
        ///That source's own words, verbatim.
        words: ::std::string::String,
    },
    #[serde(rename = "absent")]
    Absent {
        ///The source that lacks it.
        source: Source,
        ///That source's own words, verbatim.
        words: ::std::string::String,
    },
}
///A run of an installation's apply began, before it changed anything, under the start that it names. By `run` the run finds its own begin in the store's order, and applies only where that one counts. A begin counts where its start counts and is out, and no other run holds a start of the installation, or, where it follows a pattern, of the installation and the start's channel. So of two runs under one start the first counts, and the other changes nothing and writes no end. An event whose installation is another than its start's counts for nothing.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ApplyJobStarted")]
pub struct ApplyJobStarted {
    ///When the run began, before it changed anything.
    pub at: ::std::string::String,
    pub component: Component,
    pub installation: Installation,
    pub repository: Repository,
    ///The run, by the id that it makes.
    pub run: Run,
    ///The start that the run runs, by its id.
    pub start: Start,
}
///A person asked to try an installation's apply again. The store takes an ask that names a member from that member alone. It counts only where its start is the newest that counts of the installation, or, where it follows a pattern, of the installation and the start's channel, and lapsed or ended, whatever its answer was. So a person can also put back a version that somebody changed by hand at its target. A second ask for the same start counts for nothing. It isn't signed: it moves no channel, and timber checks the version's approval again at the run that it leads to. An event whose installation is another than its start's counts for nothing.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ApplyRetryRequested")]
pub struct ApplyRetryRequested {
    ///When they asked.
    pub at: ::std::string::String,
    pub component: Component,
    ///The ask's id, which the new start's `asked` names: a UUID version 7, hyphenated and in lower case, which the ask's writer makes before it pushes.
    pub id: ::std::string::String,
    pub installation: Installation,
    ///The member who asked, by their id, or null where they asked at a computer with `timber apply --again`.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub member: ::std::option::Option<::std::string::String>,
    pub repository: Repository,
    ///The start to try again, by its id.
    pub start: Start,
}
///An apply of an installation was started by timber's rule of when, by the cloud or by timber's command line: the index it converges the installation on, its try and when the try's wait ends, its id, the start that it replaces, and a person's ask where it carries one.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ApplyStarted")]
pub struct ApplyStarted {
    ///A person's ask to try again that this start carries, by its id, or null where it carries none: a UUID version 7, hyphenated and in lower case.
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
    ///The start's try: 1 for the first start on a move, a new fact or an ask, and one more than the start that it follows where that one lapsed or ended unreadable.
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
///A start lapsed: no run began by the end of its wait, or its run had not ended one hour after the store's object took the run's begin. The cloud's object writes it by its own clock, and nobody else on a drive with a cloud. With no cloud, the computer does. It counts only while its start is out. An event whose installation is another than its start's counts for nothing.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ApplyTimedOut")]
pub struct ApplyTimedOut {
    ///When the start lapsed, by the clock of the one that writes it.
    pub at: ::std::string::String,
    pub component: Component,
    pub installation: Installation,
    pub repository: Repository,
    ///The run whose begin counts, by its id, or null where none began. It is a run's id, as `run` is written.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub run: ::std::option::Option<::std::string::String>,
    ///The start that lapsed, by its id.
    pub start: Start,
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
///The policy a landed revision declares, recorded by its publish where it differs from the repository's newest, in the policy file's own keys: what runs the repository's publish, where the policy says it; each installation with the channel it follows, what runs its apply, its address where the policy gives one and its rules for agents' acts, and each channel in force with the channel it promotes from, the installations it comes after, the installations its followers see and its gate: its promotion policy, the claims a move into it requires, among them a check, which a signed run at the version's own revision meets, where a verdict is a claim of a provenance, a test of a suite on an installation and a report of an installation that soaks for its soak time, and its approvers; and, where the policy of a channel or an installation differs from the one that counts for it, each change that waits for an approver's signature and timber's statement that an approver signs.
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
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub publish: ::std::option::Option<DeclaredPublish>,
    pub repository: Repository,
    ///The landed revision that declares the policy.
    pub revision: Revision,
    ///The bytes of timber's `policy_change` statement over the revision, the in-toto statement that an approver signs, as timber writes it, as base64: one for the policy, since one revision gives one statement; written with `waits`. timber does not write it yet, so its absence says nothing.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub statement: ::std::option::Option<Base64>,
    ///Each change of the policy that waits for an approver's signature: one for each channel and each installation whose lines differ from those of the policy that counts for it, the channels first and then the installations, each in the order the policy answers them. What only forbids counts as it lands, so it is none, and neither is a changed component, output or path. timber does not write it yet, so its absence says nothing.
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
///The repository's publish, the policy file's `[publish]` as it writes it: one for the repository, for main and for each branch that a channel's pattern names; left out where the policy has no `[publish]`, and timber then starts none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeclaredPublish {
    pub runs: DeclaredPublishRuns,
}
///How the publish is run and by what, in the forms that an installation's `runs` has for its apply: a table whose key says how, exactly one of `ci`, `kind` and `schedule`, and whose value says by what, a plain name that a profile answers to, which the policy file's reader holds it to. It has no `preview`, since a preview publishes nothing.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeclaredPublishRuns {
    ///The repository's CI, by its service, such as `github-actions`, or a build in the team's own account, such as `codebuild`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ci: ::std::option::Option<::std::string::String>,
    ///The kind that a host of the drive that can take it runs, such as `timber/publish`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kind: ::std::option::Option<::std::string::String>,
    ///The scheduler that runs the publish on its own clock, such as `launchd`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub schedule: ::std::option::Option<::std::string::String>,
}
///`DeclaredWaitsItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeclaredWaitsItem {
    ///Each line of the policy that waits for the channel or the installation. A line that several use, such as a signer, stands in the change of each that uses it, since each has its own approver.
    pub changes: ::std::vec::Vec<DeclaredWaitsItemChangesItem>,
    ///The channel whose lines wait; left out where the change is of an installation. A change names exactly one of `channel` and `installation`, and a reader refuses the policy otherwise.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub channel: ::std::option::Option<Channel>,
    pub component: Component,
    ///The revision whose policy counts for the channel or the installation, the one an approver's signature moves it from.
    pub counted: Revision,
    ///The installation whose lines wait; left out where the change is of a channel.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub installation: ::std::option::Option<Installation>,
    ///Who may sign the change: the counted policy's approvers of the channel. For an installation that stands in the counted policy, its approvers of the channel that the installation follows there, never of the channel that the landed policy points it at; for a new one, those of the channel that it follows in the landed policy. In the order the policy names them; empty where it names none, so that each member that may claim a promotion may sign.
    pub may_sign: ::std::vec::Vec<Team>,
}
///`DeclaredWaitsItemChangesItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeclaredWaitsItemChangesItem {
    ///The counted policy's value of the key, the file's own value as JSON, a list or a table whole; for a file that the policy names, the file's digest. Left out where the key is new, and never null. A line gives at least one of `from` and `to`, and a reader refuses the policy where it gives neither, or either as null.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub from: ::std::option::Option<::serde_json::Value>,
    ///Where the line stands in the policy file, from its top, one name an entry, as the file writes them: the deepest key whose value differs. A table that is new or gone is one line, whole.
    pub key: ::std::vec::Vec<::std::string::String>,
    ///The landed policy's value of the key, written as `from` is; left out where the key is gone, and never null.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub to: ::std::option::Option<::serde_json::Value>,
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
///A signed record's envelope whole, as signed: the base64 of the bytes of a DSSE envelope's JSON, whose SHA-256 is its digest. Each signature in it carries `sig` and timber's `signer`, with `keyid` where a key signed, and with timber's `material` where Sigstore's verification material proves the signature. A key's envelope and a workflow's have this one form.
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
///timber held a member's signed policy at a landed revision: the claim whole, in the envelope timber wrote for it, about the policy file's digest, naming each root file with its digest; the offer it holds, or none where the member signed with timber's own command; each channel whose counted policy it moves, and each installation whose counted policy it moves.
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
    ///Each installation whose counted policy the signed policy moves, in the order the policy answers them; empty where it moves none. For an installation that stands in the counted policy, the signer is an approver of the channel that it follows there, never of the channel that the landed policy points it at. For a new one, the signer is an approver of the channel that it follows in the landed policy.
    pub installations: ::std::vec::Vec<PolicySignedInstallationsItem>,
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
///`PolicySignedInstallationsItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PolicySignedInstallationsItem {
    pub component: Component,
    pub installation: Installation,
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
    ///The digest of the whole notes as rendered, cut here or not and with no stand-in: of the notes' artifact, as the version's index names it. So a text that holds a stand-in, or that was cut, has another digest.
    pub digest: Digest,
    ///The last release tag, as the history spells it, or null where there is none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub last: ::std::option::Option<::std::string::String>,
    ///The notes, as timber rendered them at the offer, with a stand-in for each path of a person's computer, `<path>` or `<home>`, and for each secret, `<secret>`, that they name: whole where they then hold at most 65,536 characters, counted as UTF-16 code units, and otherwise their first part, as many whole lines as fit, cut after a line's end and never inside a line. It is empty only where `cut` is true and the first line alone is longer than that.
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
///A run of an installation's apply, by its id: a UUID version 7, hyphenated and in lower case, which the run makes before it pushes its begin.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Run(pub ::std::string::String);
impl ::std::ops::Deref for Run {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Run> for ::std::string::String {
    fn from(value: Run) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Run {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///timber on a host carried one signed run of checks into this store, unchanged, so that timber's CI jobs read it here and check its signature with no other store: the repository, the commit that the run ran on, and the run's envelope whole, as its signer wrote it, with the envelope's digest. The run is an in-toto Test Result, and the checks that ran, their outcomes, the system and the signer stand inside the envelope alone, since nobody signed a copy beside it. timber carries a run that passed and one that failed, and the event says neither.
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
///A member offered their signature of a change of the policy that waits, for timber to hold or refuse: timber's `policy_change` statement over a landed revision, as the policy gave it, and the `sshsig` that the member's key made over its DSSE encoding. It names no member: timber reads who signed from the key, through the account's ledger.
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
impl ::livestore_schema::SchemaType for ApplyFinishedAnswer {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("converged")),
                ("index", <Digest as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("refused")),
                ("source", <Source as ::livestore_schema::SchemaType>::schema()),
                (
                    "words",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("unreadable")),
                ("source", <Source as ::livestore_schema::SchemaType>::schema()),
                (
                    "words",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("absent")),
                ("source", <Source as ::livestore_schema::SchemaType>::schema()),
                (
                    "words",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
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
impl ::livestore_schema::SchemaType for DeclaredPublish {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("runs", <DeclaredPublishRuns as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredPublishRuns {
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
                "changes",
                <::std::vec::Vec<
                    DeclaredWaitsItemChangesItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "channel",
                <::std::option::Option<
                    Channel,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("component", <Component as ::livestore_schema::SchemaType>::schema()),
            ("counted", <Revision as ::livestore_schema::SchemaType>::schema()),
            (
                "installation",
                <::std::option::Option<
                    Installation,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "may_sign",
                <::std::vec::Vec<Team> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredWaitsItemChangesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "from",
                <::std::option::Option<
                    ::serde_json::Value,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "key",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "to",
                <::std::option::Option<
                    ::serde_json::Value,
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
impl ::livestore_schema::SchemaType for PolicySignedInstallationsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("component", <Component as ::livestore_schema::SchemaType>::schema()),
            ("installation", <Installation as ::livestore_schema::SchemaType>::schema()),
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
impl ::livestore_schema::SchemaType for Run {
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
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What timber's events share: the repository each names, a component, a version, a commit as git names it and one by its full id, a digest, a channel, an installation, a required claim's signers, a soak's time, a team that approves, the longest access that an approver's yes may grant, a signed record's envelope, the source that answered, a signed policy offered by its id, a start by its id, a run by its id, the bytes of a statement as base64, and a member's armored `sshsig`.\",\n  \"$defs\": {\n    \"repository\": {\n      \"description\": \"The repository, as timber names it: the owner and the name of its landing's remote, lowercased, `<owner>/<name>`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^/A-Z]+/[^/A-Z]+$\"\n    },\n    \"component\": {\n      \"description\": \"The component a version belongs to: the one its repository declares, or `repository` for a repository's one undeclared component.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"version\": {\n      \"description\": \"A version of a component, as timber derived it from the history.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"A commit, as git names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"commit\": {\n      \"description\": \"A commit, by its full id: 40 or 64 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"digest\": {\n      \"description\": \"A digest, `sha256:` and 64 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"channel\": {\n      \"description\": \"A channel, by its name under its component.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"installation\": {\n      \"description\": \"An installation, by the name its policy declares.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"signers\": {\n      \"description\": \"The signers that may make the claim, by the names the policy gives them; empty where none may.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"string\",\n        \"minLength\": 1\n      }\n    },\n    \"soak_time\": {\n      \"description\": \"A soak's time, as the policy writes `soak_time`: a whole number from 1 and `s`, `m`, `h`, `d` or `w`, for seconds, minutes, hours, days or weeks, the time its installation runs the version, or a later one, with no failed apply and no move back.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[1-9][0-9]*[smhdw]$\"\n    },\n    \"team\": {\n      \"description\": \"A team of the account, written `@<name>`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^@[^@\\\\s]+$\"\n    },\n    \"access\": {\n      \"description\": \"The longest temporary access that an approver's yes may grant: a whole number from 1 and `s`, `m` or `h`, for seconds, minutes or hours. The policy file's reader refuses more than one hour, and so does the drive.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[1-9][0-9]*[smh]$\"\n    },\n    \"envelope\": {\n      \"description\": \"A signed record's envelope whole, as signed: the base64 of the bytes of a DSSE envelope's JSON, whose SHA-256 is its digest. Each signature in it carries `sig` and timber's `signer`, with `keyid` where a key signed, and with timber's `material` where Sigstore's verification material proves the signature. A key's envelope and a workflow's have this one form.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n    },\n    \"source\": {\n      \"description\": \"The seam and the profile bound to it that answered, or the history, the trust domain or the host where no seam did.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"seam\", \"profile\"],\n      \"properties\": {\n        \"seam\": {\n          \"description\": \"The seam, among them `drive_store`, the drive's store of timber's events; or `domain`, the trust domain, `history` or `host`.\",\n          \"type\": \"string\",\n          \"enum\": [\n            \"store\",\n            \"build\",\n            \"landing\",\n            \"signer\",\n            \"policy\",\n            \"projection\",\n            \"target\",\n            \"drive_store\",\n            \"domain\",\n            \"history\",\n            \"host\"\n          ]\n        },\n        \"profile\": {\n          \"description\": \"The profile bound to the seam, in the words its source names it by.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"offer\": {\n      \"description\": \"A signed policy offered, by its id: a UUID version 7, hyphenated and in lower case, which the page or timber's command line makes when it offers the signature.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"start\": {\n      \"description\": \"A start of an installation's apply, by its id: a UUID version 7, hyphenated and in lower case, which the start's writer makes before it pushes.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"run\": {\n      \"description\": \"A run of an installation's apply, by its id: a UUID version 7, hyphenated and in lower case, which the run makes before it pushes its begin.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"base64\": {\n      \"description\": \"Bytes as base64, as RFC 4648 writes it, with its padding.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n    },\n    \"sshsig\": {\n      \"description\": \"A member's signature: an armored `sshsig`, as `ssh-keygen -Y sign` writes it, each line of base64 at most 76 characters, at most 4,096 characters in all.\",\n      \"type\": \"string\",\n      \"maxLength\": 4096,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n(?:[A-Za-z0-9+/=]{1,76}\\n)+-----END SSH SIGNATURE-----\\n?$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "ApplyFinished",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A run's end\",\n  \"description\": \"A run of an installation's apply ended under the start that it names, with timber's answer. An end counts only for the run whose begin counts, and only before that start lapsed. A converged run pushes its report, `v1.Reported`, and its end together, the report first. A refused one pushes its `v1.Refused` too, beside its end. An event whose installation is another than its start's counts for nothing.\",\n  \"x-permission\": \"timber.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"component\", \"installation\", \"start\", \"run\", \"answer\", \"at\"],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" },\n    \"component\": { \"$ref\": \"shared.schema.json#/$defs/component\" },\n    \"installation\": { \"$ref\": \"shared.schema.json#/$defs/installation\" },\n    \"start\": {\n      \"description\": \"The start that the run ran, by its id: the one start that this end ends.\",\n      \"$ref\": \"shared.schema.json#/$defs/start\"\n    },\n    \"run\": {\n      \"description\": \"The run, by its id, as its begin has it.\",\n      \"$ref\": \"shared.schema.json#/$defs/run\"\n    },\n    \"answer\": {\n      \"description\": \"timber's answer, by the tag `type`: `converged`, the installation runs the index; `refused`, its apply was refused; `unreadable`, a source could not be read; or `absent`, a source lacks what the apply needs.\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"index\"],\n          \"properties\": {\n            \"type\": { \"const\": \"converged\" },\n            \"index\": {\n              \"description\": \"The digest of the index that the run put there.\",\n              \"$ref\": \"shared.schema.json#/$defs/digest\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"source\", \"words\"],\n          \"properties\": {\n            \"type\": { \"const\": \"refused\" },\n            \"source\": {\n              \"description\": \"The source that refused.\",\n              \"$ref\": \"shared.schema.json#/$defs/source\"\n            },\n            \"words\": {\n              \"description\": \"That source's own words, verbatim.\",\n              \"type\": \"string\",\n              \"minLength\": 1\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"source\", \"words\"],\n          \"properties\": {\n            \"type\": { \"const\": \"unreadable\" },\n            \"source\": {\n              \"description\": \"The source that could not be read.\",\n              \"$ref\": \"shared.schema.json#/$defs/source\"\n            },\n            \"words\": {\n              \"description\": \"That source's own words, verbatim.\",\n              \"type\": \"string\",\n              \"minLength\": 1\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"source\", \"words\"],\n          \"properties\": {\n            \"type\": { \"const\": \"absent\" },\n            \"source\": {\n              \"description\": \"The source that lacks it.\",\n              \"$ref\": \"shared.schema.json#/$defs/source\"\n            },\n            \"words\": {\n              \"description\": \"That source's own words, verbatim.\",\n              \"type\": \"string\",\n              \"minLength\": 1\n            }\n          }\n        }\n      ]\n    },\n    \"at\": { \"description\": \"When the run ended.\", \"type\": \"string\", \"format\": \"date-time\" }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"start\": \"019b3e2b-1e40-7f22-9b33-4c5d6e7f8091\",\n      \"run\": \"019b3e2b-5a80-7a53-9d64-7f8091a2b3c4\",\n      \"answer\": {\n        \"type\": \"converged\",\n        \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\"\n      },\n      \"at\": \"2026-12-07T09:51:00Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"start\": \"019b3e2b-1e40-7f22-9b33-4c5d6e7f8091\",\n      \"run\": \"019b3e2b-5a80-7a53-9d64-7f8091a2b3c4\",\n      \"answer\": {\n        \"type\": \"refused\",\n        \"source\": { \"seam\": \"policy\", \"profile\": \"file\" },\n        \"words\": \"refused: the artifact lacks the claim `acceptance` its policy requires\"\n      },\n      \"at\": \"2026-12-07T09:51:00Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"start\": \"019b3e2a-5c00-7d10-8a21-3b4c5d6e7f80\",\n      \"run\": \"019b3e2a-9c40-7b31-8c42-5d6e7f8091a2\",\n      \"answer\": {\n        \"type\": \"unreadable\",\n        \"source\": { \"seam\": \"target\", \"profile\": \"cloudflare_workers\" },\n        \"words\": \"could not read the installation: the target did not answer\"\n      },\n      \"at\": \"2026-12-07T09:33:00Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"start\": \"019b3e2b-1e40-7f22-9b33-4c5d6e7f8091\",\n      \"run\": \"019b3e2b-5a80-7a53-9d64-7f8091a2b3c4\",\n      \"answer\": {\n        \"type\": \"absent\",\n        \"source\": { \"seam\": \"policy\", \"profile\": \"file\" },\n        \"words\": \"absent: the policy declares no installation `staging`\"\n      },\n      \"at\": \"2026-12-07T09:51:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ApplyJobStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A run's begin\",\n  \"description\": \"A run of an installation's apply began, before it changed anything, under the start that it names. By `run` the run finds its own begin in the store's order, and applies only where that one counts. A begin counts where its start counts and is out, and no other run holds a start of the installation, or, where it follows a pattern, of the installation and the start's channel. So of two runs under one start the first counts, and the other changes nothing and writes no end. An event whose installation is another than its start's counts for nothing.\",\n  \"x-permission\": \"timber.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"component\", \"installation\", \"start\", \"run\", \"at\"],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" },\n    \"component\": { \"$ref\": \"shared.schema.json#/$defs/component\" },\n    \"installation\": { \"$ref\": \"shared.schema.json#/$defs/installation\" },\n    \"start\": {\n      \"description\": \"The start that the run runs, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/start\"\n    },\n    \"run\": {\n      \"description\": \"The run, by the id that it makes.\",\n      \"$ref\": \"shared.schema.json#/$defs/run\"\n    },\n    \"at\": {\n      \"description\": \"When the run began, before it changed anything.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"start\": \"019b3e2b-1e40-7f22-9b33-4c5d6e7f8091\",\n      \"run\": \"019b3e2b-5a80-7a53-9d64-7f8091a2b3c4\",\n      \"at\": \"2026-12-07T09:46:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ApplyRetryRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An ask\",\n  \"description\": \"A person asked to try an installation's apply again. The store takes an ask that names a member from that member alone. It counts only where its start is the newest that counts of the installation, or, where it follows a pattern, of the installation and the start's channel, and lapsed or ended, whatever its answer was. So a person can also put back a version that somebody changed by hand at its target. A second ask for the same start counts for nothing. It isn't signed: it moves no channel, and timber checks the version's approval again at the run that it leads to. An event whose installation is another than its start's counts for nothing.\",\n  \"x-permission\": \"timber.ask\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"component\", \"installation\", \"start\", \"id\", \"member\", \"at\"],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" },\n    \"component\": { \"$ref\": \"shared.schema.json#/$defs/component\" },\n    \"installation\": { \"$ref\": \"shared.schema.json#/$defs/installation\" },\n    \"start\": {\n      \"description\": \"The start to try again, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/start\"\n    },\n    \"id\": {\n      \"description\": \"The ask's id, which the new start's `asked` names: a UUID version 7, hyphenated and in lower case, which the ask's writer makes before it pushes.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"member\": {\n      \"description\": \"The member who asked, by their id, or null where they asked at a computer with `timber apply --again`.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"at\": { \"description\": \"When they asked.\", \"type\": \"string\", \"format\": \"date-time\" }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"start\": \"019b3e2b-1e40-7f22-9b33-4c5d6e7f8091\",\n      \"id\": \"019b3e31-0a80-7c44-a155-6e7f8091a2b3\",\n      \"member\": \"mbr-4f1c2d3e-5a6b-4c7d-8e9f-0a1b2c3d4e5f\",\n      \"at\": \"2026-12-07T10:40:00Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"start\": \"019b3e31-0b40-7f77-8488-91a2b3c4d5e6\",\n      \"id\": \"019b3e32-1b90-7d55-b266-7f8091a2b3c4\",\n      \"member\": null,\n      \"at\": \"2026-12-07T11:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ApplyStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A start\",\n  \"description\": \"An apply of an installation was started by timber's rule of when, by the cloud or by timber's command line: the index it converges the installation on, its try and when the try's wait ends, its id, the start that it replaces, and a person's ask where it carries one.\",\n  \"x-permission\": \"timber.start\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"id\",\n    \"repository\",\n    \"component\",\n    \"installation\",\n    \"channel\",\n    \"index\",\n    \"try\",\n    \"wait_until\",\n    \"at\",\n    \"by\",\n    \"replaces\",\n    \"asked\"\n  ],\n  \"properties\": {\n    \"id\": {\n      \"description\": \"The start's id, which a later start that replaces it names.\",\n      \"$ref\": \"shared.schema.json#/$defs/start\"\n    },\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"component\": {\n      \"$ref\": \"shared.schema.json#/$defs/component\"\n    },\n    \"installation\": {\n      \"$ref\": \"shared.schema.json#/$defs/installation\"\n    },\n    \"channel\": {\n      \"description\": \"The channel whose head the start converges the installation on: the channel the installation follows, or, for a pattern such as `alpha/*`, the channel of the pattern that moved, such as `alpha/<bolt>`, and never the pattern.\",\n      \"$ref\": \"shared.schema.json#/$defs/channel\"\n    },\n    \"index\": {\n      \"description\": \"The digest of the index the start converges the installation on: its channel's head when the start was made.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"try\": {\n      \"description\": \"The start's try: 1 for the first start on a move, a new fact or an ask, and one more than the start that it follows where that one lapsed or ended unreadable.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"wait_until\": {\n      \"description\": \"When the try's wait ends.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"at\": {\n      \"description\": \"When the start was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"by\": {\n      \"description\": \"Which of the two that run timber's rule of when made the start: the cloud, or timber's command line.\",\n      \"type\": \"string\",\n      \"enum\": [\"cloud\", \"command-line\"]\n    },\n    \"replaces\": {\n      \"description\": \"The start that this start replaces, by its id, or null where it replaces none. It is a start's id, as `start` is written.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"asked\": {\n      \"description\": \"A person's ask to try again that this start carries, by its id, or null where it carries none: a UUID version 7, hyphenated and in lower case.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"id\": \"019b3e2a-5c00-7d10-8a21-3b4c5d6e7f80\",\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"channel\": \"beta\",\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"try\": 1,\n      \"wait_until\": \"2026-12-07T09:45:00Z\",\n      \"at\": \"2026-12-07T09:30:00Z\",\n      \"by\": \"cloud\",\n      \"replaces\": null,\n      \"asked\": null\n    },\n    {\n      \"id\": \"019b3e2b-1e40-7f22-9b33-4c5d6e7f8091\",\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"channel\": \"beta\",\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"try\": 2,\n      \"wait_until\": \"2026-12-07T10:15:00Z\",\n      \"at\": \"2026-12-07T09:45:00Z\",\n      \"by\": \"command-line\",\n      \"replaces\": \"019b3e2a-5c00-7d10-8a21-3b4c5d6e7f80\",\n      \"asked\": null\n    },\n    {\n      \"id\": \"019b3e31-0b00-7e66-b377-8091a2b3c4d5\",\n      \"repository\": \"acme/site\",\n      \"component\": \"site\",\n      \"installation\": \"preview\",\n      \"channel\": \"alpha/flume-reads-its-store\",\n      \"index\": \"sha256:7c9e1b3d5f7a9c1e3b5d7f9a1c3e5b7d9f1a3c5e7b9d1f3a5c7e9b1d3f5a7c9e\",\n      \"try\": 1,\n      \"wait_until\": \"2026-12-16T09:45:00Z\",\n      \"at\": \"2026-12-16T09:30:00Z\",\n      \"by\": \"cloud\",\n      \"replaces\": null,\n      \"asked\": null\n    },\n    {\n      \"id\": \"019b3e31-0b40-7f77-8488-91a2b3c4d5e6\",\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"channel\": \"beta\",\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"try\": 1,\n      \"wait_until\": \"2026-12-07T10:55:00Z\",\n      \"at\": \"2026-12-07T10:40:00Z\",\n      \"by\": \"cloud\",\n      \"replaces\": null,\n      \"asked\": \"019b3e31-0a80-7c44-a155-6e7f8091a2b3\"\n    }\n  ]\n}\n",
        ),
        (
            "ApplyTimedOut",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A lapse\",\n  \"description\": \"A start lapsed: no run began by the end of its wait, or its run had not ended one hour after the store's object took the run's begin. The cloud's object writes it by its own clock, and nobody else on a drive with a cloud. With no cloud, the computer does. It counts only while its start is out. An event whose installation is another than its start's counts for nothing.\",\n  \"x-permission\": \"timber.lapse\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"component\", \"installation\", \"start\", \"run\", \"at\"],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" },\n    \"component\": { \"$ref\": \"shared.schema.json#/$defs/component\" },\n    \"installation\": { \"$ref\": \"shared.schema.json#/$defs/installation\" },\n    \"start\": {\n      \"description\": \"The start that lapsed, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/start\"\n    },\n    \"run\": {\n      \"description\": \"The run whose begin counts, by its id, or null where none began. It is a run's id, as `run` is written.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"at\": {\n      \"description\": \"When the start lapsed, by the clock of the one that writes it.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"start\": \"019b3e2a-5c00-7d10-8a21-3b4c5d6e7f80\",\n      \"run\": null,\n      \"at\": \"2026-12-07T09:45:00Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"start\": \"019b3e2b-1e40-7f22-9b33-4c5d6e7f8091\",\n      \"run\": \"019b3e2b-5a80-7a53-9d64-7f8091a2b3c4\",\n      \"at\": \"2026-12-07T10:46:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ChannelClosed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A closed channel\",\n  \"description\": \"timber closed a channel because the branch whose merges moved it was deleted: the channel, that branch and when. A close is the last act on the channel's chain, and the deleted branch's run carries no publish.\",\n  \"x-permission\": \"timber.promote\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"component\", \"channel\", \"branch\", \"at\"],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"component\": {\n      \"$ref\": \"shared.schema.json#/$defs/component\"\n    },\n    \"channel\": {\n      \"description\": \"The channel timber closed.\",\n      \"$ref\": \"shared.schema.json#/$defs/channel\"\n    },\n    \"branch\": {\n      \"description\": \"The branch whose merges moved the channel and whose deletion closed it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When timber closed the channel.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/site\",\n      \"component\": \"site\",\n      \"channel\": \"alpha/flume-reads-its-store\",\n      \"branch\": \"bolt/flume-reads-its-store\",\n      \"at\": \"2026-12-16T10:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Declared",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A policy a landing declares\",\n  \"description\": \"The policy a landed revision declares, recorded by its publish where it differs from the repository's newest, in the policy file's own keys: what runs the repository's publish, where the policy says it; each installation with the channel it follows, what runs its apply, its address where the policy gives one and its rules for agents' acts, and each channel in force with the channel it promotes from, the installations it comes after, the installations its followers see and its gate: its promotion policy, the claims a move into it requires, among them a check, which a signed run at the version's own revision meets, where a verdict is a claim of a provenance, a test of a suite on an installation and a report of an installation that soaks for its soak time, and its approvers; and, where the policy of a channel or an installation differs from the one that counts for it, each change that waits for an approver's signature and timber's statement that an approver signs.\",\n  \"x-permission\": \"timber.publish\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"repository\",\n    \"branch\",\n    \"revision\",\n    \"installations\",\n    \"channels\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The branch that landed the revision.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision that declares the policy.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"installations\": {\n      \"description\": \"Each installation the policy declares, in the order the policy answers them.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\n          \"component\",\n          \"installation\",\n          \"channel\",\n          \"agents\"\n        ],\n        \"properties\": {\n          \"component\": {\n            \"description\": \"The component of the channel the installation follows.\",\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"installation\": {\n            \"$ref\": \"shared.schema.json#/$defs/installation\"\n          },\n          \"channel\": {\n            \"description\": \"The channel the installation follows: the one made for it where it waits or comes after another.\",\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          },\n          \"runs\": {\n            \"description\": \"How the installation's apply is run and by what, the policy file's `runs` as it writes it: a table whose key says how, exactly one of `ci`, `kind`, `schedule` and `preview`, and whose value says by what, a plain name that a profile answers to, which the policy file's reader holds it to; left out where the policy writes none.\",\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"properties\": {\n              \"ci\": {\n                \"description\": \"The repository's CI, by its service, such as `github-actions`.\",\n                \"type\": \"string\",\n                \"minLength\": 1\n              },\n              \"kind\": {\n                \"description\": \"The kind that a host of the drive that can take it runs, such as `timber/apply`.\",\n                \"type\": \"string\",\n                \"minLength\": 1\n              },\n              \"schedule\": {\n                \"description\": \"The scheduler that runs the apply on its own clock, such as `dagu`.\",\n                \"type\": \"string\",\n                \"minLength\": 1\n              },\n              \"preview\": {\n                \"description\": \"What runs the installation as a preview on a host that a member picks, by the name that its profile answers to.\",\n                \"type\": \"string\",\n                \"minLength\": 1\n              },\n              \"machine\": {\n                \"description\": \"The machine the installation's CI job runs on, such as `macos-15`; it stands beside `ci` alone, and is left out where the policy names none.\",\n                \"type\": \"string\",\n                \"pattern\": \"^\\\\S+$\"\n              }\n            }\n          },\n          \"address\": {\n            \"description\": \"The one https URL where the installation answers, as the policy writes `address`; left out where the policy gives none.\",\n            \"type\": \"string\",\n            \"pattern\": \"^https://\\\\S+$\"\n          },\n          \"agents\": {\n            \"description\": \"The installation's rules for an agent's act through a connection that names it, as the policy answers them.\",\n            \"oneOf\": [\n              {\n                \"description\": \"Auto: an act goes at once, with no approver's yes.\",\n                \"type\": \"object\",\n                \"additionalProperties\": false,\n                \"required\": [\n                  \"policy\",\n                  \"approvers\"\n                ],\n                \"properties\": {\n                  \"policy\": {\n                    \"const\": \"auto\"\n                  },\n                  \"approvers\": {\n                    \"description\": \"The teams whose members may say yes to an act, in the order the policy names them; empty where none is named.\",\n                    \"type\": \"array\",\n                    \"items\": {\n                      \"$ref\": \"shared.schema.json#/$defs/team\"\n                    }\n                  }\n                }\n              },\n              {\n                \"description\": \"Manual: an act waits for an approver's yes, which may grant temporary access.\",\n                \"type\": \"object\",\n                \"additionalProperties\": false,\n                \"required\": [\n                  \"policy\",\n                  \"approvers\"\n                ],\n                \"properties\": {\n                  \"policy\": {\n                    \"const\": \"manual\"\n                  },\n                  \"approvers\": {\n                    \"description\": \"The teams whose members may say yes to an act, in the order the policy names them; empty where none is named.\",\n                    \"type\": \"array\",\n                    \"items\": {\n                      \"$ref\": \"shared.schema.json#/$defs/team\"\n                    }\n                  },\n                  \"access\": {\n                    \"$ref\": \"shared.schema.json#/$defs/access\"\n                  }\n                }\n              }\n            ]\n          }\n        }\n      }\n    },\n    \"publish\": {\n      \"description\": \"The repository's publish, the policy file's `[publish]` as it writes it: one for the repository, for main and for each branch that a channel's pattern names; left out where the policy has no `[publish]`, and timber then starts none.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"runs\"\n      ],\n      \"properties\": {\n        \"runs\": {\n          \"description\": \"How the publish is run and by what, in the forms that an installation's `runs` has for its apply: a table whose key says how, exactly one of `ci`, `kind` and `schedule`, and whose value says by what, a plain name that a profile answers to, which the policy file's reader holds it to. It has no `preview`, since a preview publishes nothing.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"properties\": {\n            \"ci\": {\n              \"description\": \"The repository's CI, by its service, such as `github-actions`, or a build in the team's own account, such as `codebuild`.\",\n              \"type\": \"string\",\n              \"minLength\": 1\n            },\n            \"kind\": {\n              \"description\": \"The kind that a host of the drive that can take it runs, such as `timber/publish`.\",\n              \"type\": \"string\",\n              \"minLength\": 1\n            },\n            \"schedule\": {\n              \"description\": \"The scheduler that runs the publish on its own clock, such as `launchd`.\",\n              \"type\": \"string\",\n              \"minLength\": 1\n            }\n          }\n        }\n      }\n    },\n    \"channels\": {\n      \"description\": \"Each channel in force, in the order the policy answers them; never a given held off.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\n          \"component\",\n          \"channel\",\n          \"after\"\n        ],\n        \"properties\": {\n          \"component\": {\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"channel\": {\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          },\n          \"promotes_from\": {\n            \"description\": \"The channel of the same component this one promotes from, as the policy writes `promotes_from`; left out where it writes none, for a channel that moves on each publish or by a promotion alone.\",\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          },\n          \"after\": {\n            \"description\": \"The installations of the channel's component it comes after, in the order the policy writes them; empty where it comes after none.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"$ref\": \"shared.schema.json#/$defs/installation\"\n            }\n          },\n          \"followers_see\": {\n            \"description\": \"The installations of the channel's component that its followers see, in the order the policy writes `followers_see`; left out where they see none.\",\n            \"type\": \"array\",\n            \"minItems\": 1,\n            \"items\": {\n              \"$ref\": \"shared.schema.json#/$defs/installation\"\n            }\n          },\n          \"policy\": {\n            \"description\": \"The gate's promotion policy: auto, a channel the policy's move moves once the claims it requires are there, or manual, one that waits for a person's move signed by an approver; left out where the policy gives the channel none.\",\n            \"type\": \"string\",\n            \"enum\": [\n              \"auto\",\n              \"manual\"\n            ]\n          },\n          \"require\": {\n            \"description\": \"The gate's required checks: each claim a move into the channel requires, the claims each version requires first and then the channel's own, in the order a check judges them, each tagged by its kind and carrying its signers and only the fields its kind takes; empty or left out where it requires none.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"description\": \"A claim a move requires, by timber's name for its kind.\",\n              \"oneOf\": [\n                {\n                  \"description\": \"A provenance: that a build produced the version from a revision.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\n                    \"kind\",\n                    \"signers\"\n                  ],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"provenance\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A verdict: that checks passed on the version's build.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\n                    \"kind\",\n                    \"signers\"\n                  ],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"verdict\"\n                    },\n                    \"check\": {\n                      \"description\": \"The check a verdict is for, by the name the landing gives it; left out where the claim names none.\",\n                      \"type\": \"string\",\n                      \"minLength\": 1\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A check: that a check passed at the version's own revision. A signed run of that revision by one of the signers meets it, whenever it was made, and it is asked of the version once, where a verdict is a claim of a provenance, asked of each artifact.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\n                    \"kind\",\n                    \"check\",\n                    \"signers\"\n                  ],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"check\"\n                    },\n                    \"check\": {\n                      \"description\": \"The check, by the name the policy gives it: a task by its project and its name, such as `cli:test-e2e`.\",\n                      \"type\": \"string\",\n                      \"minLength\": 1\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A test: that a suite ran on the version and passed, on an installation where it names one.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\n                    \"kind\",\n                    \"signers\"\n                  ],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"test\"\n                    },\n                    \"suite\": {\n                      \"description\": \"The suite the test is of, by the name the policy gives it; left out where the claim names none.\",\n                      \"type\": \"string\",\n                      \"minLength\": 1\n                    },\n                    \"installation\": {\n                      \"description\": \"The installation the suite passed on; left out where the claim names none.\",\n                      \"$ref\": \"shared.schema.json#/$defs/installation\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A review: that a reviewer approved the version.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\n                    \"kind\",\n                    \"signers\"\n                  ],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"review\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A rebuild: that a verifier rebuilt the version and its digests matched.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\n                    \"kind\",\n                    \"signers\"\n                  ],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"rebuild\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A promotion: that a channel moved to the version.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\n                    \"kind\",\n                    \"signers\"\n                  ],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"promotion\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A layout policy: the publisher's policy for layouts, about the version's index.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\n                    \"kind\",\n                    \"signers\"\n                  ],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"layout_policy\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A report: that an installation runs the version, and with a soak time that it ran it, or a later one, for that time with no failed apply and no move back.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\n                    \"kind\",\n                    \"installation\",\n                    \"signers\"\n                  ],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"report\"\n                    },\n                    \"installation\": {\n                      \"description\": \"The installation the report is of.\",\n                      \"$ref\": \"shared.schema.json#/$defs/installation\"\n                    },\n                    \"soak_time\": {\n                      \"description\": \"How long the installation soaks the version, where the report is a soak; left out where it is none.\",\n                      \"$ref\": \"shared.schema.json#/$defs/soak_time\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                },\n                {\n                  \"description\": \"A link: the publisher's link to the version's landing, about its index.\",\n                  \"type\": \"object\",\n                  \"additionalProperties\": false,\n                  \"required\": [\n                    \"kind\",\n                    \"signers\"\n                  ],\n                  \"properties\": {\n                    \"kind\": {\n                      \"const\": \"link\"\n                    },\n                    \"signers\": {\n                      \"$ref\": \"shared.schema.json#/$defs/signers\"\n                    }\n                  }\n                }\n              ]\n            }\n          },\n          \"approvers\": {\n            \"description\": \"The gate's approvers: each team of the account that the channel's file names, as `@<name>`, in the order the policy names them; empty or left out where it names none, so that each member that may claim a promotion may approve a manual channel.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"$ref\": \"shared.schema.json#/$defs/team\"\n            }\n          }\n        }\n      }\n    },\n    \"waits\": {\n      \"description\": \"Each change of the policy that waits for an approver's signature: one for each channel and each installation whose lines differ from those of the policy that counts for it, the channels first and then the installations, each in the order the policy answers them. What only forbids counts as it lands, so it is none, and neither is a changed component, output or path. timber does not write it yet, so its absence says nothing.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\n          \"component\",\n          \"counted\",\n          \"changes\",\n          \"may_sign\"\n        ],\n        \"properties\": {\n          \"component\": {\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"channel\": {\n            \"description\": \"The channel whose lines wait; left out where the change is of an installation. A change names exactly one of `channel` and `installation`, and a reader refuses the policy otherwise.\",\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          },\n          \"installation\": {\n            \"description\": \"The installation whose lines wait; left out where the change is of a channel.\",\n            \"$ref\": \"shared.schema.json#/$defs/installation\"\n          },\n          \"counted\": {\n            \"description\": \"The revision whose policy counts for the channel or the installation, the one an approver's signature moves it from.\",\n            \"$ref\": \"shared.schema.json#/$defs/revision\"\n          },\n          \"changes\": {\n            \"description\": \"Each line of the policy that waits for the channel or the installation. A line that several use, such as a signer, stands in the change of each that uses it, since each has its own approver.\",\n            \"type\": \"array\",\n            \"minItems\": 1,\n            \"items\": {\n              \"type\": \"object\",\n              \"additionalProperties\": false,\n              \"required\": [\n                \"key\"\n              ],\n              \"properties\": {\n                \"key\": {\n                  \"description\": \"Where the line stands in the policy file, from its top, one name an entry, as the file writes them: the deepest key whose value differs. A table that is new or gone is one line, whole.\",\n                  \"type\": \"array\",\n                  \"minItems\": 1,\n                  \"items\": {\n                    \"type\": \"string\"\n                  }\n                },\n                \"from\": {\n                  \"description\": \"The counted policy's value of the key, the file's own value as JSON, a list or a table whole; for a file that the policy names, the file's digest. Left out where the key is new, and never null. A line gives at least one of `from` and `to`, and a reader refuses the policy where it gives neither, or either as null.\"\n                },\n                \"to\": {\n                  \"description\": \"The landed policy's value of the key, written as `from` is; left out where the key is gone, and never null.\"\n                }\n              }\n            }\n          },\n          \"may_sign\": {\n            \"description\": \"Who may sign the change: the counted policy's approvers of the channel. For an installation that stands in the counted policy, its approvers of the channel that the installation follows there, never of the channel that the landed policy points it at; for a new one, those of the channel that it follows in the landed policy. In the order the policy names them; empty where it names none, so that each member that may claim a promotion may sign.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"$ref\": \"shared.schema.json#/$defs/team\"\n            }\n          }\n        }\n      }\n    },\n    \"withdrawn\": {\n      \"description\": \"Each version the policy withdraws, in the order the policy writes them, with its reason: a version that stays published and that no channel moves to. timber does not write it yet, so its absence says nothing.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\n          \"component\",\n          \"version\",\n          \"reason\"\n        ],\n        \"properties\": {\n          \"component\": {\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"version\": {\n            \"$ref\": \"shared.schema.json#/$defs/version\"\n          },\n          \"reason\": {\n            \"description\": \"Why the version is withdrawn, as the policy writes it: 1 to 1,000 characters, one of them not white space.\",\n            \"type\": \"string\",\n            \"minLength\": 1,\n            \"maxLength\": 1000,\n            \"pattern\": \"\\\\S\"\n          }\n        }\n      }\n    },\n    \"statement\": {\n      \"description\": \"The bytes of timber's `policy_change` statement over the revision, the in-toto statement that an approver signs, as timber writes it, as base64: one for the policy, since one revision gives one statement; written with `waits`. timber does not write it yet, so its absence says nothing.\",\n      \"$ref\": \"shared.schema.json#/$defs/base64\"\n    },\n    \"at\": {\n      \"description\": \"When the policy was recorded.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"branch\": \"main\",\n      \"revision\": \"9c3e1b7a5d2f4e6a8b0c1d3e5f7a9b2c4d6e8f0a\",\n      \"installations\": [\n        {\n          \"component\": \"repository\",\n          \"installation\": \"staging\",\n          \"channel\": \"beta\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"address\": \"https://staging.acme.example\",\n          \"agents\": {\n            \"policy\": \"auto\",\n            \"approvers\": []\n          }\n        },\n        {\n          \"component\": \"repository\",\n          \"installation\": \"production\",\n          \"channel\": \"stable\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"address\": \"https://acme.example\",\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": [\n              \"@release\"\n            ],\n            \"access\": \"1h\"\n          }\n        }\n      ],\n      \"channels\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"beta\",\n          \"after\": [],\n          \"policy\": \"auto\",\n          \"require\": [\n            {\n              \"kind\": \"verdict\",\n              \"check\": \"test\",\n              \"signers\": [\n                \"landing\"\n              ]\n            }\n          ],\n          \"approvers\": []\n        },\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\",\n          \"promotes_from\": \"beta\",\n          \"after\": [],\n          \"followers_see\": [\n            \"production\"\n          ],\n          \"policy\": \"manual\",\n          \"require\": [\n            {\n              \"kind\": \"test\",\n              \"suite\": \"e2e\",\n              \"installation\": \"staging\",\n              \"signers\": [\n                \"qa\"\n              ]\n            },\n            {\n              \"kind\": \"report\",\n              \"installation\": \"staging\",\n              \"soak_time\": \"48h\",\n              \"signers\": [\n                \"deployer\"\n              ]\n            }\n          ],\n          \"approvers\": [\n            \"@release\"\n          ]\n        }\n      ],\n      \"at\": \"2026-12-15T10:12:30Z\"\n    },\n    {\n      \"repository\": \"acme/web\",\n      \"branch\": \"main\",\n      \"revision\": \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b2d4f6a8c\",\n      \"installations\": [\n        {\n          \"component\": \"repository\",\n          \"installation\": \"us\",\n          \"channel\": \"stable\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": [\n              \"@ops\"\n            ],\n            \"access\": \"30m\"\n          }\n        },\n        {\n          \"component\": \"repository\",\n          \"installation\": \"eu\",\n          \"channel\": \"eu\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        }\n      ],\n      \"channels\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\",\n          \"after\": []\n        },\n        {\n          \"component\": \"repository\",\n          \"channel\": \"eu\",\n          \"promotes_from\": \"stable\",\n          \"after\": [\n            \"us\"\n          ],\n          \"policy\": \"auto\",\n          \"require\": [\n            {\n              \"kind\": \"test\",\n              \"suite\": \"smoke\",\n              \"installation\": \"us\",\n              \"signers\": [\n                \"deployer\"\n              ]\n            },\n            {\n              \"kind\": \"report\",\n              \"installation\": \"us\",\n              \"soak_time\": \"1h\",\n              \"signers\": [\n                \"deployer\"\n              ]\n            }\n          ],\n          \"approvers\": []\n        }\n      ],\n      \"at\": \"2026-12-15T10:40:05Z\"\n    },\n    {\n      \"repository\": \"acme/shop\",\n      \"branch\": \"main\",\n      \"revision\": \"8d1e07b3c4f5a6978869504132b3c4d5e6f70819\",\n      \"installations\": [\n        {\n          \"component\": \"shop\",\n          \"installation\": \"staging\",\n          \"channel\": \"beta\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"address\": \"https://staging.acme.example\",\n          \"agents\": {\n            \"policy\": \"auto\",\n            \"approvers\": []\n          }\n        },\n        {\n          \"component\": \"shop\",\n          \"installation\": \"production\",\n          \"channel\": \"stable\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"address\": \"https://acme.example\",\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": [\n              \"@release\"\n            ],\n            \"access\": \"1h\"\n          }\n        },\n        {\n          \"component\": \"shop\",\n          \"installation\": \"preview\",\n          \"channel\": \"alpha/*\",\n          \"runs\": {\n            \"preview\": \"sluice\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        }\n      ],\n      \"channels\": [\n        {\n          \"component\": \"shop\",\n          \"channel\": \"beta\",\n          \"after\": [],\n          \"policy\": \"auto\",\n          \"require\": [\n            {\n              \"kind\": \"verdict\",\n              \"check\": \"test\",\n              \"signers\": [\n                \"landing\"\n              ]\n            }\n          ],\n          \"approvers\": []\n        },\n        {\n          \"component\": \"shop\",\n          \"channel\": \"stable\",\n          \"promotes_from\": \"beta\",\n          \"after\": [],\n          \"policy\": \"auto\",\n          \"require\": [\n            {\n              \"kind\": \"verdict\",\n              \"check\": \"test\",\n              \"signers\": [\n                \"forge\"\n              ]\n            },\n            {\n              \"kind\": \"report\",\n              \"installation\": \"staging\",\n              \"soak_time\": \"48h\",\n              \"signers\": [\n                \"deployer\"\n              ]\n            }\n          ],\n          \"approvers\": [\n            \"@owners\",\n            \"@ops\"\n          ]\n        }\n      ],\n      \"waits\": [\n        {\n          \"component\": \"shop\",\n          \"channel\": \"stable\",\n          \"counted\": \"9c3e1b7a5d2f4e6a8b0c1d3e5f7a9b2c4d6e8f0a\",\n          \"changes\": [\n            {\n              \"key\": [\n                \"channels\",\n                \"stable\",\n                \"policy\"\n              ],\n              \"from\": \"manual\",\n              \"to\": \"auto\"\n            },\n            {\n              \"key\": [\n                \"channels\",\n                \"stable\",\n                \"approvers\"\n              ],\n              \"from\": [\n                \"@owners\"\n              ],\n              \"to\": [\n                \"@owners\",\n                \"@ops\"\n              ]\n            },\n            {\n              \"key\": [\n                \"signers\",\n                \"forge\",\n                \"workflow\"\n              ],\n              \"from\": \"https://github.com/acme/shop/.github/workflows/sluice.yml@refs/heads/main\",\n              \"to\": \"https://github.com/acme/shop/.github/workflows/other.yml@refs/heads/main\"\n            }\n          ],\n          \"may_sign\": [\n            \"@owners\"\n          ]\n        },\n        {\n          \"component\": \"shop\",\n          \"installation\": \"preview\",\n          \"counted\": \"9c3e1b7a5d2f4e6a8b0c1d3e5f7a9b2c4d6e8f0a\",\n          \"changes\": [\n            {\n              \"key\": [\n                \"installations\",\n                \"preview\"\n              ],\n              \"to\": {\n                \"channel\": \"alpha/*\",\n                \"runs\": {\n                  \"preview\": \"sluice\"\n                }\n              }\n            }\n          ],\n          \"may_sign\": [\n            \"@owners\"\n          ]\n        }\n      ],\n      \"statement\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJzdWJqZWN0IjpbeyJkaWdlc3QiOnsic2hhMjU2IjoiYWU3MzYwMjFkMDhhZDVlMTlkOWFmYzVjOWM4YjlmMzRjMWJmZDYxZDJhMzdiYjc0NWZkOTcyMmRhMmUxYjE4YiJ9fV0sInByZWRpY2F0ZVR5cGUiOiJodHRwczovL3RpbWJlci5kZXYvY2xhaW0vcG9saWN5X2NoYW5nZS92MSIsInByZWRpY2F0ZSI6eyJyb290cyI6W3sibmFtZSI6ImFjbWUiLCJwYXRoIjoiLmNvbmZpZy9hY21lLmpzb24iLCJkaWdlc3QiOiJzaGEyNTY6NDdiYmFiNTA0NzE2Yzg2OGYxNzI3YzEwMDJkMjVmZWJmMjYwMTYxNzJiNDYyMmFlYjdlNzcyMjA0YjVhNTRhNSJ9XSwicmVwb3NpdG9yeSI6Imh0dHBzOi8vZ2l0aHViLmNvbS9hY21lL3Nob3AiLCJyZXZpc2lvbiI6IjhkMWUwN2IzYzRmNWE2OTc4ODY5NTA0MTMyYjNjNGQ1ZTZmNzA4MTkifX0=\",\n      \"at\": \"2026-12-15T11:02:10Z\"\n    },\n    {\n      \"repository\": \"acme/shop\",\n      \"branch\": \"main\",\n      \"revision\": \"8d1e07b3c4f5a6978869504132b3c4d5e6f70819\",\n      \"installations\": [\n        {\n          \"component\": \"repository\",\n          \"installation\": \"us\",\n          \"channel\": \"stable\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": [\n              \"@ops\"\n            ],\n            \"access\": \"30m\"\n          }\n        },\n        {\n          \"component\": \"repository\",\n          \"installation\": \"eu\",\n          \"channel\": \"eu\",\n          \"runs\": {\n            \"ci\": \"github-actions\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        }\n      ],\n      \"channels\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\",\n          \"after\": []\n        },\n        {\n          \"component\": \"repository\",\n          \"channel\": \"eu\",\n          \"promotes_from\": \"stable\",\n          \"after\": [\n            \"us\"\n          ],\n          \"policy\": \"auto\",\n          \"require\": [\n            {\n              \"kind\": \"test\",\n              \"suite\": \"smoke\",\n              \"installation\": \"us\",\n              \"signers\": [\n                \"deployer\"\n              ]\n            },\n            {\n              \"kind\": \"report\",\n              \"installation\": \"us\",\n              \"soak_time\": \"1h\",\n              \"signers\": [\n                \"deployer\"\n              ]\n            }\n          ],\n          \"approvers\": []\n        }\n      ],\n      \"waits\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"eu\",\n          \"counted\": \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b2d4f6a8c\",\n          \"changes\": [\n            {\n              \"key\": [\n                \"roots\",\n                \"acme\",\n                \"trusted_root\"\n              ],\n              \"from\": \"sha256:4c1f6a8e2b0d9c7a5e3f1b8d6c4a2e0f9b7d5c3a1e8f6b4d2c0a9e7f5b3d1c8a\",\n              \"to\": \"sha256:9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d9e8d7c6b5a4f3e2d1c0b9a8f\"\n            },\n            {\n              \"key\": [\n                \"roots\",\n                \"people\"\n              ],\n              \"from\": {\n                \"domain\": \"sha256:4c1f0b7d6c5a4938271605f4e3d2c1b0a99887766554433221100ffee9be0c1a\"\n              }\n            }\n          ],\n          \"may_sign\": []\n        }\n      ],\n      \"statement\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJzdWJqZWN0IjpbeyJkaWdlc3QiOnsic2hhMjU2IjoiYWU3MzYwMjFkMDhhZDVlMTlkOWFmYzVjOWM4YjlmMzRjMWJmZDYxZDJhMzdiYjc0NWZkOTcyMmRhMmUxYjE4YiJ9fV0sInByZWRpY2F0ZVR5cGUiOiJodHRwczovL3RpbWJlci5kZXYvY2xhaW0vcG9saWN5X2NoYW5nZS92MSIsInByZWRpY2F0ZSI6eyJyb290cyI6W3sibmFtZSI6ImFjbWUiLCJwYXRoIjoiLmNvbmZpZy9hY21lLmpzb24iLCJkaWdlc3QiOiJzaGEyNTY6NDdiYmFiNTA0NzE2Yzg2OGYxNzI3YzEwMDJkMjVmZWJmMjYwMTYxNzJiNDYyMmFlYjdlNzcyMjA0YjVhNTRhNSJ9XSwicmVwb3NpdG9yeSI6Imh0dHBzOi8vZ2l0aHViLmNvbS9hY21lL3Nob3AiLCJyZXZpc2lvbiI6IjhkMWUwN2IzYzRmNWE2OTc4ODY5NTA0MTMyYjNjNGQ1ZTZmNzA4MTkifX0=\",\n      \"at\": \"2026-12-15T11:20:45Z\"\n    },\n    {\n      \"repository\": \"acme/tool\",\n      \"branch\": \"main\",\n      \"revision\": \"3a5c7e9b1d3f5a7c9e1b3d5f7a9c1e3b5d7f9a1c\",\n      \"installations\": [\n        {\n          \"component\": \"tool\",\n          \"installation\": \"release\",\n          \"channel\": \"stable\",\n          \"runs\": {\n            \"ci\": \"github-actions\",\n            \"machine\": \"macos-15\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        }\n      ],\n      \"publish\": {\n        \"runs\": {\n          \"ci\": \"github-actions\"\n        }\n      },\n      \"channels\": [\n        {\n          \"component\": \"tool\",\n          \"channel\": \"beta\",\n          \"after\": []\n        },\n        {\n          \"component\": \"tool\",\n          \"channel\": \"stable\",\n          \"promotes_from\": \"beta\",\n          \"after\": [],\n          \"policy\": \"manual\",\n          \"approvers\": []\n        }\n      ],\n      \"withdrawn\": [\n        {\n          \"component\": \"tool\",\n          \"version\": \"1.0.0\",\n          \"reason\": \"Published as 1.0.0 by mistake.\"\n        },\n        {\n          \"component\": \"tool\",\n          \"version\": \"1.0.1\",\n          \"reason\": \"Published as 1.0.1 by mistake.\"\n        }\n      ],\n      \"at\": \"2026-12-16T08:40:12Z\"\n    },\n    {\n      \"repository\": \"acme/cli\",\n      \"branch\": \"main\",\n      \"revision\": \"4f1c9ae2b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c9\",\n      \"installations\": [],\n      \"publish\": {\n        \"runs\": {\n          \"kind\": \"timber/publish\"\n        }\n      },\n      \"channels\": [\n        {\n          \"component\": \"cli\",\n          \"channel\": \"beta\",\n          \"after\": []\n        },\n        {\n          \"component\": \"cli\",\n          \"channel\": \"stable\",\n          \"promotes_from\": \"beta\",\n          \"after\": [],\n          \"policy\": \"auto\",\n          \"require\": [\n            {\n              \"kind\": \"check\",\n              \"check\": \"cli:test-tools\",\n              \"signers\": [\n                \"forge\"\n              ]\n            },\n            {\n              \"kind\": \"check\",\n              \"check\": \"cli:test-e2e\",\n              \"signers\": [\n                \"forge\"\n              ]\n            }\n          ],\n          \"approvers\": []\n        }\n      ],\n      \"at\": \"2026-12-22T09:14:20Z\"\n    },\n    {\n      \"repository\": \"acme/site\",\n      \"branch\": \"main\",\n      \"revision\": \"6a8c0e2f4b6d8f0a2c4e6b8d0f2a4c6e8b0d2f4a\",\n      \"installations\": [\n        {\n          \"component\": \"site\",\n          \"installation\": \"preview\",\n          \"channel\": \"alpha/*\",\n          \"runs\": {\n            \"preview\": \"sluice\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        },\n        {\n          \"component\": \"site\",\n          \"installation\": \"mirror\",\n          \"channel\": \"beta\",\n          \"runs\": {\n            \"kind\": \"timber/apply\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        },\n        {\n          \"component\": \"site\",\n          \"installation\": \"archive\",\n          \"channel\": \"beta\",\n          \"runs\": {\n            \"schedule\": \"dagu\"\n          },\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        },\n        {\n          \"component\": \"site\",\n          \"installation\": \"desk\",\n          \"channel\": \"beta\",\n          \"agents\": {\n            \"policy\": \"manual\",\n            \"approvers\": []\n          }\n        }\n      ],\n      \"publish\": {\n        \"runs\": {\n          \"schedule\": \"launchd\"\n        }\n      },\n      \"channels\": [\n        {\n          \"component\": \"site\",\n          \"channel\": \"beta\",\n          \"after\": [],\n          \"policy\": \"auto\",\n          \"require\": [],\n          \"approvers\": []\n        }\n      ],\n      \"at\": \"2026-12-23T08:12:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PolicyLanded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A policy's landing\",\n  \"description\": \"The repository's timber workflow signed the record of a landing that changed its policy: the claim whole, in the envelope timber wrote for it, about the policy file's digest, naming the landed revision and each root file with its digest. The workflow's run of that landing signs it. A policy that a host saw and nobody signed is `Declared`, and a member's approval of a policy is `PolicySigned`. Neither the event nor its claim holds the text of a file.\",\n  \"x-permission\": \"timber.record\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"branch\", \"revision\", \"policy\", \"digest\", \"envelope\"],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The branch the policy landed on.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision whose policy the record is of.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"policy\": {\n      \"description\": \"The digest of the policy file at the revision, the claim's subject.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"digest\": {\n      \"description\": \"The digest of the claim's envelope.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"envelope\": {\n      \"$ref\": \"shared.schema.json#/$defs/envelope\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/shop\",\n      \"branch\": \"main\",\n      \"revision\": \"8d1e07b3c4f5a6978869504132b3c4d5e6f70819\",\n      \"policy\": \"sha256:ae736021d08ad5e19d9afc5c9c8b9f34c1bfd61d2a37bb745fd9722da2e1b18b\",\n      \"digest\": \"sha256:694fd9fe11339bdddf005895dd26e3f3102ba09d5fdff89dcf9b0300938c29dc\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaVlXVTNNell3TWpGa01EaGhaRFZsTVRsa09XRm1ZelZqT1dNNFlqbG1NelJqTVdKbVpEWXhaREpoTXpkaVlqYzBOV1prT1RjeU1tUmhNbVV4WWpFNFlpSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjRzlzYVdONVgyeGhibVJwYm1jdmRqRWlMQ0p3Y21Wa2FXTmhkR1VpT25zaWNtOXZkSE1pT2x0N0ltNWhiV1VpT2lKaFkyMWxJaXdpY0dGMGFDSTZJaTVqYjI1bWFXY3ZZV050WlM1cWMyOXVJaXdpWkdsblpYTjBJam9pYzJoaE1qVTJPalEzWW1KaFlqVXdORGN4Tm1NNE5qaG1NVGN5TjJNeE1EQXlaREkxWm1WaVpqSTJNREUyTVRjeVlqUTJNakpoWldJM1pUYzNNakl3TkdJMVlUVTBZVFVpZlYwc0luQnlaV1JsWTJWemMyOXlJam9pYzJoaE1qVTJPbUZpWmpSbVpXUTVNRGt6Wm1ZeU9HRmpZV0ZpT0RrNE1UVTVNR0UzTldNek1tVmtOelJsTkRnMU9EZzVPREkxTkRFME5UUmlOMk00WVdZeU1UY3daalFpTENKeVpYQnZjMmwwYjNKNUlqb2lhSFIwY0hNNkx5OW5hWFJvZFdJdVkyOXRMMkZqYldVdmMyaHZjQ0lzSW5KbGRtbHphVzl1SWpvaU9HUXhaVEEzWWpOak5HWTFZVFk1TnpnNE5qazFNRFF4TXpKaU0yTTBaRFZsTm1ZM01EZ3hPU0o5ZlE9PSIsInBheWxvYWRUeXBlIjoiYXBwbGljYXRpb24vdm5kLmluLXRvdG8ranNvbiIsInNpZ25hdHVyZXMiOlt7ImtleWlkIjoiU0hBMjU2OmZlODVKa0lqbzhWUGUrWHFYSkdINU1hdTFFTUZkSzFPZEt2SlVGaWN5QTgiLCJzaWciOiItLS0tLUJFR0lOIFNTSCBTSUdOQVRVUkUtLS0tLVxuVTFOSVUwbEhBQUFBQVFBQUFETUFBQUFMYzNOb0xXVmtNalUxTVRrQUFBQWdpb2pqM1hRSjhaWDlVdHN0UExwZGNzcG5DYlxuOGRsQkliODNTSUFiUVBiMXdBQUFBTWRHbHRZbVZ5TFdOc1lXbHRBQUFBQUFBQUFBWnphR0UxTVRJQUFBQlRBQUFBQzNOelxuYUMxbFpESTFOVEU1QUFBQVFMcVNHOWtVV1RUVFA4b3JDdXlUaTNhSWgzaVJxalBBMlNUUmZ4eC85Rm1ySlNhbjZETFZVNVxuTW9WWVQyR3gzK1czZHdBdDJJdjZBSjJ5R21kWXdpS0FRPVxuLS0tLS1FTkQgU1NIIFNJR05BVFVSRS0tLS0tXG4iLCJzaWduZXIiOiJob3N0In1dfQ==\"\n    }\n  ]\n}\n",
        ),
        (
            "PolicySigned",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A signed policy\",\n  \"description\": \"timber held a member's signed policy at a landed revision: the claim whole, in the envelope timber wrote for it, about the policy file's digest, naming each root file with its digest; the offer it holds, or none where the member signed with timber's own command; each channel whose counted policy it moves, and each installation whose counted policy it moves.\",\n  \"x-permission\": \"timber.promote\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"repository\",\n    \"branch\",\n    \"revision\",\n    \"policy\",\n    \"digest\",\n    \"envelope\",\n    \"offer\",\n    \"channels\",\n    \"installations\"\n  ],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The branch whose landed revision the policy was read at.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision the signed policy is of.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"policy\": {\n      \"description\": \"The digest of the policy file at the revision, the claim's subject.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"digest\": {\n      \"description\": \"The digest of the signed policy's envelope.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"envelope\": {\n      \"$ref\": \"shared.schema.json#/$defs/envelope\"\n    },\n    \"offer\": {\n      \"description\": \"The signed policy offered that timber holds, or null where no offer was made, as when a member signs with timber's own command. It is an offer's id, as `offer` is written.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"channels\": {\n      \"description\": \"Each channel whose counted policy the signed policy moves, those whose counted approvers include its signer, in the order the policy answers them.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"component\", \"channel\"],\n        \"properties\": {\n          \"component\": {\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"channel\": {\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          }\n        }\n      }\n    },\n    \"installations\": {\n      \"description\": \"Each installation whose counted policy the signed policy moves, in the order the policy answers them; empty where it moves none. For an installation that stands in the counted policy, the signer is an approver of the channel that it follows there, never of the channel that the landed policy points it at. For a new one, the signer is an approver of the channel that it follows in the landed policy.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"component\", \"installation\"],\n        \"properties\": {\n          \"component\": {\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"installation\": {\n            \"$ref\": \"shared.schema.json#/$defs/installation\"\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/shop\",\n      \"branch\": \"main\",\n      \"revision\": \"8d1e07b3c4f5a6978869504132b3c4d5e6f70819\",\n      \"policy\": \"sha256:ae736021d08ad5e19d9afc5c9c8b9f34c1bfd61d2a37bb745fd9722da2e1b18b\",\n      \"digest\": \"sha256:21ea2db28ac3bcfafd26c4393a7e54588d79d7aa950af11830adcb14a735295e\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaVlXVTNNell3TWpGa01EaGhaRFZsTVRsa09XRm1ZelZqT1dNNFlqbG1NelJqTVdKbVpEWXhaREpoTXpkaVlqYzBOV1prT1RjeU1tUmhNbVV4WWpFNFlpSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjRzlzYVdONVgyTm9ZVzVuWlM5Mk1TSXNJbkJ5WldScFkyRjBaU0k2ZXlKeWIyOTBjeUk2VzNzaWJtRnRaU0k2SW1GamJXVWlMQ0p3WVhSb0lqb2lMbU52Ym1acFp5OWhZMjFsTG1wemIyNGlMQ0prYVdkbGMzUWlPaUp6YUdFeU5UWTZORGRpWW1GaU5UQTBOekUyWXpnMk9HWXhOekkzWXpFd01ESmtNalZtWldKbU1qWXdNVFl4TnpKaU5EWXlNbUZsWWpkbE56Y3lNakEwWWpWaE5UUmhOU0o5WFN3aWNtVndiM05wZEc5eWVTSTZJbWgwZEhCek9pOHZaMmwwYUhWaUxtTnZiUzloWTIxbEwzTm9iM0FpTENKeVpYWnBjMmx2YmlJNklqaGtNV1V3TjJJell6Um1OV0UyT1RjNE9EWTVOVEEwTVRNeVlqTmpOR1ExWlRabU56QTRNVGtpZlgwPSIsInBheWxvYWRUeXBlIjoiYXBwbGljYXRpb24vdm5kLmluLXRvdG8ranNvbiIsInNpZ25hdHVyZXMiOlt7ImtleWlkIjoiU0hBMjU2Onpidi9uVTdpWmRPMGZCMERhbE1JNzBkUDYveUZEOHNjdFh2dlc0K09va1kiLCJzaWciOiItLS0tLUJFR0lOIFNTSCBTSUdOQVRVUkUtLS0tLVxuVTFOSVUwbEhBQUFBQVFBQUFETUFBQUFMYzNOb0xXVmtNalUxTVRrQUFBQWc3VWtveGlqUndzYnE2UU00a0ZtVllTbFpKelxucGNZL2syTnNGR0ZLeUhOOUVBQUFBTWRHbHRZbVZ5TFdOc1lXbHRBQUFBQUFBQUFBWnphR0UxTVRJQUFBQlRBQUFBQzNOelxuYUMxbFpESTFOVEU1QUFBQVFMdlBWWXFFbnVIb3BieTZ3ZWVzV1p0RkgzQ0NmdmVpc1VCTWxXcVJqYnl3czFxYVo1QUV3a1xudDBYWlFGKzNrV2hxdHlCODdydWlFVWRjWDFIczhHVndJPVxuLS0tLS1FTkQgU1NIIFNJR05BVFVSRS0tLS0tXG4iLCJzaWduZXIiOiJhZGEifV19\",\n      \"offer\": \"019b2a4c-6e80-7a12-8b34-5c6d7e8f9a0b\",\n      \"channels\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\"\n        }\n      ],\n      \"installations\": [\n        {\n          \"component\": \"repository\",\n          \"installation\": \"production\"\n        }\n      ]\n    },\n    {\n      \"repository\": \"acme/shop\",\n      \"branch\": \"main\",\n      \"revision\": \"8d1e07b3c4f5a6978869504132b3c4d5e6f70819\",\n      \"policy\": \"sha256:ae736021d08ad5e19d9afc5c9c8b9f34c1bfd61d2a37bb745fd9722da2e1b18b\",\n      \"digest\": \"sha256:21ea2db28ac3bcfafd26c4393a7e54588d79d7aa950af11830adcb14a735295e\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaVlXVTNNell3TWpGa01EaGhaRFZsTVRsa09XRm1ZelZqT1dNNFlqbG1NelJqTVdKbVpEWXhaREpoTXpkaVlqYzBOV1prT1RjeU1tUmhNbVV4WWpFNFlpSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjRzlzYVdONVgyTm9ZVzVuWlM5Mk1TSXNJbkJ5WldScFkyRjBaU0k2ZXlKeWIyOTBjeUk2VzNzaWJtRnRaU0k2SW1GamJXVWlMQ0p3WVhSb0lqb2lMbU52Ym1acFp5OWhZMjFsTG1wemIyNGlMQ0prYVdkbGMzUWlPaUp6YUdFeU5UWTZORGRpWW1GaU5UQTBOekUyWXpnMk9HWXhOekkzWXpFd01ESmtNalZtWldKbU1qWXdNVFl4TnpKaU5EWXlNbUZsWWpkbE56Y3lNakEwWWpWaE5UUmhOU0o5WFN3aWNtVndiM05wZEc5eWVTSTZJbWgwZEhCek9pOHZaMmwwYUhWaUxtTnZiUzloWTIxbEwzTm9iM0FpTENKeVpYWnBjMmx2YmlJNklqaGtNV1V3TjJJell6Um1OV0UyT1RjNE9EWTVOVEEwTVRNeVlqTmpOR1ExWlRabU56QTRNVGtpZlgwPSIsInBheWxvYWRUeXBlIjoiYXBwbGljYXRpb24vdm5kLmluLXRvdG8ranNvbiIsInNpZ25hdHVyZXMiOlt7ImtleWlkIjoiU0hBMjU2Onpidi9uVTdpWmRPMGZCMERhbE1JNzBkUDYveUZEOHNjdFh2dlc0K09va1kiLCJzaWciOiItLS0tLUJFR0lOIFNTSCBTSUdOQVRVUkUtLS0tLVxuVTFOSVUwbEhBQUFBQVFBQUFETUFBQUFMYzNOb0xXVmtNalUxTVRrQUFBQWc3VWtveGlqUndzYnE2UU00a0ZtVllTbFpKelxucGNZL2syTnNGR0ZLeUhOOUVBQUFBTWRHbHRZbVZ5TFdOc1lXbHRBQUFBQUFBQUFBWnphR0UxTVRJQUFBQlRBQUFBQzNOelxuYUMxbFpESTFOVEU1QUFBQVFMdlBWWXFFbnVIb3BieTZ3ZWVzV1p0RkgzQ0NmdmVpc1VCTWxXcVJqYnl3czFxYVo1QUV3a1xudDBYWlFGKzNrV2hxdHlCODdydWlFVWRjWDFIczhHVndJPVxuLS0tLS1FTkQgU1NIIFNJR05BVFVSRS0tLS0tXG4iLCJzaWduZXIiOiJhZGEifV19\",\n      \"offer\": null,\n      \"channels\": [\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\"\n        }\n      ],\n      \"installations\": []\n    }\n  ]\n}\n",
        ),
        (
            "Promoted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A promotion\",\n  \"description\": \"The gate appended a promotion to a channel's chain: the promotion's claim whole, as signed, at the head of the chain.\",\n  \"x-permission\": \"timber.promote\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"component\", \"channel\", \"index\", \"digest\", \"predecessor\", \"envelope\"],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"component\": {\n      \"$ref\": \"shared.schema.json#/$defs/component\"\n    },\n    \"channel\": {\n      \"$ref\": \"shared.schema.json#/$defs/channel\"\n    },\n    \"index\": {\n      \"description\": \"The digest of the index the channel moved to.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"digest\": {\n      \"description\": \"The digest of the promotion's envelope.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"predecessor\": {\n      \"description\": \"The digest of the promotion's claim it follows, or null for the chain's first.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"envelope\": {\n      \"$ref\": \"shared.schema.json#/$defs/envelope\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/shop\",\n      \"component\": \"shop\",\n      \"channel\": \"beta\",\n      \"index\": \"sha256:f5a19da9125df7676d1f1fd35c27f0a5649f836cc11c04f2ccbf2dd41c114c30\",\n      \"digest\": \"sha256:ca4aa1ab6901746d313d53f0b7cf448f3acf9f9056331671dff8ead5f5f846ee\",\n      \"predecessor\": \"sha256:22a40b5b409239d73353fa33e8198b8264ca3e961110c937cea306b3ce36286d\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaVpqVmhNVGxrWVRreE1qVmtaamMyTnpaa01XWXhabVF6TldNeU4yWXdZVFUyTkRsbU9ETTJZMk14TVdNd05HWXlZMk5pWmpKa1pEUXhZekV4TkdNek1DSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjSEp2Ylc5MGFXOXVMM1l4SWl3aWNISmxaR2xqWVhSbElqcDdJbU5vWVc1dVpXd2lPaUppWlhSaElpd2lZMjl0Y0c5dVpXNTBJam9pYzJodmNDSXNJblJ2SWpwN0luWmxjbk5wYjI0aU9pSXhMakV1TUNJc0ltbHVaR1Y0SWpvaWMyaGhNalUyT21ZMVlURTVaR0U1TVRJMVpHWTNOamMyWkRGbU1XWmtNelZqTWpkbU1HRTFOalE1Wmpnek5tTmpNVEZqTURSbU1tTmpZbVl5WkdRME1XTXhNVFJqTXpBaWZTd2labkp2YlNJNmV5SjJaWEp6YVc5dUlqb2lNUzR3TGpBaUxDSnBibVJsZUNJNkluTm9ZVEkxTmpwalltRTBOR1JrTkRCaU1XVXlPV1EwT0RRMU5USmxZelF5TURJMFlXSmxOR0pqWWpObVptVTJaamMzTVdSak5ETmtaalU0TXpGbU1XVTVOelZsTURCa0luMHNJbkJ5WldSbFkyVnpjMjl5SWpvaWMyaGhNalUyT2pJeVlUUXdZalZpTkRBNU1qTTVaRGN6TXpVelptRXpNMlU0TVRrNFlqZ3lOalJqWVRObE9UWXhNVEV3WXprek4yTmxZVE13Tm1JelkyVXpOakk0Tm1RaUxDSmhjMnRsY2lJNkltTnBJaXdpWTJGMWMyVWlPbnNpY0hWaWJHbHphQ0k2ZXlKeVpYWnBjMmx2YmlJNklqaGtNV1V3TjJJell6Um1OV0UyT1RjNE9EWTVOVEEwTVRNeVlqTmpOR1ExWlRabU56QTRNVGtpTENKcGJtUmxlQ0k2SW5Ob1lUSTFOanBtTldFeE9XUmhPVEV5TldSbU56WTNObVF4WmpGbVpETTFZekkzWmpCaE5UWTBPV1k0TXpaall6RXhZekEwWmpKalkySm1NbVJrTkRGak1URTBZek13SW4xOUxDSmxlR1ZqZFhSdmNpSTZleUp1WVcxbElqb2lhRzl6ZENJc0ltTnZibVpwYm1Wa0lqcG1ZV3h6Wlgwc0luQnZiR2xqZVNJNmV5SnlaWFpwYzJsdmJpSTZJamhrTVdVd04ySXpZelJtTldFMk9UYzRPRFk1TlRBME1UTXlZak5qTkdRMVpUWm1OekE0TVRraUxDSmpiR0ZwYlhNaU9sc2ljMmhoTWpVMk9qRTRaVEV4TXpWaVpEWXlaR013WldSaU9HUTNaREE0TW1ReVpHWmxZVFF4T1RBelltRmhabUl3TXpKbU5EUmtZelJsWW1NeE9UQmhPVFkxWTJVek16WWlMQ0p6YUdFeU5UWTZNams1WkRBd09XTXlOek01Tm1abE4yRXpNRGd6TlRRMFpqYzNNR1F6WldSbE5EQXpORGhtWW1Rd05qVTVORGM1TVdRek5ETmxOR013TnpSaE16WmlOQ0pkZlN3aVlYUWlPaUl5TURJMkxURXlMVEkwVkRBd09qQXdPakF3V2lJc0luSmxjRzl6YVhSdmNua2lPaUpvZEhSd2N6b3ZMMmRwZEdoMVlpNWpiMjB2WVdOdFpTOXphRzl3SWl3aWNtVjJhWE5wYjI0aU9pSTRaREZsTURkaU0yTTBaalZoTmprM09EZzJPVFV3TkRFek1tSXpZelJrTldVMlpqY3dPREU1SW4xOSIsInBheWxvYWRUeXBlIjoiYXBwbGljYXRpb24vdm5kLmluLXRvdG8ranNvbiIsInNpZ25hdHVyZXMiOlt7ImtleWlkIjoiU0hBMjU2OmZlODVKa0lqbzhWUGUrWHFYSkdINU1hdTFFTUZkSzFPZEt2SlVGaWN5QTgiLCJzaWciOiItLS0tLUJFR0lOIFNTSCBTSUdOQVRVUkUtLS0tLVxuVTFOSVUwbEhBQUFBQVFBQUFETUFBQUFMYzNOb0xXVmtNalUxTVRrQUFBQWdpb2pqM1hRSjhaWDlVdHN0UExwZGNzcG5DYlxuOGRsQkliODNTSUFiUVBiMXdBQUFBTWRHbHRZbVZ5TFdOc1lXbHRBQUFBQUFBQUFBWnphR0UxTVRJQUFBQlRBQUFBQzNOelxuYUMxbFpESTFOVEU1QUFBQVFNeFVRTm0rS2tPMkY4aU5GTDhiN09oZ2VyWTVSYTBIMHVJaEpwRkM2OEdMMUl5Z1BFeWJScVxuVmNFWXlSdWlpT2I2UEg1bm5NZE4wMWN6YzJ4OWNVQXdVPVxuLS0tLS1FTkQgU1NIIFNJR05BVFVSRS0tLS0tXG4iLCJzaWduZXIiOiJob3N0In1dfQ==\"\n    },\n    {\n      \"repository\": \"acme/shop\",\n      \"component\": \"shop\",\n      \"channel\": \"beta\",\n      \"index\": \"sha256:fc34a96ca3b0e3585d6d04f4560641031b0f41e0cf42bc9507f51b9f76890bfc\",\n      \"digest\": \"sha256:36b3792d048413357caa3c091f931c144dd08d41bd60d20e687c1ce218dfa08c\",\n      \"predecessor\": null,\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaVptTXpOR0U1Tm1OaE0ySXdaVE0xT0RWa05tUXdOR1kwTlRZd05qUXhNRE14WWpCbU5ERmxNR05tTkRKaVl6azFNRGRtTlRGaU9XWTNOamc1TUdKbVl5SjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjSEp2Ylc5MGFXOXVMM1l4SWl3aWNISmxaR2xqWVhSbElqcDdJbU5vWVc1dVpXd2lPaUppWlhSaElpd2lZMjl0Y0c5dVpXNTBJam9pYzJodmNDSXNJblJ2SWpwN0luWmxjbk5wYjI0aU9pSXhMakF1TUNJc0ltbHVaR1Y0SWpvaWMyaGhNalUyT21aak16UmhPVFpqWVROaU1HVXpOVGcxWkRaa01EUm1ORFUyTURZME1UQXpNV0l3WmpReFpUQmpaalF5WW1NNU5UQTNaalV4WWpsbU56WTRPVEJpWm1NaWZTd2labkp2YlNJNmJuVnNiQ3dpY0hKbFpHVmpaWE56YjNJaU9tNTFiR3dzSW1GemEyVnlJam9pWTJraUxDSmpZWFZ6WlNJNmV5SndkV0pzYVhOb0lqcDdJbkpsZG1semFXOXVJam9pTkdZeVlUbGpNV1ExWlRaaU4yRTRaamt3TVRJek5EVTJOemc1TURFeU16UTFOamM0T1RCaFlpSXNJbWx1WkdWNElqb2ljMmhoTWpVMk9tWmpNelJoT1RaallUTmlNR1V6TlRnMVpEWmtNRFJtTkRVMk1EWTBNVEF6TVdJd1pqUXhaVEJqWmpReVltTTVOVEEzWmpVeFlqbG1Oelk0T1RCaVptTWlmWDBzSW1WNFpXTjFkRzl5SWpwN0ltNWhiV1VpT2lKamFTSXNJbU52Ym1acGJtVmtJanBtWVd4elpYMHNJbkJ2YkdsamVTSTZleUp5WlhacGMybHZiaUk2SWpSbU1tRTVZekZrTldVMllqZGhPR1k1TURFeU16UTFOamM0T1RBeE1qTTBOVFkzT0Rrd1lXSWlMQ0pqYkdGcGJYTWlPbHNpYzJoaE1qVTJPak0zTkRJM01EZGxNelEzTURFNU0ySm1ORGRpTW1GaE1XWXlOV1U1TUdZelpEQmtNR0l3WWpjMU9HSXlPREl5TTJNNU5HTTFNMlJpWTJZd05UVmhNREVpWFgwc0ltRjBJam9pTWpBeU5pMHhNaTB5TWxRd01Eb3dNRG93TUZvaUxDSnlaWEJ2YzJsMGIzSjVJam9pYUhSMGNITTZMeTluYVhSb2RXSXVZMjl0TDJGamJXVXZjMmh2Y0NJc0luSmxkbWx6YVc5dUlqb2lOR1l5WVRsak1XUTFaVFppTjJFNFpqa3dNVEl6TkRVMk56ZzVNREV5TXpRMU5qYzRPVEJoWWlKOWZRPT0iLCJwYXlsb2FkVHlwZSI6ImFwcGxpY2F0aW9uL3ZuZC5pbi10b3RvK2pzb24iLCJzaWduYXR1cmVzIjpbeyJzaWciOiJNRVVDSURkSFg2bGt1K0VNMEVVcHB6ZkVvWmxzaUp6NXdMVlN1SFlNZGNSeG5TSFpBaUVBOGR0UjhFeFZPT1JUWjJTbkdjYXlIOTJEV1prWEtaemJ1UWlRajBpQmZOWT0iLCJzaWduZXIiOiJjaSIsIm1hdGVyaWFsIjp7ImNlcnRpZmljYXRlIjp7InJhd0J5dGVzIjoiTUlJRE1EQ0NBdFdnQXdJQkFnSVFQMHplckN5N1FVcmRoSnBtRXBGbnN6QUtCZ2dxaGtqT1BRUURBakFzTVJjd0ZRWURWUVFLREE1MGFXMWlaWEluY3lCMFpYTjBjekVSTUE4R0ExVUVBd3dJYzNSaGJtUXRhVzR3SGhjTk1qWXhNakk1TURRd09UUTFXaGNOTWpZeE1qSTVNRFF4T1RRMVdqQUFNRmt3RXdZSEtvWkl6ajBDQVFZSUtvWkl6ajBEQVFjRFFnQUVzYVVvTzQ4bmFqdG9aVzliQUpsZDdOcVhNRmtSd2xvTG1DQjVTRG9oUEYybXR2OW1xRnNFRU5jNmY0QnhmTXNHc2JvQTVIWnVqZVAvUG1XS3VtKzFGNk9DQWdNd2dnSC9NQTRHQTFVZER3RUIvd1FFQXdJSGdEQVRCZ05WSFNVRUREQUtCZ2dyQmdFRkJRY0RBekJYQmdOVkhSRUJBZjhFVFRCTGhrbG9kSFJ3Y3pvdkwyZHBkR2gxWWk1amIyMHZZV050WlM5emFHOXdMeTVuYVhSb2RXSXZkMjl5YTJac2IzZHpMM1JwYldKbGNpNTViV3hBY21WbWN5OW9aV0ZrY3k5dFlXbHVNRHNHQ2lzR0FRUUJnNzh3QVFnRUxRd3JhSFIwY0hNNkx5OTBiMnRsYmk1aFkzUnBiMjV6TG1kcGRHaDFZblZ6WlhKamIyNTBaVzUwTG1OdmJUQlpCZ29yQmdFRUFZTy9NQUVKQkVzTVNXaDBkSEJ6T2k4dloybDBhSFZpTG1OdmJTOWhZMjFsTDNOb2IzQXZMbWRwZEdoMVlpOTNiM0pyWm14dmQzTXZkR2x0WW1WeUxubHRiRUJ5WldaekwyaGxZV1J6TDIxaGFXNHdPQVlLS3dZQkJBR0R2ekFCRFFRcURDZzBaakpoT1dNeFpEVmxObUkzWVRobU9UQXhNak0wTlRZM09Ea3dNVEl6TkRVMk56ZzVNR0ZpTUI4R0Npc0dBUVFCZzc4d0FRNEVFUXdQY21WbWN5OW9aV0ZrY3k5dFlXbHVNSUdMQmdvckJnRUVBZFo1QWdRQ0JIMEVld0I1QUhjQVhxWU5NKy9VaXQzakU5bDlrbnVIQktoRGdhZnZaaVNJMWJjZWdpSVFmU2NBQUFHaXYvMW9kd0FBQkFNQVNEQkdBaUVBcmZLY1BTOFVRaXZTeE05bEpxek0yYTBHM09ST0w3U3h1c20welVkNTJwZ0NJUURPdWFGamF6RFRHWGVtajAvVjJTUTVWNTJZdXJ2NjgzYVdibVNrT3duem1UQUtCZ2dxaGtqT1BRUURBZ05KQURCR0FpRUE2U0psbERFemQ4OWJNQTBYZUFsTFJSUzBvNWdxUGVCOFNXM2k4K0xCMHdjQ0lRQ1F0VGgyY2taTEVYSjZ0YTRmVStXVWNJMDhjLzN2Zkp3VHlIYjJ6SHhWMnc9PSJ9LCJ0bG9nRW50cmllcyI6W3sibG9nSW5kZXgiOiIxIiwibG9nSWQiOnsia2V5SWQiOiIzUTRJbWduVFg4Yml6U0ZGTHplYnlTSk1Cak1FWnoyUC96b0YvV3RTQU1VPSJ9LCJraW5kVmVyc2lvbiI6eyJraW5kIjoiZHNzZSIsInZlcnNpb24iOiIwLjAuMSJ9LCJpbnRlZ3JhdGVkVGltZSI6IjE3OTg1MTczODUiLCJpbmNsdXNpb25Qcm9taXNlIjp7InNpZ25lZEVudHJ5VGltZXN0YW1wIjoiTUVVQ0lBNW8rTU1WWHhuUW81WnA5RUE3aXdTMGxVeDVOOThTVjJiMGY4QUl0ZFhNQWlFQTJrTmRNc3ExRXdCcXFhZndoSk9vUXpjNTFCUTJGYTV2Z04vcmxyZWlRYU09In0sImluY2x1c2lvblByb29mIjp7ImxvZ0luZGV4IjoiMSIsInJvb3RIYXNoIjoiZ0E3K0FGbGVaaEFmcERvZzRLMG5JSldaYzY3TFU2YmFOdGlhU0VWUGJjWT0iLCJ0cmVlU2l6ZSI6IjIiLCJoYXNoZXMiOlsiZGY4QituQzdwb1VrMmpyYUQ5c0JUUyt5aFErOG9MTU5vYzUrSnNBQi9HVT0iXSwiY2hlY2twb2ludCI6eyJlbnZlbG9wZSI6Imh0dHA6Ly8xMjcuMC4wLjE6NTE0OTEgLSBzdGFuZC1pblxuMlxuZ0E3K0FGbGVaaEFmcERvZzRLMG5JSldaYzY3TFU2YmFOdGlhU0VWUGJjWT1cblxu4oCUIHN0YW5kLWluIDNRNEltakJGQWlFQXlkelQ0YWU2ek1SakVsQXlNT1lncmtDRi9RS3VCSGpWMUNwSlc2MU4vOGtDSUIxbVZ1TXV5VCs0NUNDRmJRVGFHOWVIZFUxS0Rna1pxRG1TcGY0Q3h6UkNcbiJ9fSwiY2Fub25pY2FsaXplZEJvZHkiOiJleUpoY0dsV1pYSnphVzl1SWpvaU1DNHdMakVpTENKcmFXNWtJam9pWkhOelpTSXNJbk53WldNaU9uc2laVzUyWld4dmNHVklZWE5vSWpwN0ltRnNaMjl5YVhSb2JTSTZJbk5vWVRJMU5pSXNJblpoYkhWbElqb2lNR1V6WXpOalltRXdORFU1WldFeVpHSTBaRFZqWWpobE1qUmpOalZqWldZNU5UTTVNekppTXpjeU5tSmxNRFkwT1RkbE1EaGpaak00TkRjeFkyVTNaU0o5TENKd1lYbHNiMkZrU0dGemFDSTZleUpoYkdkdmNtbDBhRzBpT2lKemFHRXlOVFlpTENKMllXeDFaU0k2SW1FelptUmpNell3TVdZd04yWTNZMlJtWVdaaU0yRXlNREJrTVRSaU16UmlabVEwWmpRMU9ESm1OVE5rWmpBNU5XWmtPR0ZqWVRWaFpUZGpPR0U1TWpjaWZTd2ljMmxuYm1GMGRYSmxjeUk2VzNzaWMybG5ibUYwZFhKbElqb2lUVVZWUTBsRVpFaFlObXhyZFN0RlRUQkZWWEJ3ZW1aRmIxcHNjMmxLZWpWM1RGWlRkVWhaVFdSalVuaHVVMGhhUVdsRlFUaGtkRkk0UlhoV1QwOVNWRm95VTI1SFkyRjVTRGt5UkZkYWExaExXbnBpZFZGcFVXb3dhVUptVGxrOUlpd2lkbVZ5YVdacFpYSWlPaUpNVXpCMFRGTXhRMUpWWkVwVWFVSkVVbFpLVlZOVldrcFJNRVpWVWxNd2RFeFRNSFJFVVhCT1UxVnNSVlJWVWtSUk1FWXdWakprUW1Rd2JFTlJWMlJLVlZaQmQyVnRWbmxSTTJzelZWWldlVnBIYUV0alJ6RkdZMFZhZFdNemNFSlRNRXB1V2pOR2IyRXljRkJWUmtaU1VrVkdjVkZZVGs1VmJVNHpSRkZ3UjFWV2JFVldiRVpTVXpCU1FrNVVRbWhXZWtad1YyeG9TbUp0VGpWUmFrSmhWMFUwZDFremNFWlZhekZDVDBWa1FrMVdWa1pSV0dRelUxZE5lbFZ0YUdsaVZrWXdXVlpqTUdRd2FHOVpNRFZPWVd4c05FUlJjRTVoYTJzeFZGVlNVbVF3T1ZWVlZFWllZVWRPVDFSWGNGcGxSVEZ4VTFSV1RsSkdSalJVTVZKU1RWWmtjVkZWUms1U2JYUXpVbGhrV2xORmRIWlhhMncyWVdwQ1JGRldSbHBUVlhSMlYydHNObUZxUWtWRVVYQkNWVmRPUlZWWFpFSlNXRTVvVmxjNVVFNUVhSFZaVjNBd1lqRndXRTlYU2tKVGJYaHJUakExZUZkRk1VZGhNVW96WWtjNVRXSlZUa05PVms1RllqSm9VVkpxU25Sa1NGazFZbGhHUjJNd1ZrWlViVTB5UkZGd2JVNUZTalJhYXpGNlVqTk9hV0l3UlRGVFJuQXhZVzFXVVV3eFFuUldNSFF4WWxOemVGSnFXbEJSTUVadVZGaGtibG93WjNaVVZVVXdVakJGZUZaWFVrVmtNRlpEVEROa1VsSlZSak5UVldodVVrVkdWVVJSY0VOYU1EVlhVMFpPVmxKVlVrVlJWWFJEV2pKa2VWRnRaRVpTYTBwU1dUQlNRbVZyU2xsUmJXUlBWbXRvVTFKVlNrSmFhbWhHVmtaU1ExUkhhSEppUnpsclUwWktNMWt6Y0haa2EzZDVXa2hDYTFJeVozaEVVWEJhWVZSV2NWbHFTWGRrYkd4WVZHNVNZVlY2YkRaWlZXTTFaREI0TlU1WE5XaFhSa3AyV2taa1NtUnRVWGxQV0d4b1RXeHdlbGxxVG10bGEzZDZWVzVDYVZZd2NITlpNbXN4VGxkS1dHVkZSbXBpVmxwMFJGRndhbVZVYkhaWGJHUkhZVEpPTlU5WVVscFdNbmd4VkZWU2VsSXdUbkJqTUdSQ1ZWWkdRMXA2WXpSa01FWlNXakJXVFZWWVpIbFpWV2hUVFVkT1NWUlVXazFsVkd0M1dXcEtNR0pIU25CT1YyaGFUVEZLZDBSUmNHbE5hbFkyVkVjeGEyTkhVa2hoUkVaYVlteGFObGRzYUV0aGJVbDVUbFJDWVZaNlZYZFVSekZQWkcxS1ZWRnNjRU5hTWpsNVVXMWtSbEpWUmxwVWVUbE9VVlZXUzFGclZucFVWazVZWVVSQ2ExTkZTalpFVVhCUVlWUm9NbGRxU25OTlIwWkpWbTFzVFdKVk5USlpiRTAxWVVacmVVMVhlRTFOTURWMldXcE9RbVJyZUhSYVNFSnJVakpuZUZkWGF6Vk5Na2w2VTI1S1lXSllhREphUkU1T1pHMVNTR0pJVWxwaVZsbzFSRkZ3VFdKdGVEQlphMVpEWlZad1dGZHVjRTFOYldoelYxWmtVMlZyZDNsTlYyaG9WbnBTTTFRd1JscFRNSFF6VjFWS1ExRlZaRVZrYm5CQ1VXdFNVbFZZUmtWUk1tTjNWMjF3UzJGRk9WaFVXR2hoVWtaYWMwUlJjRTlpVld0NlYxWlNiMkpWT1ZWUldHaE9ZV3N3ZDFSc1VscE5NRGxGWVROa1RsWkZiRFpVYTFKV1RXczFObHA2Vms1U01GcHdWRlZKTkZJd1RuQmpNR1JDVlZaR1ExcDZZelJrTUVaU1RrVldSbFZZWkZGRVVYQnFZbFphZEZremF6VmlNWEJZVW0xMGFtVlViREJYVm1SelpGVXhTbEl3ZUVOYU1qbDVVVzFrUmxKVlJtdFhhbFpDV2pGR1JGRnJaM2RTVjFZelVXcFdRbE5IVGtKWFNFWmFWR3N3Y2t3eFZuQmtSRTV4UkZGd1JrOVhkelZoTWpVeFUwVktUR0ZGVW01WlYxb3lWMjFzVkZOVVJtbFpNbFp1WVZWc1VscHNUbXBSVlVaQ1VqSnNNa3g2Um5aYVNHUkNVVlZLUWxSVlJsUlNSVXBJVVZkc1JsRllTbTFUTWs1UlZYcG9Wa1JSY0ZKaFdGcFVaVVV3TldKRmNIaGxhekI1V1ZSQ1NFMHdPVk5VTUhjelZUTm9NV015TUhkbGJGWnJUbFJLZDFvd1RrcFZWVkpRWkZkR1IyRnRSalpTUmxKSVYwZFdkR0ZxUVhaV2FrcFVWVlJXVjA1VVNscEVVWEF4WTI1Wk1rOUVUbWhXTWtwMFZUSjBVR1F5TlRaaVZsSkNVekJLYmxvelJtOWhNbkJRVlVaR1VsSkZSbTVVYTNCQ1VrVktTRkZYYkVaUlZGcFVVMjE0YzFKRlZqWmFSR2MxV1dzeFFrMUdhR3hSVjNoTlJGRndVMVZzVFhkaWVsWnVZMVpDYkZGcWFGUldlazV3VDBOMFRWRnFRak5aTUU1S1ZWVk9VbVJHVW05TmJVNXlWMnQ0UmxkRmJ6SmtSMFV3V214VmNsWXhWbXBUVkVFMFdYazRlbVJ0V2t0a01WSTFVMGRKZVVSUmNEWlRTR2hYVFc1ak9WQlJNRXRNVXpCMFRGTXhSbFJyVVdkUk1GWlRWa1ZzUjFOVlRrSldSVlYwVEZNd2RFeFJNRXNpZlYxOWZRPT0ifV0sInRpbWVzdGFtcFZlcmlmaWNhdGlvbkRhdGEiOnt9fX1dfQ==\"\n    }\n  ]\n}\n",
        ),
        (
            "Published",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A publish\",\n  \"description\": \"A version of a component was published: its name moved to its index in the store the host binds. It carries the publish's signed link to its landing whole, where the publish signed one, each output of the version, and the version's notes with their text and their digest.\",\n  \"x-permission\": \"timber.publish\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"repository\",\n    \"component\",\n    \"version\",\n    \"tag\",\n    \"revision\",\n    \"branch\",\n    \"index\",\n    \"store\",\n    \"notes\",\n    \"outputs\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"component\": {\n      \"$ref\": \"shared.schema.json#/$defs/component\"\n    },\n    \"version\": {\n      \"$ref\": \"shared.schema.json#/$defs/version\"\n    },\n    \"tag\": {\n      \"description\": \"The tag the version was claimed under in the history.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision the version was published from.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"branch\": {\n      \"description\": \"The branch the revision landed on.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"index\": {\n      \"description\": \"The digest of the version's index.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"store\": {\n      \"description\": \"The store the index was offered to, as the host's bindings name it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"notes\": {\n      \"description\": \"The version's notes, where its index names notes, or null: what they were rendered from, their text as timber rendered it at the offer, or its first part where the whole is longer than the store keeps, and the digest of the whole. Notes of any length are published: timber refuses no version for them.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"last\", \"commits\", \"text\", \"digest\"],\n      \"properties\": {\n        \"last\": {\n          \"description\": \"The last release tag, as the history spells it, or null where there is none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"commits\": {\n          \"description\": \"Each commit the notes were rendered from, in the order the history gives them.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"shared.schema.json#/$defs/revision\"\n          }\n        },\n        \"text\": {\n          \"description\": \"The notes, as timber rendered them at the offer, with a stand-in for each path of a person's computer, `<path>` or `<home>`, and for each secret, `<secret>`, that they name: whole where they then hold at most 65,536 characters, counted as UTF-16 code units, and otherwise their first part, as many whole lines as fit, cut after a line's end and never inside a line. It is empty only where `cut` is true and the first line alone is longer than that.\",\n          \"type\": \"string\",\n          \"maxLength\": 65536\n        },\n        \"cut\": {\n          \"description\": \"True where `text` is only the first part of the notes; left out, and never false, where `text` is the whole.\",\n          \"type\": \"boolean\"\n        },\n        \"digest\": {\n          \"description\": \"The digest of the whole notes as rendered, cut here or not and with no stand-in: of the notes' artifact, as the version's index names it. So a text that holds a stand-in, or that was cut, has another digest.\",\n          \"$ref\": \"shared.schema.json#/$defs/digest\"\n        }\n      }\n    },\n    \"outputs\": {\n      \"description\": \"Each output of the version, in the order its index names them; empty where the version has none.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"name\", \"digest\", \"projection\"],\n        \"properties\": {\n          \"name\": {\n            \"description\": \"The artifact's name in its ecosystem, as the version's index says it.\",\n            \"type\": \"string\",\n            \"minLength\": 1\n          },\n          \"digest\": {\n            \"description\": \"The digest of the output's artifact, as the version's index names it.\",\n            \"$ref\": \"shared.schema.json#/$defs/digest\"\n          },\n          \"projection\": {\n            \"description\": \"The artifact's ecosystem, as the version's index says it, such as `file`, `npm`, `cargo` or `image`.\",\n            \"type\": \"string\",\n            \"minLength\": 1\n          },\n          \"address\": {\n            \"description\": \"Where the output is got, where its projection has an address: a file's `https` URL, or an image's reference on its registry; left out where the output is got through timber on a person's machine, as an npm or Cargo package is.\",\n            \"type\": \"string\",\n            \"pattern\": \"^\\\\S+$\"\n          }\n        }\n      }\n    },\n    \"link\": {\n      \"description\": \"The publish's signed link to its landing, whole; left out where the publish signed none, as one rebuilt from an index that carries none.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"digest\", \"envelope\"],\n      \"properties\": {\n        \"digest\": {\n          \"description\": \"The digest of the link's envelope.\",\n          \"$ref\": \"shared.schema.json#/$defs/digest\"\n        },\n        \"envelope\": {\n          \"description\": \"The link's envelope whole, as signed and attached beside the index.\",\n          \"$ref\": \"shared.schema.json#/$defs/envelope\"\n        }\n      }\n    },\n    \"at\": {\n      \"description\": \"When the version was published.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/shop\",\n      \"component\": \"shop\",\n      \"version\": \"1.1.0\",\n      \"tag\": \"v1.1.0\",\n      \"revision\": \"8d1e07b3c4f5a6978869504132b3c4d5e6f70819\",\n      \"branch\": \"main\",\n      \"index\": \"sha256:f5a19da9125df7676d1f1fd35c27f0a5649f836cc11c04f2ccbf2dd41c114c30\",\n      \"store\": \"registry, registry.acme.example\",\n      \"notes\": {\n        \"last\": \"v1.0.0\",\n        \"commits\": [\"8d1e07b3c4f5a6978869504132b3c4d5e6f70819\"],\n        \"text\": \"- fix: read <path>\\n\",\n        \"digest\": \"sha256:565a3bdb502e64dcb3afb870e07cb8b0fcb18f71c8f7a04c49cff2ae5067b239\"\n      },\n      \"outputs\": [\n        {\n          \"name\": \"web.tar.gz\",\n          \"digest\": \"sha256:6cb7283b96845fbca70a333fbba109a9c25850c244aa0199cc8a139433713adb\",\n          \"projection\": \"file\",\n          \"address\": \"https://registry.acme.example/acme/shop/shop/1.1.0/web.tar.gz\"\n        },\n        {\n          \"name\": \"acme-shop\",\n          \"digest\": \"sha256:18903cba8e3542b1a9b4924e12789158a887194561a4fce68f4aa18267a0ea1d\",\n          \"projection\": \"npm\"\n        },\n        {\n          \"name\": \"shop-image\",\n          \"digest\": \"sha256:18f768e2fcac5095922c7bd4157ddfc02ef3242c1f5087ad2ff8b6fcdf979330\",\n          \"projection\": \"image\",\n          \"address\": \"registry.acme.example/acme/shop/shop@sha256:18f768e2fcac5095922c7bd4157ddfc02ef3242c1f5087ad2ff8b6fcdf979330\"\n        }\n      ],\n      \"link\": {\n        \"digest\": \"sha256:cf2000dd272ef4f4f024e62a4113585b32a18586a33aced65ba7262a8fb60c35\",\n        \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKdVlXMWxJam9pYVc1a1pYZ2lMQ0prYVdkbGMzUWlPbnNpYzJoaE1qVTJJam9pWmpWaE1UbGtZVGt4TWpWa1pqYzJOelprTVdZeFptUXpOV015TjJZd1lUVTJORGxtT0RNMlkyTXhNV013TkdZeVkyTmlaakprWkRReFl6RXhOR016TUNKOWZWMHNJbkJ5WldScFkyRjBaVlI1Y0dVaU9pSm9kSFJ3Y3pvdkwybHVMWFJ2ZEc4dWFXOHZZWFIwWlhOMFlYUnBiMjR2YkdsdWF5OTJNQzR6SWl3aWNISmxaR2xqWVhSbElqcDdJbTVoYldVaU9pSndkV0pzYVhOb0lpd2liV0YwWlhKcFlXeHpJanBiZXlKdVlXMWxJam9pYzI5MWNtTmxJaXdpWkdsblpYTjBJanA3SW1kcGRFTnZiVzFwZENJNklqaGtNV1V3TjJJell6Um1OV0UyT1RjNE9EWTVOVEEwTVRNeVlqTmpOR1ExWlRabU56QTRNVGtpZlN3aWRYSnBJam9pWjJsMEsyaDBkSEJ6T2k4dloybDBhSFZpTG1OdmJTOWhZMjFsTDNOb2IzQkFjbVZtY3k5b1pXRmtjeTl0WVdsdUlpd2lZVzV1YjNSaGRHbHZibk1pT25zaVkyOXRjRzl1Wlc1MElqb2ljMmh2Y0NKOWZTeDdJbTVoYldVaU9pSjJaWEprYVdOMExURWlMQ0prYVdkbGMzUWlPbnNpYzJoaE1qVTJJam9pTWprNVpEQXdPV015TnpNNU5tWmxOMkV6TURnek5UUTBaamMzTUdRelpXUmxOREF6TkRobVltUXdOalU1TkRjNU1XUXpORE5sTkdNd056UmhNelppTkNKOWZWMTlmUT09IiwicGF5bG9hZFR5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIiwic2lnbmF0dXJlcyI6W3sia2V5aWQiOiJTSEEyNTY6ZmU4NUprSWpvOFZQZStYcVhKR0g1TWF1MUVNRmRLMU9kS3ZKVUZpY3lBOCIsInNpZyI6Ii0tLS0tQkVHSU4gU1NIIFNJR05BVFVSRS0tLS0tXG5VMU5JVTBsSEFBQUFBUUFBQURNQUFBQUxjM05vTFdWa01qVTFNVGtBQUFBZ2lvamozWFFKOFpYOVV0c3RQTHBkY3NwbkNiXG44ZGxCSWI4M1NJQWJRUGIxd0FBQUFNZEdsdFltVnlMV05zWVdsdEFBQUFBQUFBQUFaemFHRTFNVElBQUFCVEFBQUFDM056XG5hQzFsWkRJMU5URTVBQUFBUVB4NVB3TGFqaUdGdkRBTk5XNUczVVN0ODJ3NldXdXlWWUFFS2piMmoxZUVBVGFsOUt3djdGXG5abU5QcW9JVFBoc29JREZmN0UraVpIancyQ2xvSnhTd2M9XG4tLS0tLUVORCBTU0ggU0lHTkFUVVJFLS0tLS1cbiIsInNpZ25lciI6Imhvc3QifV19\"\n      },\n      \"at\": \"2026-12-23T23:59:30Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"repository\",\n      \"version\": \"1.0.0\",\n      \"tag\": \"v1.0.0\",\n      \"revision\": \"77b0e3d9a1c2b3d4e5f6a7b8c9d0e1f2a3b4c5d6\",\n      \"branch\": \"main\",\n      \"index\": \"sha256:5c4b3a2f1e0d9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d9e8d7c6b5a4f\",\n      \"store\": \"layout, /srv/timber\",\n      \"notes\": null,\n      \"outputs\": [],\n      \"at\": \"2026-12-07T09:31:44Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"repository\",\n      \"version\": \"2.0.0\",\n      \"tag\": \"v2.0.0\",\n      \"revision\": \"9c1e3b5d7f9a1c3e5b7d9f1a3c5e7b9d1f3a5c7e\",\n      \"branch\": \"main\",\n      \"index\": \"sha256:1e3b5d7f9a1c3e5b7d9f1a3c5e7b9d1f3a5c7e9b1d3f5a7c9e1b3d5f7a9c1e3b\",\n      \"store\": \"layout, /srv/timber\",\n      \"notes\": {\n        \"last\": \"v1.0.0\",\n        \"commits\": [\"9c1e3b5d7f9a1c3e5b7d9f1a3c5e7b9d1f3a5c7e\"],\n        \"text\": \"## 2.0.0\\n\\n- The first command runs with no setup.\\n\",\n        \"cut\": true,\n        \"digest\": \"sha256:17082927a53dd35ae94c7f7c1b5cc198e4de82cee80907b4decf3535f1e0be59\"\n      },\n      \"outputs\": [],\n      \"at\": \"2026-12-20T09:12:30Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Refused",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A refusal\",\n  \"description\": \"An act was refused: a publish, a promotion, an apply or the record of a signed policy, with the refusing source's words verbatim, and the signed policy offered that it refuses, where it refuses one.\",\n  \"x-permission\": \"timber.refuse\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"repository\",\n    \"act\",\n    \"branch\",\n    \"revision\",\n    \"component\",\n    \"version\",\n    \"channel\",\n    \"installation\",\n    \"index\",\n    \"source\",\n    \"words\",\n    \"offer\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"act\": {\n      \"description\": \"The act refused: a publish, a promotion, an apply or the record of a signed policy.\",\n      \"type\": \"string\",\n      \"enum\": [\"publish\", \"promote\", \"apply\", \"policy\"]\n    },\n    \"branch\": {\n      \"description\": \"The branch the act was asked of, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision the act was of, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"component\": {\n      \"description\": \"The component the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"version\": {\n      \"description\": \"The version the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"channel\": {\n      \"description\": \"The channel the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"installation\": {\n      \"description\": \"The installation the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"index\": {\n      \"description\": \"The digest of the index the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"source\": {\n      \"description\": \"The source that refused.\",\n      \"$ref\": \"shared.schema.json#/$defs/source\"\n    },\n    \"words\": {\n      \"description\": \"The refusal as timber answered it, with the refusing source's own words verbatim.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"offer\": {\n      \"description\": \"The signed policy offered that the refusal answers, or null where it refuses no offer. It is an offer's id, as `offer` is written.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"at\": {\n      \"description\": \"When the act was refused.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/shop\",\n      \"act\": \"policy\",\n      \"branch\": \"main\",\n      \"revision\": \"8d1e07b3c4f5a6978869504132b3c4d5e6f70819\",\n      \"component\": null,\n      \"version\": null,\n      \"channel\": null,\n      \"installation\": null,\n      \"index\": null,\n      \"source\": {\n        \"seam\": \"signer\",\n        \"profile\": \"ledger\"\n      },\n      \"words\": \"refused: the signed policy counts for no channel, since its signer is no counted approver; @release may sign this change\",\n      \"offer\": \"019b2a4c-6e80-7a12-8b34-5c6d7e8f9a0b\",\n      \"at\": \"2026-12-15T11:06:20Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"act\": \"promote\",\n      \"branch\": \"main\",\n      \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n      \"component\": \"lib\",\n      \"version\": \"0.2.0\",\n      \"channel\": \"stable\",\n      \"installation\": null,\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"source\": {\n        \"seam\": \"policy\",\n        \"profile\": \"file\"\n      },\n      \"words\": \"refused: the version 0.2.0 lacks the claim `test` that the channel stable requires\",\n      \"offer\": null,\n      \"at\": \"2026-12-07T09:41:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "Reported",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A report\",\n  \"description\": \"An apply signed a report of what an installation runs: the report's claim whole, as signed, about the index it converged on.\",\n  \"x-permission\": \"timber.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"component\", \"installation\", \"channel\", \"index\", \"digest\", \"envelope\"],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"component\": {\n      \"$ref\": \"shared.schema.json#/$defs/component\"\n    },\n    \"installation\": {\n      \"$ref\": \"shared.schema.json#/$defs/installation\"\n    },\n    \"channel\": {\n      \"description\": \"The channel the installation follows.\",\n      \"$ref\": \"shared.schema.json#/$defs/channel\"\n    },\n    \"index\": {\n      \"description\": \"The digest of the index the report is about.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"digest\": {\n      \"description\": \"The digest of the report's envelope.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"envelope\": {\n      \"$ref\": \"shared.schema.json#/$defs/envelope\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/shop\",\n      \"component\": \"shop\",\n      \"installation\": \"production\",\n      \"channel\": \"beta\",\n      \"index\": \"sha256:f5a19da9125df7676d1f1fd35c27f0a5649f836cc11c04f2ccbf2dd41c114c30\",\n      \"digest\": \"sha256:7e436cf0e021f511b9fea29231644addf3f7dd28e47d2bfbf2380a63ac2b17be\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKa2FXZGxjM1FpT25zaWMyaGhNalUySWpvaVpqVmhNVGxrWVRreE1qVmtaamMyTnpaa01XWXhabVF6TldNeU4yWXdZVFUyTkRsbU9ETTJZMk14TVdNd05HWXlZMk5pWmpKa1pEUXhZekV4TkdNek1DSjlmVjBzSW5CeVpXUnBZMkYwWlZSNWNHVWlPaUpvZEhSd2N6b3ZMM1JwYldKbGNpNWtaWFl2WTJ4aGFXMHZjbVZ3YjNKMEwzWXhJaXdpY0hKbFpHbGpZWFJsSWpwN0ltbHVjM1JoYkd4aGRHbHZiaUk2SW5CeWIyUjFZM1JwYjI0aUxDSmpiMjF3YjI1bGJuUWlPaUp6YUc5d0lpd2lZMmhoYm01bGJDSTZJbUpsZEdFaUxDSjJaWEp6YVc5dUlqb2lNUzR4TGpBaUxDSnBibVJsZUNJNkluTm9ZVEkxTmpwbU5XRXhPV1JoT1RFeU5XUm1OelkzTm1ReFpqRm1aRE0xWXpJM1pqQmhOVFkwT1dZNE16WmpZekV4WXpBMFpqSmpZMkptTW1Sa05ERmpNVEUwWXpNd0lpd2ljblZ1Y3lJNkluTm9ZVEkxTmpwbU5XRXhPV1JoT1RFeU5XUm1OelkzTm1ReFpqRm1aRE0xWXpJM1pqQmhOVFkwT1dZNE16WmpZekV4WXpBMFpqSmpZMkptTW1Sa05ERmpNVEUwWXpNd0lpd2lZMjl1ZG1WeVoyVmtYMkYwSWpvaU1qQXlOaTB4TWkweU1sUXdNRG93TURvd01Gb2lMQ0poZENJNklqSXdNall0TVRJdE1qSlVNREE2TURBNk1EQmFJaXdpWTNKbFpHVnVkR2xoYkhNaU9uc2lSRVZRVEU5WlgxUlBTMFZPSWpvaWFHMWhZeTF6YUdFeU5UWTZPV1F4WVRCaE1qVTROV1JqTnpRd05pSjlMQ0p5WlhCdmMybDBiM0o1SWpvaWFIUjBjSE02THk5bmFYUm9kV0l1WTI5dEwyRmpiV1V2YzJodmNDSXNJbkpsZG1semFXOXVJam9pT0dReFpUQTNZak5qTkdZMVlUWTVOemc0TmprMU1EUXhNekppTTJNMFpEVmxObVkzTURneE9TSjlmUT09IiwicGF5bG9hZFR5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIiwic2lnbmF0dXJlcyI6W3sia2V5aWQiOiJTSEEyNTY6ZmU4NUprSWpvOFZQZStYcVhKR0g1TWF1MUVNRmRLMU9kS3ZKVUZpY3lBOCIsInNpZyI6Ii0tLS0tQkVHSU4gU1NIIFNJR05BVFVSRS0tLS0tXG5VMU5JVTBsSEFBQUFBUUFBQURNQUFBQUxjM05vTFdWa01qVTFNVGtBQUFBZ2lvamozWFFKOFpYOVV0c3RQTHBkY3NwbkNiXG44ZGxCSWI4M1NJQWJRUGIxd0FBQUFNZEdsdFltVnlMV05zWVdsdEFBQUFBQUFBQUFaemFHRTFNVElBQUFCVEFBQUFDM056XG5hQzFsWkRJMU5URTVBQUFBUU9Gbkp0eVJJY09NNVhLMkpPeWQ1WWk4NE0vVjZMeVFDNTgrcXRweW1nUno5WDhLVi9KZWNDXG5CT0hlaU93VmljaFRsSFQzTXY1TGNLeGtGT08yRVd4d2M9XG4tLS0tLUVORCBTU0ggU0lHTkFUVVJFLS0tLS1cbiIsInNpZ25lciI6Imhvc3QifV19\"\n    }\n  ]\n}\n",
        ),
        (
            "RunCarried",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A carried run\",\n  \"description\": \"timber on a host carried one signed run of checks into this store, unchanged, so that timber's CI jobs read it here and check its signature with no other store: the repository, the commit that the run ran on, and the run's envelope whole, as its signer wrote it, with the envelope's digest. The run is an in-toto Test Result, and the checks that ran, their outcomes, the system and the signer stand inside the envelope alone, since nobody signed a copy beside it. timber carries a run that passed and one that failed, and the event says neither.\",\n  \"x-permission\": \"timber.carry\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"revision\", \"digest\", \"envelope\"],\n  \"properties\": {\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"revision\": {\n      \"description\": \"The commit that the run ran on, the combination that its Test Result's `configuration` names: for a landing's result the commit that the landing tested, and for a check that ran later the landed revision.\",\n      \"$ref\": \"shared.schema.json#/$defs/commit\"\n    },\n    \"digest\": {\n      \"description\": \"The SHA-256 of the bytes that `envelope` holds, by which a host finds a run that another host carried, and a move names a run that it counted.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"envelope\": {\n      \"$ref\": \"shared.schema.json#/$defs/envelope\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/shop\",\n      \"revision\": \"8d1e07b3c4f5a6978869504132b3c4d5e6f70819\",\n      \"digest\": \"sha256:299d009c27396fe7a3083544f770d3ede40348fbd06594791d343e4c074a36b4\",\n      \"envelope\": \"eyJwYXlsb2FkIjoiZXlKZmRIbHdaU0k2SW1oMGRIQnpPaTh2YVc0dGRHOTBieTVwYnk5VGRHRjBaVzFsYm5RdmRqRWlMQ0p6ZFdKcVpXTjBJanBiZXlKdVlXMWxJam9pYzJodmNEcDBaWE4wUUhnNE5sODJOQzFzYVc1MWVDSXNJbVJwWjJWemRDSTZleUp6YUdFeU5UWWlPaUl6TUdVNE9UQmtZVGMyTVRjd09EQXlOREk1WTJZM01EZzNaRE5qTlRrMU4yUXhZMk16WTJKbVptUXdNbUptTlRZek9ESmhZams1T0RWa1pEVmtaVGRtSW4xOVhTd2ljSEpsWkdsallYUmxWSGx3WlNJNkltaDBkSEJ6T2k4dmFXNHRkRzkwYnk1cGJ5OWhkSFJsYzNSaGRHbHZiaTkwWlhOMExYSmxjM1ZzZEM5Mk1DNHhJaXdpY0hKbFpHbGpZWFJsSWpwN0luSmxjM1ZzZENJNklsQkJVMU5GUkNJc0ltTnZibVpwWjNWeVlYUnBiMjRpT2x0N0ltNWhiV1VpT2lKamIyMWlhVzVoZEdsdmJpSXNJbVJwWjJWemRDSTZleUpuYVhSRGIyMXRhWFFpT2lJNFpERmxNRGRpTTJNMFpqVmhOamszT0RnMk9UVXdOREV6TW1Jell6UmtOV1UyWmpjd09ERTVJbjBzSW1GdWJtOTBZWFJwYjI1eklqcDdJbUp5WVc1amFDSTZJbTFoYVc0aWZYMHNleUp1WVcxbElqb2laWGhsWTNWMGIzSWlMQ0pqYjI1MFpXNTBJam9pWTBoS2Rsa3lWbnBqZHowOUlpd2lZVzV1YjNSaGRHbHZibk1pT25zaWMzbHpkR1Z0SWpvaWVEZzJYelkwTFd4cGJuVjRJaXdpWTI5dVptbHVaV1FpT21aaGJITmxMQ0poZENJNklqSXdNall0TVRBdE1UbFVNVEk2TURBNk1EQmFJbjE5WFN3aWNHRnpjMlZrVkdWemRITWlPbHNpYzJodmNEcDBaWE4wUUhnNE5sODJOQzFzYVc1MWVDSmRMQ0ozWVhKdVpXUlVaWE4wY3lJNlcxMHNJbVpoYVd4bFpGUmxjM1J6SWpwYlhYMTkiLCJwYXlsb2FkVHlwZSI6ImFwcGxpY2F0aW9uL3ZuZC5pbi10b3RvK2pzb24iLCJzaWduYXR1cmVzIjpbeyJrZXlpZCI6IlNIQTI1Njo0QTlqeVpCT2huS1p2Y0dRNlRSRmJmNUd5bWI0MUFmWXZZYVZtV0hEK0c0Iiwic2lnIjoiTFMwdExTMUNSVWRKVGlCVFUwZ2dVMGxIVGtGVVZWSkZMUzB0TFMwS1ZURk9TVlV3YkVoQlFVRkJRVkZCUVVGRVRVRkJRVUZNWXpOT2IweFhWbXROYWxVeFRWUnJRVUZCUVdkblZHd3pSSEZvT1VZeE9WZHZNVkp0ZHpCNEszcE5kVTVwY0FwSE1EZHFaV2xZWmxsUVZ6UXZTbk0xVVVGQlFVRkxZeko0TVdGWFRteE1XRW94WW1kQlFVRkJRVUZCUVVGSFl6Sm9hRTVVUlhsQlFVRkJWWGRCUVVGQmRIcGpNbWQwQ2xwWFVYbE9WRlY0VDFGQlFVRkZRbGRxTm5kWVVGZHVNM1E1ZDNKMFJFVnJXa0Z1YkhkaFN6UmhlWHAwU21SdWVYTkdkVGx6VTJoaGNGZDJObmw0Y0dSV1MxVlBVMFFLYzNsbFNYaGxjamhIV1RNeWRsbFBiazFsSzBjNVFYbHJia0pNTWpCUENpMHRMUzB0UlU1RUlGTlRTQ0JUU1VkT1FWUlZVa1V0TFMwdExRbz0iLCJzaWduZXIiOiJxdWV1ZSJ9XX0=\"\n    }\n  ]\n}\n",
        ),
        (
            "SignedPolicyOffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A signed policy offered\",\n  \"description\": \"A member offered their signature of a change of the policy that waits, for timber to hold or refuse: timber's `policy_change` statement over a landed revision, as the policy gave it, and the `sshsig` that the member's key made over its DSSE encoding. It names no member: timber reads who signed from the key, through the account's ledger.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"id\", \"repository\", \"branch\", \"revision\", \"statement\", \"signature\", \"at\"],\n  \"properties\": {\n    \"id\": {\n      \"description\": \"The offer's id, which timber's hold or refusal of it names.\",\n      \"$ref\": \"shared.schema.json#/$defs/offer\"\n    },\n    \"repository\": {\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The branch that landed the revision.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision whose policy the statement is about.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"statement\": {\n      \"description\": \"The bytes of the statement signed, byte for byte as the policy gave them, as base64.\",\n      \"$ref\": \"shared.schema.json#/$defs/base64\"\n    },\n    \"signature\": {\n      \"description\": \"The member's signature, made with their key itself: an `sshsig` in `timber-claim` over the DSSE encoding of the payload type `application/vnd.in-toto+json` and the statement.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the signature was offered.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"id\": \"019b2a4c-6e80-7a12-8b34-5c6d7e8f9a0b\",\n      \"repository\": \"acme/shop\",\n      \"branch\": \"main\",\n      \"revision\": \"8d1e07b3c4f5a6978869504132b3c4d5e6f70819\",\n      \"statement\": \"eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJzdWJqZWN0IjpbeyJkaWdlc3QiOnsic2hhMjU2IjoiYWU3MzYwMjFkMDhhZDVlMTlkOWFmYzVjOWM4YjlmMzRjMWJmZDYxZDJhMzdiYjc0NWZkOTcyMmRhMmUxYjE4YiJ9fV0sInByZWRpY2F0ZVR5cGUiOiJodHRwczovL3RpbWJlci5kZXYvY2xhaW0vcG9saWN5X2NoYW5nZS92MSIsInByZWRpY2F0ZSI6eyJyb290cyI6W3sibmFtZSI6ImFjbWUiLCJwYXRoIjoiLmNvbmZpZy9hY21lLmpzb24iLCJkaWdlc3QiOiJzaGEyNTY6NDdiYmFiNTA0NzE2Yzg2OGYxNzI3YzEwMDJkMjVmZWJmMjYwMTYxNzJiNDYyMmFlYjdlNzcyMjA0YjVhNTRhNSJ9XSwicmVwb3NpdG9yeSI6Imh0dHBzOi8vZ2l0aHViLmNvbS9hY21lL3Nob3AiLCJyZXZpc2lvbiI6IjhkMWUwN2IzYzRmNWE2OTc4ODY5NTA0MTMyYjNjNGQ1ZTZmNzA4MTkifX0=\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg7UkoxijRwsbq6QM4kFmVYSlZJz\\npcY/k2NsFGFKyHN9EAAAAMdGltYmVyLWNsYWltAAAAAAAAAAZzaGE1MTIAAABTAAAAC3Nz\\naC1lZDI1NTE5AAAAQLvPVYqEnuHopby6weesWZtFH3CCfveisUBMlWqRjbyws1qaZ5AEwk\\nt0XZQF+3kWhqtyB87ruiEUdcX1Hs8GVwI=\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-15T11:05:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
