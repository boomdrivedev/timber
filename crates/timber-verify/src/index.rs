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

/// An index's version, and in a descriptor's annotations its artifact's.
pub const VERSION: &str = "org.opencontainers.image.version";
/// An index's revision, the key the OCI image specification defines for
/// a source control revision
/// (every-claim-names-its-revision-and-its-build,
/// an-artifacts-name-points-at-its-versions-index).
pub const REVISION: &str = "org.opencontainers.image.revision";

/// One set of timber's own names in what a store holds: each type and
/// each annotation's key. A manifest is read by one set, the set of its
/// own type, and never by some of each
/// (timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it).
#[derive(Debug, PartialEq, Eq)]
pub struct Names {
    /// An index's artifact type.
    pub index: &'static str,
    /// An artifact's artifact type, before its ecosystem and after it.
    artifact: (&'static str, &'static str),
    /// The media type of an artifact's config: its metadata as canonical
    /// JSON.
    pub meta: &'static str,
    /// An attestation's type: the envelope as canonical JSON.
    pub envelope: &'static str,
    /// A cache manifest's artifact type: the manifest a registry names
    /// bytes through, which is no artifact.
    pub cache: &'static str,
    /// An index's component.
    pub component: &'static str,
    /// An artifact's ecosystem, in its descriptor's annotations.
    pub ecosystem: &'static str,
    /// An artifact's name in its ecosystem, in its descriptor's
    /// annotations.
    pub name: &'static str,
    /// An index's publishing repository, `owner/name`; never the image
    /// source key, which is a URL and names a host
    /// (an-address-a-client-records-names-no-host-and-no-owner,
    /// an-artifacts-name-points-at-its-versions-index).
    pub repository: &'static str,
    /// An index's component's mark
    /// (each-version-carries-the-path-of-what-caused-it).
    pub mark: &'static str,
    /// The digest of the index of the component's version before an
    /// index's (each-version-carries-the-path-of-what-caused-it).
    pub previous: &'static str,
    /// An index's causes, a JSON list of each one's `path` and `version`
    /// (each-version-carries-the-path-of-what-caused-it).
    pub causes: &'static str,
    /// The marks in an index's causes that are a private repository's, a
    /// JSON list (each-version-carries-the-path-of-what-caused-it).
    pub private: &'static str,
    /// Whether one of the commits of an index's version holds a breaking
    /// change, `true` or `false`; an index put before indexes said it has
    /// none (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
    pub breaking: &'static str,
    /// An attestation's entry in a layout's `index.json`: the digest it is
    /// about.
    pub subject: &'static str,
    /// The store name a cache manifest was made for, `cache/<build>` for a
    /// cache entry, or `moved` for a root's mark
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    pub store_name: &'static str,
}

impl Names {
    /// The names of before, which timber reads, and writes only for a copy
    /// that keeps its digest.
    pub const BEFORE: Names = Names {
        index: "application/vnd.agentplot.timber.index",
        artifact: ("application/vnd.agentplot.timber.artifact.", ""),
        meta: "application/vnd.agentplot.timber.meta.v1+json",
        envelope: "application/vnd.agentplot.timber.envelope.v1+json",
        cache: "application/vnd.agentplot.timber.cache.v1",
        component: "io.github.agentplot.timber.component",
        ecosystem: "io.github.agentplot.timber.ecosystem",
        name: "io.github.agentplot.timber.name",
        repository: "io.github.agentplot.timber.repository",
        mark: "io.github.agentplot.timber.mark",
        previous: "io.github.agentplot.timber.previous",
        causes: "io.github.agentplot.timber.causes",
        private: "io.github.agentplot.timber.private",
        breaking: "io.github.agentplot.timber.breaking",
        subject: "io.github.agentplot.timber.subject",
        store_name: "io.github.agentplot.timber.store-name",
    };

    /// The names that stay, which timber writes.
    pub const TIMBER: Names = Names {
        index: "application/vnd.timber.index.v1",
        artifact: ("application/vnd.timber.artifact.", ".v1"),
        meta: "application/vnd.timber.meta.v1+json",
        envelope: "application/vnd.timber.envelope.v1+json",
        cache: "application/vnd.timber.cache.v1",
        component: "dev.timber.component",
        ecosystem: "dev.timber.ecosystem",
        name: "dev.timber.name",
        repository: "dev.timber.repository",
        mark: "dev.timber.mark",
        previous: "dev.timber.previous",
        causes: "dev.timber.causes",
        private: "dev.timber.private",
        breaking: "dev.timber.breaking",
        subject: "dev.timber.subject",
        store_name: "dev.timber.store-name",
    };

    /// Both sets, the one that timber writes first.
    pub const ALL: [&'static Names; 2] = [&Names::TIMBER, &Names::BEFORE];

    /// The artifact type of an artifact of `ecosystem`.
    pub fn artifact(&self, ecosystem: &str) -> String {
        let (before, after) = self.artifact;
        format!("{before}{ecosystem}{after}")
    }

    /// Whether `artifact_type` is this set's type of an artifact, of any
    /// ecosystem.
    pub fn is_artifact(&self, artifact_type: &str) -> bool {
        let (before, after) = self.artifact;
        artifact_type
            .strip_prefix(before)
            .is_some_and(|rest| rest.ends_with(after))
    }

    /// The set whose type of an index is `artifact_type`.
    pub fn of_index(artifact_type: &str) -> Option<&'static Names> {
        Names::ALL.into_iter().find(|n| n.index == artifact_type)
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

/// The index `bytes` say, rebuilt from its descriptors' annotations
/// without opening an artifact, by the names of the index's own type
/// alone; the parser's or timber's words when they hold no index of this
/// form, or one of another type.
pub fn read(bytes: &[u8]) -> Result<IndexMeta, String> {
    let index: ImageIndex = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let names = Names::of_index(&index.artifact_type).ok_or_else(|| {
        format!(
            "its artifact type is {}, and an index's is {} or {}",
            index.artifact_type,
            Names::TIMBER.index,
            Names::BEFORE.index
        )
    })?;
    let artifacts = index
        .manifests
        .into_iter()
        .map(|d| {
            let meta = ArtifactMeta::new(
                Ecosystem::new(annotation(&d.annotations, names.ecosystem)?),
                EcosystemName::new(annotation(&d.annotations, names.name)?),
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
        .get(names.repository)
        .map(|r| repository(names, r.as_str()))
        .transpose()?;
    let caused = caused(names, &index.annotations)?;
    let breaking = breaking(names, &index.annotations);
    IndexMeta::new(
        ComponentName::new(annotation(&index.annotations, names.component)?),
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
fn repository(names: &Names, written: &str) -> Result<RepositoryName, String> {
    match written.split_once('/') {
        Some((owner, name)) if !owner.is_empty() && !name.is_empty() => Ok(RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }),
        _ => Err(format!(
            "its annotation {} is \"{written}\", and a repository is written owner/name",
            names.repository
        )),
    }
}

/// What an index's annotations say of its causes, nothing for those it
/// lacks; timber's words naming the first that is of another form
/// (each-version-carries-the-path-of-what-caused-it).
fn caused(names: &Names, annotations: &BTreeMap<String, String>) -> Result<Caused, String> {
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
        .get(names.mark)
        .map(|written| {
            Mark::parse(written).map_err(|e| format!("its annotation {}: {e}", names.mark))
        })
        .transpose()?;
    Ok(Caused {
        mark,
        previous: previous(names, annotations)?,
        causes: list(annotations, names.causes)?,
        private: list(annotations, names.private)?,
    })
}

/// What an index's annotations say of a breaking change: nothing where
/// they lack it, and nothing where its value is neither `true` nor
/// `false`, since only a later timber writes one and no word on a break is
/// a reason to refuse an index a host installs by
/// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
fn breaking(names: &Names, annotations: &BTreeMap<String, String>) -> Option<bool> {
    annotations.get(names.breaking)?.parse().ok()
}

/// The previous index that the annotations of an index of the set `names`
/// name, none where they name none; timber's words where it is no digest.
pub fn previous(
    names: &Names,
    annotations: &BTreeMap<String, String>,
) -> Result<Option<Digest>, String> {
    annotations
        .get(names.previous)
        .map(|written| {
            Digest::parse(written).map_err(|e| format!("its annotation {}: {e}", names.previous))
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
    /// profile of the binary writes, under `names`.
    fn stored(names: &Names) -> serde_json::Value {
        json!({
            "schemaVersion": 2,
            "mediaType": "application/vnd.oci.image.index.v1+json",
            "artifactType": names.index,
            "manifests": [{
                "mediaType": "application/vnd.oci.image.manifest.v1+json",
                "digest": Digest::of(b"site").to_string(),
                "size": 412,
                "artifactType": names.artifact("npm"),
                "annotations": {
                    (names.ecosystem): "npm",
                    (names.name): "@acme/site",
                    "org.opencontainers.image.version": "1.3.0",
                },
            }],
            "annotations": {
                (names.component): "web",
                (names.repository): "acme/site",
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
        for names in Names::ALL {
            assert_eq!(read_json(&stored(names)).as_ref(), Ok(&expected));
        }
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
        for names in Names::ALL {
            let mut index = stored(names);
            index["annotations"][names.mark] = json!(three);
            index["annotations"][names.previous] = json!(previous);
            index["annotations"][names.causes] =
                json!(json!([{ "path": [one, three], "version": "0.62.1" }]).to_string());
            index["annotations"][names.private] = json!(json!([three]).to_string());
            let meta = read_json(&index).unwrap();
            assert_eq!(meta.mark(), Some(&three));
            assert_eq!(meta.previous(), Some(&previous));
            assert_eq!(meta.causes(), std::slice::from_ref(&cause));
            assert_eq!(meta.private(), std::slice::from_ref(&three));
        }
    }

    /// A word on a breaking change reads back under either set, and one
    /// that is neither `true` nor `false` says nothing.
    #[test]
    fn a_breaking_change_reads_back() {
        for names in Names::ALL {
            for (written, says) in [
                ("true", Some(true)),
                ("false", Some(false)),
                ("perhaps", None),
            ] {
                let mut index = stored(names);
                index["annotations"][names.breaking] = json!(written);
                assert_eq!(read_json(&index).unwrap().breaking(), says, "{written}");
            }
        }
    }

    /// A cause of another form makes the index unreadable, naming the
    /// annotation that holds it
    /// (each-version-carries-the-path-of-what-caused-it).
    #[test]
    fn a_malformed_cause_makes_the_index_unreadable_naming_its_annotation() {
        let mark = "0f".repeat(16);
        let bad = |names: &'static Names| {
            [
                (names.mark, "0F".repeat(16)),
                (names.previous, "sha256:00".into()),
                (names.causes, "not json".into()),
                (names.causes, r#"{"version":"1.0.0"}"#.into()),
                (names.causes, r#"[{"version":"1.0.0"}]"#.into()),
                (names.causes, r#"[{"path":[],"version":"1.0.0"}]"#.into()),
                (
                    names.causes,
                    r#"[{"path":["0f"],"version":"1.0.0"}]"#.into(),
                ),
                (
                    names.causes,
                    format!(r#"[{{"path":["{mark}"],"version":""}}]"#),
                ),
                (names.private, r#"["a name"]"#.into()),
            ]
        };
        for names in Names::ALL {
            for (key, bad) in bad(names) {
                let mut index = stored(names);
                index["annotations"][key] = json!(bad);
                let words = read_json(&index).unwrap_err();
                assert!(words.contains(key), "{bad}: {words}");
            }
        }
    }

    /// Bytes of another form are none, in words that say what they lack.
    #[test]
    fn bytes_of_another_form_are_none_in_words() {
        let words = read(b"{}").unwrap_err();
        assert!(words.contains("missing field"), "{words}");
        assert!(read(b"no JSON").is_err());
        for names in Names::ALL {
            let mut unnamed = stored(names);
            unnamed["annotations"]
                .as_object_mut()
                .unwrap()
                .remove(names.component);
            let words = read_json(&unnamed).unwrap_err();
            assert!(words.contains(names.component), "{words}");
            let mut unnamed = stored(names);
            unnamed["manifests"][0]["annotations"] = json!({});
            let words = read_json(&unnamed).unwrap_err();
            assert!(words.contains(names.ecosystem), "{words}");
        }
    }

    /// Each name of the set that stays, spelled out.
    #[test]
    fn the_names_that_stay_are_spelled_as_they_are_written() {
        let names = &Names::TIMBER;
        for (name, spelled) in [
            (names.index, "application/vnd.timber.index.v1"),
            (
                &names.artifact("npm"),
                "application/vnd.timber.artifact.npm.v1",
            ),
            (names.meta, "application/vnd.timber.meta.v1+json"),
            (names.envelope, "application/vnd.timber.envelope.v1+json"),
            (names.cache, "application/vnd.timber.cache.v1"),
            (names.component, "dev.timber.component"),
            (names.ecosystem, "dev.timber.ecosystem"),
            (names.name, "dev.timber.name"),
            (names.repository, "dev.timber.repository"),
            (names.mark, "dev.timber.mark"),
            (names.previous, "dev.timber.previous"),
            (names.causes, "dev.timber.causes"),
            (names.private, "dev.timber.private"),
            (names.breaking, "dev.timber.breaking"),
            (names.subject, "dev.timber.subject"),
            (names.store_name, "dev.timber.store-name"),
        ] {
            assert_eq!(name, spelled);
        }
    }

    /// Each type of an artifact is of one set, and no other type of timber's
    /// is an artifact's.
    #[test]
    fn an_artifacts_type_is_of_one_set() {
        let (before, stays) = (&Names::BEFORE, &Names::TIMBER);
        for ecosystem in ["npm", "vnd.acme.v1"] {
            assert!(before.is_artifact(&before.artifact(ecosystem)));
            assert!(stays.is_artifact(&stays.artifact(ecosystem)));
            assert!(!before.is_artifact(&stays.artifact(ecosystem)));
            assert!(!stays.is_artifact(&before.artifact(ecosystem)));
        }
        for names in Names::ALL {
            for other in [names.index, names.meta, names.envelope, names.cache] {
                assert!(!before.is_artifact(other) && !stays.is_artifact(other));
            }
        }
    }

    /// An index of one set that says its component under the other's name
    /// lacks the annotation of its own, and is unreadable naming it.
    #[test]
    fn an_index_is_read_by_the_names_of_its_own_type_alone() {
        let (before, stays) = (&Names::BEFORE, &Names::TIMBER);
        for (own, other) in [(stays, before), (before, stays)] {
            let mut index = stored(own);
            let annotations = index["annotations"].as_object_mut().unwrap();
            let component = annotations.remove(own.component).unwrap();
            annotations.insert(other.component.into(), component);
            let words = read_json(&index).unwrap_err();
            assert!(words.ends_with(own.component), "{words}");
        }
    }

    /// An index of another type is unreadable naming that type.
    #[test]
    fn an_index_of_another_type_is_none_in_words() {
        for other in [
            "application/vnd.timber.index.v2",
            "application/vnd.timber.artifact.npm.v1",
            "application/vnd.example.index",
        ] {
            let mut index = stored(&Names::TIMBER);
            index["artifactType"] = json!(other);
            let words = read_json(&index).unwrap_err();
            assert!(words.contains(other), "{words}");
        }
    }
}
