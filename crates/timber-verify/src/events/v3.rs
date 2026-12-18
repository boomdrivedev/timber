// Written by `weir schema gen` from version 3 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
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
///The policy a landed revision declares, recorded by its publish where it differs from the repository's newest: each installation with the channel it follows, what runs its apply and its address where the policy gives one, and each channel in force with its binding, the installations it comes after and its gate: its promotion policy, the claims a move into it requires and its approvers.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.Declared")]
#[serde(deny_unknown_fields)]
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
}
///`DeclaredChannelsItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DeclaredChannelsItem {
    ///The installations of the channel's component it comes after, in the order the policy writes them; empty where it comes after none.
    pub after: ::std::vec::Vec<Installation>,
    ///The gate's approvers: each team of the account that the channel's file names, as `@<name>`, in the order the policy names them; empty or left out where it names none, so that each member that may claim a promotion may approve a manual channel.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub approvers: ::std::vec::Vec<::std::string::String>,
    ///The channel of the same component this one is bound to, or null where it moves on each publish or by a promotion alone.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub bound_to: ::std::option::Option<::std::string::String>,
    pub channel: Channel,
    pub component: Component,
    ///The gate's promotion policy: auto, a channel the policy's move moves once the claims it requires are there, or manual, one that waits for a person's move signed by an approver; left out where the policy gives the channel none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub policy: ::std::option::Option<DeclaredChannelsItemPolicy>,
    ///The gate's required checks: each claim a move into the channel requires, the claims each version requires first and then the channel's own, in the order a check judges them; empty or left out where it requires none.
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
///`DeclaredChannelsItemRequireItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DeclaredChannelsItemRequireItem {
    ///The check a verdict is for, by the name the landing gives it; left out where the claim names none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub check: ::std::option::Option<::std::string::String>,
    ///The installation a report is of; left out where the claim names none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub installation: ::std::option::Option<Installation>,
    ///The kind of claim required, by timber's name for it.
    pub kind: DeclaredChannelsItemRequireItemKind,
    ///The signers that may make the claim, by the names the policy gives them; empty where none may.
    pub signers: ::std::vec::Vec<::std::string::String>,
}
///The kind of claim required, by timber's name for it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum DeclaredChannelsItemRequireItemKind {
    #[serde(rename = "provenance")]
    Provenance,
    #[serde(rename = "verdict")]
    Verdict,
    #[serde(rename = "test")]
    Test,
    #[serde(rename = "review")]
    Review,
    #[serde(rename = "rebuild")]
    Rebuild,
    #[serde(rename = "acceptance")]
    Acceptance,
    #[serde(rename = "promotion")]
    Promotion,
    #[serde(rename = "carried")]
    Carried,
    #[serde(rename = "layout_policy")]
    LayoutPolicy,
    #[serde(rename = "report")]
    Report,
    #[serde(rename = "link")]
    Link,
    #[serde(rename = "policy_change")]
    PolicyChange,
}
///`DeclaredInstallationsItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DeclaredInstallationsItem {
    ///The one https URL where the installation answers, as the policy writes `address`; left out where the policy gives none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub address: ::std::option::Option<::std::string::String>,
    ///What runs the installation's apply, as the policy writes `runs`, or null where it writes none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub applied_by: ::std::option::Option<DeclaredInstallationsItemAppliedBy>,
    ///The channel the installation follows: the one made for it where it waits or comes after another.
    pub channel: Channel,
    ///The component of the channel the installation follows.
    pub component: Component,
    pub installation: Installation,
}
///What runs the installation's apply, as the policy writes `runs`, or null where it writes none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DeclaredInstallationsItemAppliedBy {
    ///The binding: the repository's CI service, a kind that a host of the drive takes, or a scheduler on its own clock.
    pub by: DeclaredInstallationsItemAppliedByBy,
    ///The binding's one name, as the policy writes it.
    pub name: ::std::string::String,
}
///The binding: the repository's CI service, a kind that a host of the drive takes, or a scheduler on its own clock.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum DeclaredInstallationsItemAppliedByBy {
    #[serde(rename = "ci")]
    Ci,
    #[serde(rename = "kind")]
    Kind,
    #[serde(rename = "schedule")]
    Schedule,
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
///A signed claim's envelope whole, as signed: the base64 of its canonical JSON, the bytes whose SHA-256 is its digest.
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
///A member signed the policy at a landed revision: the claim whole, as signed, about the policy file's digest, naming each root file with its digest. It counts for each channel whose counted approvers include its signer, once its policy changes who signs a person's move.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.PolicySigned")]
#[serde(deny_unknown_fields)]
pub struct PolicySigned {
    ///The branch whose landed revision the policy was read at.
    pub branch: ::std::string::String,
    ///The digest of the signed policy's envelope.
    pub digest: Digest,
    pub envelope: Envelope,
    ///The digest of the policy file at the revision, the claim's subject.
    pub policy: Digest,
    pub repository: Repository,
    ///The landed revision the signed policy is of.
    pub revision: Revision,
}
///An act was refused: a publish, the gate's judgment of a version, a promotion, an apply or the record of a signed policy, with the refusing source's words verbatim.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.Refused")]
#[serde(deny_unknown_fields)]
pub struct Refused {
    ///The act refused: a publish, the gate's judgment of a version, a promotion, an apply or the record of a signed policy.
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
///The act refused: a publish, the gate's judgment of a version, a promotion, an apply or the record of a signed policy.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RefusedAct {
    #[serde(rename = "publish")]
    Publish,
    #[serde(rename = "accept")]
    Accept,
    #[serde(rename = "promote")]
    Promote,
    #[serde(rename = "apply")]
    Apply,
    #[serde(rename = "policy")]
    Policy,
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
///The seam and the profile bound to it that answered, or the history or the host where no seam did.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Source {
    ///The profile bound to the seam, in the words its source names it by.
    pub profile: ::std::string::String,
    ///The seam, or the history or the host.
    pub seam: SourceSeam,
}
///The seam, or the history or the host.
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
    #[serde(rename = "ledger")]
    Ledger,
    #[serde(rename = "history")]
    History,
    #[serde(rename = "host")]
    Host,
}
impl ::livestore_schema::SchemaType for Channel {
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
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "bound_to",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("channel", <Channel as ::livestore_schema::SchemaType>::schema()),
            ("component", <Component as ::livestore_schema::SchemaType>::schema()),
            (
                "policy",
                <::std::option::Option<
                    DeclaredChannelsItemPolicy,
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
        ::livestore_schema::value_schema::struct_([
            (
                "check",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "installation",
                <::std::option::Option<
                    Installation,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "kind",
                <DeclaredChannelsItemRequireItemKind as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "signers",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredChannelsItemRequireItemKind {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "provenance",
            "verdict",
            "test",
            "review",
            "rebuild",
            "acceptance",
            "promotion",
            "carried",
            "layout_policy",
            "report",
            "link",
            "policy_change",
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
                "applied_by",
                <::std::option::Option<
                    DeclaredInstallationsItemAppliedBy,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("channel", <Channel as ::livestore_schema::SchemaType>::schema()),
            ("component", <Component as ::livestore_schema::SchemaType>::schema()),
            ("installation", <Installation as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredInstallationsItemAppliedBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "by",
                <DeclaredInstallationsItemAppliedByBy as ::livestore_schema::SchemaType>::schema(),
            ),
            ("name", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeclaredInstallationsItemAppliedByBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["ci", "kind", "schedule"])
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
impl ::livestore_schema::SchemaType for RefusedAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "publish",
            "accept",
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
            "ledger",
            "history",
            "host",
        ])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 3,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 3's events share: the repository each names, a component, a commit, a digest, a channel, an installation, a signed envelope and the source that answered, each as version 1's are.\",\n  \"$defs\": {\n    \"repository\": {\n      \"description\": \"The repository, as timber names it: the owner and the name of its landing's remote, lowercased, `<owner>/<name>`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^/A-Z]+/[^/A-Z]+$\"\n    },\n    \"component\": {\n      \"description\": \"The component a version belongs to: the one its repository declares, or `repository` for a repository's one undeclared component.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"A commit, as git names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"digest\": {\n      \"description\": \"A digest, `sha256:` and 64 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"channel\": {\n      \"description\": \"A channel, by its name under its component.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"installation\": {\n      \"description\": \"An installation, by the name its policy declares.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"envelope\": {\n      \"description\": \"A signed claim's envelope whole, as signed: the base64 of its canonical JSON, the bytes whose SHA-256 is its digest.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n    },\n    \"source\": {\n      \"description\": \"The seam and the profile bound to it that answered, or the history or the host where no seam did.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"seam\", \"profile\"],\n      \"properties\": {\n        \"seam\": {\n          \"description\": \"The seam, or the history or the host.\",\n          \"type\": \"string\",\n          \"enum\": [\n            \"store\",\n            \"build\",\n            \"landing\",\n            \"signer\",\n            \"policy\",\n            \"projection\",\n            \"target\",\n            \"ledger\",\n            \"history\",\n            \"host\"\n          ]\n        },\n        \"profile\": {\n          \"description\": \"The profile bound to the seam, in the words its source names it by.\",\n          \"type\": \"string\"\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Declared",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A policy a landing declares\",\n  \"description\": \"The policy a landed revision declares, recorded by its publish where it differs from the repository's newest: each installation with the channel it follows, what runs its apply and its address where the policy gives one, and each channel in force with its binding, the installations it comes after and its gate: its promotion policy, the claims a move into it requires and its approvers.\",\n  \"x-permission\": \"timber.publish\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"branch\", \"revision\", \"installations\", \"channels\", \"at\"],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" },\n    \"branch\": {\n      \"description\": \"The branch that landed the revision.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision that declares the policy.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"installations\": {\n      \"description\": \"Each installation the policy declares, in the order the policy answers them.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"component\", \"installation\", \"channel\", \"applied_by\"],\n        \"properties\": {\n          \"component\": {\n            \"description\": \"The component of the channel the installation follows.\",\n            \"$ref\": \"shared.schema.json#/$defs/component\"\n          },\n          \"installation\": { \"$ref\": \"shared.schema.json#/$defs/installation\" },\n          \"channel\": {\n            \"description\": \"The channel the installation follows: the one made for it where it waits or comes after another.\",\n            \"$ref\": \"shared.schema.json#/$defs/channel\"\n          },\n          \"applied_by\": {\n            \"description\": \"What runs the installation's apply, as the policy writes `runs`, or null where it writes none.\",\n            \"type\": [\"object\", \"null\"],\n            \"additionalProperties\": false,\n            \"required\": [\"by\", \"name\"],\n            \"properties\": {\n              \"by\": {\n                \"description\": \"The binding: the repository's CI service, a kind that a host of the drive takes, or a scheduler on its own clock.\",\n                \"type\": \"string\",\n                \"enum\": [\"ci\", \"kind\", \"schedule\"]\n              },\n              \"name\": {\n                \"description\": \"The binding's one name, as the policy writes it.\",\n                \"type\": \"string\",\n                \"minLength\": 1\n              }\n            }\n          },\n          \"address\": {\n            \"description\": \"The one https URL where the installation answers, as the policy writes `address`; left out where the policy gives none.\",\n            \"type\": \"string\",\n            \"pattern\": \"^https://\\\\S+$\"\n          }\n        }\n      }\n    },\n    \"channels\": {\n      \"description\": \"Each channel in force, in the order the policy answers them; never a given held off.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"component\", \"channel\", \"bound_to\", \"after\"],\n        \"properties\": {\n          \"component\": { \"$ref\": \"shared.schema.json#/$defs/component\" },\n          \"channel\": { \"$ref\": \"shared.schema.json#/$defs/channel\" },\n          \"bound_to\": {\n            \"description\": \"The channel of the same component this one is bound to, or null where it moves on each publish or by a promotion alone.\",\n            \"type\": [\"string\", \"null\"],\n            \"minLength\": 1\n          },\n          \"after\": {\n            \"description\": \"The installations of the channel's component it comes after, in the order the policy writes them; empty where it comes after none.\",\n            \"type\": \"array\",\n            \"items\": { \"$ref\": \"shared.schema.json#/$defs/installation\" }\n          },\n          \"policy\": {\n            \"description\": \"The gate's promotion policy: auto, a channel the policy's move moves once the claims it requires are there, or manual, one that waits for a person's move signed by an approver; left out where the policy gives the channel none.\",\n            \"type\": \"string\",\n            \"enum\": [\"auto\", \"manual\"]\n          },\n          \"require\": {\n            \"description\": \"The gate's required checks: each claim a move into the channel requires, the claims each version requires first and then the channel's own, in the order a check judges them; empty or left out where it requires none.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"type\": \"object\",\n              \"additionalProperties\": false,\n              \"required\": [\"kind\", \"signers\"],\n              \"properties\": {\n                \"kind\": {\n                  \"description\": \"The kind of claim required, by timber's name for it.\",\n                  \"type\": \"string\",\n                  \"enum\": [\n                    \"provenance\",\n                    \"verdict\",\n                    \"test\",\n                    \"review\",\n                    \"rebuild\",\n                    \"acceptance\",\n                    \"promotion\",\n                    \"carried\",\n                    \"layout_policy\",\n                    \"report\",\n                    \"link\",\n                    \"policy_change\"\n                  ]\n                },\n                \"check\": {\n                  \"description\": \"The check a verdict is for, by the name the landing gives it; left out where the claim names none.\",\n                  \"type\": \"string\",\n                  \"minLength\": 1\n                },\n                \"installation\": {\n                  \"description\": \"The installation a report is of; left out where the claim names none.\",\n                  \"$ref\": \"shared.schema.json#/$defs/installation\"\n                },\n                \"signers\": {\n                  \"description\": \"The signers that may make the claim, by the names the policy gives them; empty where none may.\",\n                  \"type\": \"array\",\n                  \"items\": { \"type\": \"string\", \"minLength\": 1 }\n                }\n              }\n            }\n          },\n          \"approvers\": {\n            \"description\": \"The gate's approvers: each team of the account that the channel's file names, as `@<name>`, in the order the policy names them; empty or left out where it names none, so that each member that may claim a promotion may approve a manual channel.\",\n            \"type\": \"array\",\n            \"items\": { \"type\": \"string\", \"pattern\": \"^@[^@\\\\s]+$\" }\n          }\n        }\n      }\n    },\n    \"at\": {\n      \"description\": \"When the policy was recorded.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"branch\": \"main\",\n      \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n      \"installations\": [\n        {\n          \"component\": \"repository\",\n          \"installation\": \"production\",\n          \"channel\": \"stable\",\n          \"applied_by\": { \"by\": \"ci\", \"name\": \"github-actions\" },\n          \"address\": \"https://acme.example\"\n        }\n      ],\n      \"channels\": [\n        { \"component\": \"repository\", \"channel\": \"eu\", \"bound_to\": \"us\", \"after\": [\"us\"] },\n        {\n          \"component\": \"repository\",\n          \"channel\": \"stable\",\n          \"bound_to\": null,\n          \"after\": [],\n          \"policy\": \"manual\",\n          \"require\": [{ \"kind\": \"review\", \"signers\": [\"qa\"] }],\n          \"approvers\": [\"@release\"]\n        }\n      ],\n      \"at\": \"2026-12-07T09:25:05Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"branch\": \"main\",\n      \"revision\": \"77b0e3d9a1c2b3d4e5f6a7b8c9d0e1f2a3b4c5d6\",\n      \"installations\": [\n        { \"component\": \"lib\", \"installation\": \"site\", \"channel\": \"beta\", \"applied_by\": null }\n      ],\n      \"channels\": [\n        {\n          \"component\": \"lib\",\n          \"channel\": \"beta\",\n          \"bound_to\": null,\n          \"after\": [],\n          \"policy\": \"auto\",\n          \"require\": [{ \"kind\": \"verdict\", \"check\": \"test\", \"signers\": [\"landing\"] }],\n          \"approvers\": []\n        },\n        { \"component\": \"lib\", \"channel\": \"stable\", \"bound_to\": null, \"after\": [] }\n      ],\n      \"at\": \"2026-12-07T09:31:40Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PolicySigned",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A signed policy\",\n  \"description\": \"A member signed the policy at a landed revision: the claim whole, as signed, about the policy file's digest, naming each root file with its digest. It counts for each channel whose counted approvers include its signer, once its policy changes who signs a person's move.\",\n  \"x-permission\": \"timber.promote\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"branch\", \"revision\", \"policy\", \"digest\", \"envelope\"],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" },\n    \"branch\": {\n      \"description\": \"The branch whose landed revision the policy was read at.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision the signed policy is of.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"policy\": {\n      \"description\": \"The digest of the policy file at the revision, the claim's subject.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"digest\": {\n      \"description\": \"The digest of the signed policy's envelope.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"envelope\": { \"$ref\": \"shared.schema.json#/$defs/envelope\" }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"branch\": \"main\",\n      \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n      \"policy\": \"sha256:2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae\",\n      \"digest\": \"sha256:9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d9e8d7c6b5a4f3e2d1c0b9a8f\",\n      \"envelope\": \"eyJwYXlsb2FkX3R5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIn0=\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"branch\": \"main\",\n      \"revision\": \"a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0\",\n      \"policy\": \"sha256:fcde2b2edba56bf408601fb721fe9b5c338d10ee429ea04fae5511b68fbf8fb9\",\n      \"digest\": \"sha256:0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n      \"envelope\": \"eyJwYXlsb2FkX3R5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIn0=\"\n    }\n  ]\n}\n",
        ),
        (
            "Refused",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A refusal\",\n  \"description\": \"An act was refused: a publish, the gate's judgment of a version, a promotion, an apply or the record of a signed policy, with the refusing source's words verbatim.\",\n  \"x-permission\": \"timber.refuse\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"repository\",\n    \"act\",\n    \"branch\",\n    \"revision\",\n    \"component\",\n    \"version\",\n    \"channel\",\n    \"installation\",\n    \"index\",\n    \"source\",\n    \"words\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" },\n    \"act\": {\n      \"description\": \"The act refused: a publish, the gate's judgment of a version, a promotion, an apply or the record of a signed policy.\",\n      \"type\": \"string\",\n      \"enum\": [\"publish\", \"accept\", \"promote\", \"apply\", \"policy\"]\n    },\n    \"branch\": {\n      \"description\": \"The branch the act was asked of, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landed revision the act was of, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"component\": {\n      \"description\": \"The component the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"version\": {\n      \"description\": \"The version the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"channel\": {\n      \"description\": \"The channel the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"installation\": {\n      \"description\": \"The installation the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"index\": {\n      \"description\": \"The digest of the index the act was about, or null where it names none.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"source\": {\n      \"description\": \"The source that refused.\",\n      \"$ref\": \"shared.schema.json#/$defs/source\"\n    },\n    \"words\": {\n      \"description\": \"The refusal as timber answered it, with the refusing source's own words verbatim.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the act was refused.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"act\": \"publish\",\n      \"branch\": \"main\",\n      \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n      \"component\": null,\n      \"version\": null,\n      \"channel\": null,\n      \"installation\": null,\n      \"index\": null,\n      \"source\": { \"seam\": \"landing\", \"profile\": \"sluice\" },\n      \"words\": \"refused: the output `site` is one no verdict names\",\n      \"at\": \"2026-12-07T09:40:12Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"act\": \"accept\",\n      \"branch\": \"main\",\n      \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n      \"component\": \"lib\",\n      \"version\": \"0.2.0\",\n      \"channel\": null,\n      \"installation\": null,\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"source\": { \"seam\": \"policy\", \"profile\": \"file\" },\n      \"words\": \"refused: the artifact lacks the claim `acceptance` its policy requires\",\n      \"at\": \"2026-12-07T09:41:00Z\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"act\": \"policy\",\n      \"branch\": \"main\",\n      \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n      \"component\": null,\n      \"version\": null,\n      \"channel\": null,\n      \"installation\": null,\n      \"index\": null,\n      \"source\": { \"seam\": \"policy\", \"profile\": \"file\" },\n      \"words\": \"refused: the signed policy counts for no channel, since its signer is no counted approver\",\n      \"at\": \"2026-12-07T09:42:30Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
