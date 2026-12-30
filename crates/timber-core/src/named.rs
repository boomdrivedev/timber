//! The cache entries each branch's newest landing names: the build
//! identity of each passing verdict of the newest revision that the
//! landing landed on each branch it lands on and the repository holds,
//! main and each bolt among them, whoever signed the verdict
//! (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store,
//! prune-removes-each-cache-entry-once-its-keeping-time-has-passed). A
//! failing verdict, and a verdict of an older landing alone, names
//! nothing. A verdict that names the files its run pushed names the entry
//! of each too, under the build identity and the file's digest
//! (a-pass-names-the-digest-of-each-file-its-check-made).
//!
//! To a prune alone, a landing commit that names signed results names each
//! of them, and each build and file that one gives for any of its checks; and
//! so does each landing within the keeping time, whether or not it is a
//! branch's newest. Each line of such a landing counts on its own, so one that
//! cannot be read leaves what the others name. A named result that the store
//! lacks is said, since what it gave is not known, and so is a line that
//! cannot be read of a landing of the branch pruned; neither stops the prune.
//! What another branch's landing says never refuses it: what that landing
//! can still name is kept.
//!
//! Prune keeps what is named, and the first publish after the store moves
//! carries what the verdicts name; both read it here and nowhere else. Both
//! act on what a list leaves out, and a list as last fetched leaves out what
//! landed since, so it is answered from the landing's source alone.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use timber_seams::{
    cache_name, cache_name_at, result_name, utc, Branch, BuildId, Check, Digest, LandedResult,
    LandedResults, Landing, Name, NewestLanding, Outcome, ProvenAt, Read, Revision, Seam,
    SeamError, SeamResult, Source, Store, UnreadLine, BOUND, CACHE, RUNS,
};

use crate::results::{self, Builds, Given};

/// A branch's newest landing and the build identity of each passing
/// verdict the landing recorded for it, with the digest of each file that
/// those verdicts name; or, for a prune, the signed results that its commit
/// names and what they give.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NamedLanding {
    pub branch: Branch,
    pub revision: Revision,
    pub builds: BTreeMap<BuildId, BTreeSet<Digest>>,
    /// The digest of each signed result that it names, none for the carry
    /// after a move.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub results: BTreeSet<Digest>,
}

/// A signed result that a landing names and the store lacks: the check, the
/// system and the hash that a line of the landing gives, and the newest
/// landing that names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LostResult {
    pub check: Check,
    pub system: String,
    pub result: Digest,
    pub landing: Revision,
}

/// A line of a landing of the branch pruned, within the keeping time, that
/// is to name a signed result and cannot be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LineUnread {
    pub landing: Revision,
    #[serde(flatten)]
    pub line: UnreadLine,
}

/// What a prune keeps however old: what each branch's newest landing names,
/// and what the recent landings name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedToKeep {
    pub newest: Named,
    /// Each entry, as the store lists it, that a recent landing names, with
    /// the newest of those that do.
    pub recent: BTreeMap<BuildId, Revision>,
    /// Each named result that the store lacks, once.
    pub lost: Vec<LostResult>,
    /// Each line that cannot be read of the recent landings of the branch
    /// pruned, the newest landing's first.
    pub unread: Vec<LineUnread>,
}

impl NamedToKeep {
    /// The newest landing with a line that may name the entry that the store
    /// lists as `entry`: any signed result, where a line has a form that is
    /// not known.
    pub fn may_name(&self, entry: &BuildId) -> Option<&Revision> {
        if !cache_name(entry).as_str().starts_with(RUNS) {
            return None;
        }
        let mut unread = self.unread.iter();
        let unknown = unread.find(|unread| unread.line.unknown_form)?;
        Some(&unknown.landing)
    }
}

/// Each branch's newest landing, by branch, with the builds it names, each
/// read from the landing's source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Named {
    pub landings: Vec<NamedLanding>,
}

impl Named {
    /// Each branch whose newest landing names the cache entry that the
    /// store lists as `entry`, by name: a build identity, one with the
    /// digest of a file that is named for the build, or a signed result's.
    pub fn builds(&self, entry: &BuildId) -> Vec<Branch> {
        self.landings
            .iter()
            .filter(|landing| {
                landing.builds.contains_key(entry)
                    || landing.builds.iter().any(|(build, files)| {
                        files.iter().any(|file| entry_at(build, file) == *entry)
                    })
                    || landing.results.iter().any(|r| result_entry(r) == *entry)
            })
            .map(|landing| landing.branch.clone())
            .collect()
    }

    /// Every build identity a newest landing names, once each, in order,
    /// with the digest of each file that a landing names for it.
    pub fn every_build(&self) -> BTreeMap<BuildId, BTreeSet<Digest>> {
        let mut every: BTreeMap<BuildId, BTreeSet<Digest>> = BTreeMap::new();
        for (build, files) in self.landings.iter().flat_map(|l| &l.builds) {
            let named = every.entry(build.clone()).or_default();
            named.extend(files.iter().cloned());
        }
        every
    }

    /// Each branch's newest landing without the builds it names.
    pub fn newest(&self) -> Vec<NewestLanding> {
        self.landings
            .iter()
            .map(|landing| NewestLanding {
                branch: landing.branch.clone(),
                revision: landing.revision.clone(),
            })
            .collect()
    }
}

/// The entry of `build`'s file at `digest` as the store lists it: what its
/// name holds after `cache/`.
pub(crate) fn entry_at(build: &BuildId, digest: &Digest) -> BuildId {
    listed_as(&cache_name_at(build, digest))
}

/// The signed result at `digest` as the store lists it.
fn result_entry(digest: &Digest) -> BuildId {
    listed_as(&result_name(digest))
}

/// What `name`, one of the cache space, has after `cache/`.
fn listed_as(name: &Name) -> BuildId {
    BuildId::new(name.as_str().strip_prefix(CACHE).unwrap_or(name.as_str()))
}

/// Each branch's newest landing and what its verdicts name, as [`named_by`]
/// reads them, for the carry after a move of the store. It passes over a
/// landing that names signed results, or that comes after one that does:
/// such a landing names nothing here, since its own publish copies what it
/// names, and lines of it that cannot be read stop that publish alone.
pub fn named(landing: &dyn Landing) -> SeamResult<Named> {
    named_by(landing, each_newest(landing)?, |_, said| match said {
        LandedResults::Before => Ok(None),
        _ => Ok(Some(Names::default())),
    })
}

/// What a prune keeps: what each branch's newest landing names, as
/// [`named_by`] reads them, and what each landing dated after `since` does.
/// The recent landings are asked right after the newest, so one made between
/// the two is among them, and then each named result is read from `store`,
/// once, whoever signed it. Recent landings that cannot be read, and a result
/// with other bytes or that the landing cannot read, is the whole answer; a
/// result that `store` lacks is lost, and stops nothing.
///
/// So is a newest landing of `pruned` that says nothing of its results where
/// an earlier one does, that says that a later landing of its push names them,
/// or whose lines of them cannot be read; and a recent landing of `pruned`
/// whose date cannot be read. What is written on another branch stops no
/// prune, and what it can still name is kept: the results of the lines that
/// can be read; for a landing that says nothing, what its verdicts name and
/// what the earlier landing does; and for one with no date, what it names.
pub fn named_in(
    landing: &dyn Landing,
    store: &dyn Store,
    pruned: &Branch,
    since: u64,
) -> SeamResult<NamedToKeep> {
    let newest = each_newest(landing)?;
    let own: BTreeSet<Revision> = newest
        .iter()
        .filter(|landing| landing.branch == *pruned)
        .map(|landing| landing.revision.clone())
        .collect();
    let landings = landing.naming_since(pruned, since)?;
    let mut read = Reading {
        given: Given::new(landing, store),
        lost: Vec::new(),
    };
    // The newest first, so the first landing that names an entry, or a lost
    // result, is the newest that does.
    let mut recent = BTreeMap::new();
    let mut unread = Vec::new();
    for landing in landings {
        if landing.of_branch {
            if landing.at.is_none() {
                return Err(SeamError::unreadable(
                    &Source::new(Seam::Landing, BOUND),
                    format!("the date of the landing {}", landing.revision),
                    None,
                ));
            }
            unread.extend(landing.unread.into_iter().map(|line| LineUnread {
                landing: landing.revision.clone(),
                line,
            }));
        }
        for entry in read.names(&landing.revision, &landing.results)?.entries() {
            recent
                .entry(entry)
                .or_insert_with(|| landing.revision.clone());
        }
    }
    let newest = named_by(landing, newest, |newest, said| {
        let own = own.contains(&newest.revision);
        Ok(Some(match said {
            LandedResults::Before => return Ok(None),
            LandedResults::Named(results) => read.names(&newest.revision, &results)?,
            LandedResults::OfOthers => Names::default(),
            LandedResults::LaterEntry { later } if own => {
                return Err(results::before_the_last(&newest.revision, later))
            }
            LandedResults::Unread { why, .. } if own => return Err(why),
            LandedResults::Silent { earlier } if own => {
                return Err(results::silent(&newest.revision, earlier))
            }
            LandedResults::LaterEntry { .. } => Names::default(),
            LandedResults::Unread { named, .. } => read.names(&newest.revision, &named)?,
            LandedResults::Silent { earlier } => {
                let mut names = recorded(landing, &newest.revision)?;
                if let LandedResults::Named(named) | LandedResults::Unread { named, .. } =
                    landing.results_of(&earlier, None)?
                {
                    names.and(read.names(&earlier, &named)?);
                }
                names
            }
        }))
    })?;
    Ok(NamedToKeep {
        newest,
        recent,
        lost: read.lost,
        unread,
    })
}

/// What one landing names: the builds with their files, and the results.
#[derive(Clone, Default)]
struct Names {
    builds: Builds,
    results: BTreeSet<Digest>,
}

impl Names {
    /// What `other` names, beside what these do.
    fn and(&mut self, other: Names) {
        for (build, files) in other.builds {
            self.builds.entry(build).or_default().extend(files);
        }
        self.results.extend(other.results);
    }

    /// Each entry named, as the store lists it.
    fn entries(self) -> impl Iterator<Item = BuildId> {
        let results: Vec<BuildId> = self.results.iter().map(result_entry).collect();
        let builds = self.builds.into_iter().flat_map(|(build, files)| {
            let files: Vec<BuildId> = files.iter().map(|file| entry_at(&build, file)).collect();
            files.into_iter().chain([build])
        });
        builds.chain(results)
    }
}

/// The named results as they are read, and those lost so far.
struct Reading<'a> {
    given: Given<'a>,
    lost: Vec<LostResult>,
}

impl Reading<'_> {
    /// What the landing `revision` names by `results`: each of them, and what
    /// each that the store holds gives.
    fn names(&mut self, revision: &Revision, results: &[LandedResult]) -> SeamResult<Names> {
        let mut names = Names::default();
        for named in results {
            names.results.insert(named.digest.clone());
            let Some(given) = self.given.of(named)? else {
                if !self.lost.iter().any(|lost| lost.result == named.digest) {
                    self.lost.push(LostResult {
                        check: named.check.clone(),
                        system: named.system.clone(),
                        result: named.digest.clone(),
                        landing: revision.clone(),
                    });
                }
                continue;
            };
            for (build, files) in given {
                let of_build = names.builds.entry(build.clone()).or_default();
                of_build.extend(files.iter().cloned());
            }
        }
        Ok(names)
    }
}

/// Each branch's newest landing, read from the landing's source.
fn each_newest(landing: &dyn Landing) -> SeamResult<Vec<NewestLanding>> {
    let newest = landing.newest()?;
    from_the_source(&newest.read, || "each branch's newest landing".into())?;
    Ok(newest.landings)
}

/// What the verdicts that the landing recorded for `revision` name: the build
/// identity of each that passed, with its files.
fn recorded(landing: &dyn Landing, revision: &Revision) -> SeamResult<Names> {
    let recorded = landing.verdicts_of(revision)?;
    from_the_source(&recorded.read, || format!("the verdicts of {revision}"))?;
    let mut names = Names::default();
    for verdict in recorded.verdicts {
        if verdict.outcome == Outcome::Pass {
            let of_build = names.builds.entry(verdict.build).or_default();
            of_build.extend(verdict.files);
        }
    }
    Ok(names)
}

/// What each of `newest`, each branch's newest landing, names: what `of`
/// gives for what its commit says of signed results, or, where it gives none,
/// what its verdicts name ([`recorded`]). Each is asked in branch order and
/// once for each revision, since branches cut from one landing share it; the
/// first answer of either that is not one, or that was read as last fetched
/// ([`from_the_source`]), is the whole answer.
fn named_by(
    landing: &dyn Landing,
    newest: Vec<NewestLanding>,
    mut of: impl FnMut(&NewestLanding, LandedResults) -> SeamResult<Option<Names>>,
) -> SeamResult<Named> {
    let mut landings = Vec::new();
    let mut read: BTreeMap<Revision, Names> = BTreeMap::new();
    for newest in newest {
        if !read.contains_key(&newest.revision) {
            let revision = &newest.revision;
            let said = landing.results_of(revision, None)?;
            let names = match of(&newest, said)? {
                Some(names) => names,
                None => recorded(landing, revision)?,
            };
            read.insert(revision.clone(), names);
        }
        let NewestLanding { branch, revision } = newest;
        let Names { builds, results } = read[&revision].clone();
        landings.push(NamedLanding {
            branch,
            revision,
            builds,
            results,
        });
    }
    Ok(Named { landings })
}

/// Nothing where `read` says that the landing answered from its source;
/// unreadable naming `what`, with when the copy was fetched and the
/// remote's words, where it answered as last fetched
/// (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
pub(crate) fn from_the_source(read: &Read, what: impl FnOnce() -> String) -> SeamResult<()> {
    match read.away() {
        None => Ok(()),
        Some(away) => Err(as_last_fetched(&what(), away)),
    }
}

/// `what`, unreadable where the landing answers it from its copy, fetched then,
/// or from git's own, merged then, for `said`, the remote's words.
pub(crate) fn as_last_fetched(what: &str, (when, said): (ProvenAt, &str)) -> SeamError {
    let when = match when {
        ProvenAt::Read(at) => format!("as last fetched at {}", utc(at)),
        ProvenAt::Merged(at) => format!("from git's own copy, merged {}", utc(at)),
    };
    SeamError::unreadable(
        &Source::new(Seam::Landing, BOUND),
        format!("{what}, which the landing answers {when}"),
        Some(said.into()),
    )
}
