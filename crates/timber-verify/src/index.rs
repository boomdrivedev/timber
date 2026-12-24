//! A version's index as a store holds it, an OCI image index whose
//! descriptors name each artifact and whose annotations name the version,
//! read from its bytes alone. A store names an index by the SHA-256 of
//! these bytes, so the check of a followed channel's moves holds them to
//! the digest that a signed move names and reads them here, as the
//! binary's store profiles do. The writer, the binary's, takes the form
//! and each annotation's key from here, so the two never part.

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use timber_seams::{
    Artifact, ArtifactMeta, Caused, ComponentName, Digest, Ecosystem, EcosystemName, IndexMeta,
    Mark, RepositoryName, Revision, Version,
};

/// The media type of an image index.
pub const IMAGE_INDEX: &str = "application/vnd.oci.image.index.v1+json";
/// An index's artifact type.
pub const INDEX_TYPE: &str = "application/vnd.agentplot.timber.index";

/// An index's version, and in a descriptor's annotations its artifact's.
pub const VERSION: &str = "org.opencontainers.image.version";
/// An index's component.
pub const COMPONENT: &str = "io.github.agentplot.timber.component";
/// An artifact's ecosystem, in its descriptor's annotations.
pub const ECOSYSTEM: &str = "io.github.agentplot.timber.ecosystem";
/// An artifact's name in its ecosystem, in its descriptor's annotations.
pub const NAME: &str = "io.github.agentplot.timber.name";
/// An index's revision, the key the OCI image specification defines for
/// a source control revision
/// (every-claim-names-its-revision-and-its-build,
/// an-artifacts-name-points-at-its-versions-index).
pub const REVISION: &str = "org.opencontainers.image.revision";
/// An index's publishing repository, `owner/name`; never the image
/// source key, which is a URL and names a host
/// (an-address-a-client-records-names-no-host-and-no-owner,
/// an-artifacts-name-points-at-its-versions-index).
pub const REPOSITORY: &str = "io.github.agentplot.timber.repository";
/// An index's component's mark
/// (each-version-carries-the-path-of-what-caused-it).
pub const MARK: &str = "io.github.agentplot.timber.mark";
/// The digest of the index of the component's version before an index's
/// (each-version-carries-the-path-of-what-caused-it).
pub const PREVIOUS: &str = "io.github.agentplot.timber.previous";
/// An index's causes, a JSON list of each one's `path` and `version`
/// (each-version-carries-the-path-of-what-caused-it).
pub const CAUSES: &str = "io.github.agentplot.timber.causes";
/// The marks in an index's causes that are a private repository's, a JSON
/// list (each-version-carries-the-path-of-what-caused-it).
pub const PRIVATE: &str = "io.github.agentplot.timber.private";
/// Whether one of the commits of an index's version holds a breaking
/// change, `true` or `false`; an index put before indexes said it has none
/// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
pub const BREAKING: &str = "io.github.agentplot.timber.breaking";

/// An OCI descriptor: what a manifest, an index or `index.json` names a
/// blob by.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Descriptor {
    pub media_type: String,
    pub digest: Digest,
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_type: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub annotations: BTreeMap<String, String>,
}

/// The image index a version's index is written as: each artifact's
/// manifest by its descriptor, and the version in its annotations.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageIndex {
    pub schema_version: u32,
    pub media_type: String,
    pub artifact_type: String,
    pub manifests: Vec<Descriptor>,
    pub annotations: BTreeMap<String, String>,
}

/// The index `bytes` say, rebuilt from its descriptors' annotations
/// without opening an artifact; the parser's or timber's words when they
/// hold no index of this form.
pub fn read(bytes: &[u8]) -> Result<IndexMeta, String> {
    let index: ImageIndex = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let artifacts = index
        .manifests
        .into_iter()
        .map(|d| {
            let meta = ArtifactMeta::new(
                Ecosystem::new(annotation(&d.annotations, ECOSYSTEM)?),
                EcosystemName::new(annotation(&d.annotations, NAME)?),
                Version::new(annotation(&d.annotations, VERSION)?),
            )
            .map_err(|e| format!("the descriptor of {}: {e}", d.digest))?;
            Ok(Artifact {
                digest: d.digest,
                meta,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let revision = index.annotations.get(REVISION).cloned().map(Revision::new);
    let repository = index
        .annotations
        .get(REPOSITORY)
        .map(|r| repository(r.as_str()))
        .transpose()?;
    let caused = caused(&index.annotations)?;
    let breaking = breaking(&index.annotations);
    IndexMeta::new(
        ComponentName::new(annotation(&index.annotations, COMPONENT)?),
        Version::new(annotation(&index.annotations, VERSION)?),
        artifacts,
    )
    .map(|meta| {
        meta.with(revision, repository)
            .caused(caused)
            .says_breaking(breaking)
    })
    .map_err(|e| e.to_string())
}

/// The repository an index's annotation names, `owner/name` split at its
/// first `/`; timber's words for one with no `/` or a part empty.
fn repository(written: &str) -> Result<RepositoryName, String> {
    match written.split_once('/') {
        Some((owner, name)) if !owner.is_empty() && !name.is_empty() => Ok(RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }),
        _ => Err(format!(
            "its annotation {REPOSITORY} is \"{written}\", and a repository is written owner/name"
        )),
    }
}

/// What an index's annotations say of its causes, nothing for those it
/// lacks; timber's words naming the first that is of another form
/// (each-version-carries-the-path-of-what-caused-it).
fn caused(annotations: &BTreeMap<String, String>) -> Result<Caused, String> {
    fn list<T: DeserializeOwned>(
        annotations: &BTreeMap<String, String>,
        key: &str,
    ) -> Result<Vec<T>, String> {
        match annotations.get(key) {
            None => Ok(Vec::new()),
            Some(written) => serde_json::from_str(written)
                .map_err(|e| format!("its annotation {key} is \"{written}\": {e}")),
        }
    }
    let mark = annotations
        .get(MARK)
        .map(|written| Mark::parse(written).map_err(|e| format!("its annotation {MARK}: {e}")))
        .transpose()?;
    Ok(Caused {
        mark,
        previous: previous(annotations)?,
        causes: list(annotations, CAUSES)?,
        private: list(annotations, PRIVATE)?,
    })
}

/// What an index's annotations say of a breaking change: nothing where
/// they lack it, and nothing where its value is neither `true` nor
/// `false`, since only a later timber writes one and no word on a break is
/// a reason to refuse an index a host installs by
/// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
fn breaking(annotations: &BTreeMap<String, String>) -> Option<bool> {
    annotations.get(BREAKING)?.parse().ok()
}

/// The previous index a manifest's annotations name, none where they name
/// none; timber's words where it is no digest.
pub fn previous(annotations: &BTreeMap<String, String>) -> Result<Option<Digest>, String> {
    annotations
        .get(PREVIOUS)
        .map(|written| {
            Digest::parse(written).map_err(|e| format!("its annotation {PREVIOUS}: {e}"))
        })
        .transpose()
}

fn annotation(annotations: &BTreeMap<String, String>, key: &str) -> Result<String, String> {
    annotations
        .get(key)
        .cloned()
        .ok_or_else(|| format!("it names no annotation {key}"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// `web` 1.3.0's index of one npm package, in the bytes a store
    /// profile of the binary writes.
    fn stored() -> serde_json::Value {
        json!({
            "schemaVersion": 2,
            "mediaType": "application/vnd.oci.image.index.v1+json",
            "artifactType": "application/vnd.agentplot.timber.index",
            "manifests": [{
                "mediaType": "application/vnd.oci.image.manifest.v1+json",
                "digest": Digest::of(b"site").to_string(),
                "size": 412,
                "artifactType": "application/vnd.agentplot.timber.artifact.npm",
                "annotations": {
                    "io.github.agentplot.timber.ecosystem": "npm",
                    "io.github.agentplot.timber.name": "@acme/site",
                    "org.opencontainers.image.version": "1.3.0",
                },
            }],
            "annotations": {
                "io.github.agentplot.timber.component": "web",
                "io.github.agentplot.timber.repository": "acme/site",
                "org.opencontainers.image.revision": "4f2a9c1",
                "org.opencontainers.image.version": "1.3.0",
            },
        })
    }

    fn read_json(index: &serde_json::Value) -> Result<IndexMeta, String> {
        read(&serde_json::to_vec(index).unwrap())
    }

    /// An index as a store holds it reads back naming its component, its
    /// version, its revision, its repository and each artifact.
    #[test]
    fn an_index_a_store_holds_reads_back() {
        let site = Artifact {
            digest: Digest::of(b"site"),
            meta: ArtifactMeta::new(
                Ecosystem::new("npm"),
                EcosystemName::new("@acme/site"),
                Version::new("1.3.0"),
            )
            .unwrap(),
        };
        let expected = IndexMeta::new(ComponentName::new("web"), Version::new("1.3.0"), vec![site])
            .unwrap()
            .published_from(
                Revision::new("4f2a9c1"),
                Some(RepositoryName {
                    owner: "acme".into(),
                    name: "site".into(),
                }),
            );
        assert_eq!(read_json(&stored()), Ok(expected));
    }

    /// An index that names its causes reads back saying them.
    #[test]
    fn an_indexs_causes_read_back() {
        let (one, three) = (Mark::of([1; 16]), Mark::of([3; 16]));
        let previous = Digest::of(b"1.2.0's index");
        let mut index = stored();
        index["annotations"][MARK] = json!(three);
        index["annotations"][PREVIOUS] = json!(previous);
        index["annotations"][CAUSES] =
            json!(json!([{ "path": [one, three], "version": "0.62.1" }]).to_string());
        index["annotations"][PRIVATE] = json!(json!([three]).to_string());
        let meta = read_json(&index).unwrap();
        let cause =
            timber_seams::cause::Cause::new(Version::new("0.62.1"), vec![one, three.clone()]);
        assert_eq!(meta.mark(), Some(&three));
        assert_eq!(meta.previous(), Some(&previous));
        assert_eq!(meta.causes(), [cause.unwrap()]);
        assert_eq!(meta.private(), [three]);
    }

    /// A cause of another form makes the index unreadable, naming the
    /// annotation that holds it
    /// (each-version-carries-the-path-of-what-caused-it).
    #[test]
    fn a_malformed_cause_makes_the_index_unreadable_naming_its_annotation() {
        let mark = "0f".repeat(16);
        for (key, bad) in [
            (MARK, "0F".repeat(16)),
            (PREVIOUS, "sha256:00".into()),
            (CAUSES, "not json".into()),
            (CAUSES, r#"{"version":"1.0.0"}"#.into()),
            (CAUSES, r#"[{"version":"1.0.0"}]"#.into()),
            (CAUSES, r#"[{"path":[],"version":"1.0.0"}]"#.into()),
            (CAUSES, r#"[{"path":["0f"],"version":"1.0.0"}]"#.into()),
            (CAUSES, format!(r#"[{{"path":["{mark}"],"version":""}}]"#)),
            (PRIVATE, r#"["a name"]"#.into()),
        ] {
            let mut index = stored();
            index["annotations"][key] = json!(bad);
            let words = read_json(&index).unwrap_err();
            assert!(words.contains(key), "{bad}: {words}");
        }
    }

    /// Bytes of another form are none, in words that say what they lack.
    #[test]
    fn bytes_of_another_form_are_none_in_words() {
        let words = read(b"{}").unwrap_err();
        assert!(words.contains("missing field"), "{words}");
        assert!(read(b"no JSON").is_err());
        let mut unnamed = stored();
        unnamed["annotations"]
            .as_object_mut()
            .unwrap()
            .remove(COMPONENT);
        let words = read_json(&unnamed).unwrap_err();
        assert!(words.contains(COMPONENT), "{words}");
        let mut unnamed = stored();
        unnamed["manifests"][0]["annotations"] = json!({});
        let words = read_json(&unnamed).unwrap_err();
        assert!(words.contains(ECOSYSTEM), "{words}");
    }
}
