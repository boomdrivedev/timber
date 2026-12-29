//! Where a version is read, and where a later claim about it is written:
//! the store its publish record names, opened through the binding's
//! opener for the checkout's repository, never the store the command
//! binds for writing (a-published-version-stays-where-it-was-published).
//! A version is found by its record three ways, by its version, by its
//! index and by its tag. Where the drive store holds no record of it, the
//! bound store is read in its place, as before records: a drive of no
//! account binds the file's store, and an account's drive binds none, its
//! store `unbound` holding nothing, so its answer is absent naming the
//! version's name. The core needs no test of the drive's kind.

use timber_seams::{
    version_name, Component, ComponentName, Digest, DriveStore, Name, NotesFrom, Publish, Seam,
    SeamError, SeamResult, Seams, Source, Store, Stores, Version, BOUND,
};

/// A version as its record finds it: its index, the store its record
/// names as the record keeps it, and that store opened; or, for a version
/// with no record, the index the bound store names or was given, and the
/// bound store, named [`BOUND`]. `notes` is what the record says that its
/// notes were rendered from, none where no record says it.
pub struct Stored<'a> {
    pub index: Digest,
    pub name: Source,
    pub notes: Option<NotesFrom>,
    store: Held<'a>,
}

/// The store a [`Stored`] reads: the one its record names, opened, or the
/// binding's own.
enum Held<'a> {
    Opened(Box<dyn Store>),
    Bound(&'a dyn Store),
}

impl Stored<'_> {
    /// The store the version is read in, and each later claim about it
    /// attached in.
    pub fn store(&self) -> &dyn Store {
        match &self.store {
            Held::Opened(store) => store.as_ref(),
            Held::Bound(store) => *store,
        }
    }

    /// Whether the version was found by its record, and not in the bound
    /// store.
    pub fn recorded(&self) -> bool {
        matches!(self.store, Held::Opened(_))
    }
}

/// The bound store's name, as the core names it, which each opener opens
/// as the binding's own store.
fn bound() -> Source {
    Source::new(Seam::Store, BOUND)
}

/// What a version is found through: the drive store holding its record,
/// the opener of the store a record names, and the bound store, read for
/// a version no record names. A binding's seams give each, and a target
/// that reads a version by its tag is handed each.
#[derive(Clone, Copy)]
pub struct Reach<'a> {
    pub drive_store: &'a dyn DriveStore,
    pub stores: &'a dyn Stores,
    pub store: &'a dyn Store,
}

impl<'a> From<&'a Seams> for Reach<'a> {
    fn from(seams: &'a Seams) -> Reach<'a> {
        Reach {
            drive_store: seams.drive_store.as_ref(),
            stores: seams.stores.as_ref(),
            store: seams.store.as_ref(),
        }
    }
}

/// The record of `component`'s that `matches` finds, the newest where it
/// holds several; none where the drive store holds no publish of it, and
/// the drive store's answer where it cannot be read.
fn record(
    reach: Reach<'_>,
    component: &ComponentName,
    matches: impl Fn(&Publish) -> bool,
) -> SeamResult<Option<Publish>> {
    Ok(records_in(reach, component)?
        .into_iter()
        .rev()
        .find(|p| matches(p)))
}

/// Every record of `component` the drive store holds, in the order
/// recorded; none where it holds none, and the drive store's answer where
/// it cannot be read. A reader of several versions reads them once.
pub fn records(seams: &Seams, component: &ComponentName) -> SeamResult<Vec<Publish>> {
    records_in(Reach::from(seams), component)
}

fn records_in(reach: Reach<'_>, component: &ComponentName) -> SeamResult<Vec<Publish>> {
    match reach.drive_store.published(Some(component)) {
        Ok(publishes) => Ok(publishes),
        Err(SeamError::Absent(_)) => Ok(Vec::new()),
        Err(not) => Err(not),
    }
}

/// `record` found: its index, and the store it names opened through the
/// binding's opener; unreadable naming that store where the opener binds
/// none of its name.
fn opened<'a>(reach: Reach<'_>, record: Publish) -> SeamResult<Stored<'a>> {
    let store = reach.stores.open(&record.store)?;
    Ok(Stored {
        index: record.index,
        name: record.store,
        notes: record.notes.map(|notes| notes.from),
        store: Held::Opened(store),
    })
}

/// `name` resolved in the bound store, for a version no record names: its
/// absent answer naming `name`, whatever the store's own words name, so
/// an account's drive's store, `unbound`, answers absent naming the
/// version's name (every-act-resolves-a-name-to-a-digest-first).
fn resolved<'a>(reach: Reach<'a>, name: &Name) -> SeamResult<Stored<'a>> {
    let index = reach.store.resolve(name).map_err(|not| match not {
        SeamError::Absent(a) if !a.what.contains(name.as_str()) => {
            SeamError::absent(&a.source, format!("name {name}; {}", a.what))
        }
        not => not,
    })?;
    Ok(Stored {
        index,
        name: bound(),
        notes: None,
        store: Held::Bound(reach.store),
    })
}

/// `version` of `component` found by its record, the record whose version
/// it is; where none is, its name, the component's prefix followed by the
/// version, resolved in the bound store.
pub fn of_version<'a>(
    seams: &'a Seams,
    component: &Component,
    version: &Version,
) -> SeamResult<Stored<'a>> {
    let reach = Reach::from(seams);
    match record(reach, &component.name, |p| p.version == *version)? {
        Some(record) => opened(reach, record),
        None => {
            let tag = format!("{}{}", component.prefix, version);
            resolved(reach, &version_name(&component.name, &tag))
        }
    }
}

/// The version of `component` whose index is `index` found by its record;
/// where none is, the index as given, in the bound store.
pub fn of_index<'a>(
    seams: &'a Seams,
    component: &ComponentName,
    index: &Digest,
) -> SeamResult<Stored<'a>> {
    of_index_among(seams, &records(seams, component)?, index)
}

/// [`of_index`] among `records`, the component's records as [`records`]
/// read them.
pub fn of_index_among<'a>(
    seams: &'a Seams,
    records: &[Publish],
    index: &Digest,
) -> SeamResult<Stored<'a>> {
    match records.iter().rev().find(|p| p.index == *index) {
        Some(record) => opened(Reach::from(seams), record.clone()),
        None => Ok(Stored {
            index: index.clone(),
            name: bound(),
            notes: None,
            store: Held::Bound(seams.store.as_ref()),
        }),
    }
}

/// The version of `component` whose tag is `tag` found by its record;
/// where none is, the tag's name resolved in the bound store, absent
/// naming it where the store holds none.
pub fn of_tag<'a>(seams: &'a Seams, component: &Component, tag: &str) -> SeamResult<Stored<'a>> {
    of_tag_in(Reach::from(seams), &component.name, tag)
}

/// [`of_tag`] through `reach`, the drive store, the opener and the bound
/// store a target is handed.
pub fn of_tag_in<'a>(
    reach: Reach<'a>,
    component: &ComponentName,
    tag: &str,
) -> SeamResult<Stored<'a>> {
    match record(reach, component, |p| p.tag == tag)? {
        Some(record) => opened(reach, record),
        None => resolved(reach, &version_name(component, tag)),
    }
}

/// The version at `index` read in the store `name`, as a [`Stored`] found
/// earlier named it: the bound store where it names [`BOUND`], and the
/// store the binding's opener opens of that name otherwise.
pub fn reopened<'a>(seams: &'a Seams, index: &Digest, name: &Source) -> SeamResult<Stored<'a>> {
    if *name == bound() {
        return Ok(Stored {
            index: index.clone(),
            name: name.clone(),
            notes: None,
            store: Held::Bound(seams.store.as_ref()),
        });
    }
    Ok(Stored {
        index: index.clone(),
        name: name.clone(),
        notes: None,
        store: Held::Opened(seams.stores.open(name)?),
    })
}
