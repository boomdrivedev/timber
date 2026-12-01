//! What a build leaves and what an artifact says of its bytes: the
//! revision and branch, the component and its outputs, the build identity
//! and outcome, the version, the ecosystem, artifact and index metadata,
//! the manifest the store is handed, what a digest holds and the names
//! that point at digests (every-act-resolves-a-name-to-a-digest-first).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::Digest;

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

impl Name {
    /// [`artifact_name`] read back: after [`ARTIFACT`], the ecosystem up
    /// to the first `/`, the version after the last `@` and the name
    /// between; none for a name outside the space or with a part empty
    /// (an-artifacts-name-points-at-its-versions-index).
    pub fn as_artifact(&self) -> Option<(Ecosystem, EcosystemName, Version)> {
        let rest = self.as_str().strip_prefix(ARTIFACT)?;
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
    /// outside the artifact, cache and channel spaces holding a `:`, the
    /// component before the first `:` and the tag after it; none for any
    /// other name, the undeclared component's bare tag among them, and
    /// none where either part is empty.
    pub fn as_version(&self) -> Option<(ComponentName, String)> {
        let text = self.as_str();
        if [ARTIFACT, "cache/", "channel/"]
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
/// an-artifacts-name-points-at-its-versions-index). An index put before
/// it named either still reads, naming neither, and is written in the
/// same form.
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
}

impl TryFrom<RawIndexMeta> for IndexMeta {
    type Error = BadMeta;

    fn try_from(raw: RawIndexMeta) -> Result<Self, BadMeta> {
        Ok(IndexMeta::new(raw.component, raw.version, raw.artifacts)?
            .with(raw.revision, raw.repository))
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

    pub fn component(&self) -> &ComponentName {
        &self.component
    }

    pub fn version(&self) -> &Version {
        &self.version
    }

    pub fn artifacts(&self) -> &[Artifact] {
        &self.artifacts
    }

    /// The revision the index was published from, none for an index put
    /// before indexes named it.
    pub fn revision(&self) -> Option<&Revision> {
        self.revision.as_ref()
    }

    /// The publishing repository by its remote's owner and name, none
    /// where its remote gave none or the index was put before indexes
    /// named it.
    pub fn repository(&self) -> Option<&RepositoryName> {
        self.repository.as_ref()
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

    use super::*;
    use crate::round_trip;

    fn meta(version: &str) -> ArtifactMeta {
        ArtifactMeta::new(
            Ecosystem::new("eco"),
            EcosystemName::new("pkg"),
            Version::new(version),
        )
        .unwrap()
    }

    fn artifact(bytes: &[u8], version: &str) -> Artifact {
        Artifact {
            digest: Digest::of(bytes),
            meta: meta(version),
        }
    }

    #[test]
    fn metadata_with_an_empty_part_is_rejected_naming_it() {
        let made = |e: &str, n: &str, v: &str| {
            ArtifactMeta::new(Ecosystem::new(e), EcosystemName::new(n), Version::new(v))
        };
        assert_eq!(
            made("", "pkg", "1.0.0"),
            Err(BadMeta::Empty(Part::Ecosystem))
        );
        assert_eq!(made("eco", "", "1.0.0"), Err(BadMeta::Empty(Part::Name)));
        assert_eq!(made("eco", "pkg", ""), Err(BadMeta::Empty(Part::Version)));
        assert_eq!(
            made("eco", "pkg", "").unwrap_err().to_string(),
            "the metadata names no version"
        );
        let m = made("eco", "pkg", "1.0.0").unwrap();
        assert_eq!(
            (
                m.ecosystem().as_str(),
                m.name().as_str(),
                m.version().as_str()
            ),
            ("eco", "pkg", "1.0.0")
        );
    }

    #[test]
    fn metadata_read_with_an_empty_part_is_rejected_naming_it() {
        let err = serde_json::from_str::<ArtifactMeta>(
            r#"{"ecosystem":"eco","name":"","version":"1.0.0"}"#,
        )
        .unwrap_err();
        assert!(err.to_string().contains("names no name"), "{err}");
    }

    #[test]
    fn an_index_names_each_artifact_at_its_version() {
        let a = artifact(b"a", "1.0.0");
        let b = artifact(b"b", "1.0.0");
        let index = IndexMeta::new(
            ComponentName::new("web"),
            Version::new("1.0.0"),
            vec![a.clone(), b.clone()],
        )
        .unwrap();
        assert_eq!(index.component().as_str(), "web");
        assert_eq!(index.version().as_str(), "1.0.0");
        assert_eq!(index.artifacts(), &[a, b]);
    }

    #[test]
    fn an_index_names_where_it_came_from() {
        let index = IndexMeta::new(
            ComponentName::new("web"),
            Version::new("1.0.0"),
            vec![artifact(b"a", "1.0.0")],
        )
        .unwrap()
        .published_from(
            Revision::new("4f2a9c1"),
            Some(RepositoryName {
                owner: "acme".into(),
                name: "site".into(),
            }),
        );
        assert_eq!(index.revision(), Some(&Revision::new("4f2a9c1")));
        assert_eq!(
            index.repository().map(ToString::to_string).as_deref(),
            Some("acme/site")
        );
        let json = serde_json::to_value(&index).unwrap();
        assert_eq!(json["revision"], "4f2a9c1");
        assert_eq!(
            json["repository"],
            serde_json::json!({ "owner": "acme", "name": "site" })
        );
        round_trip(index);
    }

    #[test]
    fn an_index_written_before_it_named_where_it_came_from_reads_and_writes_the_same() {
        let before = concat!(
            r#"{"component":"web","version":"1.0.0","artifacts":[{"digest":"#,
            r#""sha256:ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb","#,
            r#""meta":{"ecosystem":"eco","name":"pkg","version":"1.0.0"}}]}"#
        );
        let index: IndexMeta = serde_json::from_str(before).unwrap();
        assert_eq!(index.revision(), None);
        assert_eq!(index.repository(), None);
        assert_eq!(index.artifacts(), &[artifact(b"a", "1.0.0")]);
        assert_eq!(serde_json::to_string(&index).unwrap(), before);
    }

    #[test]
    fn an_index_rejects_an_artifact_of_another_version() {
        let a = artifact(b"a", "1.0.0");
        let b = artifact(b"b", "0.9.0");
        let err = IndexMeta::new(
            ComponentName::new("web"),
            Version::new("1.0.0"),
            vec![a, b.clone()],
        )
        .unwrap_err();
        assert_eq!(
            err,
            BadMeta::OtherVersion {
                artifact: b.digest.clone(),
                version: Version::new("0.9.0"),
                index: Version::new("1.0.0"),
            }
        );
        assert!(err.to_string().contains(b.digest.as_str()));
    }

    #[test]
    fn an_index_rejects_an_empty_component_or_version() {
        assert_eq!(
            IndexMeta::new(ComponentName::new(""), Version::new("1.0.0"), vec![]),
            Err(BadMeta::Empty(Part::Component))
        );
        assert_eq!(
            IndexMeta::new(ComponentName::new("web"), Version::new(""), vec![]),
            Err(BadMeta::Empty(Part::Version))
        );
    }

    #[test]
    fn an_index_read_with_an_artifact_of_another_version_is_rejected() {
        let a = artifact(b"a", "0.9.0");
        let json = serde_json::json!({"component": "web", "version": "1.0.0", "artifacts": [a]});
        let err = serde_json::from_value::<IndexMeta>(json).unwrap_err();
        assert!(err.to_string().contains("of version 0.9.0"), "{err}");
    }

    #[test]
    fn every_type_round_trips_through_json() {
        round_trip(Revision::new("4f2a9c1"));
        round_trip(Branch::new("main"));
        round_trip(Component {
            name: ComponentName::new("web"),
            outputs: vec![OutputName::new("site"), OutputName::new("cli")],
            paths: vec!["site/".into(), "crates/".into()],
            prefix: "web-v".into(),
        });
        round_trip(Output {
            name: OutputName::new("site"),
            files: vec!["dist/index.html".into()],
        });
        round_trip(BuildId::new("b7e1"));
        round_trip(Outcome::Pass);
        round_trip(Outcome::Fail);
        round_trip(meta("1.0.0"));
        round_trip(artifact(b"a", "1.0.0"));
        let index = IndexMeta::new(
            ComponentName::new("web"),
            Version::new("1.0.0"),
            vec![artifact(b"a", "1.0.0")],
        )
        .unwrap();
        round_trip(index.clone());
        round_trip(Manifest::Artifact {
            meta: meta("1.0.0"),
            layers: vec![Digest::of(b"layer")],
        });
        round_trip(Manifest::Index(index.clone()));
        round_trip(Held::Bytes(vec![0, 159, 146, 150, 255]));
        round_trip(Held::Manifest(Manifest::Index(index)));
        round_trip(Name::new("web-v1.0.0"));
        round_trip(ChannelName::new("beta"));
    }

    #[test]
    fn an_artifact_name_reads_back_to_what_spelled_it() {
        for (e, n, v, spelled) in [
            ("eco", "site", "1.3.0", "artifact/eco/site@1.3.0"),
            (
                "npm",
                "@acme/site",
                "1.3.0+b.1",
                "artifact/npm/@acme/site@1.3.0+b.1",
            ),
            (
                "cargo",
                "site",
                "1.0.0+build.1",
                "artifact/cargo/site@1.0.0+build.1",
            ),
        ] {
            let parts = (Ecosystem::new(e), EcosystemName::new(n), Version::new(v));
            let name = artifact_name(&parts.0, &parts.1, &parts.2);
            assert_eq!(name.as_str(), spelled);
            assert_eq!(name.as_artifact(), Some(parts), "{spelled}");
        }
    }

    #[test]
    fn a_declared_components_version_is_named_with_it_and_read_back() {
        let name = version_name(&ComponentName::new("lib"), "lib-v1.2.0");
        assert_eq!(name.as_str(), "lib:lib-v1.2.0");
        assert_eq!(
            name.as_version(),
            Some((ComponentName::new("lib"), "lib-v1.2.0".to_string()))
        );
    }

    #[test]
    fn the_undeclared_components_version_is_its_bare_tag_and_reads_back_as_none() {
        let name = version_name(&ComponentName::new(REPOSITORY_COMPONENT), "v1.2.0");
        assert_eq!(name.as_str(), "v1.2.0");
        assert_eq!(name.as_version(), None);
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
    fn a_name_outside_the_artifact_space_reads_back_as_none() {
        for name in [
            "cache/b7e1",
            "cache/x",
            "artifact/npm",
            "artifact/npm/site@",
            "artifact/npm/site",
            "artifact//site@1.0.0",
            "artifact/npm/@1.0.0",
            "web-v1.0.0",
            "channel/beta",
        ] {
            assert_eq!(Name::new(name).as_artifact(), None, "{name}");
        }
    }

    fn named(url: &str) -> Option<String> {
        RepositoryName::from_remote(url).map(|r| r.to_string())
    }

    #[test]
    fn a_remote_of_every_form_names_its_last_two_parts() {
        for url in [
            "https://example.com/agentplot/timber.git",
            "ssh://git@example.com:22/agentplot/timber",
            "git@example.com:agentplot/timber",
            "https://example.com/group/agentplot/timber/",
        ] {
            assert_eq!(named(url).as_deref(), Some("agentplot/timber"), "{url}");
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
            assert_eq!(named(url), None, "{url}");
        }
    }

    #[test]
    fn the_path_is_the_owner_then_the_name() {
        let name = RepositoryName::from_remote("https://example.com/o/r.git").unwrap();
        assert_eq!(name.path(), "/o/r");
    }

    #[test]
    fn a_channel_is_spelled_with_its_component_where_one_is_declared() {
        let beta = ChannelId::new(None, ChannelName::new("beta"));
        let libs = ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta"));
        assert_eq!(beta.spelled(), "beta");
        assert_eq!(libs.spelled(), "lib/beta");
        assert_eq!(libs.to_string(), "lib/beta");
        assert_ne!(beta, libs);
        assert_eq!(beta.component_name().as_str(), REPOSITORY_COMPONENT);
        assert_eq!(libs.component_name().as_str(), "lib");
        assert_eq!(
            serde_json::to_value(&beta).unwrap(),
            serde_json::json!({ "component": null, "name": "beta" })
        );
        round_trip(beta);
        round_trip(libs);
    }

    #[test]
    fn channels_are_ordered_by_name_then_component() {
        let id = |c: Option<&str>, n: &str| {
            ChannelId::new(c.map(ComponentName::new), ChannelName::new(n))
        };
        let mut ids = [
            id(Some("web"), "beta"),
            id(Some("lib"), "stable"),
            id(None, "edge"),
            id(Some("lib"), "beta"),
        ];
        ids.sort();
        assert_eq!(
            ids.iter().map(ChannelId::spelled).collect::<Vec<_>>(),
            ["lib/beta", "web/beta", "edge", "lib/stable"]
        );
    }
}
