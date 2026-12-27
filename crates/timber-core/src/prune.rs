//! `timber prune`: a repository's cache entries removed once the keeping
//! time its policy gives at a landed revision has passed since their push,
//! but each that a branch's newest landing names, which stays however old
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
//! each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
//! The landing is asked first, and a revision its branch has not landed
//! is refused before anything else is asked
//! (publish-refuses-a-revision-that-has-not-landed); then the keeping
//! time, read from the policy at that revision, and nothing is removed
//! while it is not known; then each branch's newest landing and the
//! verdicts of each, read through [`named_in`], and the store asked nothing
//! while they cannot be read from the landing's source; then the store's
//! cache entries, each answered on its own: an entry the store could not read carried as
//! answered and never removed, an entry whose build identity, alone or
//! with the digest of a file, a passing verdict of a branch's newest
//! landing names kept naming each such branch, an entry with no push moment removed, since it was pushed
//! before moments were written, an entry whose time has passed removed at
//! the digest it was listed at, and any other kept, naming when its time
//! passes. One removal never stops the next, and a removal
//! answered absent is gone already, which another prune or the store's
//! own retention did.
//!
//! Prune asks the landing, the policy, the history for its branch's head
//! and the store's two cache operations alone: no drive store, signer,
//! projection or target, and no other operation of the store. It removes cache entries and nothing
//! else, the store seam having no removal that names another name, so
//! anything accepted or released stays, and it reads no git ref but the
//! branch and writes none, so the record of claimed versions
//! (the-version-is-derived-and-claimed-before-anything-is-packed) and the
//! promotion chain
//! (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved) are
//! out of its reach. It signs nothing and keeps nothing. What runs it is
//! the operator's: timber starts nothing
//! (the-core-starts-nothing-after-an-offer-or-a-landing).

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    Branch, BuildId, Keeping, NewestLanding, Revision, SeamError, SeamResult, Seams, UnknownKey,
};

use crate::{answer_json, named_in, AskedPolicy, History, Landed};

/// The seconds of a day of the keeping time.
const DAY: u64 = 86_400;

/// What a prune is asked: the landed revision whose policy gives the
/// keeping time, the branch that landed it, and the moment it runs, in
/// seconds since the Unix epoch, which the command reads from the host's
/// clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PruneAsk {
    pub branch: Branch,
    pub revision: Revision,
    pub now: u64,
}

/// What became of one cache entry the store listed, each moment in
/// seconds since the Unix epoch
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "fate", rename_all = "snake_case")]
pub enum Fate {
    /// Removed: pushed at `pushed`, or, where none, before push moments
    /// were written.
    Removed { pushed: Option<u64> },
    /// Listed, and gone by the time it was removed.
    GoneAlready { pushed: Option<u64> },
    /// Kept: pushed at `pushed`, its time passing at `until`.
    Kept { pushed: u64, until: u64 },
    /// Kept however old: pushed at `pushed`, or, where none, before push
    /// moments were written, and named by a passing verdict of the newest
    /// landing of each of `branches`
    /// (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
    Named {
        pushed: Option<u64>,
        branches: Vec<Branch>,
    },
}

/// What a prune answers: the branch, the landed revision and the
/// keeping time read there, each branch's newest landing it kept by, read
/// from the landing's source, and each entry the store listed, in its order,
/// with its own answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pruned {
    pub branch: Branch,
    pub revision: Revision,
    pub keeping: Keeping,
    pub landings: Vec<NewestLanding>,
    /// Each key that timber does not know and that the policy of an
    /// older revision was read without
    /// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    pub unknown_keys: Vec<UnknownKey>,
    pub entries: Vec<(BuildId, SeamResult<Fate>)>,
}

/// Each entry's answer as a program reads it, the build identity beside
/// it.
fn entries_json(entries: &[(BuildId, SeamResult<Fate>)]) -> Vec<Value> {
    entries
        .iter()
        .map(|(build, answer)| {
            let mut value = answer_json(answer);
            value["build"] = json!(build);
            value
        })
        .collect()
}

impl Serialize for Pruned {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut value = json!({
            "branch": self.branch,
            "revision": self.revision,
            "keeping": self.keeping,
            "landings": self.landings,
            "entries": entries_json(&self.entries),
        });
        if !self.unknown_keys.is_empty() {
            value["unknown_keys"] = json!(self.unknown_keys);
        }
        value.serialize(serializer)
    }
}

/// Each cache entry the store holds removed once `keeping`'s days have
/// passed since its push by `ask.now`, at or after the moment its time
/// passes, but each that a passing verdict of a branch's newest landing
/// names, kept however old, as the module says; refused naming the branch
/// and the revision where the branch has not landed it, and the policy's,
/// the landing's or the store's own answer where the keeping time, the
/// newest landings and their verdicts from its source, or the listing
/// cannot be had, nothing removed and, but for the listing and each signed
/// result that a newest landing names, the store asked nothing
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
/// each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
pub fn prune(seams: &Seams, history: &History, ask: &PruneAsk) -> SeamResult<Pruned> {
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &ask.revision)?;
    let asked = AskedPolicy::of(seams, history, &landed);
    let keeping = asked.policy().cache_kept(landed.revision())?;
    let unknown_keys = asked.unknown_keys()?;
    let kept_for = u64::from(keeping.days) * DAY;
    let named = named_in(seams.landing.as_ref(), seams.store.as_ref(), &ask.branch)?;
    let store = seams.store.as_ref();
    let entries = store
        .cache_entries()?
        .into_iter()
        .map(|(build, listed)| {
            let fate = listed.and_then(|pushed| {
                let branches = named.builds(&build);
                if !branches.is_empty() {
                    return Ok(Fate::Named {
                        pushed: pushed.at,
                        branches,
                    });
                }
                if let Some(at) = pushed.at {
                    let until = at.saturating_add(kept_for);
                    if until > ask.now {
                        return Ok(Fate::Kept { pushed: at, until });
                    }
                }
                match store.remove_cache_entry(&build, &pushed.digest) {
                    Ok(()) => Ok(Fate::Removed { pushed: pushed.at }),
                    Err(SeamError::Absent(_)) => Ok(Fate::GoneAlready { pushed: pushed.at }),
                    Err(not) => Err(not),
                }
            });
            (build, fate)
        })
        .collect();
    Ok(Pruned {
        branch: ask.branch.clone(),
        revision: landed.revision().clone(),
        keeping,
        landings: named.newest(),
        unknown_keys,
        entries,
    })
}
