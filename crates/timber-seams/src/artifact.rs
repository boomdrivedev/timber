//! What a build leaves and what an artifact says of its bytes: the
//! revision and branch, the component and its outputs, the build identity
//! and outcome, the version, the ecosystem, artifact and index metadata,
//! the manifest the store is handed, what a digest holds and the names
//! that point at digests (every-act-resolves-a-name-to-a-digest-first).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::cause::{Cause, Mark};
use crate::{Digest, FILE};

text! {
    /// One commit of a repository, by its git id.
    Revision
}

text! {
    /// A branch a revision lands on.
    Branch
}

text! {
    /// The name the authors give a component
    /// (a-version-belongs-to-a-declared-component).
    ComponentName
}

impl Branch {
    /// The bolt's name, what follows `bolt/`, where this is a bolt's branch.
    pub fn bolt(&self) -> Option<&str> {
        let name = self.as_str().strip_prefix("bolt/")?;
        (!name.is_empty()).then_some(name)
    }
}

/// What the one component of a repository that declares none is named
/// (a-version-belongs-to-a-declared-component), so every profile and
/// the core name it alike.
pub const REPOSITORY_COMPONENT: &str = "repository";

/// The name a version takes in the store, its tag as the authors spell
/// it where the repository declares no component, and
/// `<component>:<tag>` where it declares one, so every store can tell
/// whose version it is
/// (the-version-is-derived-and-claimed-before-anything-is-packed,
/// a-version-belongs-to-a-declared-component). No git tag holds a `:`,
/// so the one is never the other.
pub fn version_name(component: &ComponentName, tag: &str) -> Name {
    if component.as_str() == REPOSITORY_COMPONENT {
        Name::new(tag)
    } else {
        Name::new(format!("{component}:{tag}"))
    }
}

/// The outputs the authors declare to take one version together, the
/// paths whose changes version it, and the prefix its tags carry
/// (a-version-belongs-to-a-declared-component).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Component {
    pub name: ComponentName,
    pub outputs: Vec<OutputName>,
    pub paths: Vec<String>,
    pub prefix: String,
}

text! {
    /// The name the authors declare an output by.
    OutputName
}

/// An output a build left: its name and where its files are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Output {
    pub name: OutputName,
    pub files: Vec<String>,
}

text! {
    /// The name a build gives the inputs it ran over, by which two parties
    /// name the same build without seeing each other
    /// (every-claim-names-its-revision-and-its-build).
    BuildId
}

/// How a build, or a check over it, ended
/// (every-outputs-outcome-is-read-before-anything-is-offered).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Pass,
    Fail,
}

text! {
    /// The name a publish gives a component's artifacts, in the
    /// ecosystem's own version rules
    /// (the-version-is-derived-from-history-after-the-landing).
    Version
}

text! {
    /// An ecosystem, by the name a projection is bound under
    /// (the-host-binds-its-seams-in-one-file).
    Ecosystem
}

text! {
    /// An artifact's name in its ecosystem.
    EcosystemName
}

text! {
    /// A name the store moves to a digest: a version's, an ecosystem
    /// name's or a channel's, each a pointer to a digest and never the
    /// other way (every-act-resolves-a-name-to-a-digest-first).
    Name
}

/// What every name of a version's index by ecosystem, name and version
/// begins with (an-artifacts-name-points-at-its-versions-index).
pub const ARTIFACT: &str = "artifact/";

/// The store's name for the index of `version` of `name` in `ecosystem`,
/// spelled from the three alone, so it names no host, store, component,
/// prefix or repository
/// (an-address-a-client-records-names-no-host-and-no-owner,
/// an-artifacts-name-points-at-its-versions-index).
pub fn artifact_name(ecosystem: &Ecosystem, name: &EcosystemName, version: &Version) -> Name {
    Name::new(format!("{ARTIFACT}{ecosystem}/{name}@{version}"))
}

/// What every name of a kept public package by ecosystem, name and
/// version begins with: a space of its own, apart from the owner's
/// [`ARTIFACT`] names
/// (timber-reads-public-packages-through-a-pull-through-cache).
pub const UPSTREAM: &str = "upstream/";

/// The store's name for the kept public package `version` of `name` in
/// `ecosystem`, which the pull-through cache fetched from an upstream:
/// it points at the package's one artifact, never at an index, and is
/// spelled from the three alone, so it names no host, no upstream and no
/// repository
/// (an-address-a-client-records-names-no-host-and-no-owner,
/// timber-reads-public-packages-through-a-pull-through-cache).
pub fn upstream_name(ecosystem: &Ecosystem, name: &EcosystemName, version: &Version) -> Name {
    Name::new(format!("{UPSTREAM}{ecosystem}/{name}@{version}"))
}

impl Name {
    /// [`artifact_name`] read back: after [`ARTIFACT`], the ecosystem up
    /// to the first `/`, the version after the last `@` and the name
    /// between; none for a name outside the space or with a part empty
    /// (an-artifacts-name-points-at-its-versions-index).
    pub fn as_artifact(&self) -> Option<(Ecosystem, EcosystemName, Version)> {
        self.parts_after(ARTIFACT)
    }

    /// [`upstream_name`] read back as [`Name::as_artifact`] reads an
    /// artifact's name: after [`UPSTREAM`], the ecosystem up to the first
    /// `/`, the version after the last `@` and the name between; none for
    /// a name outside the space or with a part empty. The name points at
    /// a kept public package's artifact, never at an index
    /// (timber-reads-public-packages-through-a-pull-through-cache).
    pub fn as_upstream(&self) -> Option<(Ecosystem, EcosystemName, Version)> {
        self.parts_after(UPSTREAM)
    }

    /// The ecosystem, name and version of a name of the space `space`
    /// begins.
    fn parts_after(&self, space: &str) -> Option<(Ecosystem, EcosystemName, Version)> {
        let rest = self.as_str().strip_prefix(space)?;
        let (ecosystem, rest) = rest.split_once('/')?;
        let (name, version) = rest.rsplit_once('@')?;
        if ecosystem.is_empty() || name.is_empty() || version.is_empty() {
            return None;
        }
        Some((
            Ecosystem::new(ecosystem),
            EcosystemName::new(name),
            Version::new(version),
        ))
    }

    /// [`version_name`] read back for a declared component: for a name
    /// outside the artifact, upstream, cache and channel spaces holding a
    /// `:`, the component before the first `:` and the tag after it; none
    /// for any other name, the undeclared component's bare tag among them,
    /// and none where either part is empty.
    pub fn as_version(&self) -> Option<(ComponentName, String)> {
        let text = self.as_str();
        if [ARTIFACT, UPSTREAM, "cache/", "channel/"]
            .iter()
            .any(|space| text.starts_with(space))
        {
            return None;
        }
        let (component, tag) = text.split_once(':')?;
        if component.is_empty() || tag.is_empty() {
            return None;
        }
        Some((ComponentName::new(component), tag.to_string()))
    }
}

text! {
    /// A channel, by name.
    ChannelName
}

/// The placeholder that a [`ChannelName::slug`] fills, as a definition and a
/// setting name it between braces, and in capitals after `TIMBER_` the variable
/// that each run sees it in. Every refusal that advises it takes it from here.
pub const CHANNEL_SLUG: &str = "channel_slug";

/// The most characters that a [`ChannelName::slug`] holds.
const SLUG: usize = 40;

/// The hex digits of the name's digest that end a slug which lost something.
const HASH: usize = 8;

impl ChannelName {
    /// The name for a tool that takes no `/` in one, such as a stage or a Worker:
    /// small ASCII letters, digits and dashes, at most [`SLUG`], beginning with a
    /// letter or a digit and ending with no dash
    /// (each-bolt-moves-an-alpha-channel-of-its-own). `alpha/reads-its-store` is
    /// `alpha-reads-its-store`: a first `/`, the one after a pattern's name,
    /// becomes a dash and counts as no loss. Any other change puts a dash and the
    /// first [`HASH`] hex digits of the name's SHA-256 at the end, and so does a
    /// name that ends as such a hash does by itself, so two names of one pattern
    /// have two slugs. It is worked out from the name alone, so each computer
    /// gives the same.
    pub fn slug(&self) -> String {
        let name = self.as_str();
        let mut slug = String::with_capacity(name.len());
        for c in name.chars().map(|c| c.to_ascii_lowercase()) {
            match c {
                'a'..='z' | '0'..='9' => slug.push(c),
                _ if slug.is_empty() || slug.ends_with('-') => {}
                _ => slug.push('-'),
            }
        }
        let slug = slug.trim_end_matches('-');
        let last = slug.rsplit('-').next().unwrap_or_default();
        let ends_as_a_hash = last.len() == HASH && last.bytes().all(|b| b.is_ascii_hexdigit());
        if !slug.is_empty()
            && slug == name.replacen('/', "-", 1)
            && slug.len() <= SLUG
            && !ends_as_a_hash
        {
            return slug.to_string();
        }
        let digest = Digest::of(name.as_bytes());
        let hash = &digest.hex()[..HASH];
        let kept = &slug[..slug.len().min(SLUG - HASH - 1)];
        match kept.trim_end_matches('-') {
            "" => hash.to_string(),
            kept => format!("{kept}-{hash}"),
        }
    }
}

/// A channel as every seam that takes one knows it, its component and
/// its name together; the component none where the repository declares
/// no component (a-version-belongs-to-a-declared-component), so two
/// components' channels of one name are two channels
/// (a-channel-is-its-component-and-its-name). Ordered by name, then
/// component.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChannelId {
    pub component: Option<ComponentName>,
    pub name: ChannelName,
}

impl ChannelId {
    pub fn new(component: Option<ComponentName>, name: ChannelName) -> Self {
        ChannelId { component, name }
    }

    /// The channel as a ref and a store name spell it: its name where
    /// no component is declared, `<component>/<name>` where one is.
    pub fn spelled(&self) -> String {
        match &self.component {
            None => self.name.to_string(),
            Some(component) => format!("{component}/{}", self.name),
        }
    }

    /// The component the channel is of: the one declared, or the one
    /// named [`REPOSITORY_COMPONENT`] where none is
    /// (a-version-belongs-to-a-declared-component).
    pub fn component_name(&self) -> ComponentName {
        self.component
            .clone()
            .unwrap_or_else(|| ComponentName::new(REPOSITORY_COMPONENT))
    }
}

impl Ord for ChannelId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (&self.name, &self.component).cmp(&(&other.name, &other.component))
    }
}

impl PartialOrd for ChannelId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for ChannelId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.spelled())
    }
}

/// What an artifact's bytes are: the ecosystem whose form they take,
/// their name in it and their version. None of the three is ever empty.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawArtifactMeta")]
pub struct ArtifactMeta {
    ecosystem: Ecosystem,
    name: EcosystemName,
    version: Version,
}

#[derive(Deserialize)]
struct RawArtifactMeta {
    ecosystem: Ecosystem,
    name: EcosystemName,
    version: Version,
}

impl TryFrom<RawArtifactMeta> for ArtifactMeta {
    type Error = BadMeta;

    fn try_from(raw: RawArtifactMeta) -> Result<Self, BadMeta> {
        ArtifactMeta::new(raw.ecosystem, raw.name, raw.version)
    }
}

impl ArtifactMeta {
    /// Metadata that names all three, or rejected naming the first that
    /// is empty.
    pub fn new(
        ecosystem: Ecosystem,
        name: EcosystemName,
        version: Version,
    ) -> Result<Self, BadMeta> {
        if ecosystem.as_str().is_empty() {
            return Err(BadMeta::Empty(Part::Ecosystem));
        }
        if name.as_str().is_empty() {
            return Err(BadMeta::Empty(Part::Name));
        }
        if version.as_str().is_empty() {
            return Err(BadMeta::Empty(Part::Version));
        }
        Ok(ArtifactMeta {
            ecosystem,
            name,
            version,
        })
    }

    pub fn ecosystem(&self) -> &Ecosystem {
        &self.ecosystem
    }

    pub fn name(&self) -> &EcosystemName {
        &self.name
    }

    pub fn version(&self) -> &Version {
        &self.version
    }
}

/// An artifact: the digest the store names its bytes by, and what they
/// are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Artifact {
    pub digest: Digest,
    pub meta: ArtifactMeta,
}

/// A repository by its owner and name, the last two parts of the path
/// of its landing's remote, whatever host holds it, as the serving
/// process's path and an index name it
/// (an-address-a-client-records-names-no-host-and-no-owner,
/// one-serving-process-answers-a-host,
/// an-artifacts-name-points-at-its-versions-index).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RepositoryName {
    pub owner: String,
    pub name: String,
}

impl RepositoryName {
    /// The owner and name of the remote at `url`, the last two parts of
    /// its path without a trailing `/` or `.git`: of
    /// `scheme://[user@]host[:port]/<path>`, or of `[user@]host:<path>`;
    /// `None` for a local path, a path of fewer than two parts, or one
    /// whose last two parts are not both named.
    pub fn from_remote(url: &str) -> Option<RepositoryName> {
        let path = match url.split_once("://") {
            Some((_, rest)) => {
                let (host, path) = rest.split_once('/')?;
                if host.is_empty() {
                    return None;
                }
                path
            }
            None => {
                let (host, path) = url.split_once(':')?;
                if host.is_empty() || host.contains('/') {
                    return None;
                }
                path
            }
        };
        let path = path.strip_suffix('/').unwrap_or(path);
        let path = path.strip_suffix(".git").unwrap_or(path);
        let mut parts = path.rsplit('/');
        let name = parts.next()?;
        let owner = parts.next()?;
        if owner.is_empty() || name.is_empty() {
            return None;
        }
        Some(RepositoryName {
            owner: owner.to_string(),
            name: name.to_string(),
        })
    }

    /// The repository's path on the serving process, `/owner/name`.
    pub fn path(&self) -> String {
        format!("/{}/{}", self.owner, self.name)
    }

    /// The owner and name each lowercased, as a store spells a root, so
    /// two roots are one where they differ only in case.
    pub fn lowercased(&self) -> RepositoryName {
        RepositoryName {
            owner: self.owner.to_lowercase(),
            name: self.name.to_lowercase(),
        }
    }
}

impl fmt::Display for RepositoryName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.owner, self.name)
    }
}

/// An index's metadata: one component, one version, and every artifact
/// of the component at that version by digest and metadata, each
/// carrying the index's version; and, where it has them, the revision
/// it was published from and the publishing repository
/// (every-claim-names-its-revision-and-its-build,
/// an-artifacts-name-points-at-its-versions-index); its component's
/// mark, the index of the component's version before it, its causes, and
/// which marks in their paths are a private repository's
/// (each-version-carries-the-path-of-what-caused-it); and whether one of
/// the version's commits holds a breaking change
/// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
/// An index put before it named any of these still reads, naming none,
/// and is written in the same form.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawIndexMeta")]
pub struct IndexMeta {
    component: ComponentName,
    version: Version,
    artifacts: Vec<Artifact>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    revision: Option<Revision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    repository: Option<RepositoryName>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mark: Option<Mark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    previous: Option<Digest>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    causes: Vec<Cause>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    private: Vec<Mark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    breaking: Option<bool>,
}

#[derive(Deserialize)]
struct RawIndexMeta {
    component: ComponentName,
    version: Version,
    artifacts: Vec<Artifact>,
    #[serde(default)]
    revision: Option<Revision>,
    #[serde(default)]
    repository: Option<RepositoryName>,
    #[serde(flatten)]
    caused: Caused,
    #[serde(default)]
    breaking: Option<bool>,
}

/// What an index says of its causes, each part empty where it says none
/// (each-version-carries-the-path-of-what-caused-it).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Caused {
    /// The component's mark.
    pub mark: Option<Mark>,
    /// The index of the component's version before this one.
    pub previous: Option<Digest>,
    /// What brought something new, each with the way it came.
    pub causes: Vec<Cause>,
    /// Each mark in the causes' paths, the component's own among them,
    /// that is a private repository's.
    pub private: Vec<Mark>,
}

impl TryFrom<RawIndexMeta> for IndexMeta {
    type Error = BadMeta;

    fn try_from(raw: RawIndexMeta) -> Result<Self, BadMeta> {
        Ok(IndexMeta::new(raw.component, raw.version, raw.artifacts)?
            .with(raw.revision, raw.repository)
            .caused(raw.caused)
            .says_breaking(raw.breaking))
    }
}

impl IndexMeta {
    /// An index naming `artifacts`, or rejected naming an empty component
    /// or version, or the first artifact of another version.
    pub fn new(
        component: ComponentName,
        version: Version,
        artifacts: Vec<Artifact>,
    ) -> Result<Self, BadMeta> {
        if component.as_str().is_empty() {
            return Err(BadMeta::Empty(Part::Component));
        }
        if version.as_str().is_empty() {
            return Err(BadMeta::Empty(Part::Version));
        }
        if let Some(other) = artifacts.iter().find(|a| a.meta.version != version) {
            return Err(BadMeta::OtherVersion {
                artifact: other.digest.clone(),
                version: other.meta.version.clone(),
                index: version,
            });
        }
        Ok(IndexMeta {
            component,
            version,
            artifacts,
            revision: None,
            repository: None,
            mark: None,
            previous: None,
            causes: Vec::new(),
            private: Vec::new(),
            breaking: None,
        })
    }

    /// The index naming the revision a publish put it from and the
    /// publishing repository, where its remote gives one
    /// (every-claim-names-its-revision-and-its-build,
    /// an-artifacts-name-points-at-its-versions-index).
    pub fn published_from(self, revision: Revision, repository: Option<RepositoryName>) -> Self {
        self.with(Some(revision), repository)
    }

    /// The index naming `revision` and `repository` as they are, none
    /// for either it does not name: as read, or as a copy keeps them.
    pub fn with(self, revision: Option<Revision>, repository: Option<RepositoryName>) -> Self {
        IndexMeta {
            revision,
            repository,
            ..self
        }
    }

    /// The index saying `caused` of its causes, sorted by their maker's
    /// mark and then their version, and its private marks sorted, so one
    /// set of them is written as one digest
    /// (each-version-carries-the-path-of-what-caused-it).
    pub fn caused(self, caused: Caused) -> Self {
        let Caused {
            mark,
            previous,
            mut causes,
            mut private,
        } = caused;
        causes.sort_by(|a, b| a.key().cmp(&b.key()));
        private.sort();
        IndexMeta {
            mark,
            previous,
            causes,
            private,
            ..self
        }
    }

    /// The index saying whether one of its version's commits holds a
    /// breaking change, or nothing of it: as derived, or as read
    /// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
    pub fn says_breaking(self, breaking: Option<bool>) -> Self {
        IndexMeta { breaking, ..self }
    }

    pub fn component(&self) -> &ComponentName {
        &self.component
    }

    pub fn version(&self) -> &Version {
        &self.version
    }

    pub fn artifacts(&self) -> &[Artifact] {
        &self.artifacts
    }

    /// The artifact the index names for `output` in the ecosystem
    /// [`FILE`], the file the version holds of it; none where it names
    /// none.
    pub fn file_of(&self, output: &OutputName) -> Option<&Artifact> {
        self.artifacts
            .iter()
            .find(|a| a.meta.ecosystem.as_str() == FILE && a.meta.name.as_str() == output.as_str())
    }

    /// The revision the index was published from, none for an index
    /// that names none.
    pub fn revision(&self) -> Option<&Revision> {
        self.revision.as_ref()
    }

    /// The publishing repository by its remote's owner and name, none
    /// where its remote gave none.
    pub fn repository(&self) -> Option<&RepositoryName> {
        self.repository.as_ref()
    }

    /// The component's mark, none for an index that names none.
    pub fn mark(&self) -> Option<&Mark> {
        self.mark.as_ref()
    }

    /// The index of the component's version before this one, none for its
    /// first.
    pub fn previous(&self) -> Option<&Digest> {
        self.previous.as_ref()
    }

    /// What brought something new in the version; empty where the index
    /// says none, so a reader counts the version itself as new.
    pub fn causes(&self) -> &[Cause] {
        &self.causes
    }

    /// The marks in the causes' paths that are a private repository's,
    /// the component's own among them.
    pub fn private(&self) -> &[Mark] {
        &self.private
    }

    /// Whether one of the version's commits holds a breaking change; none
    /// where the index says nothing of it, which is never a no
    /// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
    pub fn breaking(&self) -> Option<bool> {
        self.breaking
    }
}

/// What put-artifact is handed: an artifact's metadata and the digests
/// of its bytes, or an index, an artifact whose bytes are the artifacts
/// it names. The store chooses the digest it names either by.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Manifest {
    Artifact {
        meta: ArtifactMeta,
        layers: Vec<Digest>,
    },
    Index(IndexMeta),
}

/// What a digest holds, as read answers it: the bytes put-bytes held,
/// or the manifest put-artifact held, so an index is read back to name
/// its artifacts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Held {
    Bytes(Vec<u8>),
    Manifest(Manifest),
}

/// Metadata that cannot be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BadMeta {
    /// A part the metadata must name is empty.
    Empty(Part),
    /// An artifact the index names carries a version not the index's.
    OtherVersion {
        artifact: Digest,
        version: Version,
        index: Version,
    },
}

/// A part metadata names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Ecosystem,
    Name,
    Version,
    Component,
}

impl fmt::Display for Part {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Part::Ecosystem => "ecosystem",
            Part::Name => "name",
            Part::Version => "version",
            Part::Component => "component",
        })
    }
}

impl fmt::Display for BadMeta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BadMeta::Empty(part) => write!(f, "the metadata names no {part}"),
            BadMeta::OtherVersion {
                artifact,
                version,
                index,
            } => write!(
                f,
                "the index is of version {index} and names {artifact}, of version {version}"
            ),
        }
    }
}

impl std::error::Error for BadMeta {}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::{arbitrary, cache_name, channel_name};

    /// A part of metadata as given: empty, or a name.
    fn part() -> impl Strategy<Value = String> {
        prop_oneof![1 => Just(String::new()), 3 => arbitrary::word()]
    }

    // Requirement: A run is named the channel in a form that holds no slash

    fn slug(name: &str) -> String {
        ChannelName::new(name).slug()
    }

    /// Each hash is written down here, so every computer gives this one.
    #[test]
    fn a_slug_says_the_channel_and_ends_in_a_hash_where_it_lost_something() {
        let long = |end: &str| format!("alpha/{}{end}", "a".repeat(53));
        let fits = format!("alpha/{}", "a".repeat(34));
        let cut = |hash: &str| format!("alpha-{}-{hash}", "a".repeat(25));
        for (name, expected) in [
            ("beta", "beta".to_string()),
            ("alpha/reads-its-store", "alpha-reads-its-store".into()),
            (fits.as_str(), fits.replace('/', "-")),
            ("alpha/a-b", "alpha-a-b".into()),
            ("alpha/a/b", "alpha-a-b-f35feb49".into()),
            ("alpha/a--b", "alpha-a-b-77fa640e".into()),
            ("alpha/x", "alpha-x".into()),
            ("alpha/X", "alpha-x-ff0b965b".into()),
            ("alpha/deadbeef", "alpha-deadbeef-35fc2b79".into()),
            ("$$", "523ff5b6".into()),
            (long("x").as_str(), cut("62f125b7")),
            (long("y").as_str(), cut("94254d18")),
        ] {
            assert_eq!(slug(name), expected, "{name}");
            assert!(expected.len() <= SLUG, "{expected}");
        }
        assert_eq!(slug(&long("x")).len(), SLUG);
    }

    proptest! {
        #[test]
        fn a_slug_is_a_name_that_every_tool_takes(name in ".{1,80}", other in "[a-zA-Z0-9._/-]{1,60}") {
            let made = slug(&name);
            prop_assert!(!made.is_empty() && made.len() <= SLUG, "{made}");
            let signs = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
            prop_assert!(made.chars().all(signs), "{made}");
            prop_assert!(!made.starts_with('-') && !made.ends_with('-'), "{made}");

            // No other bolt's channel by the same pattern has it.
            let (one, two) = (format!("alpha/{name}"), format!("alpha/{other}"));
            prop_assert!(one == two || slug(&one) != slug(&two), "{one} and {two}");
        }
    }

    #[test]
    fn an_index_answers_the_file_of_an_output_and_none_it_lacks() {
        let artifact = |ecosystem: &str, name: &str| Artifact {
            digest: Digest::of(format!("{ecosystem}/{name}").as_bytes()),
            meta: ArtifactMeta::new(
                Ecosystem::new(ecosystem),
                EcosystemName::new(name),
                Version::new("1.2.0"),
            )
            .unwrap(),
        };
        let index = IndexMeta::new(
            ComponentName::new("site"),
            Version::new("1.2.0"),
            vec![
                artifact("npm", "site.tar.gz"),
                artifact(FILE, "site.tar.gz"),
                artifact(crate::NOTES, "docs.tar.gz"),
            ],
        )
        .unwrap();
        assert_eq!(
            index.file_of(&OutputName::new("site.tar.gz")),
            Some(&artifact(FILE, "site.tar.gz"))
        );
        assert_eq!(index.file_of(&OutputName::new("docs.tar.gz")), None);
    }

    proptest! {
        /// Metadata, made or read from its JSON, names its ecosystem, name
        /// and version, and with any of them empty is refused naming the
        /// first that is (an-artifacts-name-points-at-its-versions-index).
        #[test]
        fn metadata_names_every_part_or_is_refused_naming_the_first_empty(
            ecosystem in part(),
            name in part(),
            version in part(),
        ) {
            let empty = [
                (Part::Ecosystem, &ecosystem),
                (Part::Name, &name),
                (Part::Version, &version),
            ]
            .into_iter()
            .find(|(_, text)| text.is_empty())
            .map(|(part, _)| part);
            let made = ArtifactMeta::new(
                Ecosystem::new(&ecosystem),
                EcosystemName::new(&name),
                Version::new(&version),
            );
            let read = serde_json::from_value::<ArtifactMeta>(serde_json::json!({
                "ecosystem": ecosystem, "name": name, "version": version,
            }));
            match empty {
                Some(part) => {
                    prop_assert_eq!(made, Err(BadMeta::Empty(part)));
                    let refused = read.unwrap_err().to_string();
                    prop_assert!(refused.contains(&format!("names no {part}")), "{refused}");
                }
                None => {
                    let made = made.unwrap();
                    prop_assert_eq!(
                        (made.ecosystem().as_str(), made.name().as_str(), made.version().as_str()),
                        (ecosystem.as_str(), name.as_str(), version.as_str())
                    );
                    prop_assert_eq!(read.unwrap(), made.clone());
                    crate::round_trip(made);
                }
            }
        }

        /// An index is made only of artifacts at its version: an empty
        /// component or version, or an artifact of another version, is
        /// refused naming it, the first such artifact among them
        /// (an-artifacts-name-points-at-its-versions-index).
        #[test]
        fn an_index_names_only_artifacts_at_its_version(
            component in part(),
            version in prop_oneof![1 => Just(String::new()), 3 => "[0-9]\\.[0-9]\\.[0-9]"],
            artifacts in prop::collection::vec((arbitrary::digest(), prop::bool::weighted(0.8)), 0..4),
        ) {
            let artifacts: Vec<Artifact> = artifacts
                .into_iter()
                .map(|(digest, same)| Artifact {
                    meta: ArtifactMeta::new(
                        Ecosystem::new("eco"),
                        EcosystemName::new("pkg"),
                        Version::new(if same && !version.is_empty() { version.as_str() } else { "9.9.9-other" }),
                    )
                    .unwrap(),
                    digest,
                })
                .collect();
            let made = IndexMeta::new(
                ComponentName::new(&component),
                Version::new(&version),
                artifacts.clone(),
            );
            let other = artifacts.iter().find(|a| a.meta.version().as_str() != version);
            match (component.is_empty(), version.is_empty(), other) {
                (true, _, _) => prop_assert_eq!(made, Err(BadMeta::Empty(Part::Component))),
                (false, true, _) => prop_assert_eq!(made, Err(BadMeta::Empty(Part::Version))),
                (false, false, Some(other)) => prop_assert_eq!(
                    made,
                    Err(BadMeta::OtherVersion {
                        artifact: other.digest.clone(),
                        version: other.meta.version().clone(),
                        index: Version::new(&version),
                    })
                ),
                (false, false, None) => prop_assert_eq!(made.map(|m| m.artifacts().to_vec()), Ok(artifacts)),
            }
        }

        /// Each name the store holds reads back to what spelled it, and in
        /// no other space: an artifact's index by ecosystem, name and
        /// version; a declared component's version by the component and
        /// its tag, the undeclared one's by its bare tag; a channel by its
        /// component and name; and a cache entry by its build identity
        /// (an-artifacts-name-points-at-its-versions-index,
        /// a-channels-store-name-is-made-by-the-seams-one-function,
        /// a-version-belongs-to-a-declared-component).
        #[test]
        fn each_store_name_reads_back_to_what_spelled_it_and_in_no_other_space(
            ecosystem in arbitrary::word(),
            name in "[@a-z][a-z0-9@/-]{0,7}",
            version in "[0-9][0-9a-z.+-]{0,7}",
            component in arbitrary::component().prop_filter("declared", |c| c.as_str() != REPOSITORY_COMPONENT),
            tag in "[a-z][a-z0-9./-]{0,9}",
            bare in arbitrary::version(),
            channel in arbitrary::channel(),
            build in "[0-9a-f:]{1,8}",
        ) {
            let parts = (Ecosystem::new(ecosystem), EcosystemName::new(name), Version::new(version));
            let artifact = artifact_name(&parts.0, &parts.1, &parts.2);
            prop_assert_eq!(artifact.as_str(), format!("artifact/{}/{}@{}", parts.0, parts.1, parts.2));
            prop_assert_eq!(artifact.as_artifact(), Some(parts));
            prop_assert_eq!(artifact.as_version(), None);
            prop_assert_eq!(artifact.as_channel(), None);

            let declared = version_name(&component, &tag);
            prop_assert_eq!(declared.as_str(), format!("{component}:{tag}"));
            prop_assert_eq!(declared.as_version(), Some((component, tag)));
            prop_assert_eq!(declared.as_artifact(), None);
            prop_assert_eq!(declared.as_channel(), None);

            let bare = format!("v{bare}");
            let undeclared = version_name(&ComponentName::new(REPOSITORY_COMPONENT), &bare);
            prop_assert_eq!(undeclared.as_str(), bare.as_str());
            prop_assert_eq!(undeclared.as_version(), None);

            let named = channel_name(&channel);
            prop_assert_eq!(named.as_str(), format!("channel/{}", channel.spelled()));
            prop_assert_eq!(named.as_channel(), Some(channel));
            prop_assert_eq!(named.as_artifact(), None);
            prop_assert_eq!(named.as_version(), None);

            let cache = cache_name(&BuildId::new(&build));
            prop_assert_eq!(cache.as_str(), format!("cache/{build}"));
            prop_assert_eq!(cache.as_artifact(), None);
            prop_assert_eq!(cache.as_version(), None);
            prop_assert_eq!(cache.as_channel(), None);
        }

        /// A name reads as an artifact's index or as a channel only where
        /// `artifact_name` or `channel_name` would spell it so, and any
        /// other name reads as neither
        /// (a-channels-store-name-is-made-by-the-seams-one-function).
        #[test]
        fn a_name_reads_as_an_artifact_or_a_channel_only_as_its_function_spells_it(
            text in prop_oneof![
                "(artifact|channel|cache)/[a-z@/]{0,8}",
                "[a-z:/@]{0,12}",
                "\\PC{0,12}",
            ],
        ) {
            let name = Name::new(&text);
            if let Some((ecosystem, name, version)) = name.as_artifact() {
                prop_assert_eq!(artifact_name(&ecosystem, &name, &version), Name::new(&text));
            }
            if let Some(channel) = Name::new(&text).as_channel() {
                prop_assert_eq!(channel_name(&channel), Name::new(&text));
            }
        }

        /// A remote of every form a forge spells one in, over https or ssh
        /// or scp's form, under a group or not, with `.git` or a trailing
        /// `/` or neither, names the repository by its last two parts
        /// (an-address-a-client-records-names-no-host-and-no-owner).
        #[test]
        fn a_remote_of_every_form_names_its_last_two_parts(
            owner in arbitrary::word(),
            name in arbitrary::word(),
            host in "[a-z]{1,6}\\.(com|org)",
            group in proptest::option::of(arbitrary::word()),
            form in 0..4usize,
            git in any::<bool>(),
            slash in any::<bool>(),
        ) {
            let path = format!(
                "{}{owner}/{name}{}{}",
                group.map(|g| format!("{g}/")).unwrap_or_default(),
                if git { ".git" } else { "" },
                if slash { "/" } else { "" },
            );
            let url = match form {
                0 => format!("https://{host}/{path}"),
                1 => format!("ssh://git@{host}:22/{path}"),
                2 => format!("git@{host}:{path}"),
                _ => format!("{host}:{path}"),
            };
            let named = RepositoryName::from_remote(&url);
            prop_assert_eq!(&named, &Some(RepositoryName { owner: owner.clone(), name: name.clone() }), "{}", url);
            prop_assert_eq!(named.unwrap().path(), format!("/{owner}/{name}"));
        }
    }

    proptest! {
        /// An index's causes and private marks, given in any order, are
        /// written in one order and read back in it, and its own mark and
        /// previous index as given
        /// (each-version-carries-the-path-of-what-caused-it).
        #[test]
        fn an_indexs_causes_read_back_sorted(caused in arbitrary::caused()) {
            let index = |caused: Caused| {
                IndexMeta::new(ComponentName::new("lib"), Version::new("0.2.0"), vec![])
                    .unwrap()
                    .caused(caused)
            };
            let made = index(caused.clone());
            let reversed = index(Caused {
                causes: caused.causes.iter().rev().cloned().collect(),
                private: caused.private.iter().rev().cloned().collect(),
                ..caused.clone()
            });
            prop_assert_eq!(&made, &reversed);
            prop_assert!(made.causes().is_sorted_by_key(|c| c.key()));
            prop_assert!(made.private().is_sorted());
            prop_assert_eq!(made.causes().len(), caused.causes.len());
            prop_assert_eq!(made.mark(), caused.mark.as_ref());
            prop_assert_eq!(made.previous(), caused.previous.as_ref());
            crate::round_trip(made);
        }

        /// An index says yes, no or nothing of a breaking change, beside
        /// whatever it says of its causes, and reads back saying it
        /// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
        #[test]
        fn breaking_reads_back_as_yes_no_or_nothing(
            caused in arbitrary::caused(),
            breaking in arbitrary::breaking(),
        ) {
            let made = IndexMeta::new(ComponentName::new("lib"), Version::new("0.2.0"), vec![])
                .unwrap()
                .caused(caused)
                .says_breaking(breaking);
            prop_assert_eq!(made.breaking(), breaking);
            let json = serde_json::to_value(&made).unwrap();
            prop_assert_eq!(json.get("breaking").cloned(), breaking.map(serde_json::Value::Bool));
            let back: IndexMeta = serde_json::from_value(json).unwrap();
            prop_assert_eq!(back.breaking(), breaking);
            crate::round_trip(made);
        }
    }

    #[test]
    fn breaking_left_unsaid_writes_as_before() {
        let before = serde_json::json!({
            "component": "lib",
            "version": "0.2.0",
            "artifacts": [],
        });
        let read: IndexMeta = serde_json::from_value(before.clone()).unwrap();
        assert_eq!(read.breaking(), None);
        assert_eq!(serde_json::to_value(read).unwrap(), before);
    }

    #[test]
    fn an_index_with_no_causes_writes_as_before() {
        let before = serde_json::json!({
            "component": "lib",
            "version": "0.2.0",
            "artifacts": [],
            "revision": "4f2a9c1",
            "repository": {"owner": "acme", "name": "tools"},
        });
        let read: IndexMeta = serde_json::from_value(before.clone()).unwrap();
        assert_eq!(read.mark(), None);
        assert_eq!(read.previous(), None);
        assert!(read.causes().is_empty() && read.private().is_empty());
        assert_eq!(serde_json::to_value(read).unwrap(), before);
    }

    #[test]
    fn an_upstream_name_reads_back() {
        let parts = (
            Ecosystem::new("npm"),
            EcosystemName::new("@types/node"),
            Version::new("20.1.0"),
        );
        let name = upstream_name(&parts.0, &parts.1, &parts.2);
        assert_eq!(name.as_str(), "upstream/npm/@types/node@20.1.0");
        assert_eq!(name.as_upstream(), Some(parts));
    }

    #[test]
    fn an_upstream_name_is_no_artifacts_and_no_versions() {
        assert_eq!(Name::new("artifact/npm/left-pad@1.3.0").as_upstream(), None);
        let upstream = Name::new("upstream/npm/left-pad@1.3.0");
        assert_eq!(upstream.as_artifact(), None);
        assert_eq!(upstream.as_version(), None);
        assert_eq!(Name::new("upstream/npm/left-pad@1:2").as_version(), None);
    }

    #[test]
    fn a_name_holding_a_colon_elsewhere_reads_back_as_no_version() {
        for name in [
            "cache/sha256:ab",
            "artifact/eco/site@1:2",
            "channel/lib:x/beta",
            ":v1",
            "lib:",
        ] {
            assert_eq!(Name::new(name).as_version(), None, "{name}");
        }
    }

    #[test]
    fn a_local_path_or_a_path_of_one_part_names_none() {
        for url in [
            "/srv/timber.git",
            "file:///srv/timber.git",
            "https://example.com/timber",
            "https://example.com//timber",
        ] {
            assert_eq!(RepositoryName::from_remote(url), None, "{url}");
        }
    }
}
