//! The carry after a move of the store: the first publish whose store is
//! another than the one the drive's newest publish record names puts into
//! the store it binds each cache entry that a passing verdict of a
//! branch's newest landing names, read from the store the record names,
//! before any component is derived
//! (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store,
//! a-change-of-registry-takes-effect-at-the-next-publish). Each entry is
//! resolved in the bound store first, and the store left is opened, once,
//! only for an entry the bound store lacks; an entry the bound store
//! holds, or whose name it holds at any digest when the carry makes it,
//! is held already and unmoved
//! (a-name-moves-only-from-the-digest-it-is-expected-at); an entry the
//! store left lacks is not held, and the carry goes on. An entry carried
//! is its bytes, then its name made from nothing. A signed result that a
//! newest landing names is read from the bound store, or else from the store
//! left, for the files of its check; it is carried once they are, and one
//! that neither store holds, or that does not say what its line does, is
//! answered so and the carry goes on. Any other answer of
//! either store, the opening of the store left among them, and landings or
//! verdicts read as last fetched, before either store is asked, is the
//! publish's answer before any tag is claimed: no publish is recorded, so
//! the newest record still names the store left and the next publish
//! carries again.

use std::collections::BTreeSet;

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    cache_name, result_name, BuildId, Digest, Held, LandedResults, Name, Refusal, Seam, SeamError,
    SeamResult, Seams, Source, Store, Why,
};

use crate::named::{after_cache, entry_at, named_by};
use crate::{results, BOUND};

/// What became of one cache entry a newest landing names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "entry", rename_all = "snake_case")]
pub enum MovedEntry {
    /// Put into the bound store from the store left, named at `digest`.
    Carried { digest: Digest },
    /// The bound store holds its name already, at `digest`; the store
    /// left was not read for it.
    HeldAlready { digest: Digest },
    /// Neither the bound store nor the store left holds it.
    NotHeld,
    /// A signed result that does not say what its landing's line says, and
    /// `why`: it was not carried, and neither was a file of it.
    NotTaken { why: String },
}

/// A move of the store a publish read: the store the newest record
/// names, the store the publish binds, and each cache entry a newest
/// landing names, by its build identity, by that and the digest of a
/// file, or, for a signed result, by its name after `cache/`, with what became of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub from: Source,
    pub to: Source,
    pub entries: Vec<(BuildId, MovedEntry)>,
}

impl Moved {
    /// How many entries were carried, and how many found held already.
    pub fn counts(&self) -> (usize, usize) {
        let carried = self
            .entries
            .iter()
            .filter(|(_, e)| matches!(e, MovedEntry::Carried { .. }))
            .count();
        let held = self
            .entries
            .iter()
            .filter(|(_, e)| matches!(e, MovedEntry::HeldAlready { .. }))
            .count();
        (carried, held)
    }
}

impl Serialize for Moved {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let entries: Vec<Value> = self
            .entries
            .iter()
            .map(|(build, entry)| {
                let mut value = json!(entry);
                value["build"] = json!(build);
                value
            })
            .collect();
        json!({ "from": self.from, "to": self.to, "entries": entries }).serialize(serializer)
    }
}

/// The move a publish binding `to` reads, and each entry it carried:
/// none where the drive store holds no publish or its newest names `to`;
/// otherwise each build identity a passing verdict of a branch's newest
/// landing names, in order, and each file that those verdicts name for
/// it, and then each signed result that a newest landing names, carried into
/// the bound store as the module says. Any answer of the drive store but its publishes or absent, of
/// the landing but its newest landings and their verdicts read from its
/// source ([`named`]), and of either store but held, absent or a name made, is the answer.
pub fn moved(seams: &Seams, to: &Source) -> SeamResult<Option<Moved>> {
    let from = match seams.drive_store.published(None) {
        Ok(publishes) => match publishes.last() {
            Some(newest) => newest.store.clone(),
            None => return Ok(None),
        },
        Err(SeamError::Absent(_)) => return Ok(None),
        Err(not) => return Err(not),
    };
    if from == *to {
        return Ok(None);
    }
    let mut left: Option<Box<dyn Store>> = None;
    // Each signed result that a newest landing names, once, with what became
    // of it where it is not carried.
    let mut results: Vec<(Digest, Option<MovedEntry>)> = Vec::new();
    let named = named_by(seams.landing.as_ref(), |_, said| {
        // A landing that says nothing of its results after one that does
        // names no entry, and its own publish refuses it.
        let LandedResults::Named(lines) = said else {
            return Ok(Vec::new());
        };
        let mut taken = Vec::new();
        for line in &lines {
            let bytes = match results::held(seams.store.as_ref(), line)? {
                Some(bytes) => Some(bytes),
                None => results::held(opened(seams, &from, &mut left)?, line)?,
            };
            let stays = match bytes.map(|b| results::read(seams.landing.as_ref(), line, &b)) {
                Some(Ok(said)) => {
                    taken.push(said);
                    None
                }
                Some(Err(not)) => Some(MovedEntry::NotTaken {
                    why: not.to_string(),
                }),
                None => Some(MovedEntry::NotHeld),
            };
            match results.iter_mut().find(|(d, _)| *d == line.digest) {
                Some((_, was)) if stays.is_none() => *was = None,
                Some(_) => {}
                None => results.push((line.digest.clone(), stays)),
            }
        }
        Ok(taken)
    })?;
    let mut entries = Vec::new();
    for (build, files) in named.every_build() {
        // A landing that names no file of the build is read at its own name.
        let alone = named
            .landings
            .iter()
            .any(|landing| landing.builds.get(&build).is_some_and(BTreeSet::is_empty));
        let mut lacks = alone;
        for file in &files {
            lacks |= held(seams, &entry_at(&build, file))? == MovedEntry::NotHeld;
        }
        // Where the bound store has every file, the store left has nothing
        // that a reader needs, so it is not asked for the build's own name.
        let own = if lacks {
            carry(seams, &from, &mut left, &build, None)?
        } else {
            held(seams, &build)?
        };
        let at = match &own {
            MovedEntry::Carried { digest } | MovedEntry::HeldAlready { digest } => {
                Some(digest.clone())
            }
            MovedEntry::NotHeld | MovedEntry::NotTaken { .. } => None,
        };
        // Each file stands under a name of its own, so a build whose
        // verdicts name its files lacks nothing where its own name is absent.
        if alone || at.is_some() {
            entries.push((build.clone(), own));
        }
        // A reader takes a file at the build's own name too, so one that is
        // there needs no second name.
        for file in files.iter().filter(|file| at.as_ref() != Some(*file)) {
            let listed = entry_at(&build, file);
            let entry = carry(seams, &from, &mut left, &listed, Some((&build, file)))?;
            entries.push((listed, entry));
        }
    }
    for (digest, stays) in results {
        let listed = after_cache(&result_name(&digest));
        let entry = match stays {
            Some(entry) => entry,
            None => carry(seams, &from, &mut left, &listed, None)?,
        };
        entries.push((listed, entry));
    }
    Ok(Some(Moved {
        from,
        to: to.clone(),
        entries,
    }))
}

/// The store `from` names, opened into `left` the first time it is asked.
fn opened<'a>(
    seams: &Seams,
    from: &Source,
    left: &'a mut Option<Box<dyn Store>>,
) -> SeamResult<&'a dyn Store> {
    if left.is_none() {
        *left = Some(seams.stores.cache_of(from)?);
    }
    Ok(left.as_deref().expect("the store left was opened"))
}

/// Whether the bound store holds the cache entry of `build`, and where.
fn held(seams: &Seams, build: &BuildId) -> SeamResult<MovedEntry> {
    match seams.store.resolve(&cache_name(build)) {
        Ok(digest) => Ok(MovedEntry::HeldAlready { digest }),
        Err(SeamError::Absent(_)) => Ok(MovedEntry::NotHeld),
        Err(not) => Err(not),
    }
}

/// The cache entry of `build` carried from the store `from` names, opened
/// into `left` the first time an entry the bound store lacks is read. Where
/// it is the entry of a `file`, a build and a digest, the store left may
/// hold those bytes under the build's own name instead.
fn carry(
    seams: &Seams,
    from: &Source,
    left: &mut Option<Box<dyn Store>>,
    build: &BuildId,
    file: Option<(&BuildId, &Digest)>,
) -> SeamResult<MovedEntry> {
    let name = cache_name(build);
    let there = held(seams, build)?;
    if there != MovedEntry::NotHeld {
        return Ok(there);
    }
    let left = opened(seams, from, left)?;
    let mut found = left.resolve(&name);
    if let (Err(SeamError::Absent(_)), Some((own, file))) = (&found, file) {
        found = match left.resolve(&cache_name(own)) {
            Ok(other) if other != *file => return Ok(MovedEntry::NotHeld),
            answer => answer,
        };
    }
    let digest = match found {
        Ok(digest) => digest,
        Err(SeamError::Absent(_)) => return Ok(MovedEntry::NotHeld),
        Err(not) => return Err(not),
    };
    let bytes = match left.read(&digest) {
        Ok(Held::Bytes(bytes)) => bytes,
        Ok(Held::Manifest(_)) => {
            return Err(SeamError::unreadable(
                &Source::new(Seam::Store, from.profile.as_str()),
                format!("the cache entry {build}"),
                Some(format!(
                    "{name} names {digest}, which holds a manifest, not a cache entry's bytes"
                )),
            ))
        }
        Err(SeamError::Absent(_)) => return Ok(MovedEntry::NotHeld),
        Err(not) => return Err(not),
    };
    made(seams, &name, &digest, &bytes)
}

/// `bytes`, which have `digest`, put into the bound store and then `name`
/// made at them from nothing; a name that is there already is left where it
/// is (a-name-moves-only-from-the-digest-it-is-expected-at).
pub(crate) fn made(
    seams: &Seams,
    name: &Name,
    digest: &Digest,
    bytes: &[u8],
) -> SeamResult<MovedEntry> {
    let put = seams.store.put_bytes(bytes)?;
    if put.digest != *digest {
        return Err(SeamError::refused(
            &Source::new(Seam::Store, BOUND),
            Why::OtherBytes {
                expected: digest.clone(),
                answered: put.digest,
            },
            None,
        ));
    }
    match seams.store.name(name, digest, None) {
        Ok(()) => Ok(MovedEntry::Carried {
            digest: digest.clone(),
        }),
        Err(SeamError::Refused(Refusal {
            why: Why::NameAt { at: Some(at) },
            ..
        })) => Ok(MovedEntry::HeldAlready { digest: at }),
        Err(not) => Err(not),
    }
}
