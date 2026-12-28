//! `index.json`: one entry per manifest put, per name and per
//! attestation, read by any reader with no lock, and changed only under
//! an exclusive lock on `oci-layout`, through a temporary file renamed
//! over it, keeping every entry the change does not touch as it was.

use std::fs::{self, File};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use timber_seams::{Digest, SeamError, SeamResult};

use super::oci::{self, Descriptor, Names, IMAGE_INDEX, IMAGE_MANIFEST, REF_NAME};
use super::{path_text, Layout};

/// `index.json` as the layout holds it: its entries as written, whoever
/// wrote them, and every other field it holds.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct IndexFile {
    schema_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    media_type: Option<String>,
    manifests: Vec<Value>,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

/// What an entry of `index.json` is, read from its annotations.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    /// A manifest put-artifact held.
    Manifest(Descriptor),
    /// A name, by its ref name.
    Name(String, Descriptor),
    /// An attestation, about the digest its subject annotation names.
    Attestation(Digest, Descriptor),
    /// Another tool's: kept as it is and never answered.
    Other,
}

impl Entry {
    fn of(value: &Value) -> Entry {
        let Ok(d) = Descriptor::deserialize(value) else {
            return Entry::Other;
        };
        if Names::ALL
            .iter()
            .any(|names| d.annotations.contains_key(names.subject))
        {
            // Read by the set of the entry's own media type alone.
            let subject = oci::of_envelope(&d.media_type)
                .and_then(|names| d.annotations.get(names.subject))
                .and_then(|subject| Digest::parse(subject).ok());
            return match subject {
                Some(subject) => Entry::Attestation(subject, d),
                None => Entry::Other,
            };
        }
        if let Some(name) = d.annotations.get(REF_NAME) {
            return Entry::Name(name.clone(), d);
        }
        let manifest = d.media_type == IMAGE_MANIFEST || d.media_type == IMAGE_INDEX;
        match &d.artifact_type {
            Some(t) if manifest && oci::is_timbers(t) => Entry::Manifest(d),
            _ => Entry::Other,
        }
    }
}

/// `index.json` read, and what a change makes of it.
pub(super) struct Index {
    file: IndexFile,
    entries: Vec<Entry>,
    changed: bool,
}

impl Index {
    fn parse(bytes: &[u8]) -> Result<Index, String> {
        let file: IndexFile = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if file.schema_version != 2 {
            return Err(format!(
                "its schemaVersion is {}, and an image index's is 2",
                file.schema_version
            ));
        }
        if let Some(other) = file.media_type.as_deref().filter(|t| *t != IMAGE_INDEX) {
            return Err(format!(
                "its mediaType is {other}, and an image index's is {IMAGE_INDEX}"
            ));
        }
        let entries = file.manifests.iter().map(Entry::of).collect();
        Ok(Index {
            file,
            entries,
            changed: false,
        })
    }

    /// The entry of the manifest put-artifact held under `digest`.
    pub(super) fn manifest(&self, digest: &Digest) -> Option<&Descriptor> {
        self.entries.iter().find_map(|e| match e {
            Entry::Manifest(d) if &d.digest == digest => Some(d),
            _ => None,
        })
    }

    /// The entry of `name`.
    pub(super) fn named(&self, name: &str) -> Option<&Descriptor> {
        self.entries.iter().find_map(|e| match e {
            Entry::Name(n, d) if n == name => Some(d),
            _ => None,
        })
    }

    /// Every name an entry holds with its entry, in the order of
    /// `index.json`.
    pub(super) fn name_entries(&self) -> impl Iterator<Item = (&str, &Descriptor)> {
        self.entries.iter().filter_map(|e| match e {
            Entry::Name(n, d) => Some((n.as_str(), d)),
            _ => None,
        })
    }

    /// `name`'s one entry removed, every other entry kept as it was.
    pub(super) fn remove_name(&mut self, name: &str) {
        if let Some(i) = self
            .entries
            .iter()
            .position(|e| matches!(e, Entry::Name(n, _) if n == name))
        {
            self.file.manifests.remove(i);
            self.entries.remove(i);
            self.changed = true;
        }
    }

    /// Every name an entry holds, in the order of `index.json`.
    pub(super) fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().filter_map(|e| match e {
            Entry::Name(n, _) => Some(n.as_str()),
            _ => None,
        })
    }

    /// The entries of the attestations about `subject`, in the order
    /// attached.
    pub(super) fn attestations<'a>(
        &'a self,
        subject: &'a Digest,
    ) -> impl Iterator<Item = &'a Descriptor> + 'a {
        self.entries.iter().filter_map(move |e| match e {
            Entry::Attestation(s, d) if s == subject => Some(d),
            _ => None,
        })
    }

    /// `descriptor` added as the last entry.
    pub(super) fn add(&mut self, descriptor: Descriptor) {
        self.file.manifests.push(json(&descriptor));
        self.entries
            .push(Entry::of(self.file.manifests.last().unwrap()));
        self.changed = true;
    }

    /// `name`'s one entry made `descriptor`, in its place where it has
    /// one, else added last.
    pub(super) fn set_name(&mut self, name: &str, descriptor: Descriptor) {
        let at = self
            .entries
            .iter()
            .position(|e| matches!(e, Entry::Name(n, _) if n == name));
        match at {
            Some(i) => {
                self.file.manifests[i] = json(&descriptor);
                self.entries[i] = Entry::of(&self.file.manifests[i]);
                self.changed = true;
            }
            None => self.add(descriptor),
        }
    }
}

fn json(descriptor: &Descriptor) -> Value {
    serde_json::to_value(descriptor).expect("a descriptor serializes to JSON")
}

impl Layout {
    /// `index.json` as it is now, with no lock: a change renames a whole
    /// new file over it, so a reader sees it before or after a change and
    /// never part of one. Unreadable naming it, with the parser's words,
    /// when it holds no image index.
    pub(super) fn read_index(&self) -> SeamResult<Index> {
        let path = self.index_path();
        let bytes = self.whole(&path).map_err(|e| self.unreadable(&path, &e))?;
        Index::parse(&bytes)
            .map_err(|words| SeamError::unreadable(&self.source, path_text(&path), Some(words)))
    }

    /// `change` made to `index.json` under an exclusive lock on
    /// `marker`, the open `oci-layout`, which nothing rewrites: the index
    /// is read, changed, and written whole through a temporary file
    /// renamed over it before the lock is released. A change that answers
    /// otherwise than what was asked, or changes nothing, writes nothing.
    pub(super) fn change_index<T>(
        &self,
        marker: &File,
        change: impl FnOnce(&mut Index) -> SeamResult<T>,
    ) -> SeamResult<T> {
        marker
            .lock()
            .map_err(|e| self.unreadable(&self.marker_path(), &e))?;
        let answer = self.change_locked(change);
        // A lock this leaves held is released when the operation closes
        // `marker`, and the change it guarded is whole either way.
        let _ = marker.unlock();
        answer
    }

    fn change_locked<T>(&self, change: impl FnOnce(&mut Index) -> SeamResult<T>) -> SeamResult<T> {
        let mut index = self.read_index()?;
        let answer = change(&mut index)?;
        if index.changed {
            let bytes = serde_json::to_vec(&index.file).expect("an index serializes to JSON");
            let temporary = self.write_temporary(&bytes)?;
            let path = self.index_path();
            if let Err(e) = fs::rename(&temporary, &path) {
                let _ = fs::remove_file(&temporary);
                return Err(self.unreadable(&path, &e));
            }
        }
        Ok(answer)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::profiles::store::layout::tests::fresh;

    fn descriptor(bytes: &[u8]) -> Descriptor {
        Descriptor {
            media_type: oci::OCTETS.into(),
            digest: Digest::of(bytes),
            size: bytes.len() as u64,
            artifact_type: None,
            annotations: BTreeMap::new(),
        }
    }

    #[test]
    fn a_malformed_index_is_unreadable_naming_it_and_left_as_found() {
        let (_dir, layout) = fresh();
        let path = layout.root().join("index.json");
        fs::write(&path, b"{\"schemaVersion\": 2, \"manifests\": [").unwrap();
        let words = serde_json::from_slice::<IndexFile>(&fs::read(&path).unwrap())
            .err()
            .unwrap()
            .to_string();
        let expected =
            SeamError::unreadable(layout.source(), path.display().to_string(), Some(words));
        assert_eq!(layout.read_index().err(), Some(expected.clone()));
        let marker = layout.opened().unwrap();
        let changed = layout.change_index(&marker, |index| {
            index.add(descriptor(b"ours"));
            Ok(())
        });
        assert_eq!(changed.err(), Some(expected));
        assert_eq!(
            fs::read(&path).unwrap(),
            b"{\"schemaVersion\": 2, \"manifests\": ["
        );
    }
}
