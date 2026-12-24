//! The OCI forms of what the store profiles hold, and the keys timber
//! names: an artifact as an image manifest whose config is its metadata
//! and whose layers are its bytes, an index as an image index naming each
//! artifact, and an attestation as the envelope's own JSON. Each is
//! written through one struct whose fields are in a fixed order and whose
//! annotations are sorted, so the same manifest writes the same bytes, and
//! so the same digest, on every host and in every store. A registry holds
//! an attestation as a referrer, an image manifest whose subject is the
//! digest it is about and whose one layer is the envelope, and lists a
//! subject's referrers in a referrers index; and it names bytes through a
//! cache manifest, an image manifest whose one layer is the bytes, since a
//! tag names only a manifest, annotated with the name it was made for and
//! the moment it was put, so each name has a manifest of its own and a
//! cache entry says when it was pushed
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use timber_seams::{
    canonical, utc, utc_seconds, Artifact, ArtifactMeta, Caused, ComponentName, Digest, Ecosystem,
    EcosystemName, Envelope, IndexMeta, Manifest, Mark, Name, RepositoryName, Revision, SeamError,
    SeamResult, Source, Version, Why, IN_TOTO,
};

pub(super) const IMAGE_MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
pub(super) const IMAGE_INDEX: &str = "application/vnd.oci.image.index.v1+json";
/// An artifact's config: its metadata as canonical JSON.
pub(super) const META: &str = "application/vnd.agentplot.timber.meta.v1+json";
/// An artifact's layer, and a blob a name names that no manifest entry
/// does.
pub(super) const OCTETS: &str = "application/octet-stream";
/// An attestation: the envelope as canonical JSON.
pub(super) const ENVELOPE: &str = "application/vnd.agentplot.timber.envelope.v1+json";
/// An index's artifact type.
pub(super) const INDEX_TYPE: &str = "application/vnd.agentplot.timber.index";
/// An artifact's artifact type, before its ecosystem.
const ARTIFACT_TYPE: &str = "application/vnd.agentplot.timber.artifact.";
/// A cache manifest's artifact type: the manifest a registry names bytes
/// through, which is no artifact.
pub(super) const CACHE: &str = "application/vnd.agentplot.timber.cache.v1";
/// The config of a manifest that has none to give, a referrer's or a
/// cache manifest's: the two bytes `{}`.
pub(super) const EMPTY: &str = "application/vnd.oci.empty.v1+json";
pub(super) const EMPTY_JSON: &[u8] = b"{}";

/// A name's entry in `index.json`.
pub(super) const REF_NAME: &str = "org.opencontainers.image.ref.name";
/// An attestation's entry in `index.json`: the digest it is about.
pub(super) const SUBJECT: &str = "io.github.agentplot.timber.subject";
const VERSION: &str = "org.opencontainers.image.version";
const COMPONENT: &str = "io.github.agentplot.timber.component";
const ECOSYSTEM: &str = "io.github.agentplot.timber.ecosystem";
const NAME: &str = "io.github.agentplot.timber.name";
/// An index's revision, the key the OCI image specification defines for
/// a source control revision
/// (every-claim-names-its-revision-and-its-build,
/// an-artifacts-name-points-at-its-versions-index).
const REVISION: &str = "org.opencontainers.image.revision";
/// An index's publishing repository, `owner/name`; never the image
/// source key, which is a URL and names a host
/// (an-address-a-client-records-names-no-host-and-no-owner,
/// an-artifacts-name-points-at-its-versions-index).
const REPOSITORY: &str = "io.github.agentplot.timber.repository";
/// An index's component's mark
/// (each-version-carries-the-path-of-what-caused-it).
const MARK: &str = "io.github.agentplot.timber.mark";
/// The digest of the index of the component's version before an index's
/// (each-version-carries-the-path-of-what-caused-it).
const PREVIOUS: &str = "io.github.agentplot.timber.previous";
/// An index's causes, a JSON list of each one's `path` and `version`
/// (each-version-carries-the-path-of-what-caused-it).
const CAUSES: &str = "io.github.agentplot.timber.causes";
/// The marks in an index's causes that are a private repository's, a JSON
/// list (each-version-carries-the-path-of-what-caused-it).
const PRIVATE: &str = "io.github.agentplot.timber.private";
/// Whether one of the commits of an index's version holds a breaking
/// change, `true` or `false`; an index put before indexes said it has none
/// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
const BREAKING: &str = "io.github.agentplot.timber.breaking";
/// A referrer's annotation: the predicate type of the in-toto statement
/// its envelope holds, which no media type can carry.
pub(super) const PREDICATE_TYPE: &str = "in-toto.io/predicate-type";
/// A cache manifest's annotation: the store name it was made for,
/// `cache/<build>` for a cache entry, or `moved` for a root's mark
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
pub(super) const STORE_NAME: &str = "io.github.agentplot.timber.store-name";
/// When a cache manifest was put, or a layout's name made, as `utc`
/// writes it: the key the OCI image specification defines for a
/// creation time
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
pub(super) const CREATED: &str = "org.opencontainers.image.created";

/// An OCI descriptor: what a manifest, an index or `index.json` names a
/// blob by.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Descriptor {
    pub media_type: String,
    pub digest: Digest,
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_type: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub annotations: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImageManifest {
    schema_version: u32,
    media_type: String,
    artifact_type: String,
    config: Descriptor,
    layers: Vec<Descriptor>,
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

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReferrerManifest {
    schema_version: u32,
    media_type: String,
    artifact_type: String,
    config: Descriptor,
    layers: Vec<Descriptor>,
    subject: Descriptor,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    annotations: BTreeMap<String, String>,
}

/// A manifest as the layout writes it: the media type and artifact type
/// its `index.json` entry names, its bytes, and for an artifact the bytes
/// of its config.
#[derive(Debug)]
pub(super) struct Written {
    pub media_type: &'static str,
    pub artifact_type: String,
    pub bytes: Vec<u8>,
    pub config: Option<Vec<u8>>,
}

/// What a manifest's bytes say, before an artifact's config is read.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Read {
    Artifact { config: Digest, layers: Vec<Digest> },
    Index(IndexMeta),
}

/// The descriptor of the empty config, [`EMPTY_JSON`].
fn empty() -> Descriptor {
    Descriptor {
        media_type: EMPTY.into(),
        digest: Digest::of(EMPTY_JSON),
        size: EMPTY_JSON.len() as u64,
        artifact_type: None,
        annotations: BTreeMap::new(),
    }
}

/// Whether `artifact_type` is one timber writes an artifact or an index
/// as; a cache manifest's is not.
pub(super) fn is_timbers(artifact_type: &str) -> bool {
    artifact_type == INDEX_TYPE || artifact_type.starts_with(ARTIFACT_TYPE)
}

/// The artifact type of an artifact of `ecosystem`, refused naming an
/// ecosystem holding a character outside RFC 6838's restricted name
/// characters, which no media type carries.
pub(super) fn artifact_type(ecosystem: &Ecosystem, source: &Source) -> SeamResult<String> {
    let restricted = |c: char| c.is_ascii_alphanumeric() || "!#$&-^_.+".contains(c);
    match ecosystem.as_str().chars().find(|c| !restricted(*c)) {
        Some(c) => Err(SeamError::refused(
            source,
            Why::Said,
            Some(format!(
                "the ecosystem `{ecosystem}` holds {c:?}, which a media type cannot carry"
            )),
        )),
        None => Ok(format!("{ARTIFACT_TYPE}{ecosystem}")),
    }
}

/// `manifest` in its OCI form, each digest it names described by the size
/// `size` answers: refused naming an ecosystem no media type carries, and
/// absent naming the first digest `size` does not hold.
pub(super) fn write(
    manifest: &Manifest,
    source: &Source,
    size: &dyn Fn(&Digest) -> SeamResult<u64>,
) -> SeamResult<Written> {
    match manifest {
        Manifest::Artifact { meta, layers } => {
            let artifact_type = artifact_type(meta.ecosystem(), source)?;
            let layers = layers
                .iter()
                .map(|digest| {
                    Ok(Descriptor {
                        media_type: OCTETS.into(),
                        digest: digest.clone(),
                        size: size(digest)?,
                        artifact_type: None,
                        annotations: BTreeMap::new(),
                    })
                })
                .collect::<SeamResult<Vec<_>>>()?;
            let config = canonical(meta);
            let bytes = canonical(&ImageManifest {
                schema_version: 2,
                media_type: IMAGE_MANIFEST.into(),
                artifact_type: artifact_type.clone(),
                config: Descriptor {
                    media_type: META.into(),
                    digest: Digest::of(&config),
                    size: config.len() as u64,
                    artifact_type: None,
                    annotations: BTreeMap::new(),
                },
                layers,
                annotations: BTreeMap::new(),
            });
            Ok(Written {
                media_type: IMAGE_MANIFEST,
                artifact_type,
                bytes,
                config: Some(config),
            })
        }
        Manifest::Index(index) => {
            let types = index
                .artifacts()
                .iter()
                .map(|a| artifact_type(a.meta.ecosystem(), source))
                .collect::<SeamResult<Vec<_>>>()?;
            let manifests = index
                .artifacts()
                .iter()
                .zip(types)
                .map(|(a, artifact_type)| {
                    Ok(Descriptor {
                        media_type: IMAGE_MANIFEST.into(),
                        digest: a.digest.clone(),
                        size: size(&a.digest)?,
                        artifact_type: Some(artifact_type),
                        annotations: BTreeMap::from([
                            (ECOSYSTEM.into(), a.meta.ecosystem().to_string()),
                            (NAME.into(), a.meta.name().to_string()),
                            (VERSION.into(), a.meta.version().to_string()),
                        ]),
                    })
                })
                .collect::<SeamResult<Vec<_>>>()?;
            let mut annotations = BTreeMap::from([
                (COMPONENT.into(), index.component().to_string()),
                (VERSION.into(), index.version().to_string()),
            ]);
            if let Some(revision) = index.revision() {
                annotations.insert(REVISION.into(), revision.to_string());
            }
            if let Some(repository) = index.repository() {
                annotations.insert(REPOSITORY.into(), repository.to_string());
            }
            if let Some(mark) = index.mark() {
                annotations.insert(MARK.into(), mark.to_string());
            }
            if let Some(previous) = index.previous() {
                annotations.insert(PREVIOUS.into(), previous.to_string());
            }
            if !index.causes().is_empty() {
                annotations.insert(CAUSES.into(), listed(index.causes()));
            }
            if !index.private().is_empty() {
                annotations.insert(PRIVATE.into(), listed(index.private()));
            }
            if let Some(breaking) = index.breaking() {
                annotations.insert(BREAKING.into(), breaking.to_string());
            }
            let bytes = canonical(&ImageIndex {
                schema_version: 2,
                media_type: IMAGE_INDEX.into(),
                artifact_type: INDEX_TYPE.into(),
                manifests,
                annotations,
            });
            Ok(Written {
                media_type: IMAGE_INDEX,
                artifact_type: INDEX_TYPE.into(),
                bytes,
                config: None,
            })
        }
    }
}

/// What `bytes`, written as `media_type`, say: an artifact's config and
/// layers, or an index rebuilt from its descriptors' annotations without
/// opening an artifact; the parser's or timber's words when they hold
/// no manifest of this form.
pub(super) fn read(media_type: &str, bytes: &[u8]) -> Result<Read, String> {
    match media_type {
        IMAGE_MANIFEST => {
            let manifest: ImageManifest =
                serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
            if manifest.config.media_type != META {
                return Err(format!(
                    "its config is of media type {}, not {META}",
                    manifest.config.media_type
                ));
            }
            Ok(Read::Artifact {
                config: manifest.config.digest,
                layers: manifest.layers.into_iter().map(|l| l.digest).collect(),
            })
        }
        IMAGE_INDEX => {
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
                Read::Index(
                    meta.with(revision, repository)
                        .caused(caused)
                        .says_breaking(breaking),
                )
            })
            .map_err(|e| e.to_string())
        }
        other => Err(format!("{other} is no manifest's media type")),
    }
}

/// An attestation as a registry holds it: the referrer's manifest, and
/// the two blobs it names, the empty config and the envelope's
/// canonical JSON, whose digest is the envelope's own.
#[derive(Debug)]
pub(super) struct Referrer {
    pub bytes: Vec<u8>,
    pub config: Vec<u8>,
    pub layer: Vec<u8>,
    annotations: BTreeMap<String, String>,
}

impl Referrer {
    /// The referrer's descriptor, as a referrers index lists it: its
    /// artifact type and annotations copied from the manifest.
    pub(super) fn descriptor(&self) -> Descriptor {
        Descriptor {
            media_type: IMAGE_MANIFEST.into(),
            digest: Digest::of(&self.bytes),
            size: self.bytes.len() as u64,
            artifact_type: Some(ENVELOPE.into()),
            annotations: self.annotations.clone(),
        }
    }
}

/// `envelope` as a referrer of `subject`: an image manifest typed by the
/// envelope, its config the empty descriptor, its one layer the envelope,
/// and, when the envelope holds an in-toto statement naming a predicate
/// type, that type in its annotations.
pub(super) fn referrer(subject: Descriptor, envelope: &Envelope) -> Referrer {
    let layer = canonical(envelope);
    let annotations = predicate_type(envelope)
        .map(|t| BTreeMap::from([(PREDICATE_TYPE.to_string(), t)]))
        .unwrap_or_default();
    let bytes = canonical(&ReferrerManifest {
        schema_version: 2,
        media_type: IMAGE_MANIFEST.into(),
        artifact_type: ENVELOPE.into(),
        config: empty(),
        layers: vec![Descriptor {
            media_type: ENVELOPE.into(),
            digest: Digest::of(&layer),
            size: layer.len() as u64,
            artifact_type: None,
            annotations: BTreeMap::new(),
        }],
        subject,
        annotations: annotations.clone(),
    });
    Referrer {
        bytes,
        config: EMPTY_JSON.to_vec(),
        layer,
        annotations,
    }
}

/// The predicate type the in-toto statement `envelope` holds names; none
/// for an envelope of another payload type, or a statement naming none.
fn predicate_type(envelope: &Envelope) -> Option<String> {
    #[derive(Deserialize)]
    struct Typed {
        #[serde(rename = "predicateType")]
        predicate_type: String,
    }
    if envelope.payload_type != IN_TOTO {
        return None;
    }
    serde_json::from_slice::<Typed>(&envelope.payload)
        .ok()
        .map(|t| t.predicate_type)
}

/// The envelope's descriptor a referrer's bytes name: its one layer,
/// when its artifact type is the envelope's; the parser's or timber's
/// words when the bytes hold no referrer of this form.
pub(super) fn referred(bytes: &[u8]) -> Result<Descriptor, String> {
    let manifest: ReferrerManifest = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if manifest.artifact_type != ENVELOPE {
        return Err(format!(
            "its artifact type is {}, not {ENVELOPE}",
            manifest.artifact_type
        ));
    }
    match <[Descriptor; 1]>::try_from(manifest.layers) {
        Ok([layer]) if layer.media_type == ENVELOPE => Ok(layer),
        Ok([layer]) => Err(format!(
            "its layer is of media type {}, not {ENVELOPE}",
            layer.media_type
        )),
        Err(layers) => Err(format!("it names {} layers, not one", layers.len())),
    }
}

/// The cache manifest of the bytes held under `digest`, `size` bytes
/// long, for the store name `name` and put at `at`, in seconds since the
/// Unix epoch: an image manifest of the cache-entry type, its config the
/// empty descriptor and its one layer the bytes, with no subject,
/// annotated with the name and the moment, so each name made at bytes
/// has a manifest of its own, which deleting it removes alone
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
pub(super) fn cache(digest: &Digest, size: u64, name: &Name, at: u64) -> Vec<u8> {
    canonical(&ImageManifest {
        schema_version: 2,
        media_type: IMAGE_MANIFEST.into(),
        artifact_type: CACHE.into(),
        config: empty(),
        layers: vec![Descriptor {
            media_type: OCTETS.into(),
            digest: digest.clone(),
            size,
            artifact_type: None,
            annotations: BTreeMap::new(),
        }],
        annotations: BTreeMap::from([
            (STORE_NAME.into(), name.to_string()),
            (CREATED.into(), utc(at)),
        ]),
    })
}

/// When a cache manifest's `bytes` say it was put, in seconds since the
/// Unix epoch; none where it carries no moment, as one written before
/// moments were; the parser's or timber's words where they hold no JSON,
/// or a moment not written `YYYY-MM-DDTHH:MM:SSZ`
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
pub(super) fn cache_pushed(bytes: &[u8]) -> Result<Option<u64>, String> {
    #[derive(Deserialize)]
    struct Annotated {
        #[serde(default)]
        annotations: BTreeMap<String, String>,
    }
    let annotated: Annotated = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let Some(created) = annotated.annotations.get(CREATED) else {
        return Ok(None);
    };
    utc_seconds(created).map(Some).ok_or_else(|| {
        format!("its annotation {CREATED} is \"{created}\", and a moment is written YYYY-MM-DDTHH:MM:SSZ")
    })
}

/// The digest of the bytes a manifest's `bytes` name when they are a
/// cache manifest: its one layer's; none for any other manifest; the
/// parser's or timber's words when they hold no JSON, or a cache
/// manifest of another form.
pub(super) fn cached(bytes: &[u8]) -> Result<Option<Digest>, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Typed {
        #[serde(default)]
        artifact_type: Option<String>,
        #[serde(default)]
        layers: Vec<Value>,
    }
    let typed: Typed = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if typed.artifact_type.as_deref() != Some(CACHE) {
        return Ok(None);
    }
    match <[Value; 1]>::try_from(typed.layers) {
        Ok([layer]) => Descriptor::deserialize(layer)
            .map(|layer| Some(layer.digest))
            .map_err(|e| format!("its layer: {e}")),
        Err(layers) => Err(format!(
            "a cache manifest names {} layers, not one",
            layers.len()
        )),
    }
}

/// A subject's referrers, as the referrers API answers them or the
/// referrers tag holds them: an image index whose entries are kept as
/// written, whoever wrote them, with every other field it holds.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Referrers {
    schema_version: u32,
    media_type: String,
    manifests: Vec<Value>,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

impl Referrers {
    /// A referrers index listing nothing, as a subject's tag starts.
    pub(super) fn empty() -> Referrers {
        Referrers {
            schema_version: 2,
            media_type: IMAGE_INDEX.into(),
            manifests: Vec::new(),
            rest: Map::new(),
        }
    }

    /// The referrers index `bytes` hold, or the parser's or timber's
    /// words when they hold no image index.
    pub(super) fn parse(bytes: &[u8]) -> Result<Referrers, String> {
        let referrers: Referrers = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if referrers.media_type != IMAGE_INDEX {
            return Err(format!(
                "its mediaType is {}, and an image index's is {IMAGE_INDEX}",
                referrers.media_type
            ));
        }
        Ok(referrers)
    }

    /// Every entry of the envelope's artifact type, in the order listed;
    /// another tool's entries are never answered.
    pub(super) fn envelopes(&self) -> Vec<Descriptor> {
        self.manifests
            .iter()
            .filter_map(|v| Descriptor::deserialize(v).ok())
            .filter(|d| d.artifact_type.as_deref() == Some(ENVELOPE))
            .collect()
    }

    /// Whether an entry names `digest`.
    pub(super) fn lists(&self, digest: &Digest) -> bool {
        self.manifests
            .iter()
            .any(|v| v.get("digest").and_then(Value::as_str) == Some(digest.as_str()))
    }

    /// `descriptor` added as the last entry, unless an entry names its
    /// digest already: true when it was added.
    pub(super) fn add(&mut self, descriptor: &Descriptor) -> bool {
        if self.lists(&descriptor.digest) {
            return false;
        }
        self.manifests
            .push(serde_json::to_value(descriptor).expect("a descriptor serializes to JSON"));
        true
    }

    pub(super) fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("a referrers index serializes to JSON")
    }
}

/// How a manifest names a digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Naming {
    /// A manifest it holds: an index's artifact.
    Manifest,
    /// A blob it holds: an image manifest's config or layer.
    Blob,
    /// The index of the version before it, which it names and does not
    /// hold, so no copy of it takes that one along
    /// (each-version-carries-the-path-of-what-caused-it).
    Previous,
}

/// The digests a manifest's `bytes` name and how each is named: an
/// index's manifests and the previous index, or an image manifest's
/// config and layers; the parser's words when they hold no JSON, and
/// timber's when the previous index is no digest.
pub(super) fn named(bytes: &[u8]) -> Result<Vec<(Naming, Digest)>, String> {
    #[derive(Deserialize)]
    struct Names {
        #[serde(default)]
        manifests: Vec<Descriptor>,
        #[serde(default)]
        config: Option<Descriptor>,
        #[serde(default)]
        layers: Vec<Descriptor>,
        #[serde(default)]
        annotations: BTreeMap<String, String>,
    }
    let names: Names = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let previous = previous(&names.annotations)?;
    let manifests = names.manifests.into_iter();
    let blobs = names.config.into_iter().chain(names.layers);
    Ok(manifests
        .map(|d| (Naming::Manifest, d.digest))
        .chain(previous.map(|digest| (Naming::Previous, digest)))
        .chain(blobs.map(|d| (Naming::Blob, d.digest)))
        .collect())
}

/// An artifact's metadata, from its config's bytes.
pub(super) fn meta(config: &[u8]) -> Result<ArtifactMeta, String> {
    serde_json::from_slice(config).map_err(|e| e.to_string())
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

/// `items` as an annotation holds a list, canonical JSON.
fn listed<T: Serialize>(items: &[T]) -> String {
    String::from_utf8(canonical(&items)).expect("JSON is UTF-8")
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

#[cfg(test)]
mod published_reader;

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::{json, Value};
    use timber_seams::{Seam, Source};

    use super::*;

    fn source() -> Source {
        Source::new(Seam::Store, "OCI layout /tmp/layout")
    }

    fn meta(ecosystem: &str, name: &str) -> ArtifactMeta {
        ArtifactMeta::new(
            Ecosystem::new(ecosystem),
            EcosystemName::new(name),
            Version::new("1.3.0"),
        )
        .unwrap()
    }

    /// The size of a blob as a layout would answer it, here its digest's
    /// first byte.
    fn size(digest: &Digest) -> SeamResult<u64> {
        Ok(u64::from_str_radix(&digest.hex()[..2], 16).unwrap())
    }

    /// `manifest` written and read back as the layout reads it.
    fn round_trip(manifest: &Manifest) -> (Written, Manifest) {
        let written = write(manifest, &source(), &size).unwrap();
        let back = match read(written.media_type, &written.bytes).unwrap() {
            Read::Index(index) => Manifest::Index(index),
            Read::Artifact { config, layers } => {
                let bytes = written.config.clone().unwrap();
                assert_eq!(config, Digest::of(&bytes));
                Manifest::Artifact {
                    meta: super::meta(&bytes).unwrap(),
                    layers,
                }
            }
        };
        (written, back)
    }

    fn artifact() -> Manifest {
        Manifest::Artifact {
            meta: meta("npm", "@acme/site"),
            layers: vec![Digest::of(b"one"), Digest::of(b"two")],
        }
    }

    fn index() -> Manifest {
        Manifest::Index(
            IndexMeta::new(
                ComponentName::new("web"),
                Version::new("1.3.0"),
                vec![
                    Artifact {
                        digest: Digest::of(b"site"),
                        meta: meta("npm", "@acme/site"),
                    },
                    Artifact {
                        digest: Digest::of(b"image"),
                        meta: meta("oci", "acme/site"),
                    },
                ],
            )
            .unwrap(),
        )
    }

    /// A text of one to twelve characters, none a control.
    fn text() -> impl Strategy<Value = String> {
        "\\PC{1,12}"
    }

    /// An ecosystem a media type can carry.
    fn ecosystem() -> impl Strategy<Value = String> {
        "[A-Za-z0-9!#$&^_.+-]{1,8}"
    }

    fn digest() -> impl Strategy<Value = Digest> {
        prop::collection::vec(any::<u8>(), 0..8).prop_map(|bytes| Digest::of(&bytes))
    }

    /// What an index says of up to three causes, or nothing.
    fn caused() -> impl Strategy<Value = Caused> {
        let mark = || any::<[u8; 16]>().prop_map(Mark::of);
        let cause = (text(), prop::collection::vec(mark(), 1..4)).prop_map(|(version, path)| {
            timber_seams::cause::Cause::new(Version::new(version), path).unwrap()
        });
        (
            prop::option::of(mark()),
            prop::option::of(digest()),
            prop::collection::vec(cause, 0..4),
            prop::collection::vec(mark(), 0..3),
        )
            .prop_map(|(mark, previous, causes, private)| Caused {
                mark,
                previous,
                causes,
                private,
            })
    }

    /// An artifact over up to three layers, or an index of up to three
    /// artifacts naming, or not, the revision and repository it was
    /// published from, and saying yes, no or nothing of a breaking change.
    fn manifest() -> impl Strategy<Value = Manifest> {
        let artifact = (
            ecosystem(),
            text(),
            text(),
            prop::collection::vec(digest(), 0..4),
        )
            .prop_map(|(ecosystem, name, version, layers)| Manifest::Artifact {
                meta: ArtifactMeta::new(
                    Ecosystem::new(ecosystem),
                    EcosystemName::new(name),
                    Version::new(version),
                )
                .unwrap(),
                layers,
            });
        let published = prop::option::of((
            text(),
            prop::option::of(("[A-Za-z0-9-]{1,8}", "[A-Za-z0-9._-]{1,8}")),
        ));
        let index = (
            text(),
            text(),
            prop::collection::vec((ecosystem(), text(), digest()), 0..4),
            published,
            caused(),
            prop::option::of(any::<bool>()),
        )
            .prop_map(
                |(component, version, artifacts, published, caused, breaking)| {
                    let artifacts = artifacts
                        .into_iter()
                        .map(|(ecosystem, name, digest)| Artifact {
                            digest,
                            meta: ArtifactMeta::new(
                                Ecosystem::new(ecosystem),
                                EcosystemName::new(name),
                                Version::new(&version),
                            )
                            .unwrap(),
                        })
                        .collect();
                    let index = IndexMeta::new(
                        ComponentName::new(component),
                        Version::new(&version),
                        artifacts,
                    )
                    .unwrap()
                    .caused(caused)
                    .says_breaking(breaking);
                    Manifest::Index(match published {
                        Some((revision, repository)) => index.published_from(
                            Revision::new(revision),
                            repository.map(|(owner, name)| RepositoryName { owner, name }),
                        ),
                        None => index,
                    })
                },
            );
        prop_oneof![artifact, index]
    }

    /// What `manifest` names, as a registry copies it: an artifact its
    /// config and then its layers, an index its artifacts and then the
    /// index before it.
    fn names(manifest: &Manifest, written: &Written) -> Vec<(Naming, Digest)> {
        match manifest {
            Manifest::Artifact { layers, .. } => {
                let config = Digest::of(written.config.as_ref().unwrap());
                std::iter::once(config)
                    .chain(layers.iter().cloned())
                    .map(|digest| (Naming::Blob, digest))
                    .collect()
            }
            Manifest::Index(index) => index
                .artifacts()
                .iter()
                .map(|a| (Naming::Manifest, a.digest.clone()))
                .chain(
                    index
                        .previous()
                        .map(|previous| (Naming::Previous, previous.clone())),
                )
                .collect(),
        }
    }

    proptest! {
        /// Every manifest, an artifact or an index, reads back as the
        /// manifest it was written from and names what a registry copies
        /// with it, and is written in the same bytes each time, so it has
        /// the same digest on every host and in every store
        /// (bytes-are-written-only-under-their-own-digest).
        #[test]
        fn every_manifest_reads_back_as_written_in_the_same_bytes_each_time(
            manifest in manifest()
        ) {
            let (written, back) = round_trip(&manifest);
            prop_assert_eq!(&back, &manifest);
            prop_assert_eq!(named(&written.bytes).unwrap(), names(&manifest, &written));
            let again = write(&manifest, &source(), &size).unwrap();
            prop_assert_eq!(again.bytes, written.bytes);
            prop_assert_eq!(again.config, written.config);
        }
    }

    #[test]
    fn a_manifest_is_written_in_the_form_a_registry_reads() {
        let (written, _) = round_trip(&artifact());
        assert_eq!(written.media_type, IMAGE_MANIFEST);
        let json: Value = serde_json::from_slice(&written.bytes).unwrap();
        assert_eq!(json["schemaVersion"], 2);
        assert_eq!(json["mediaType"], IMAGE_MANIFEST);
        assert_eq!(
            json["artifactType"],
            "application/vnd.agentplot.timber.artifact.npm"
        );
        assert_eq!(json["config"]["mediaType"], META);
        assert_eq!(json["config"]["size"], written.config.unwrap().len());
        assert_eq!(
            json["layers"][1],
            json!({
                "mediaType": OCTETS,
                "digest": Digest::of(b"two"),
                "size": size(&Digest::of(b"two")).unwrap(),
            })
        );

        let Manifest::Index(meta) = index() else {
            unreachable!()
        };
        let published = Manifest::Index(meta.published_from(
            Revision::new("4f2a9c1"),
            Some(RepositoryName {
                owner: "acme".into(),
                name: "site".into(),
            }),
        ));
        let (written, _) = round_trip(&published);
        assert_eq!(written.media_type, IMAGE_INDEX);
        assert_eq!(written.artifact_type, INDEX_TYPE);
        let json: Value = serde_json::from_slice(&written.bytes).unwrap();
        assert_eq!(
            json["annotations"],
            json!({
                COMPONENT: "web",
                VERSION: "1.3.0",
                REVISION: "4f2a9c1",
                REPOSITORY: "acme/site",
            })
        );
        assert_eq!(json["manifests"][1]["mediaType"], IMAGE_MANIFEST);
        assert_eq!(
            json["manifests"][1]["artifactType"],
            "application/vnd.agentplot.timber.artifact.oci"
        );
        assert_eq!(json["manifests"][1]["annotations"][NAME], "acme/site");
        let plain = write(&index(), &source(), &size).unwrap();
        let json: Value = serde_json::from_slice(&plain.bytes).unwrap();
        assert!(json["annotations"].get(REVISION).is_none());
        assert!(json["annotations"].get(REPOSITORY).is_none());
    }

    /// What an index says of two causes, one of them a private
    /// repository's.
    fn caused_by_two() -> Caused {
        let mark = |byte: u8| Mark::of([byte; 16]);
        let cause = |version: &str, path: Vec<Mark>| {
            timber_seams::cause::Cause::new(Version::new(version), path).unwrap()
        };
        Caused {
            mark: Some(mark(3)),
            previous: Some(Digest::of(b"1.2.0's index")),
            causes: vec![
                cause("1.3.0", vec![mark(3)]),
                cause("0.62.1", vec![mark(1), mark(3)]),
            ],
            private: vec![mark(3)],
        }
    }

    #[test]
    fn an_index_with_causes_reads_back_at_one_digest() {
        let Manifest::Index(meta) = index() else {
            unreachable!()
        };
        let (written, back) = round_trip(&Manifest::Index(meta.clone().caused(caused_by_two())));
        let Manifest::Index(back) = back else {
            panic!("an index read back as an artifact")
        };
        assert_eq!(back, meta.caused(caused_by_two()));
        let again = write(&Manifest::Index(back), &source(), &size).unwrap();
        assert_eq!(Digest::of(&again.bytes), Digest::of(&written.bytes));
        let json: Value = serde_json::from_slice(&written.bytes).unwrap();
        let (one, three) = ("01".repeat(16), "03".repeat(16));
        assert_eq!(
            json["annotations"],
            json!({
                COMPONENT: "web",
                VERSION: "1.3.0",
                MARK: three,
                PREVIOUS: Digest::of(b"1.2.0's index"),
                CAUSES: format!(
                    r#"[{{"path":["{one}","{three}"],"version":"0.62.1"}},{{"path":["{three}"],"version":"1.3.0"}}]"#
                ),
                PRIVATE: format!(r#"["{three}"]"#),
            })
        );
    }

    /// The digest of [`index`] as every timber has written it, naming
    /// nothing that indexes came to say later.
    const PUT_BEFORE: &str =
        "sha256:0fb6dd213603fe1f2b8a9adeab04ac6b4ef9f69a0bbbca042428dcf6721c6177";

    /// [`index`] saying `breaking` of a breaking change.
    fn saying(breaking: Option<bool>) -> Manifest {
        let Manifest::Index(meta) = index() else {
            unreachable!()
        };
        Manifest::Index(meta.says_breaking(breaking))
    }

    #[test]
    fn breaking_yes_and_no_read_back_at_two_digests() {
        let digests = [(true, "true"), (false, "false")].map(|(breaking, value)| {
            let (written, back) = round_trip(&saying(Some(breaking)));
            assert_eq!(back, saying(Some(breaking)));
            let json: Value = serde_json::from_slice(&written.bytes).unwrap();
            assert_eq!(
                json["annotations"],
                json!({
                    COMPONENT: "web",
                    VERSION: "1.3.0",
                    "io.github.agentplot.timber.breaking": value,
                })
            );
            Digest::of(&written.bytes)
        });
        assert_ne!(digests[0], digests[1]);
    }

    #[test]
    fn breaking_left_unsaid_keeps_the_digest() {
        let (written, back) = round_trip(&saying(None));
        assert_eq!(Digest::of(&written.bytes).as_str(), PUT_BEFORE);
        let json: Value = serde_json::from_slice(&written.bytes).unwrap();
        assert!(json["annotations"].get(BREAKING).is_none(), "{json}");
        let Manifest::Index(meta) = &back else {
            panic!("an index read back as an artifact")
        };
        assert_eq!(meta.breaking(), None);
        let again = write(&back, &source(), &size).unwrap();
        assert_eq!(Digest::of(&again.bytes).as_str(), PUT_BEFORE);
    }

    #[test]
    fn breaking_of_another_value_says_nothing_and_the_index_is_read() {
        let written = write(&index(), &source(), &size).unwrap();
        for other in ["perhaps", "", "TRUE", "1"] {
            let mut json: Value = serde_json::from_slice(&written.bytes).unwrap();
            json["annotations"][BREAKING] = json!(other);
            let read = read(IMAGE_INDEX, &serde_json::to_vec(&json).unwrap()).unwrap();
            let Read::Index(meta) = read else {
                panic!("an index read back as an artifact")
            };
            assert_eq!(Manifest::Index(meta), saying(None), "{other:?}");
        }
    }

    #[test]
    fn an_index_put_before_causes_keeps_its_digest() {
        let written = write(&index(), &source(), &size).unwrap();
        assert_eq!(Digest::of(&written.bytes).as_str(), PUT_BEFORE);
        let Read::Index(meta) = read(IMAGE_INDEX, &written.bytes).unwrap() else {
            panic!("an index read back as an artifact")
        };
        let again = write(&Manifest::Index(meta), &source(), &size).unwrap();
        assert_eq!(again.bytes, written.bytes);
    }

    #[test]
    fn a_malformed_cause_makes_the_index_unreadable_naming_its_annotation() {
        let written = write(&index(), &source(), &size).unwrap();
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
            let mut json: Value = serde_json::from_slice(&written.bytes).unwrap();
            json["annotations"][key] = json!(bad);
            let words = read(IMAGE_INDEX, &serde_json::to_vec(&json).unwrap()).unwrap_err();
            assert!(words.contains(key), "{bad}: {words}");
        }
    }

    #[test]
    fn a_malformed_repository_annotation_is_read_as_none_in_words() {
        let written = write(&index(), &source(), &size).unwrap();
        for bad in ["acme", "/site", "acme/"] {
            let mut json: Value = serde_json::from_slice(&written.bytes).unwrap();
            json["annotations"][REPOSITORY] = json!(bad);
            let words = read(IMAGE_INDEX, &serde_json::to_vec(&json).unwrap()).unwrap_err();
            assert!(words.contains(REPOSITORY) && words.contains(bad), "{words}");
        }
    }

    #[test]
    fn an_ecosystem_no_media_type_carries_is_refused_naming_it() {
        let manifest = Manifest::Artifact {
            meta: meta("my eco", "site"),
            layers: vec![],
        };
        match write(&manifest, &source(), &size) {
            Err(SeamError::Refused(r)) => {
                assert_eq!(r.why, Why::Said);
                assert!(r.said.unwrap().contains("`my eco`"));
            }
            other => panic!("a space in an ecosystem answered {other:?}"),
        }
    }

    #[test]
    fn a_manifest_of_another_form_is_read_as_none_in_words() {
        let words = read(IMAGE_MANIFEST, b"{}").unwrap_err();
        assert!(words.contains("missing field"), "{words}");
        let words = read(
            "application/vnd.docker.distribution.manifest.v2+json",
            b"{}",
        )
        .unwrap_err();
        assert!(words.contains("no manifest's media type"), "{words}");
    }

    fn statement(predicate_type: &str) -> Envelope {
        let payload = json!({
            "_type": timber_seams::STATEMENT,
            "subject": [{"digest": {"sha256": Digest::of(b"site").hex()}}],
            "predicateType": predicate_type,
            "predicate": {},
        });
        Envelope::signed(
            IN_TOTO,
            serde_json::to_vec(&payload).unwrap(),
            timber_seams::Signature {
                signer: timber_seams::SignerId::new("a tester"),
                keyid: String::new(),
                sig: vec![7, 7],
                material: None,
            },
        )
    }

    fn subject() -> Descriptor {
        Descriptor {
            media_type: IMAGE_MANIFEST.into(),
            digest: Digest::of(b"site"),
            size: 412,
            artifact_type: None,
            annotations: BTreeMap::new(),
        }
    }

    const VERDICT: &str = "https://agentplot.github.io/timber/claim/verdict/v1";

    /// An envelope holding an in-toto statement of a generated predicate
    /// type, or any payload of another type.
    fn envelope() -> impl Strategy<Value = Envelope> {
        let held = text().prop_map(|predicate_type| statement(&predicate_type));
        let other = (text(), prop::collection::vec(any::<u8>(), 0..32)).prop_map(
            |(payload_type, payload)| Envelope {
                payload_type,
                payload,
                ..statement(VERDICT)
            },
        );
        prop_oneof![held, other]
    }

    proptest! {
        /// Every envelope is held as a referrer of its subject whose one
        /// layer is the envelope under its own digest, read back as that
        /// digest, and written in the same bytes each time, so attaching it
        /// again is held already
        /// (an-attestation-is-kept-only-beside-its-digest).
        #[test]
        fn every_referrer_holds_its_envelope_in_the_same_bytes_each_time(
            envelope in envelope(),
            subject in digest(),
            size in 0u64..1 << 20,
        ) {
            let subject = Descriptor {
                digest: subject,
                size,
                ..self::subject()
            };
            let written = referrer(subject.clone(), &envelope);
            prop_assert_eq!(Digest::of(&written.layer), envelope.digest());
            prop_assert_eq!(referred(&written.bytes).unwrap().digest, envelope.digest());
            let json: Value = serde_json::from_slice(&written.bytes).unwrap();
            prop_assert_eq!(&json["subject"]["digest"], &json!(subject.digest));
            let again = referrer(subject, &envelope);
            prop_assert_eq!(again.descriptor(), written.descriptor());
            prop_assert_eq!(again.bytes, written.bytes);
        }
    }

    #[test]
    fn a_referrer_names_its_subject_the_empty_config_and_the_envelope() {
        let envelope = statement(VERDICT);
        let written = referrer(subject(), &envelope);
        let json: Value = serde_json::from_slice(&written.bytes).unwrap();
        assert_eq!(json["schemaVersion"], 2);
        assert_eq!(json["mediaType"], IMAGE_MANIFEST);
        assert_eq!(json["artifactType"], ENVELOPE);
        assert_eq!(
            json["subject"],
            json!({"mediaType": IMAGE_MANIFEST, "digest": Digest::of(b"site"), "size": 412})
        );
        assert_eq!(
            json["config"],
            json!({"mediaType": EMPTY, "digest": Digest::of(b"{}"), "size": 2})
        );
        assert_eq!(written.config, b"{}");
        let layers = json["layers"].as_array().unwrap();
        assert_eq!(layers.len(), 1);
        assert_eq!(layers[0]["mediaType"], ENVELOPE);
        assert_eq!(layers[0]["digest"], envelope.digest().as_str());
        assert_eq!(layers[0]["size"], written.layer.len());
        assert_eq!(Digest::of(&written.layer), envelope.digest());
        assert_eq!(json["annotations"], json!({PREDICATE_TYPE: VERDICT}));
        assert_eq!(referred(&written.bytes).unwrap().digest, envelope.digest());

        let descriptor = written.descriptor();
        assert_eq!(descriptor.digest, Digest::of(&written.bytes));
        assert_eq!(descriptor.size, written.bytes.len() as u64);
        assert_eq!(descriptor.artifact_type.as_deref(), Some(ENVELOPE));
        assert_eq!(descriptor.annotations[PREDICATE_TYPE], VERDICT);
    }

    #[test]
    fn a_manifest_of_another_form_is_no_referrer() {
        let (written, _) = round_trip(&artifact());
        let words = referred(&written.bytes).unwrap_err();
        assert!(words.contains("missing field"), "{words}");
        let mut other: Value =
            serde_json::from_slice(&referrer(subject(), &statement(VERDICT)).bytes).unwrap();
        other["artifactType"] = json!("application/vnd.dev.cosign.artifact.sig.v1+json");
        let words = referred(&serde_json::to_vec(&other).unwrap()).unwrap_err();
        assert!(words.contains("cosign"), "{words}");
    }

    /// The moment a cache manifest is put at in these tests.
    const AT: u64 = 1_793_000_000;

    fn entry() -> Name {
        Name::new("cache/b7e1")
    }

    /// A cache entry as a store puts it: its bytes, their size, its name
    /// and a moment before 2100.
    fn put() -> impl Strategy<Value = (Digest, u64, Name, u64)> {
        (
            digest(),
            0u64..1 << 32,
            text().prop_map(|build| Name::new(format!("cache/{build}"))),
            0u64..4_102_444_800,
        )
    }

    proptest! {
        /// Every cache manifest reads back as the bytes and the moment it
        /// was put with, and two entries differing in their bytes, their
        /// name or their moment never share one, so removing one entry
        /// leaves every other
        /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
        #[test]
        fn every_cache_manifest_reads_back_its_bytes_and_moment_and_is_its_entrys_own(
            (digest, size, name, at) in put(),
            (other_digest, _, other_name, other_at) in put(),
            differs in 0usize..3,
        ) {
            let bytes = cache(&digest, size, &name, at);
            prop_assert_eq!(cached(&bytes), Ok(Some(digest.clone())));
            prop_assert_eq!(cache_pushed(&bytes), Ok(Some(at)));
            let (other, same) = match differs {
                0 => (cache(&other_digest, size, &name, at), other_digest == digest),
                1 => (cache(&digest, size, &other_name, at), other_name == name),
                _ => (cache(&digest, size, &name, other_at), other_at == at),
            };
            prop_assert_eq!(other == bytes, same);
        }
    }

    #[test]
    fn a_cache_manifest_names_its_entry_and_the_moment_it_was_put() {
        let digest = Digest::of(b"a cache entry");
        let bytes = cache(&digest, 13, &entry(), AT);
        let json: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            json,
            json!({
                "schemaVersion": 2,
                "mediaType": IMAGE_MANIFEST,
                "artifactType": "application/vnd.agentplot.timber.cache.v1",
                "config": {"mediaType": EMPTY, "digest": Digest::of(b"{}"), "size": 2},
                "layers": [{"mediaType": OCTETS, "digest": digest, "size": 13}],
                "annotations": {
                    "io.github.agentplot.timber.store-name": "cache/b7e1",
                    "org.opencontainers.image.created": "2026-10-26T07:33:20Z",
                },
            })
        );
        assert_eq!(cache_pushed(&bytes), Ok(Some(AT)));
        assert_eq!(cached(&bytes), Ok(Some(digest.clone())));
        let mark: Value =
            serde_json::from_slice(&cache(&digest, 13, &Name::new("moved"), AT)).unwrap();
        assert_eq!(mark["annotations"][STORE_NAME], "moved");
        assert!(!is_timbers(CACHE));
    }

    #[test]
    fn a_cache_manifest_with_no_moment_reads_none() {
        let digest = Digest::of(b"a cache entry");
        let before = json!({
            "schemaVersion": 2,
            "mediaType": IMAGE_MANIFEST,
            "artifactType": CACHE,
            "config": {"mediaType": EMPTY, "digest": Digest::of(b"{}"), "size": 2},
            "layers": [{"mediaType": OCTETS, "digest": digest, "size": 13}],
        });
        let bytes = serde_json::to_vec(&before).unwrap();
        assert_eq!(cache_pushed(&bytes), Ok(None));
        assert_eq!(cached(&bytes), Ok(Some(digest)), "still read for its bytes");

        let mut other_form = before.clone();
        other_form["annotations"] = json!({ CREATED: "2026-10-26 05:33:20" });
        let words = cache_pushed(&serde_json::to_vec(&other_form).unwrap()).unwrap_err();
        assert!(words.contains("2026-10-26 05:33:20"), "{words}");
        assert!(cache_pushed(b"not json").is_err());
    }

    #[test]
    fn only_a_cache_manifest_answers_the_bytes_it_names() {
        let digest = Digest::of(b"a cache entry");
        assert_eq!(cached(&cache(&digest, 13, &entry(), AT)), Ok(Some(digest)));
        for written in [artifact(), index()] {
            let written = write(&written, &source(), &size).unwrap();
            assert_eq!(cached(&written.bytes), Ok(None));
        }
        let referrer = referrer(subject(), &statement(VERDICT));
        assert_eq!(cached(&referrer.bytes), Ok(None));
        let layer = json!({"mediaType": OCTETS, "digest": Digest::of(b"a"), "size": 1});
        let two = json!({"artifactType": CACHE, "layers": [layer, layer]});
        let words = cached(&serde_json::to_vec(&two).unwrap()).unwrap_err();
        assert!(words.contains("2 layers"), "{words}");
        assert!(cached(b"not json").is_err());
    }

    #[test]
    fn a_referrers_index_gains_a_descriptor_once_and_keeps_what_it_did_not_write() {
        let theirs = json!({
            "mediaType": IMAGE_MANIFEST,
            "digest": "sha512:00ff",
            "size": 7,
            "artifactType": "application/vnd.dev.cosign.artifact.sig.v1+json",
            "annotations": {"org.example.kept": "as written"},
        });
        let held = json!({
            "schemaVersion": 2,
            "mediaType": IMAGE_INDEX,
            "manifests": [theirs],
            "annotations": {"org.example.index": "theirs"},
        });
        let mut referrers = Referrers::parse(&serde_json::to_vec(&held).unwrap()).unwrap();
        assert_eq!(referrers.envelopes(), []);
        let ours = referrer(subject(), &statement(VERDICT)).descriptor();
        assert!(referrers.add(&ours));
        assert!(!referrers.add(&ours));
        assert!(referrers.lists(&ours.digest));
        let written: Value = serde_json::from_slice(&referrers.bytes()).unwrap();
        assert_eq!(written["manifests"].as_array().unwrap().len(), 2);
        assert_eq!(written["manifests"][0], theirs);
        assert_eq!(written["annotations"]["org.example.index"], "theirs");
        assert_eq!(
            Referrers::parse(&referrers.bytes()).unwrap().envelopes(),
            [ours]
        );

        let mut empty = Referrers::empty();
        assert_eq!(empty.envelopes(), []);
        let other = referrer(subject(), &statement("https://slsa.dev/provenance/v1"));
        assert!(empty.add(&other.descriptor()));
        let back: Value = serde_json::from_slice(&empty.bytes()).unwrap();
        assert_eq!(back["mediaType"], IMAGE_INDEX);
        assert_eq!(back["schemaVersion"], 2);
        let words = Referrers::parse(br#"{"schemaVersion":2,"mediaType":"x","manifests":[]}"#)
            .err()
            .unwrap();
        assert!(words.contains("an image index's"), "{words}");
    }
}
