//! A projection: an artifact, or a cache entry, in one ecosystem's own
//! form, as that ecosystem's clients read it, one request of those
//! clients answered from a served layout, the versions a checkout's
//! lockfile pins in it and the ranges its manifest declares for names no
//! lockfile pins yet
//! (sync-renders-each-ecosystems-own-layout-under-the-policy,
//! the-core-closes-a-layout-through-the-projection-and-the-store), and
//! what a held version's manifest requires and which versions satisfy a
//! range, by the ecosystem's own rules.

use serde::{Deserialize, Serialize};

use crate::{
    Artifact, ArtifactMeta, BuildId, Component, Digest, EcosystemName, Output, SeamError,
    SeamResult, Source, Version,
};

/// What an output is packed at as an artifact: its component's one
/// version, the component it belongs to, the component's declared
/// outputs as the build left them, and whether the component's paths
/// hold a path of the repository, so a projection knows which of what
/// the output reaches is its component's own
/// (a-version-belongs-to-a-declared-component).
#[derive(Clone, Copy)]
pub struct PackAt<'a> {
    /// The component's one version.
    pub version: &'a Version,
    /// The component the output belongs to
    /// (a-version-belongs-to-a-declared-component).
    pub component: &'a Component,
    /// The component's declared outputs, as the build left them, the
    /// output being packed among them.
    pub outputs: &'a [Output],
    /// Whether the component's paths hold a path of the repository,
    /// relative to its root, matched as the version rule matches them
    /// (a-version-belongs-to-a-declared-component).
    pub holds: &'a dyn Fn(&str) -> bool,
}

/// An output packed: the ecosystem's own bytes, the metadata that makes
/// them an artifact, present exactly where a version was given, and
/// whether the same output and version, or the same build identity, pack
/// to the same bytes again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Packed {
    pub bytes: Vec<u8>,
    pub meta: Option<ArtifactMeta>,
    pub same_again: bool,
}

/// Bytes a build left, named by their build identity and their digest,
/// which is never an artifact: it has no ecosystem, name or version,
/// and no conversion makes one an [`Artifact`]
/// (only-a-publish-makes-an-artifact-of-a-cache-entry).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheEntry {
    pub build: BuildId,
    pub digest: Digest,
}

/// What a layout is rendered from: artifacts and their metadata, or
/// cache entries by build identity.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Contents<'a> {
    Artifacts(&'a [Artifact]),
    CacheEntries(&'a [CacheEntry]),
}

/// A consumer layout, by where it was rendered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Layout {
    pub at: String,
}

/// What a layout holds: the artifacts, by metadata, it was rendered
/// from, or the build identities of the cache entries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Holds {
    Versions(Vec<ArtifactMeta>),
    BuildIds(Vec<BuildId>),
}

/// A layout rendered, and what it holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rendered {
    pub layout: Layout,
    pub holds: Holds,
}

/// One request of the ecosystem's own client of a served layout: its
/// method; its path below the layout's prefix, the query dropped; and
/// `base`, the absolute address of that prefix as the client reached it,
/// with no trailing `/`
/// (sync-renders-each-ecosystems-own-layout-under-the-policy).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub base: String,
}

/// The answer to a request in the client's own protocol: its status,
/// the type of its body, and the body's bytes, written in its
/// machine-readable form as base64
/// (sync-renders-each-ecosystems-own-layout-under-the-policy,
/// a-layout-holds-only-versions-its-policy-satisfies).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Response {
    pub status: u16,
    pub content_type: String,
    #[serde(with = "base64_body")]
    pub body: Vec<u8>,
}

mod base64_body {
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine as _;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(body: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&STANDARD.encode(body))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        let text = String::deserialize(deserializer)?;
        STANDARD.decode(text).map_err(serde::de::Error::custom)
    }
}

/// The core asked for one version a served layout lacks, by its name in
/// the ecosystem and its version: `Ok(())` where the layout now holds it,
/// and otherwise absent, refused naming the claim found wanting, or
/// unreadable, with the source's own words
/// (absent-refused-and-unreadable-are-three-answers,
/// a-layout-holds-only-versions-its-policy-satisfies).
pub type Miss<'a> = &'a dyn Fn(&Pinned) -> SeamResult<()>;

/// What a projection whose ecosystem's clients read files answers every
/// request with: absent, never refused or unreadable
/// (absent-refused-and-unreadable-are-three-answers,
/// sync-renders-each-ecosystems-own-layout-under-the-policy).
pub fn no_serving(source: &Source) -> SeamError {
    SeamError::absent(source, "serving")
}

/// A version a checkout's lockfile pins, by its name in the ecosystem
/// and its version, each as the lockfile spells it
/// (the-core-closes-a-layout-through-the-projection-and-the-store).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Pinned {
    pub name: EcosystemName,
    pub version: Version,
}

text! {
    /// A range of versions, as the manifest that requires it spells it
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    Range
}

/// A name of the ecosystem a held version's manifest requires, and the
/// range it requires of it, each as the manifest spells it
/// (the-core-closes-a-layout-through-the-projection-and-the-store).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Requirement {
    pub name: EcosystemName,
    pub range: Range,
}

/// What pinned answers for a checkout: a version its lockfile pins, or a
/// range its manifest declares for a name no lockfile pins yet, of the
/// type a held version's manifest requires one in
/// (the-core-closes-a-layout-through-the-projection-and-the-store), so
/// the core treats both alike and reads neither range itself
/// (the-core-names-no-outside-system).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pin {
    Version(Pinned),
    Range(Requirement),
}

/// What a projection that packs no cache entries answers for one:
/// absent, never refused or unreadable
/// (absent-refused-and-unreadable-are-three-answers).
pub fn no_cache_entries(source: &Source) -> SeamError {
    SeamError::absent(source, "cache entries")
}

/// What a projection answers for the pins of a checkout holding no
/// lockfile of its ecosystem: absent, never refused, unreadable or an
/// empty list of pins (absent-refused-and-unreadable-are-three-answers,
/// the-core-closes-a-layout-through-the-projection-and-the-store).
pub fn no_lockfile(source: &Source) -> SeamError {
    SeamError::absent(source, "lockfile")
}

pub trait Projection {
    /// The ecosystem's own bytes for `output` at the build identity `at`.
    /// Given what it is packed at as an artifact, `version`, their
    /// metadata at its version; given none, a cache entry, whose bytes
    /// carry no metadata that makes an offer and whose answer carries
    /// none, or [`no_cache_entries`] from a projection that packs none.
    /// `same_again` false where the projection cannot promise the same
    /// output and version, or the same build identity, pack to the same
    /// bytes.
    fn pack(
        &self,
        output: &Output,
        at: &BuildId,
        version: Option<&PackAt<'_>>,
    ) -> SeamResult<Packed>;

    /// A consumer layout of `contents` in the ecosystem's own form,
    /// rendered at `at`, and the versions or build identities it holds;
    /// [`no_cache_entries`] for cache entries from a projection that packs
    /// none.
    fn render(&self, contents: Contents<'_>, at: &str) -> SeamResult<Rendered>;

    /// `request`, one request of the ecosystem's own client of `layout`,
    /// answered in the client's own protocol from the layout alone
    /// (sync-renders-each-ecosystems-own-layout-under-the-policy). A
    /// version the layout lacks is asked of the core once through `miss`,
    /// which judges it and renders it into the layout, and is then answered
    /// from the layout; a refusal, an absence or an unreadable answer of
    /// the core is answered in a response the client reads, carrying the
    /// source's own words
    /// (a-layout-holds-only-versions-its-policy-satisfies,
    /// absent-refused-and-unreadable-are-three-answers). Every answer the
    /// client reads is a [`Response`]; a projection whose ecosystem's
    /// clients read files answers [`no_serving`] for every request and asks
    /// the core nothing. It reaches no store, policy or claim: the judgment
    /// is the core's (each-seam-is-reached-through-one-interface).
    fn serve(&self, layout: &Layout, request: &Request, miss: Miss<'_>) -> SeamResult<Response>;

    /// The versions the lockfile of the ecosystem in the checkout at
    /// `checkout` pins, as the lockfile spells them, and for each name
    /// the checkout's manifest declares and no lockfile pins yet, the
    /// range the manifest writes, as it spells it; [`no_lockfile`] where
    /// the checkout holds neither a lockfile nor a manifest declaring a
    /// range
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    /// It reads the checkout alone: the store, the policy and a version's
    /// claims are the core's
    /// (each-seam-is-reached-through-one-interface).
    fn pinned(&self, checkout: &str) -> SeamResult<Vec<Pin>>;

    /// Every name the manifest of `held`, an artifact a layout holds,
    /// requires that the layout serves, with the range it requires of it,
    /// as the manifest spells them, in the order it gives them
    /// (the-core-closes-a-layout-through-the-projection-and-the-store). A
    /// name the layout serves is one the consuming checkout's own
    /// configuration of the ecosystem routes to the served address, as
    /// the ecosystem spells that routing; every other name is the public
    /// registry's and no concern of the layout's. A projection with a
    /// manifest reads the artifact's bytes through the store seam it was
    /// bound with, never from a layout
    /// (each-seam-is-reached-through-one-interface). An ecosystem with no
    /// manifest answers none, an empty list, reading nothing, and never
    /// absent.
    fn requires(&self, held: &Artifact) -> SeamResult<Vec<Requirement>>;

    /// Those of `versions` that satisfy `range` by the ecosystem's own
    /// rules, newest first by the ecosystem's own ordering, never by
    /// spelling or by the order given, so the core learns both which
    /// satisfy and which is newest from this one answer
    /// (the-core-closes-a-layout-through-the-projection-and-the-store).
    /// An ecosystem with no manifest answers none, an empty list, and
    /// never absent.
    fn satisfying(&self, range: &Range, versions: &[Version]) -> SeamResult<Vec<Version>>;
}
