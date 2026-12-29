//! The OCI forms of what the store profiles hold, and the keys timber
//! names: an artifact as an image manifest whose config is its metadata
//! and whose layers are its bytes, an index as an image index naming each
//! artifact, which timber-verify's `index` reads, and an attestation as the envelope's own JSON. Each is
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
//!
//! timber's own names in these forms stand in two sets,
//! [`Names`]: it writes one of them, and reads each manifest by the set of
//! the manifest's own type
//! (timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it).

use std::cell::RefCell;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use timber_seams::{
    canonical, utc, utc_seconds, ArtifactMeta, Digest, Ecosystem, Envelope, IndexMeta, Manifest,
    Name, SeamError, SeamResult, Source, Why, IN_TOTO,
};
use timber_verify::index::{self, ImageIndex, REVISION, VERSION};
pub(super) use timber_verify::index::{Descriptor, Names, IMAGE_INDEX};

pub(super) const IMAGE_MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
/// An artifact's layer, and a blob a name names that no manifest entry
/// does.
pub(super) const OCTETS: &str = "application/octet-stream";
/// The config of a manifest that has none to give, a referrer's or a
/// cache manifest's: the two bytes `{}`.
pub(super) const EMPTY: &str = "application/vnd.oci.empty.v1+json";
pub(super) const EMPTY_JSON: &[u8] = b"{}";

/// A name's entry in `index.json`.
pub(super) const REF_NAME: &str = "org.opencontainers.image.ref.name";
/// A referrer's annotation: the predicate type of the in-toto statement
/// its envelope holds, which no media type can carry.
pub(super) const PREDICATE_TYPE: &str = "in-toto.io/predicate-type";
/// When a cache manifest was put, or a layout's name made, as `utc`
/// writes it: the key the OCI image specification defines for a
/// creation time
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
pub(super) const CREATED: &str = "org.opencontainers.image.created";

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

/// Whether `artifact_type` is one of an artifact or an index of timber's,
/// of either set of names; a cache manifest's is not.
pub(super) fn is_timbers(artifact_type: &str) -> bool {
    Names::of_index(artifact_type).is_some() || of_artifact(artifact_type).is_some()
}

/// The set of names whose type of an artifact `artifact_type` is.
fn of_artifact(artifact_type: &str) -> Option<&'static Names> {
    Names::ALL
        .into_iter()
        .find(|names| names.is_artifact(artifact_type))
}

/// The set of names whose type of an attestation `envelope_type` is.
pub(super) fn of_envelope(envelope_type: &str) -> Option<&'static Names> {
    Names::ALL
        .into_iter()
        .find(|names| names.envelope == envelope_type)
}

/// The artifact type under `names` of an artifact of `ecosystem`, refused naming an
/// ecosystem holding a character outside RFC 6838's restricted name
/// characters, which no media type carries.
pub(super) fn artifact_type(
    ecosystem: &Ecosystem,
    names: &Names,
    source: &Source,
) -> SeamResult<String> {
    let restricted = |c: char| c.is_ascii_alphanumeric() || "!#$&-^_.+".contains(c);
    match ecosystem.as_str().chars().find(|c| !restricted(*c)) {
        Some(c) => Err(SeamError::refused(
            source,
            Why::Said,
            Some(format!(
                "the ecosystem `{ecosystem}` holds {c:?}, which a media type cannot carry"
            )),
        )),
        None => Ok(names.artifact(ecosystem.as_str())),
    }
}

/// `manifest` in its OCI form under `names`, each digest it names described by the size
/// `size` answers: refused naming an ecosystem no media type carries, and
/// absent naming the first digest `size` does not hold.
pub(super) fn write(
    manifest: &Manifest,
    names: &Names,
    source: &Source,
    size: &dyn Fn(&Digest) -> SeamResult<u64>,
) -> SeamResult<Written> {
    match manifest {
        Manifest::Artifact { meta, layers } => {
            let artifact_type = artifact_type(meta.ecosystem(), names, source)?;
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
                    media_type: names.meta.into(),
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
                .map(|a| artifact_type(a.meta.ecosystem(), names, source))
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
                            (names.ecosystem.into(), a.meta.ecosystem().to_string()),
                            (names.name.into(), a.meta.name().to_string()),
                            (VERSION.into(), a.meta.version().to_string()),
                        ]),
                    })
                })
                .collect::<SeamResult<Vec<_>>>()?;
            let mut annotations = BTreeMap::from([
                (names.component.into(), index.component().to_string()),
                (VERSION.into(), index.version().to_string()),
            ]);
            if let Some(revision) = index.revision() {
                annotations.insert(REVISION.into(), revision.to_string());
            }
            if let Some(repository) = index.repository() {
                annotations.insert(names.repository.into(), repository.to_string());
            }
            if let Some(mark) = index.mark() {
                annotations.insert(names.mark.into(), mark.to_string());
            }
            if let Some(previous) = index.previous() {
                annotations.insert(names.previous.into(), previous.to_string());
            }
            if !index.causes().is_empty() {
                annotations.insert(names.causes.into(), listed(index.causes()));
            }
            if !index.private().is_empty() {
                annotations.insert(names.private.into(), listed(index.private()));
            }
            if let Some(breaking) = index.breaking() {
                annotations.insert(names.breaking.into(), breaking.to_string());
            }
            let bytes = canonical(&ImageIndex {
                schema_version: 2,
                media_type: IMAGE_INDEX.into(),
                artifact_type: names.index.into(),
                manifests,
                annotations,
            });
            Ok(Written {
                media_type: IMAGE_INDEX,
                artifact_type: names.index.into(),
                bytes,
                config: None,
            })
        }
    }
}

/// `manifest` in the form whose bytes are `digest`'s, under one set of
/// names or the other, the size of each digest it names asked once; refused
/// naming `digest` and the digest it has under the names that timber writes
/// where neither form has it
/// (bytes-are-written-only-under-their-own-digest).
pub(super) fn write_at(
    manifest: &Manifest,
    digest: &Digest,
    source: &Source,
    size: &dyn Fn(&Digest) -> SeamResult<u64>,
) -> SeamResult<Written> {
    let asked = RefCell::new(BTreeMap::new());
    let size = |named: &Digest| {
        if let Some(size) = asked.borrow().get(named) {
            return Ok(*size);
        }
        let size = size(named)?;
        asked.borrow_mut().insert(named.clone(), size);
        Ok(size)
    };
    let ours = write(manifest, &Names::BEFORE, source, &size)?;
    let answered = Digest::of(&ours.bytes);
    if answered == *digest {
        return Ok(ours);
    }
    let other = write(manifest, &Names::TIMBER, source, &size)?;
    if Digest::of(&other.bytes) == *digest {
        return Ok(other);
    }
    Err(SeamError::refused(
        source,
        Why::OtherBytes {
            expected: digest.clone(),
            answered,
        },
        None,
    ))
}

/// What `bytes`, written as `media_type`, say: an artifact's config and
/// layers, or an index rebuilt from its descriptors' annotations without
/// opening an artifact, by the set of names of the manifest's own type;
/// the parser's or timber's words when they hold no manifest of this form.
pub(super) fn read(media_type: &str, bytes: &[u8]) -> Result<Read, String> {
    match media_type {
        IMAGE_MANIFEST => {
            let manifest: ImageManifest =
                serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
            let Some(names) = of_artifact(&manifest.artifact_type) else {
                return Err(format!(
                    "its artifact type is {}, which is no artifact's of timber's",
                    manifest.artifact_type
                ));
            };
            if manifest.config.media_type != names.meta {
                return Err(format!(
                    "its config is of media type {}, not {}",
                    manifest.config.media_type, names.meta
                ));
            }
            Ok(Read::Artifact {
                config: manifest.config.digest,
                layers: manifest.layers.into_iter().map(|l| l.digest).collect(),
            })
        }
        IMAGE_INDEX => index::read(bytes).map(Read::Index),
        other => Err(format!("{other} is no manifest's media type")),
    }
}

/// An attestation as a registry holds it: the referrer's manifest, and
/// the two blobs it names, the empty config and the envelope's
/// own bytes, whose digest is the envelope's.
#[derive(Debug)]
pub(super) struct Referrer {
    pub bytes: Vec<u8>,
    pub config: Vec<u8>,
    pub layer: Vec<u8>,
    artifact_type: &'static str,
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
            artifact_type: Some(self.artifact_type.into()),
            annotations: self.annotations.clone(),
        }
    }
}

/// The set of names that `envelope` is held under where timber writes `names`:
/// one that is not in DSSE's own form, as a copy of a version carries it from
/// another store, is held under the names of before, since the lasting media
/// type holds DSSE's form alone.
pub(super) fn names_of<'a>(envelope: &Envelope, names: &'a Names) -> &'a Names {
    match envelope.is_dsse() {
        true => names,
        false => &Names::BEFORE,
    }
}

/// `envelope` as a referrer of `subject` under `names`: an image manifest typed by the
/// envelope, its config the empty descriptor, its one layer the envelope,
/// and, when the envelope holds an in-toto statement naming a predicate
/// type, that type in its annotations.
pub(super) fn referrer(subject: Descriptor, envelope: &Envelope, names: &Names) -> Referrer {
    let names = names_of(envelope, names);
    let layer = envelope.written().to_vec();
    let annotations = predicate_type(envelope)
        .map(|t| BTreeMap::from([(PREDICATE_TYPE.to_string(), t)]))
        .unwrap_or_default();
    let bytes = canonical(&ReferrerManifest {
        schema_version: 2,
        media_type: IMAGE_MANIFEST.into(),
        artifact_type: names.envelope.into(),
        config: empty(),
        layers: vec![Descriptor {
            media_type: names.envelope.into(),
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
        artifact_type: names.envelope,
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
/// when its artifact type is an envelope's and the layer's type is of the
/// same set of names; the parser's or timber's
/// words when the bytes hold no referrer of this form.
pub(super) fn referred(bytes: &[u8]) -> Result<Descriptor, String> {
    let manifest: ReferrerManifest = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let Some(names) = of_envelope(&manifest.artifact_type) else {
        return Err(format!(
            "its artifact type is {}, not {} or {}",
            manifest.artifact_type,
            Names::BEFORE.envelope,
            Names::TIMBER.envelope
        ));
    };
    match <[Descriptor; 1]>::try_from(manifest.layers) {
        Ok([layer]) if layer.media_type == names.envelope => Ok(layer),
        Ok([layer]) => Err(format!(
            "its layer is of media type {}, not {}",
            layer.media_type, names.envelope
        )),
        Err(layers) => Err(format!("it names {} layers, not one", layers.len())),
    }
}

/// The cache manifest of the bytes held under `digest`, `size` bytes
/// long, under `names`, for the store name `name` and put at `at`, in
/// seconds since the Unix epoch: an image manifest of the cache-entry type, its config the
/// empty descriptor and its one layer the bytes, with no subject,
/// annotated with the name and the moment, so each name made at bytes
/// has a manifest of its own, which deleting it removes alone
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
pub(super) fn cache(names: &Names, digest: &Digest, size: u64, name: &Name, at: u64) -> Vec<u8> {
    canonical(&ImageManifest {
        schema_version: 2,
        media_type: IMAGE_MANIFEST.into(),
        artifact_type: names.cache.into(),
        config: empty(),
        layers: vec![Descriptor {
            media_type: OCTETS.into(),
            digest: digest.clone(),
            size,
            artifact_type: None,
            annotations: BTreeMap::new(),
        }],
        annotations: BTreeMap::from([
            (names.store_name.into(), name.to_string()),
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
/// cache manifest of either set of names: its one layer's; none for any other manifest; the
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
    let artifact_type = typed.artifact_type.as_deref();
    if !Names::ALL.iter().any(|n| artifact_type == Some(n.cache)) {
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

    /// Every entry of an envelope's artifact type, of either set of names,
    /// in the order listed;
    /// another tool's entries are never answered.
    pub(super) fn envelopes(&self) -> Vec<Descriptor> {
        self.manifests
            .iter()
            .filter_map(|v| Descriptor::deserialize(v).ok())
            .filter(|d| {
                d.artifact_type
                    .as_deref()
                    .is_some_and(|t| of_envelope(t).is_some())
            })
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
/// config and layers, the previous index by the set of names of the
/// index's own type; the parser's words when they hold no JSON, and
/// timber's when the previous index is no digest.
pub(super) fn named(bytes: &[u8]) -> Result<Vec<(Naming, Digest)>, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Holds {
        #[serde(default)]
        artifact_type: Option<String>,
        #[serde(default)]
        manifests: Vec<Descriptor>,
        #[serde(default)]
        config: Option<Descriptor>,
        #[serde(default)]
        layers: Vec<Descriptor>,
        #[serde(default)]
        annotations: BTreeMap<String, String>,
    }
    let held: Holds = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let previous = match held.artifact_type.as_deref().and_then(Names::of_index) {
        Some(names) => index::previous(names, &held.annotations)?,
        None => None,
    };
    let manifests = held.manifests.into_iter();
    let blobs = held.config.into_iter().chain(held.layers);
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

/// `items` as an annotation holds a list, canonical JSON.
fn listed<T: Serialize>(items: &[T]) -> String {
    String::from_utf8(canonical(&items)).expect("JSON is UTF-8")
}

#[cfg(test)]
mod published_reader;

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::{json, Value};
    use timber_seams::{
        Artifact, Caused, ComponentName, EcosystemName, Mark, RepositoryName, Revision, Seam,
        Source, Version,
    };

    use super::*;

    const BEFORE: &Names = &Names::BEFORE;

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

    /// `manifest` written under the names of before.
    fn write(
        manifest: &Manifest,
        source: &Source,
        size: &dyn Fn(&Digest) -> SeamResult<u64>,
    ) -> SeamResult<Written> {
        super::write(manifest, BEFORE, source, size)
    }

    fn referrer(subject: Descriptor, envelope: &Envelope) -> Referrer {
        super::referrer(subject, envelope, BEFORE)
    }

    fn cache(digest: &Digest, size: u64, name: &Name, at: u64) -> Vec<u8> {
        super::cache(BEFORE, digest, size, name, at)
    }

    /// `manifest` written under the names of before and read back as the
    /// layout reads it.
    fn round_trip(manifest: &Manifest) -> (Written, Manifest) {
        round_trip_under(BEFORE, manifest)
    }

    /// `manifest` written under `names` and read back.
    fn round_trip_under(names: &Names, manifest: &Manifest) -> (Written, Manifest) {
        let written = super::write(manifest, names, &source(), &size).unwrap();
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
        /// the same digest on every host and in every store, under each set
        /// of names
        /// (bytes-are-written-only-under-their-own-digest).
        #[test]
        fn every_manifest_reads_back_as_written_in_the_same_bytes_each_time(
            manifest in manifest()
        ) {
            let mut digests = Vec::new();
            for set in Names::ALL {
                let (written, back) = round_trip_under(set, &manifest);
                prop_assert_eq!(&back, &manifest);
                prop_assert_eq!(named(&written.bytes).unwrap(), names(&manifest, &written));
                prop_assert!(is_timbers(&written.artifact_type));
                let again = super::write(&manifest, set, &source(), &size).unwrap();
                prop_assert_eq!(&again.bytes, &written.bytes);
                prop_assert_eq!(again.config, written.config);
                digests.push(Digest::of(&written.bytes));
            }
            prop_assert_ne!(&digests[0], &digests[1]);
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
        assert_eq!(json["config"]["mediaType"], BEFORE.meta);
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
        assert_eq!(written.artifact_type, BEFORE.index);
        let json: Value = serde_json::from_slice(&written.bytes).unwrap();
        assert_eq!(
            json["annotations"],
            json!({
                (BEFORE.component): "web",
                VERSION: "1.3.0",
                REVISION: "4f2a9c1",
                (BEFORE.repository): "acme/site",
            })
        );
        assert_eq!(json["manifests"][1]["mediaType"], IMAGE_MANIFEST);
        assert_eq!(
            json["manifests"][1]["artifactType"],
            "application/vnd.agentplot.timber.artifact.oci"
        );
        assert_eq!(
            json["manifests"][1]["annotations"][BEFORE.name],
            "acme/site"
        );
        let plain = write(&index(), &source(), &size).unwrap();
        let json: Value = serde_json::from_slice(&plain.bytes).unwrap();
        assert!(json["annotations"].get(REVISION).is_none());
        assert!(json["annotations"].get(BEFORE.repository).is_none());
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
                (BEFORE.component): "web",
                VERSION: "1.3.0",
                (BEFORE.mark): three,
                (BEFORE.previous): Digest::of(b"1.2.0's index"),
                (BEFORE.causes): format!(
                    r#"[{{"path":["{one}","{three}"],"version":"0.62.1"}},{{"path":["{three}"],"version":"1.3.0"}}]"#
                ),
                (BEFORE.private): format!(r#"["{three}"]"#),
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
                    (BEFORE.component): "web",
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
        assert!(json["annotations"].get(BEFORE.breaking).is_none(), "{json}");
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
            json["annotations"][BEFORE.breaking] = json!(other);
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

    /// The digest of [`index`] under the names that stay.
    const UNDER_THE_NAMES_THAT_STAY: &str =
        "sha256:0419493fba6cd120a4bc79ce49b73538fbd90a7995ab4bfcfeb9e17abc311a9b";

    /// One index has one digest under each set of names, and is read under
    /// both.
    #[test]
    fn an_index_has_its_digest_under_each_set_of_names() {
        for (names, digest) in [
            (BEFORE, PUT_BEFORE),
            (&Names::TIMBER, UNDER_THE_NAMES_THAT_STAY),
        ] {
            let (written, back) = round_trip_under(names, &index());
            assert_eq!(Digest::of(&written.bytes).as_str(), digest);
            assert_eq!(written.artifact_type, names.index);
            assert_eq!(back, index());
        }
    }

    /// The mark, the previous index, the causes and the private mark of one
    /// index read the same under each set of names.
    #[test]
    fn an_indexs_causes_read_under_each_set_of_names() {
        let Manifest::Index(meta) = index() else {
            unreachable!()
        };
        let caused = Manifest::Index(meta.caused(caused_by_two()));
        for names in Names::ALL {
            let (written, back) = round_trip_under(names, &caused);
            let Manifest::Index(back) = back else {
                panic!("an index read back as an artifact")
            };
            let says = caused_by_two();
            assert_eq!(back.mark(), says.mark.as_ref());
            assert_eq!(back.previous(), says.previous.as_ref());
            assert_eq!(back.causes().len(), 2);
            assert_eq!(back.private(), says.private);
            assert_eq!(Manifest::Index(back), caused);
            let json: Value = serde_json::from_slice(&written.bytes).unwrap();
            for key in [names.mark, names.previous, names.causes, names.private] {
                assert!(json["annotations"].get(key).is_some(), "{key}: {json}");
            }
        }
    }

    /// An artifact's config is of the set of the artifact's own type.
    #[test]
    fn an_artifact_whose_config_is_of_the_other_set_is_none_in_words() {
        let [before, stays] = Names::ALL;
        for (own, other) in [(before, stays), (stays, before)] {
            let written = super::write(&artifact(), own, &source(), &size).unwrap();
            let mut json: Value = serde_json::from_slice(&written.bytes).unwrap();
            json["config"]["mediaType"] = json!(other.meta);
            let words = read(IMAGE_MANIFEST, &serde_json::to_vec(&json).unwrap()).unwrap_err();
            assert!(words.ends_with(own.meta), "{words}");

            let written = super::referrer(subject(), &statement(VERDICT), own);
            let mut json: Value = serde_json::from_slice(&written.bytes).unwrap();
            json["layers"][0]["mediaType"] = json!(other.envelope);
            let words = referred(&serde_json::to_vec(&json).unwrap()).unwrap_err();
            assert!(words.ends_with(own.envelope), "{words}");
        }
    }

    #[test]
    fn a_malformed_repository_annotation_is_read_as_none_in_words() {
        let written = write(&index(), &source(), &size).unwrap();
        for bad in ["acme", "/site", "acme/"] {
            let mut json: Value = serde_json::from_slice(&written.bytes).unwrap();
            json["annotations"][BEFORE.repository] = json!(bad);
            let words = read(IMAGE_INDEX, &serde_json::to_vec(&json).unwrap()).unwrap_err();
            assert!(
                words.contains(BEFORE.repository) && words.contains(bad),
                "{words}"
            );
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
            |(payload_type, payload)| {
                statement(VERDICT).changed(|held| {
                    held.payload_type = payload_type;
                    held.payload = payload;
                })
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
            for names in Names::ALL {
                let written = super::referrer(subject.clone(), &envelope, names);
                prop_assert_eq!(Digest::of(&written.layer), envelope.digest());
                prop_assert_eq!(referred(&written.bytes).unwrap().digest, envelope.digest());
                let json: Value = serde_json::from_slice(&written.bytes).unwrap();
                prop_assert_eq!(&json["subject"]["digest"], &json!(subject.digest));
                let mut listed = Referrers::empty();
                listed.add(&written.descriptor());
                prop_assert_eq!(listed.envelopes(), vec![written.descriptor()]);
                let again = super::referrer(subject.clone(), &envelope, names);
                prop_assert_eq!(again.descriptor(), written.descriptor());
                prop_assert_eq!(again.bytes, written.bytes);
            }
        }
    }

    #[test]
    fn a_referrer_names_its_subject_the_empty_config_and_the_envelope() {
        let envelope = statement(VERDICT);
        let written = referrer(subject(), &envelope);
        let json: Value = serde_json::from_slice(&written.bytes).unwrap();
        assert_eq!(json["schemaVersion"], 2);
        assert_eq!(json["mediaType"], IMAGE_MANIFEST);
        assert_eq!(json["artifactType"], BEFORE.envelope);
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
        assert_eq!(layers[0]["mediaType"], BEFORE.envelope);
        assert_eq!(layers[0]["digest"], envelope.digest().as_str());
        assert_eq!(layers[0]["size"], written.layer.len());
        assert_eq!(Digest::of(&written.layer), envelope.digest());
        assert_eq!(json["annotations"], json!({PREDICATE_TYPE: VERDICT}));
        assert_eq!(referred(&written.bytes).unwrap().digest, envelope.digest());

        let descriptor = written.descriptor();
        assert_eq!(descriptor.digest, Digest::of(&written.bytes));
        assert_eq!(descriptor.size, written.bytes.len() as u64);
        assert_eq!(descriptor.artifact_type.as_deref(), Some(BEFORE.envelope));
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
            for names in Names::ALL {
                let cache = |digest: &Digest, name: &Name, at| super::cache(names, digest, size, name, at);
                let bytes = cache(&digest, &name, at);
                prop_assert_eq!(cached(&bytes), Ok(Some(digest.clone())));
                prop_assert_eq!(cache_pushed(&bytes), Ok(Some(at)));
                let (other, same) = match differs {
                    0 => (cache(&other_digest, &name, at), other_digest == digest),
                    1 => (cache(&digest, &other_name, at), other_name == name),
                    _ => (cache(&digest, &name, other_at), other_at == at),
                };
                prop_assert_eq!(other == bytes, same);
            }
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
        assert_eq!(mark["annotations"][BEFORE.store_name], "moved");
        assert!(!is_timbers(BEFORE.cache));
    }

    #[test]
    fn a_cache_manifest_with_no_moment_reads_none() {
        let digest = Digest::of(b"a cache entry");
        let before = json!({
            "schemaVersion": 2,
            "mediaType": IMAGE_MANIFEST,
            "artifactType": BEFORE.cache,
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
        let two = json!({"artifactType": BEFORE.cache, "layers": [layer, layer]});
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
