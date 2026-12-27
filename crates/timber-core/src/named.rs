//! The cache entries each branch's newest landing names: the build
//! identity of each passing verdict of the newest revision that the
//! landing landed on each branch it lands on and the repository holds,
//! main and each bolt among them, whoever signed the verdict
//! (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store,
//! prune-removes-each-cache-entry-once-its-keeping-time-has-passed). A
//! failing verdict, and a verdict of an older landing alone, names
//! nothing. A verdict that names the files its run pushed names the entry
//! of each too, under the build identity and the file's digest
//! (a-pass-names-the-digest-of-each-file-its-check-made). Where the landing
//! commit names signed results, each names the build and the files of its
//! check, as the result says them, to a prune alone. Prune keeps what it names, and the first publish after the
//! store moves carries what the verdicts name; both read it here and nowhere else. Both act on
//! what a list leaves out, and a list as last fetched leaves out what
//! landed since, so it is answered from the landing's source alone.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use timber_seams::{
    cache_name_at, utc, Branch, BuildId, Digest, LandedResults, Landing, Newest, NewestLanding,
    Outcome, Read, Revision, Seam, SeamError, SeamResult, Source, Store, BOUND, CACHE,
};

use crate::results::{self, Said};

/// A branch's newest landing and the build identity of each passing
/// verdict the landing recorded for it, with the digest of each file that
/// those verdicts name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NamedLanding {
    pub branch: Branch,
    pub revision: Revision,
    pub builds: BTreeMap<BuildId, BTreeSet<Digest>>,
}

/// Each branch's newest landing, by branch, with the builds it names, each
/// read from the landing's source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Named {
    pub landings: Vec<NamedLanding>,
}

impl Named {
    /// Each branch whose newest landing names the cache entry that the
    /// store lists as `entry`, by name: a build identity, or one with the
    /// digest of a file that a verdict of the build names.
    pub fn builds(&self, entry: &BuildId) -> Vec<Branch> {
        self.landings
            .iter()
            .filter(|landing| {
                landing.builds.contains_key(entry)
                    || landing.builds.iter().any(|(build, files)| {
                        files.iter().any(|file| entry_at(build, file) == *entry)
                    })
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
    let name = cache_name_at(build, digest);
    BuildId::new(name.as_str().strip_prefix(CACHE).unwrap_or(name.as_str()))
}

/// Each branch's newest landing and what its verdicts name, as [`named_of`]
/// reads them, for the carry after a move of the store. It passes over a
/// landing that names signed results, or that comes after one that does:
/// such a landing names nothing here, since its own publish copies what it
/// names, and lines of it that cannot be read stop that publish alone.
pub fn named(landing: &dyn Landing) -> SeamResult<Named> {
    named_of(landing, &landing.newest()?, |_, _| Ok(Vec::new()))
}

/// Each branch's newest landing and what it names, as [`named_of`] reads
/// them, for a prune at a landing of `pruned`, the signed results that a
/// landing names read from `store`, whoever signed them. A result that
/// `store` lacks or that does not say what its line does, and a newest
/// landing that says nothing of its results where an earlier one does, is the
/// whole answer; and so is one that says that a later landing of its push
/// names them, or whose lines cannot be read, where it is `pruned`'s own.
/// Another branch's names nothing, since what is written there stops no
/// prune.
pub fn named_in(landing: &dyn Landing, store: &dyn Store, pruned: &Branch) -> SeamResult<Named> {
    let every = landing.newest()?;
    let is_own = |at: &Revision| {
        let mut own = every.landings.iter().filter(|l| l.branch == *pruned);
        own.any(|landing| landing.revision == *at)
    };
    named_of(landing, &every, |newest, said| match said {
        LandedResults::Named(results) => {
            let at = (&newest.branch, &newest.revision);
            results::all(landing, store, at, &results)
        }
        // Its verdicts are what it recorded, which `named_of` reads.
        LandedResults::Before | LandedResults::OfOthers => Ok(Vec::new()),
        LandedResults::LaterEntry { .. } | LandedResults::Unread { .. }
            if !is_own(&newest.revision) =>
        {
            Ok(Vec::new())
        }
        LandedResults::LaterEntry { later } => {
            Err(results::before_the_last(&newest.revision, later))
        }
        LandedResults::Silent { earlier } => Err(results::silent(&newest.revision, earlier)),
        LandedResults::Unread { why } => Err(why),
    })
}

/// Each branch's newest landing, as `landing` answered it in `newest`, and
/// what it names: the builds and files that `of` gives for what its commit says of signed
/// results, or, where no landing up to it says anything of them, the verdicts
/// of each, asked in branch order and once for each revision, since branches
/// cut from one landing share it, keeping the build identity of each that
/// passed; the first answer of either that is not one, or that was read as
/// last fetched ([`from_the_source`]), is the whole answer.
fn named_of(
    landing: &dyn Landing,
    newest: &Newest,
    mut of: impl FnMut(&NewestLanding, LandedResults) -> SeamResult<Vec<Said>>,
) -> SeamResult<Named> {
    from_the_source(&newest.read, || "each branch's newest landing".into())?;
    let mut landings = Vec::new();
    let mut passed: BTreeMap<Revision, BTreeMap<BuildId, BTreeSet<Digest>>> = BTreeMap::new();
    for newest in &newest.landings {
        if !passed.contains_key(&newest.revision) {
            let revision = &newest.revision;
            let made: Vec<(BuildId, Vec<Digest>)> = match landing.results_of(revision, None)? {
                LandedResults::Before => {
                    let recorded = landing.verdicts_of(revision)?;
                    from_the_source(&recorded.read, || format!("the verdicts of {revision}"))?;
                    let passes = recorded.verdicts.into_iter();
                    passes
                        .filter(|verdict| verdict.outcome == Outcome::Pass)
                        .map(|verdict| (verdict.build, verdict.files))
                        .collect()
                }
                said => {
                    let results = of(newest, said)?.into_iter();
                    results.map(|said| (said.build, said.files)).collect()
                }
            };
            let mut builds: BTreeMap<BuildId, BTreeSet<Digest>> = BTreeMap::new();
            for (build, files) in made {
                builds.entry(build).or_default().extend(files);
            }
            passed.insert(revision.clone(), builds);
        }
        landings.push(NamedLanding {
            branch: newest.branch.clone(),
            revision: newest.revision.clone(),
            builds: passed[&newest.revision].clone(),
        });
    }
    Ok(Named { landings })
}

/// Nothing where `read` says that the landing answered from its source;
/// unreadable naming `what`, with when the copy was fetched and the
/// remote's words, where it answered as last fetched
/// (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
fn from_the_source(read: &Read, what: impl FnOnce() -> String) -> SeamResult<()> {
    match read {
        Read::Source => Ok(()),
        Read::Kept { at, said } => Err(SeamError::unreadable(
            &Source::new(Seam::Landing, BOUND),
            format!(
                "{}, which the landing answers as last fetched at {}",
                what(),
                utc(*at)
            ),
            Some(said.clone()),
        )),
    }
}
