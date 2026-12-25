//! The cache entries each branch's newest landing names: the build
//! identity of each passing verdict of the newest revision that the
//! landing landed on each branch it lands on and the repository holds,
//! main and each bolt among them, whoever signed the verdict
//! (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store,
//! prune-removes-each-cache-entry-once-its-keeping-time-has-passed). A
//! failing verdict, and a verdict of an older landing alone, names
//! nothing. Prune keeps what it names, and the first publish after the
//! store moves carries it; both read it here and nowhere else. Both act on
//! what a list leaves out, and a list as last fetched leaves out what
//! landed since, so it is answered from the landing's source alone.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use timber_seams::{
    utc, Branch, BuildId, Landing, NewestLanding, Outcome, Read, Revision, Seam, SeamError,
    SeamResult, Source, BOUND,
};

/// A branch's newest landing and the build identity of each passing
/// verdict the landing recorded for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NamedLanding {
    pub branch: Branch,
    pub revision: Revision,
    pub builds: BTreeSet<BuildId>,
}

/// Each branch's newest landing, by branch, with the builds it names, each
/// read from the landing's source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Named {
    pub landings: Vec<NamedLanding>,
}

impl Named {
    /// Each branch whose newest landing names `build`, by name.
    pub fn builds(&self, build: &BuildId) -> Vec<Branch> {
        self.landings
            .iter()
            .filter(|landing| landing.builds.contains(build))
            .map(|landing| landing.branch.clone())
            .collect()
    }

    /// Every build identity a newest landing names, once each, in order.
    pub fn every_build(&self) -> BTreeSet<BuildId> {
        self.landings
            .iter()
            .flat_map(|landing| landing.builds.iter().cloned())
            .collect()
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

/// Each branch's newest landing, asked of `landing`, and the verdicts of
/// each, asked in branch order and once for each revision, since branches
/// cut from one landing share it, keeping the build identity of each that
/// passed; the first answer of either that is not one, or that was read as
/// last fetched ([`from_the_source`]), is the whole answer.
pub fn named(landing: &dyn Landing) -> SeamResult<Named> {
    let newest = landing.newest()?;
    from_the_source(&newest.read, || "each branch's newest landing".into())?;
    let mut landings = Vec::new();
    let mut passed: BTreeMap<Revision, BTreeSet<BuildId>> = BTreeMap::new();
    for NewestLanding { branch, revision } in newest.landings {
        if !passed.contains_key(&revision) {
            let recorded = landing.verdicts_of(&revision)?;
            from_the_source(&recorded.read, || format!("the verdicts of {revision}"))?;
            let builds = recorded
                .verdicts
                .into_iter()
                .filter(|verdict| verdict.outcome == Outcome::Pass)
                .map(|verdict| verdict.build)
                .collect();
            passed.insert(revision.clone(), builds);
        }
        let builds = passed[&revision].clone();
        landings.push(NamedLanding {
            branch,
            revision,
            builds,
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
