//! A version's index as a store holds it, an OCI image index whose
//! descriptors name each artifact and whose annotations name the version,
//! read from its bytes alone. A store names an index by the SHA-256 of
//! these bytes, so the check of a followed channel's moves holds them to
//! the digest that a signed move names and reads them here, as the
//! binary's store profiles do. The writer, the binary's, takes the form
//! and each annotation's key from here, so the two never part. An artifact's
//! manifest is here too: it names the artifact's bytes by their own SHA-256.

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use timber_seams::{
    Artifact, ArtifactMeta, Caused, ComponentName, Digest, Ecosystem, EcosystemName, IndexMeta,
    Mark, RepositoryName, Revision, Version,
};

/// The media type of an image index.
pub const IMAGE_INDEX: &str = "application/vnd.oci.image.index.v1+json";

/// The media type of an image manifest.
pub const IMAGE_MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";

/// An index's version, and in a descriptor's annotations its artifact's.
pub const VERSION: &str = "org.opencontainers.image.version";
/// An index's revision, the key the OCI image specification defines for
/// a source control revision
/// (every-claim-names-its-revision-and-its-build,
/// an-artifacts-name-points-at-its-versions-index).
pub const REVISION: &str = "org.opencontainers.image.revision";

/// timber's own names in what a store holds: each type and each
/// annotation's key.
pub mod names {
    /// An index's artifact type.
    pub const INDEX: &str = "application/vnd.timber.index.v1";
    /// An artifact's artifact type, before its ecosystem and after it.
    const ARTIFACT: (&str, &str) = ("application/vnd.timber.artifact.", ".v1");
    /// The media type of an artifact's config: its metadata as canonical
    /// JSON.
    pub const META: &str = "application/vnd.timber.meta.v1+json";
    /// The media type of an attestation's bytes: DSSE's JSON envelope.
    pub const ENVELOPE: &str = "application/vnd.dsse.envelope.v1+json";
    /// The artifact type of the manifest that holds an attestation, which
    /// tells timber's from another tool's.
    pub const CLAIM: &str = "application/vnd.timber.claim.v1";
    /// A cache manifest's artifact type: the manifest a registry names
    /// bytes through, which is no artifact.
    pub const CACHE: &str = "application/vnd.timber.cache.v1";
    /// An index's component.
    pub const COMPONENT: &str = "dev.timber.component";
    /// An artifact's ecosystem, in its descriptor's annotations.
    pub const ECOSYSTEM: &str = "dev.timber.ecosystem";
    /// An artifact's name in its ecosystem, in its descriptor's
    /// annotations.
    pub const NAME: &str = "dev.timber.name";
    /// An index's publishing repository, `owner/name`; never the image
    /// source key, which is a URL and names a host
    /// (an-address-a-client-records-names-no-host-and-no-owner,
    /// an-artifacts-name-points-at-its-versions-index).
    pub const REPOSITORY: &str = "dev.timber.repository";
    /// An index's component's mark
    /// (each-version-carries-the-path-of-what-caused-it).
    pub const MARK: &str = "dev.timber.mark";
    /// The digest of the index of the component's version before an
    /// index's (each-version-carries-the-path-of-what-caused-it).
    pub const PREVIOUS: &str = "dev.timber.previous";
    /// An index's causes, a JSON list of each one's `path` and `version`
    /// (each-version-carries-the-path-of-what-caused-it).
    pub const CAUSES: &str = "dev.timber.causes";
    /// The marks in an index's causes that are a private repository's, a
    /// JSON list (each-version-carries-the-path-of-what-caused-it).
    pub const PRIVATE: &str = "dev.timber.private";
    /// Whether one of the commits of an index's version holds a breaking
    /// change, `true` or `false`
    /// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
    pub const BREAKING: &str = "dev.timber.breaking";
    /// An attestation's entry in a layout's `index.json`: the digest it is
    /// about.
    pub const SUBJECT: &str = "dev.timber.subject";
    /// The store name a cache manifest was made for, `cache/<build>` for a
    /// cache entry, or `moved` for a root's mark
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    pub const STORE_NAME: &str = "dev.timber.store-name";

    /// The artifact type of an artifact of `ecosystem`.
    pub fn artifact(ecosystem: &str) -> String {
        let (before, after) = ARTIFACT;
        format!("{before}{ecosystem}{after}")
    }

    /// Whether `artifact_type` is an artifact's, of any ecosystem.
    pub fn is_artifact(artifact_type: &str) -> bool {
        let (before, after) = ARTIFACT;
        artifact_type
            .strip_prefix(before)
            .is_some_and(|rest| rest.ends_with(after))
    }
}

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

/// The image manifest an artifact is written as: its metadata's descriptor,
/// and one descriptor for each of its bytes, whose digest is their SHA-256.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageManifest {
    pub schema_version: u32,
    pub media_type: String,
    pub artifact_type: String,
    pub config: Descriptor,
    pub layers: Vec<Descriptor>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub annotations: BTreeMap<String, String>,
}

/// The SHA-256 of the one file that `bytes`, its manifest, names; the parser's
/// or timber's words where they hold no manifest of an artifact, or one that
/// names no file or more than one.
pub fn file_of(bytes: &[u8]) -> Result<Digest, String> {
    let manifest: ImageManifest = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if !names::is_artifact(&manifest.artifact_type) {
        return Err(format!(
            "its artifact type is {}, which is no artifact's of timber's",
            manifest.artifact_type
        ));
    }
    match <[Descriptor; 1]>::try_from(manifest.layers) {
        Ok([file]) => Ok(file.digest),
        Err(layers) => Err(format!(
            "it names {} layers, and a file is one",
            layers.len()
        )),
    }
}

/// The index `bytes` say, rebuilt from its descriptors' annotations
/// without opening an artifact; the parser's or timber's words when they hold no index of this
/// form, or one of another type.
pub fn read(bytes: &[u8]) -> Result<IndexMeta, String> {
    let index: ImageIndex = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if index.artifact_type != names::INDEX {
        return Err(format!(
            "its artifact type is {}, and an index's is {}",
            index.artifact_type,
            names::INDEX
        ));
    }
    let artifacts = index
        .manifests
        .into_iter()
        .map(|d| {
            let meta = ArtifactMeta::new(
                Ecosystem::new(annotation(&d.annotations, names::ECOSYSTEM)?),
                EcosystemName::new(annotation(&d.annotations, names::NAME)?),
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
        .get(names::REPOSITORY)
        .map(|r| repository(r.as_str()))
        .transpose()?;
    let caused = caused(&index.annotations)?;
    let breaking = breaking(&index.annotations);
    IndexMeta::new(
        ComponentName::new(annotation(&index.annotations, names::COMPONENT)?),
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
            "its annotation {} is \"{written}\", and a repository is written owner/name",
            names::REPOSITORY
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
        .get(names::MARK)
        .map(|written| {
            Mark::parse(written).map_err(|e| format!("its annotation {}: {e}", names::MARK))
        })
        .transpose()?;
    Ok(Caused {
        mark,
        previous: previous(annotations)?,
        causes: list(annotations, names::CAUSES)?,
        private: list(annotations, names::PRIVATE)?,
    })
}

/// What an index's annotations say of a breaking change: nothing where
/// they lack it, and nothing where its value is neither `true` nor
/// `false`, since only a later timber writes one and no word on a break is
/// a reason to refuse an index a host installs by
/// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
fn breaking(annotations: &BTreeMap<String, String>) -> Option<bool> {
    annotations.get(names::BREAKING)?.parse().ok()
}

/// The previous index that an index's annotations name, none where they name none; timber's words where it is no digest.
pub fn previous(annotations: &BTreeMap<String, String>) -> Result<Option<Digest>, String> {
    annotations
        .get(names::PREVIOUS)
        .map(|written| {
            Digest::parse(written).map_err(|e| format!("its annotation {}: {e}", names::PREVIOUS))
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
            "artifactType": names::INDEX,
            "manifests": [{
                "mediaType": "application/vnd.oci.image.manifest.v1+json",
                "digest": Digest::of(b"site").to_string(),
                "size": 412,
                "artifactType": names::artifact("npm"),
                "annotations": {
                    (names::ECOSYSTEM): "npm",
                    (names::NAME): "@acme/site",
                    "org.opencontainers.image.version": "1.3.0",
                },
            }],
            "annotations": {
                (names::COMPONENT): "web",
                (names::REPOSITORY): "acme/site",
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
        let cause = timber_seams::cause::Cause::new(
            Version::new("0.62.1"),
            vec![one.clone(), three.clone()],
        )
        .unwrap();
        let mut index = stored();
        index["annotations"][names::MARK] = json!(three);
        index["annotations"][names::PREVIOUS] = json!(previous);
        index["annotations"][names::CAUSES] =
            json!(json!([{ "path": [one, three], "version": "0.62.1" }]).to_string());
        index["annotations"][names::PRIVATE] = json!(json!([three]).to_string());
        let meta = read_json(&index).unwrap();
        assert_eq!(meta.mark(), Some(&three));
        assert_eq!(meta.previous(), Some(&previous));
        assert_eq!(meta.causes(), std::slice::from_ref(&cause));
        assert_eq!(meta.private(), std::slice::from_ref(&three));
    }

    /// A word on a breaking change reads back, and one that is
    /// neither `true` nor `false` says nothing.
    #[test]
    fn a_breaking_change_reads_back() {
        for (written, says) in [
            ("true", Some(true)),
            ("false", Some(false)),
            ("perhaps", None),
        ] {
            let mut index = stored();
            index["annotations"][names::BREAKING] = json!(written);
            assert_eq!(read_json(&index).unwrap().breaking(), says, "{written}");
        }
    }

    /// A cause of another form makes the index unreadable, naming the
    /// annotation that holds it
    /// (each-version-carries-the-path-of-what-caused-it).
    #[test]
    fn a_malformed_cause_makes_the_index_unreadable_naming_its_annotation() {
        let mark = "0f".repeat(16);
        let bad = [
            (names::MARK, "0F".repeat(16)),
            (names::PREVIOUS, "sha256:00".into()),
            (names::CAUSES, "not json".into()),
            (names::CAUSES, r#"{"version":"1.0.0"}"#.into()),
            (names::CAUSES, r#"[{"version":"1.0.0"}]"#.into()),
            (names::CAUSES, r#"[{"path":[],"version":"1.0.0"}]"#.into()),
            (
                names::CAUSES,
                r#"[{"path":["0f"],"version":"1.0.0"}]"#.into(),
            ),
            (
                names::CAUSES,
                format!(r#"[{{"path":["{mark}"],"version":""}}]"#),
            ),
            (names::PRIVATE, r#"["a name"]"#.into()),
        ];
        for (key, bad) in bad {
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
            .remove(names::COMPONENT);
        let words = read_json(&unnamed).unwrap_err();
        assert!(words.contains(names::COMPONENT), "{words}");
        let mut unnamed = stored();
        unnamed["manifests"][0]["annotations"] = json!({});
        let words = read_json(&unnamed).unwrap_err();
        assert!(words.contains(names::ECOSYSTEM), "{words}");
    }

    /// Each name, spelled out.
    #[test]
    fn each_name_is_spelled_as_it_is_written() {
        for (name, spelled) in [
            (names::INDEX, "application/vnd.timber.index.v1"),
            (
                &names::artifact("npm"),
                "application/vnd.timber.artifact.npm.v1",
            ),
            (names::META, "application/vnd.timber.meta.v1+json"),
            (names::ENVELOPE, "application/vnd.dsse.envelope.v1+json"),
            (names::CLAIM, "application/vnd.timber.claim.v1"),
            (names::CACHE, "application/vnd.timber.cache.v1"),
            (names::COMPONENT, "dev.timber.component"),
            (names::ECOSYSTEM, "dev.timber.ecosystem"),
            (names::NAME, "dev.timber.name"),
            (names::REPOSITORY, "dev.timber.repository"),
            (names::MARK, "dev.timber.mark"),
            (names::PREVIOUS, "dev.timber.previous"),
            (names::CAUSES, "dev.timber.causes"),
            (names::PRIVATE, "dev.timber.private"),
            (names::BREAKING, "dev.timber.breaking"),
            (names::SUBJECT, "dev.timber.subject"),
            (names::STORE_NAME, "dev.timber.store-name"),
        ] {
            assert_eq!(name, spelled);
        }
    }

    /// An artifact's type is told by its form, and no other type of timber's
    /// is an artifact's.
    #[test]
    fn an_artifacts_type_is_told_from_every_other() {
        for ecosystem in ["npm", "vnd.acme.v1"] {
            assert!(names::is_artifact(&names::artifact(ecosystem)));
        }
        for other in [
            names::INDEX,
            names::META,
            names::ENVELOPE,
            names::CLAIM,
            names::CACHE,
            "application/vnd.acme.artifact.npm.v1",
        ] {
            assert!(!names::is_artifact(other), "{other}");
        }
    }

    /// An index of another type is unreadable, naming both types.
    #[test]
    fn an_index_of_another_type_is_none_in_words() {
        let mut index = stored();
        index["artifactType"] = json!("application/vnd.acme.index.v1");
        let words = read_json(&index).unwrap_err();
        for named in ["application/vnd.acme.index.v1", names::INDEX] {
            assert!(words.contains(named), "{words}");
        }
    }
}
