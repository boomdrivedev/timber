//! `timber rebuild`: the host's record of the versions it published,
//! rebuilt from what the store and git hold, so everything kept but the
//! record of claimed versions can be deleted and given back to the same
//! state (every-record-is-readable-with-no-timber-process-running). The
//! tags carrying each component's prefix are the record of claimed
//! versions
//! (the-version-is-derived-and-claimed-before-anything-is-packed); a tag
//! whose revision the branch landed and whose name the store resolves to
//! that component's index at that version is one entry, the same file a
//! publish of it writes. Where that index names notes, the entry's
//! commits are those the version rule derives the version from again at
//! the tag's revision, under the policy there
//! (the-version-is-derived-from-history-after-the-landing,
//! a-versions-notes-are-rendered-by-the-version-rules-tool). A tag whose
//! name the store does not hold gets no entry, as a publish that stopped
//! before its index keeps none.
//!
//! Every read comes before any write: the landing first, then the policy
//! file, the tags and the store, and an answer that cannot be read, a
//! name at anything but its index among them, is the whole answer, with
//! the source's own words and nothing written
//! (absent-refused-and-unreadable-are-three-answers,
//! every-act-resolves-a-name-to-a-digest-first). The store is asked only
//! to resolve and read; nothing is signed, and nothing but the record is
//! written. An entry the record holds already is left as it is, held or
//! refused, and nothing is deleted
//! (every-record-is-readable-with-no-timber-process-running).
//!
//! What a rebuilt record holds is a function of the store and git alone:
//! every version the store holds an index for under a tag the branch
//! landed. On a host that is the store's only publisher that is what it
//! kept; where several hosts publish to one store, it holds what the
//! others published too, since the store keeps no word of which host
//! offered an index
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    version_name, Branch, ComponentName, Digest, Held, IndexMeta, Manifest, Revision, SeamError,
    SeamResult, Seams, Source, Version, Why,
};

use crate::notes::noted;
use crate::{answer_json, declared, Entry, History, Kept, Landed, Tag, Written, NOTES};

/// What a rebuild is asked: the landed revision whose policy declares
/// the components, the branch that landed it, and the store as the
/// host's bindings name it, which each entry keeps
/// (the-host-binds-its-seams-in-one-file).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RebuildAsk {
    pub branch: Branch,
    pub revision: Revision,
    pub store: Source,
}

/// What a rebuild answers: the record it wrote, and each entry the
/// store and git give with what writing it answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rebuilt {
    pub record: String,
    /// Each entry the store and git give, in the order the policy
    /// declares the components and by the version rules, with what
    /// writing it answered.
    pub entries: Vec<(Entry, SeamResult<Written>)>,
}

impl Serialize for Rebuilt {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let entries: Vec<Value> = self
            .entries
            .iter()
            .map(|(entry, answer)| {
                let mut value = answer_json(answer);
                value["entry"] = json!(entry);
                value
            })
            .collect();
        json!({ "record": self.record, "entries": entries }).serialize(serializer)
    }
}

/// The record `kept` rebuilt from the store and the history at
/// `ask.revision`
/// (every-record-is-readable-with-no-timber-process-running). The
/// landing is asked first, and a revision its branch has not landed is
/// refused before anything else is read. A tag whose revision the branch
/// did not land, or whose name the store does not hold, or whose index
/// it does not hold, is passed over; every other answer that is not an
/// entry is the whole answer, and nothing is written.
pub fn rebuild(
    seams: &Seams,
    history: &History,
    kept: &Kept,
    ask: &RebuildAsk,
) -> SeamResult<Rebuilt> {
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &ask.revision)?;
    let declared = declared(seams, &landed)?;
    let mut entries = Vec::new();
    for component in &declared.components {
        let mut tags = history.tags(&landed, &component.prefix)?;
        tags.sort_by(|a, b| {
            a.version
                .cmp_precedence(&b.version)
                .then_with(|| a.version.cmp(&b.version))
        });
        for tag in tags {
            let at = match Landed::check(seams.landing.as_ref(), &ask.branch, &tag.revision) {
                Ok(at) => at,
                Err(SeamError::Refused(r))
                    if matches!(
                        r.why,
                        Why::NotLanded { .. } | Why::NotLandedAsFetched { .. }
                    ) =>
                {
                    continue
                }
                Err(SeamError::Absent(_)) => continue,
                Err(not) => return Err(not),
            };
            let index = match seams
                .store
                .resolve(&version_name(&component.name, &tag.name))
            {
                Ok(index) => index,
                Err(SeamError::Absent(_)) => continue,
                Err(not) => return Err(not),
            };
            let held = match seams.store.read(&index) {
                Ok(held) => held,
                Err(SeamError::Absent(_)) => continue,
                Err(not) => return Err(not),
            };
            let version = Version::new(tag.version.to_string());
            let meta = indexed(ask, &component.name, &version, &tag, &index, held)?;
            let notes = if meta
                .artifacts()
                .iter()
                .any(|a| a.meta.ecosystem().as_str() == NOTES)
            {
                Some(noted(seams, history, &at, &component.name, &tag)?)
            } else {
                None
            };
            entries.push(Entry {
                component: component.name.clone(),
                version,
                tag: tag.name,
                revision: tag.revision,
                branch: ask.branch.clone(),
                index,
                store: ask.store.clone(),
                notes,
            });
        }
    }
    let entries = entries
        .into_iter()
        .map(|entry| {
            let written = kept.write(&entry);
            (entry, written)
        })
        .collect();
    Ok(Rebuilt {
        record: kept.dir().display().to_string(),
        entries,
    })
}

/// Whether `held`, what the digest `tag`'s name resolves to holds, is
/// the index of `component` at `version`, answering it; unreadable
/// naming the tag and the digest when it is anything else
/// (every-act-resolves-a-name-to-a-digest-first).
fn indexed(
    ask: &RebuildAsk,
    component: &ComponentName,
    version: &Version,
    tag: &Tag,
    index: &Digest,
    held: Held,
) -> SeamResult<IndexMeta> {
    let what = format!(
        "the index of {component} {version} that {} names, {index}",
        tag.name
    );
    let holds = match held {
        Held::Manifest(Manifest::Index(meta))
            if meta.component() == component && meta.version() == version =>
        {
            return Ok(meta)
        }
        Held::Manifest(Manifest::Index(meta)) => {
            format!("the index of {} {}", meta.component(), meta.version())
        }
        Held::Manifest(Manifest::Artifact { .. }) => "an artifact's manifest".to_string(),
        Held::Bytes(_) => "bytes".to_string(),
    };
    Err(SeamError::unreadable(
        &ask.store,
        what,
        Some(format!("{index} holds {holds}")),
    ))
}
