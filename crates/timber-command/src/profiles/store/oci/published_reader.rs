//! How timber `v0.28.0`, the newest release before an index said whether
//! its version breaks something, reads an index: the index's half of its
//! `read`, with the types and functions that it uses, copied from
//! `crates/timber/src/profiles/store/oci.rs` at that tag. A published timber
//! meets the indexes that later ones write and cannot be changed, so this
//! copy never changes either: it is no reader of today's, and a change to
//! today's is not made here. A test of today's `read` says nothing about
//! what a published one does.

use std::collections::BTreeMap;

use proptest::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use timber_seams::{
    Artifact, ArtifactMeta, Caused, ComponentName, Digest, Ecosystem, EcosystemName, IndexMeta,
    Manifest, Mark, RepositoryName, Revision, Seam, Source, Version,
};

const VERSION: &str = "org.opencontainers.image.version";
const COMPONENT: &str = "io.github.agentplot.timber.component";
const ECOSYSTEM: &str = "io.github.agentplot.timber.ecosystem";
const NAME: &str = "io.github.agentplot.timber.name";
const REVISION: &str = "org.opencontainers.image.revision";
const REPOSITORY: &str = "io.github.agentplot.timber.repository";
const MARK: &str = "io.github.agentplot.timber.mark";
const PREVIOUS: &str = "io.github.agentplot.timber.previous";
const CAUSES: &str = "io.github.agentplot.timber.causes";
const PRIVATE: &str = "io.github.agentplot.timber.private";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Descriptor {
    media_type: String,
    digest: Digest,
    size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    artifact_type: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    annotations: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImageIndex {
    schema_version: u32,
    media_type: String,
    artifact_type: String,
    manifests: Vec<Descriptor>,
    annotations: BTreeMap<String, String>,
}

/// The arm of `read` for an index's media type.
fn read(bytes: &[u8]) -> Result<IndexMeta, String> {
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
    IndexMeta::new(
        ComponentName::new(annotation(&index.annotations, COMPONENT)?),
        Version::new(annotation(&index.annotations, VERSION)?),
        artifacts,
    )
    .map(|meta| meta.with(revision, repository).caused(caused))
    .map_err(|e| e.to_string())
}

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

fn previous(annotations: &BTreeMap<String, String>) -> Result<Option<Digest>, String> {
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

/// An index of one artifact, with a revision, a repository and causes, or
/// with none of these, saying `breaking`, under the names of before: the one
/// set that the reader of `v0.28.0` reads, and one that this timber writes
/// only for a copy.
fn written(whole: bool, breaking: Option<bool>) -> Vec<u8> {
    let mark = Mark::of([3; 16]);
    let version = Version::new("0.4.0");
    let mut index = IndexMeta::new(
        ComponentName::new("lib"),
        version.clone(),
        vec![Artifact {
            digest: Digest::of(b"lib"),
            meta: ArtifactMeta::new(
                Ecosystem::new("npm"),
                EcosystemName::new("@acme/lib"),
                version.clone(),
            )
            .unwrap(),
        }],
    )
    .unwrap()
    .says_breaking(breaking);
    if whole {
        index = index
            .published_from(
                Revision::new("4f2a9c1"),
                Some(RepositoryName {
                    owner: "acme".into(),
                    name: "app".into(),
                }),
            )
            .caused(Caused {
                mark: Some(mark.clone()),
                previous: Some(Digest::of(b"0.3.1's index")),
                causes: vec![timber_seams::cause::Cause::new(version, vec![mark.clone()]).unwrap()],
                private: vec![mark],
            });
    }
    let source = Source::new(Seam::Store, "OCI layout /tmp/layout");
    super::write(
        &Manifest::Index(index),
        &super::Names::BEFORE,
        &source,
        &|_| Ok(3),
    )
    .unwrap()
    .bytes
}

proptest! {
    /// A published timber answers an index that says yes or no as it
    /// answers the same index saying nothing
    /// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
    #[test]
    fn breaking_said_or_not_is_read_alike_by_a_published_timber(
        whole in any::<bool>(),
        said in any::<bool>(),
    ) {
        let (with, without) = (written(whole, Some(said)), written(whole, None));
        prop_assert_ne!(&with, &without);
        let read_without = read(&without).unwrap();
        prop_assert_eq!(read_without.component().as_str(), "lib");
        prop_assert_eq!(read_without.artifacts().len(), 1);
        prop_assert_eq!(read_without.revision().is_some(), whole);
        prop_assert_eq!(read(&with), Ok(read_without));
    }
}
