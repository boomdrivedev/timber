//! `timber rebuild`: the drive's record of the versions published and of
//! the installations' reports, rebuilt into the drive store from what the store
//! and git hold, so a host's copy of the drive's store that was lost is
//! given back to the same state
//! (every-record-is-readable-with-no-timber-process-running,
//! timbers-records-are-events-of-its-store-for-each-drive). The tags
//! carrying each component's prefix are the record of claimed versions
//! (the-version-is-derived-and-claimed-before-anything-is-packed); a tag
//! whose revision the branch landed and whose name the store resolves to
//! that component's index at that version is one publish, the same a
//! publish of it records. Where that index names notes, its commits are
//! those the version rule derives the version from again at the tag's
//! revision, under the declarations its publish read
//! (the-version-is-derived-from-history-after-the-landing,
//! a-versions-notes-are-rendered-by-the-version-rules-tool). Its link is
//! the first envelope the store holds beside that index, in the store's
//! order, that reads as a link about it made for the tag's revision, or
//! none where the store holds none, as an index published before links
//! carries none; a rebuild signs no link
//! (every-publish-signs-a-link-to-its-landing,
//! timbers-records-are-events-of-its-store-for-each-drive). A tag whose
//! name the store does not hold gets no publish, as a publish that
//! stopped before its index records none. Each report attached in the
//! store beside such an index, of an installation the policy declares for
//! the component, that the drive store lacks is recorded as signed.
//!
//! Every read comes before any record: the landing first, then the
//! policy file, the tags, the store and the drive store, read from its source
//! alone, and an answer that cannot be read, a name at anything but its
//! index among them, is the whole answer, with the source's own words and
//! nothing recorded (absent-refused-and-unreadable-are-three-answers,
//! every-act-resolves-a-name-to-a-digest-first,
//! nothing-acts-on-a-chain-read-as-last-read). The store is asked only to
//! resolve and read; nothing is signed, no promotion is appended, since
//! only a move appends
//! (the-ledger-is-a-signed-chain-held-behind-a-seam), and a refusal is
//! kept in the store alone. A record the drive store holds already is left as
//! it is, held or refused, a publish compared on every part but its link,
//! since one recorded before links holds none, and nothing is removed.

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    utc, version_name, Branch, Claim, ComponentName, Digest, Held, IndexMeta, InstallationReport,
    Link, Manifest, Publish, Read, Record, Revision, Seam, SeamError, SeamResult, Seams, Source,
    UnknownKey, Version, VersionNotes, VersionOutput, Why,
};

use crate::heads;
use crate::notes::noted;
use crate::verify::notes_at;
use crate::{
    acted_reports, answer_json, declared, AskedPolicy, History, Landed, Reported, Tag, NOTES,
};

/// What a rebuild's record of one publish or report did: recorded it, or
/// found it held already and left it as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordedAs {
    Recorded,
    Held,
}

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

/// What a rebuild answers: each publish the store and git give, in the
/// order the policy declares the components and by the version rules,
/// and each report the store holds beside their indexes, each with what
/// recording it answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rebuilt {
    pub entries: Vec<(Publish, SeamResult<RecordedAs>)>,
    pub reports: Vec<(InstallationReport, SeamResult<RecordedAs>)>,
    /// Each key that timber does not know and that the policy of an
    /// older revision was read without, the one asked for or a version's
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub unknown_keys: Vec<UnknownKey>,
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
        let reports: Vec<Value> = self
            .reports
            .iter()
            .map(|(report, answer)| {
                let mut value = answer_json(answer);
                value["report"] = json!({
                    "installation": report.installation,
                    "component": report.component,
                    "channel": report.channel,
                    "index": report.index,
                    "claim": report.envelope.digest(),
                });
                value
            })
            .collect();
        let mut value = json!({ "entries": entries, "reports": reports });
        if !self.unknown_keys.is_empty() {
            value["unknown_keys"] = json!(self.unknown_keys);
        }
        value.serialize(serializer)
    }
}

/// The drive's record rebuilt into the drive store from the store and the
/// history at `ask.revision`
/// (every-record-is-readable-with-no-timber-process-running). The
/// landing is asked first, and a revision its branch has not landed is
/// refused before anything else is read. A tag whose revision the branch
/// did not land, or whose name the store does not hold, or whose index
/// it does not hold, is passed over; every other answer that is not a
/// record is the whole answer, and nothing is recorded. The drive store read
/// as last read is unreadable with its words, whatever installations the
/// policy declares.
pub fn rebuild(seams: &Seams, history: &History, ask: &RebuildAsk) -> SeamResult<Rebuilt> {
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &ask.revision)?;
    let asked = AskedPolicy::of(seams, history, &landed);
    let declared = declared(asked.policy(), &landed)?;
    let installations = asked.policy().installations(landed.revision())?;
    let mut unknown_keys = asked.unknown_keys()?;
    let mut entries = Vec::new();
    let mut reports = Vec::new();
    for component in &declared.components {
        let mut tags = history.tags(&landed, &component.prefix)?;
        tags.sort_by(|a, b| {
            a.version
                .cmp_precedence(&b.version)
                .then_with(|| a.version.cmp(&b.version))
        });
        let mut indexes = Vec::new();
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
            let named = meta
                .artifacts()
                .iter()
                .find(|a| a.meta.ecosystem().as_str() == NOTES);
            let notes = match named {
                Some(artifact) => {
                    let from = noted(
                        seams,
                        history,
                        &at,
                        &component.name,
                        &tag.name,
                        &mut unknown_keys,
                    )?;
                    let kept = notes_at(seams.store.as_ref(), &artifact.digest)?;
                    let whole = VersionNotes {
                        from,
                        text: kept.text,
                        cut: false,
                        digest: kept.digest,
                    };
                    Some(whole.kept())
                }
                None => None,
            };
            // The first link beside the index made for the tag's revision,
            // as the first publish of it attached it, or none.
            let link = seams.store.claims_of(&index)?.into_iter().find(|envelope| {
                Claim::from_envelope(envelope)
                    .as_ref()
                    .and_then(Link::of)
                    .is_some_and(|l| l.index == index && l.revision == tag.revision)
            });
            indexes.push(index.clone());
            entries.push(Publish {
                component: component.name.clone(),
                version,
                tag: tag.name,
                revision: tag.revision,
                branch: ask.branch.clone(),
                index,
                store: ask.store.clone(),
                outputs: VersionOutput::all_of(&meta),
                notes,
                link,
            });
        }

        // Each report attached beside those indexes, of an installation the
        // policy declares for the component, that the drive store, read from
        // its source, lacks (timber-records-a-report-before-it-attaches-it).
        for installation in installations
            .iter()
            .filter(|e| e.channel.component_name() == component.name)
        {
            let kept = acted_reports(
                &crate::check::Chained(seams.drive_store.as_ref()),
                &installation.name,
                &component.name,
            )?;
            for index in &indexes {
                for envelope in seams.store.claims_of(index)? {
                    let Some(report) = Claim::from_envelope(&envelope)
                        .as_ref()
                        .and_then(Reported::of)
                        .filter(|r| {
                            r.installation == installation.name && r.component == component.name
                        })
                    else {
                        continue;
                    };
                    let held = kept.attached.iter().any(|r| r.envelope == envelope);
                    reports.push((
                        InstallationReport {
                            installation: installation.name.clone(),
                            component: component.name.clone(),
                            channel: report.channel,
                            index: index.clone(),
                            envelope,
                        },
                        held,
                    ));
                }
            }
        }
    }

    // The drive store read from its source alone, the last read before any
    // record: one answering as last read is unreadable with its words,
    // whether or not the policy declares an installation whose reports
    // said so (nothing-acts-on-a-chain-read-as-last-read).
    if let Read::Kept { at, said } = seams.drive_store.read()? {
        return Err(SeamError::unreadable(
            &Source::new(Seam::DriveStore, crate::BOUND),
            format!(
                "the drive store's record, which it answers as last read at {}",
                utc(at)
            ),
            Some(said),
        ));
    }

    // The records, each recorded once every read has answered: a publish
    // held already left as it is, held with the same content but its link
    // and its notes' text, and refused naming it with other.
    let held = match seams.drive_store.published(None) {
        Ok(held) => held,
        Err(SeamError::Absent(_)) => Vec::new(),
        Err(not) => return Err(not),
    };
    let entries = entries
        .into_iter()
        .map(|entry| {
            let written = recorded_publish(seams, &held, &entry);
            (entry, written)
        })
        .collect();
    let reports = reports
        .into_iter()
        .map(|(report, held)| {
            let written = if held {
                Ok(RecordedAs::Held)
            } else {
                seams
                    .drive_store
                    .record(&Record::Report(report.clone()))
                    .map(|()| {
                        heads::after(seams);
                        RecordedAs::Recorded
                    })
            };
            (report, written)
        })
        .collect();
    Ok(Rebuilt {
        entries,
        reports,
        unknown_keys,
    })
}

/// `entry` recorded through the drive store where the drive store holds no publish
/// of its component and version among `held`; held where it holds one of
/// the same content on every part but its link and its notes' text, and refused naming its
/// component and version where it holds one of other, which is left as
/// it is.
fn recorded_publish(seams: &Seams, held: &[Publish], entry: &Publish) -> SeamResult<RecordedAs> {
    match held
        .iter()
        .find(|p| p.component == entry.component && p.version == entry.version)
    {
        Some(same) if compared(same) == compared(entry) => Ok(RecordedAs::Held),
        Some(other) => Err(SeamError::refused(
            &Source::new(Seam::DriveStore, crate::BOUND),
            Why::Said,
            Some(format!(
                "the drive store holds {} {} published from {} at {}, not {} at {}",
                other.component,
                other.version,
                other.revision,
                other.index,
                entry.revision,
                entry.index
            )),
        )),
        None => seams
            .drive_store
            .record(&Record::Publish(entry.clone()))
            .map(|()| {
                heads::after(seams);
                RecordedAs::Recorded
            }),
    }
}

/// `publish` as a held one is compared with the one a rebuild makes: with no
/// link, since one rebuilt from an index that carried none holds none, and
/// its index may carry one since; and with its notes told by their digest,
/// not their text, which a store holds with a stand-in for each path of a
/// person's computer.
fn compared(publish: &Publish) -> Publish {
    Publish {
        link: None,
        notes: publish.notes.clone().map(|notes| VersionNotes {
            text: String::new(),
            cut: false,
            ..notes
        }),
        ..publish.clone()
    }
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
