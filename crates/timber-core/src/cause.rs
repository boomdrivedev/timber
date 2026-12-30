//! What caused a version and the way each cause came
//! (each-version-carries-the-path-of-what-caused-it): the version of the
//! component before it, whose index the new one names and since which its
//! changes are read; the causes of each version that a bump took, read in
//! the store its commit names; and the one function that makes the causes
//! of the new version out of them. Each way of being unsure ends at the version counting
//! as new, said in the publish's answer, and never at a path that says
//! less than is true.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Serialize;
use timber_seams::cause::Cause;
use timber_seams::{
    Component, Digest, Held, IndexMeta, Manifest, Mark, RepositoryName, Seam, SeamError,
    SeamResult, Seams, Source, Store, Stores, Takes, Version, Why,
};

use crate::publish::published_index;
use crate::{History, Landed, Tag, VersionsOf};

/// A component's last version: the tag that claimed it and its index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Last {
    pub tag: Tag,
    pub index: Digest,
}

/// The version of `component` before the one at the landed revision: the
/// nearest that is published on the branch's own line, following each
/// merge's first parent, the highest where one revision carries several;
/// none where the line carries none. A version of a branch merged in is
/// not on the line, and a tag whose publish stopped before its index is
/// passed over, so the changes since the answer hold every one that no
/// earlier version named. So is a version of another bolt than `of`, and each
/// bolt's for the default branch, whose next version names what it held.
pub fn last_version(
    seams: &Seams,
    history: &History,
    landed: &Landed,
    of: &VersionsOf,
    component: &Component,
) -> SeamResult<Option<Last>> {
    let mut tags = history.tags(landed, &component.prefix)?;
    tags.retain(|tag| of.reads(tag));
    if tags.is_empty() {
        return Ok(None);
    }
    tags.sort_by(|one, two| two.version.cmp(&one.version));
    for revision in history.line_before(landed)? {
        for tag in tags.iter().filter(|tag| tag.revision == revision) {
            if let Some(index) = published_index(seams, &component.name, tag)? {
                let tag = tag.clone();
                return Ok(Some(Last { tag, index }));
            }
        }
    }
    Ok(None)
}

/// The most versions read from the one a bump took back to the one its
/// pin left, so a wrong trailer walks no whole history.
const MOST_VERSIONS: usize = 100;

/// What the versions that one bump took brought: each cause they name,
/// and each mark they name as a private repository's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Brought {
    pub causes: Vec<Cause>,
    pub private: BTreeSet<Mark>,
}

/// The repository of a store that versions are read in: the registry and
/// root a bump names, and the repository.
type Place = (String, RepositoryName);

/// The reader of what each bump of one publish took. Each store is opened
/// once and each index read once, however many components took it, and an
/// answer that was no index is kept as one that was.
pub struct Takers<'a> {
    stores: &'a dyn Stores,
    opened: Vec<(Place, SeamResult<Box<dyn Store>>)>,
    indexes: BTreeMap<Digest, Vec<(Place, SeamResult<IndexMeta>)>>,
    taken: Vec<(Takes, SeamResult<Brought>)>,
}

impl<'a> Takers<'a> {
    pub fn new(stores: &'a dyn Stores) -> Self {
        Takers {
            stores,
            opened: Vec::new(),
            indexes: BTreeMap::new(),
            taken: Vec::new(),
        }
    }

    /// The causes of the version `takes` names and of each before it down
    /// to the one the pin left, that one's own left out; or the one reason
    /// they are not all known, and none of them. The version is read in
    /// the registry and root and for the repository the commit names,
    /// where its name must be at the digest the commit names.
    pub fn brought(&mut self, takes: &Takes) -> SeamResult<Brought> {
        if let Some((_, answer)) = self.taken.iter().find(|(taken, _)| taken == takes) {
            return answer.clone();
        }
        let answer = self.read(takes);
        self.taken.push((takes.clone(), answer.clone()));
        answer
    }

    fn read(&mut self, takes: &Takes) -> SeamResult<Brought> {
        let store = Source::new(Seam::Store, format!("registry {}", takes.registry));
        let place = (takes.registry.clone(), takes.repository.clone());
        let opened = self.opened(&place, &store)?;
        let at = opened.resolve(&takes.name)?;
        if at != takes.index {
            return Err(SeamError::refused(
                &store,
                Why::NameAt { at: Some(at) },
                Some(format!("the commit took {} at {}", takes.name, takes.index)),
            ));
        }
        let unknown = |said: String| {
            let what = format!("what caused {}", takes.name);
            Err(SeamError::unreadable(&store, what, Some(said)))
        };

        let mut brought = Brought::default();
        let mut at = takes.index.clone();
        for read in 0.. {
            let index = self.index(&place, &store, &at)?;
            if *index.version() == takes.after {
                break;
            }
            if read == MOST_VERSIONS {
                return unknown(format!(
                    "too many versions lie between {}, which the pin left, and the one taken",
                    takes.after
                ));
            }
            if index.causes().is_empty() {
                return unknown(format!("its version {} names no cause", index.version()));
            }
            brought.causes.extend_from_slice(index.causes());
            brought.private.extend(index.private().iter().cloned());
            let Some(previous) = index.previous() else {
                return unknown(format!(
                    "no version before it is {}, which the pin left",
                    takes.after
                ));
            };
            at = previous.clone();
        }
        Ok(brought)
    }

    /// The store opened for `place`, one for the publish, since a registry
    /// is asked for an index in the repository that the one naming it was
    /// reached in.
    fn opened(&mut self, place: &Place, store: &Source) -> SeamResult<&dyn Store> {
        let held = self.opened.iter().position(|(held, _)| held == place);
        let held = held.unwrap_or_else(|| {
            let opened = self.stores.open_for(store, &place.1);
            self.opened.push((place.clone(), opened));
            self.opened.len() - 1
        });
        match &self.opened[held].1 {
            Ok(opened) => Ok(opened.as_ref()),
            Err(not) => Err(not.clone()),
        }
    }

    fn index(&mut self, place: &Place, store: &Source, at: &Digest) -> SeamResult<IndexMeta> {
        let read = self.indexes.get(at).into_iter().flatten();
        if let Some((_, answer)) = read.into_iter().find(|(held, _)| held == place) {
            return answer.clone();
        }
        let answer = match self.opened(place, store)?.read(at) {
            Ok(Held::Manifest(Manifest::Index(index))) => Ok(index),
            Ok(_) => Err(SeamError::unreadable(
                store,
                format!("{at} as an index"),
                Some(format!("{at} holds no index")),
            )),
            Err(not) => Err(not),
        };
        let read = self.indexes.entry(at.clone()).or_default();
        read.push((place.clone(), answer.clone()));
        answer
    }
}

/// Whether anyone can read the publishing repository.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Private,
}

/// Why a version's index names no cause, so each repository that takes
/// the version counts it as new.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unsaid {
    /// Whether anyone can read the repository is not known, so neither is
    /// whether its marks may stand where anyone reads them.
    Visibility(#[serde(serialize_with = "crate::one_error")] SeamError),
    /// The causes, or the marks of one's path, are more than an index
    /// names.
    TooMany,
}

impl fmt::Display for Unsaid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unsaid::Visibility(not) => {
                write!(
                    f,
                    "whether anyone can read the repository is not known: {not}"
                )
            }
            Unsaid::TooMany => f.write_str("its causes are too many to name"),
        }
    }
}

/// The most causes an index names, and the most marks one's path holds.
const MOST_CAUSES: usize = 32;
const MOST_MARKS: usize = 256;

/// The causes of the version `version` of the component whose mark is
/// `mark`, and the marks its index names as private ones. `own` is
/// whether it holds a change of its own, and `brought` what each version
/// it took brought.
///
/// Each cause taken is named once, known by its maker's mark and its
/// version, with the marks of every way it came by and `mark` at the end
/// where the path does not hold it. A version with a change of its own,
/// or with no cause at all, is a cause itself, by `mark` alone. A private
/// repository's version names each private mark in its paths, its own
/// among them. A public one's leaves each of them out, and is itself the
/// cause in place of one that a private component made, so no private
/// mark stands where anyone reads it. A component's own mark is never
/// private to its own public version: the repository was opened since.
pub fn combine(
    version: &Version,
    own: bool,
    brought: &[Brought],
    mark: &Mark,
    visibility: &SeamResult<Visibility>,
) -> Result<(Vec<Cause>, Vec<Mark>), Unsaid> {
    let visibility = visibility.clone().map_err(Unsaid::Visibility)?;
    let mut private: BTreeSet<&Mark> = brought.iter().flat_map(|b| &b.private).collect();
    match visibility {
        Visibility::Public => private.remove(mark),
        Visibility::Private => private.insert(mark),
    };
    let left_out = |of: &Mark| visibility == Visibility::Public && private.contains(of);

    let mut own = own;
    let mut paths: BTreeMap<(&Mark, &Version), Vec<Mark>> = BTreeMap::new();
    for cause in brought.iter().flat_map(|b| &b.causes) {
        if left_out(cause.maker()) {
            own = true;
            continue;
        }
        let path = paths.entry(cause.key()).or_default();
        for through in cause.path().iter().filter(|through| !left_out(through)) {
            if !path.contains(through) {
                path.push(through.clone());
            }
        }
    }
    if own || paths.is_empty() {
        paths.entry((mark, version)).or_default();
    }
    for path in paths.values_mut() {
        if !path.contains(mark) {
            path.push(mark.clone());
        }
    }

    if paths.len() > MOST_CAUSES || paths.values().any(|path| path.len() > MOST_MARKS) {
        return Err(Unsaid::TooMany);
    }
    let private = match visibility {
        Visibility::Public => Vec::new(),
        Visibility::Private => private
            .into_iter()
            .filter(|private| paths.values().any(|path| path.contains(private)))
            .cloned()
            .collect(),
    };
    let causes = paths
        .into_iter()
        .map(|((_, version), path)| {
            Cause::new(version.clone(), path).expect("a cause read has a version, and each a mark")
        })
        .collect();
    Ok((causes, private))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mark whose digits all write `n`.
    fn mark(n: u8) -> Mark {
        Mark::of([n; 16])
    }

    /// The version `version` by the marks `path`.
    fn cause(version: &str, path: &[u8]) -> Cause {
        Cause::new(
            Version::new(version),
            path.iter().copied().map(mark).collect(),
        )
        .unwrap()
    }

    fn brought(causes: &[Cause], private: &[u8]) -> Brought {
        Brought {
            causes: causes.to_vec(),
            private: private.iter().copied().map(mark).collect(),
        }
    }

    /// The causes and the private marks of the version `1.0.0` whose
    /// component's mark is 9.
    fn combined(
        own: bool,
        brought: &[Brought],
        visibility: Visibility,
    ) -> Result<(Vec<Cause>, Vec<Mark>), Unsaid> {
        combine(
            &Version::new("1.0.0"),
            own,
            brought,
            &mark(9),
            &Ok(visibility),
        )
    }

    use Visibility::{Private, Public};

    #[test]
    fn a_mark_is_added_once_at_the_end_of_each_path() {
        let taken = [brought(
            &[cause("0.1.0", &[1, 2]), cause("0.2.0", &[2, 9, 3])],
            &[],
        )];
        assert_eq!(
            combined(false, &taken, Public).unwrap().0,
            [cause("0.1.0", &[1, 2, 9]), cause("0.2.0", &[2, 9, 3])]
        );
        assert_eq!(
            combined(true, &taken, Public).unwrap().0[2],
            cause("1.0.0", &[9])
        );
        // A version that brought nothing leaves no empty list behind.
        assert_eq!(
            combined(false, &[], Public).unwrap().0,
            [cause("1.0.0", &[9])]
        );
    }

    #[test]
    fn one_cause_by_two_ways_is_named_once_with_both_ways_marks() {
        let taken = [
            brought(&[cause("1.2.0", &[1, 2])], &[]),
            brought(&[cause("1.2.0", &[1, 3]), cause("1.2.0", &[4])], &[]),
        ];
        assert_eq!(
            combined(false, &taken, Public).unwrap().0,
            [cause("1.2.0", &[1, 2, 3, 9]), cause("1.2.0", &[4, 9])]
        );
    }

    #[test]
    fn a_public_version_drops_private_marks_and_takes_a_private_cause_as_its_own() {
        let through = [brought(&[cause("0.1.0", &[1, 5])], &[5])];
        assert_eq!(
            combined(false, &through, Public).unwrap(),
            (vec![cause("0.1.0", &[1, 9])], vec![])
        );
        let began = [brought(&[cause("0.3.0", &[5])], &[5])];
        assert_eq!(
            combined(false, &began, Public).unwrap(),
            (vec![cause("1.0.0", &[9])], vec![])
        );
        // One version names the mark as private, another version's path
        // holds it and does not say so.
        let apart = [brought(&[cause("0.1.0", &[1, 5])], &[]), began[0].clone()];
        assert_eq!(
            combined(false, &apart, Public).unwrap().0,
            [cause("0.1.0", &[1, 9]), cause("1.0.0", &[9])]
        );
        // The component was private when the mark went out.
        let opened = [brought(&[cause("0.1.0", &[9, 1])], &[9])];
        assert_eq!(
            combined(false, &opened, Public).unwrap().0,
            [cause("0.1.0", &[9, 1])]
        );
    }

    #[test]
    fn a_private_version_lists_each_private_mark() {
        let taken = [
            brought(&[cause("0.1.0", &[1, 5])], &[5, 6]),
            brought(&[cause("0.2.0", &[2])], &[]),
        ];
        let (causes, private) = combined(false, &taken, Private).unwrap();
        assert_eq!(
            causes,
            [cause("0.1.0", &[1, 5, 9]), cause("0.2.0", &[2, 9])]
        );
        assert_eq!(private, [mark(5), mark(9)]);
    }

    #[test]
    fn a_repository_not_known_public_or_private_names_no_cause() {
        let not = SeamError::unreadable(
            &Source::new(Seam::History, "origin"),
            "whether anyone can read it",
            Some("503".into()),
        );
        let version = Version::new("1.0.0");
        assert_eq!(
            combine(&version, true, &[], &mark(9), &Err(not.clone())),
            Err(Unsaid::Visibility(not))
        );
    }

    #[test]
    fn more_than_the_bound_names_no_cause() {
        let causes =
            |n: u8| -> Vec<Cause> { (0..n).map(|n| cause(&format!("0.{n}.0"), &[1])).collect() };
        let named = combined(false, &[brought(&causes(32), &[])], Public).unwrap();
        assert_eq!(named.0.len(), 32);
        for (own, taken) in [(false, 33), (true, 32)] {
            assert_eq!(
                combined(own, &[brought(&causes(taken), &[])], Public),
                Err(Unsaid::TooMany)
            );
        }

        let path = |marks: u16| -> Brought {
            let marks = (0..marks).map(|n| {
                let mut bytes = [0xff; 16];
                bytes[..2].copy_from_slice(&n.to_be_bytes());
                Mark::of(bytes)
            });
            let long = Cause::new(Version::new("0.1.0"), marks.collect()).unwrap();
            brought(&[long], &[])
        };
        let named = combined(false, &[path(255)], Public).unwrap();
        assert_eq!(named.0[0].path().len(), 256);
        assert_eq!(combined(false, &[path(256)], Public), Err(Unsaid::TooMany));
    }
}
