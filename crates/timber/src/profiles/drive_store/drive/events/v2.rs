// Written by `weir schema gen` from version 2 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///An apply of an installation was started by timber's rule of when, by the cloud or by timber's command line: the index it converges the installation on, its try and when the try's wait ends.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.ApplyStarted")]
#[serde(deny_unknown_fields)]
pub struct ApplyStarted {
    ///When the start was made.
    pub at: ::std::string::String,
    ///Which of the two that run timber's rule of when made the start: the cloud, or timber's command line.
    pub by: ApplyStartedBy,
    ///The channel the installation follows.
    pub channel: Channel,
    pub component: Component,
    ///The digest of the index the start converges the installation on: its channel's head when the start was made.
    pub index: Digest,
    pub installation: Installation,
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
impl ::livestore_schema::SchemaType for ApplyStartedBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["cloud", "command-line"])
    }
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
impl ::livestore_schema::SchemaType for Digest {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Installation {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Repository {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 2,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 2's events share: the repository each names, a component, a digest, a channel and an installation, each as version 1's are.\",\n  \"$defs\": {\n    \"repository\": {\n      \"description\": \"The repository, as timber names it: the owner and the name of its landing's remote, lowercased, `<owner>/<name>`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^/A-Z]+/[^/A-Z]+$\"\n    },\n    \"component\": {\n      \"description\": \"The component a version belongs to: the one its repository declares, or `repository` for a repository's one undeclared component.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"digest\": {\n      \"description\": \"A digest, `sha256:` and 64 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"channel\": {\n      \"description\": \"A channel, by its name under its component.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"installation\": {\n      \"description\": \"An installation, by the name its policy declares.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "ApplyStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A start\",\n  \"description\": \"An apply of an installation was started by timber's rule of when, by the cloud or by timber's command line: the index it converges the installation on, its try and when the try's wait ends.\",\n  \"x-permission\": \"timber.start\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"repository\",\n    \"component\",\n    \"installation\",\n    \"channel\",\n    \"index\",\n    \"try\",\n    \"wait_until\",\n    \"at\",\n    \"by\"\n  ],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" },\n    \"component\": { \"$ref\": \"shared.schema.json#/$defs/component\" },\n    \"installation\": { \"$ref\": \"shared.schema.json#/$defs/installation\" },\n    \"channel\": {\n      \"description\": \"The channel the installation follows.\",\n      \"$ref\": \"shared.schema.json#/$defs/channel\"\n    },\n    \"index\": {\n      \"description\": \"The digest of the index the start converges the installation on: its channel's head when the start was made.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"try\": {\n      \"description\": \"The start's try: 1 for a first start and the first after a report of the installation, and one more than the installation's last start otherwise.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"wait_until\": {\n      \"description\": \"When the try's wait ends.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"at\": {\n      \"description\": \"When the start was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"by\": {\n      \"description\": \"Which of the two that run timber's rule of when made the start: the cloud, or timber's command line.\",\n      \"type\": \"string\",\n      \"enum\": [\"cloud\", \"command-line\"]\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"channel\": \"beta\",\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"try\": 1,\n      \"wait_until\": \"2026-12-07T09:45:00Z\",\n      \"at\": \"2026-12-07T09:30:00Z\",\n      \"by\": \"cloud\"\n    },\n    {\n      \"repository\": \"acme/app\",\n      \"component\": \"srv\",\n      \"installation\": \"staging\",\n      \"channel\": \"beta\",\n      \"index\": \"sha256:4d967a30111bf29f0eba01c448b375c1629b2fed01cdfcc3aed91f1b57d5dd5e\",\n      \"try\": 2,\n      \"wait_until\": \"2026-12-07T10:15:00Z\",\n      \"at\": \"2026-12-07T09:45:00Z\",\n      \"by\": \"command-line\"\n    }\n  ]\n}\n",
        ),
    ],
};
