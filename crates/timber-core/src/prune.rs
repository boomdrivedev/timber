//! `timber prune`: a repository's cache entries, each build's and each
//! signed result, removed once the keeping time that the default branch's
//! policy gives has passed since their push, but each that a branch's newest
//! landing or a landing within the keeping time names
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
//! each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
//!
//! Prune asks in this order, and any answer but one it can act on ends it
//! with nothing removed:
//!
//! 1. The landing, whether its branch landed the revision
//!    (publish-refuses-a-revision-that-has-not-landed). Where it does not say
//!    yes, a clone that is not whole is the refusal, since what the clone
//!    lacks can be why.
//! 2. The policy, for the keeping time: at that revision where its branch is
//!    the default one, and else at the default branch's newest landing, since
//!    the store holds the entries of every branch.
//! 3. The landing, for each branch's newest landing, and then for the
//!    landings that are dated within the keeping time and name signed
//!    results; it refuses the second in a clone that is not whole. What they
//!    name is read through [`named_in`]: the verdicts of a newest landing, or
//!    the signed results that a landing names, each read from the store.
//! 4. The store, for its cache entries.
//!
//! Each entry is then answered on its own, and one never stops the next:
//!
//! - One that the store could not read is carried as answered.
//! - One that a landing names is kept however old, naming each branch whose
//!   newest landing names it, or else the newest landing that does.
//! - One whose time has not passed is kept, naming when it passes.
//! - A signed result whose time has passed is kept where a landing of the
//!   branch pruned, within the keeping time, has a line in a form that is not
//!   known here, naming that landing: the line may name the result.
//! - Any other, one with no push moment among them, since it was pushed
//!   before moments were written, is removed at the digest and the moment
//!   it was listed at. One gone by then is gone already, which another prune
//!   or the store's own retention did, and one pushed again by then stays.
//!
//! A signed result that a landing names and the store lacks is said, and
//! stops nothing: what it gave is not known, and a release of that landing is
//! refused whatever prune does. Each line that cannot be read of a landing of
//! the branch pruned, within the keeping time, is said too.
//!
//! Prune asks the landing, the policy, the history for its branch's head
//! and the store alone: no drive store, signer, projection or target, and of
//! the store its two cache operations and the reads of the named results. It
//! removes cache entries and nothing else, the store seam having no removal
//! that names another name, so anything accepted or released stays, and it
//! reads no git ref but the landing's branches and tags and writes none, so
//! the record of claimed versions
//! (the-version-is-derived-and-claimed-before-anything-is-packed) and the
//! promotion chain
//! (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved) are
//! out of its reach. It signs nothing and keeps nothing. What runs it is
//! the operator's: timber starts nothing
//! (the-core-starts-nothing-after-an-offer-or-a-landing).

use serde::{Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::{
    Branch, BuildId, Keeping, Landing, NewestLanding, Refusal, Revision, SeamError, SeamResult,
    Seams, UnknownKey, Why,
};

use crate::release::{newest_elsewhere, PRUNE};
use crate::{answer_json, named_in, AskedPolicy, History, Landed, LineUnread, LostResult};

/// What a prune is asked: the landed revision, whose policy gives the
/// keeping time where the default branch landed it, the branch that landed it,
/// and the moment it runs, in seconds since the Unix epoch, which the command
/// reads from the host's clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PruneAsk {
    pub branch: Branch,
    pub revision: Revision,
    pub now: u64,
}

/// What became of one cache entry the store listed, each moment in
/// seconds since the Unix epoch, and in its JSON text in UTC, `pushed_at`
/// and `expires_at`
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "fate", rename_all = "snake_case")]
pub enum Fate {
    /// Removed: pushed at `pushed`, or, where none, before push moments
    /// were written.
    Removed {
        #[serde(rename = "pushed_at", with = "timber_seams::utc_text::option")]
        pushed: Option<u64>,
    },
    /// Listed, and gone by the time it was removed.
    GoneAlready {
        #[serde(rename = "pushed_at", with = "timber_seams::utc_text::option")]
        pushed: Option<u64>,
    },
    /// Kept: pushed at `pushed`, its time passing at `until`.
    Kept {
        #[serde(rename = "pushed_at", with = "timber_seams::utc_text")]
        pushed: u64,
        #[serde(rename = "expires_at", with = "timber_seams::utc_text")]
        until: u64,
    },
    /// Kept however old: pushed at `pushed`, or, where none, before push
    /// moments were written, and named by the newest landing of each of
    /// `branches`; or, where no branch's newest names it, by `landing`, the
    /// newest landing within the keeping time that does
    /// (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
    Named {
        #[serde(rename = "pushed_at", with = "timber_seams::utc_text::option")]
        pushed: Option<u64>,
        branches: Vec<Branch>,
        #[serde(skip_serializing_if = "Option::is_none")]
        landing: Option<Revision>,
    },
    /// A signed result kept though its time has passed: `landing`, the newest
    /// of the branch pruned within the keeping time with a line in a form that
    /// is not known here, may name it.
    MayBeNamed {
        #[serde(rename = "pushed_at", with = "timber_seams::utc_text::option")]
        pushed: Option<u64>,
        landing: Revision,
    },
    /// Kept: its time had passed as it was listed, and it was pushed again
    /// since, at `pushed`, or, where none, with no push moment.
    PushedAgain {
        #[serde(rename = "pushed_at", with = "timber_seams::utc_text::option")]
        pushed: Option<u64>,
    },
}

/// What a prune answers: the branch, the landed revision and the default
/// branch's keeping time, each branch's newest landing it kept by, read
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
    /// Each signed result that a landing names and the store lacks, once.
    pub lost: Vec<LostResult>,
    /// Each line that cannot be read of a landing of the branch, within the
    /// keeping time.
    pub unread: Vec<LineUnread>,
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
            "lost": self.lost,
            "unread": self.unread,
        });
        if !self.unknown_keys.is_empty() {
            value["unknown_keys"] = json!(self.unknown_keys);
        }
        value.serialize(serializer)
    }
}

/// The refusal of a clone that is not whole, or `not` where `landing` gives
/// none: git shows the last commit that a shallow clone holds with no parents,
/// so a landing there reads as no landing.
fn for_what_the_clone_lacks(landing: &dyn Landing, ask: &PruneAsk, not: SeamError) -> SeamError {
    match landing.naming_since(&ask.branch, ask.now) {
        Err(lacks @ SeamError::Refused(_)) => lacks,
        _ => not,
    }
}

/// Each cache entry the store holds removed once `keeping`'s time has
/// passed since its push by `ask.now`, at or after the moment its time
/// passes, but each that a branch's newest landing or a landing within the
/// keeping time names, as the module says; refused naming the branch
/// and the revision where the branch has not landed it, and the policy's,
/// the landing's or the store's own answer where the keeping time, the
/// landings and what they name, or the listing
/// cannot be had, nothing removed and, but for the listing and each signed
/// result that a landing names, the store asked nothing
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
/// each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store).
pub fn prune(seams: &Seams, history: &History, ask: &PruneAsk) -> SeamResult<Pruned> {
    let landing = seams.landing.as_ref();
    let landed = Landed::check(landing, &ask.branch, &ask.revision)
        .map_err(|not| for_what_the_clone_lacks(landing, ask, not))?;
    // The store holds the entries of every branch, so none shortens the time
    // of another's: the default branch's policy says it.
    let default = landing.default_branch()?;
    let elsewhere = match default == ask.branch {
        true => None,
        false => Some(newest_elsewhere(landing, &default, &PRUNE, false)?),
    };
    let governing = elsewhere.as_ref().unwrap_or(&landed);
    let asked = AskedPolicy::of(seams, history, governing);
    let keeping = asked.policy().cache_kept(governing.revision())?;
    let unknown_keys = asked.unknown_keys()?;
    let kept_for = keeping.seconds;
    let since = ask.now.saturating_sub(kept_for);
    let named = named_in(landing, seams.store.as_ref(), &ask.branch, since)?;
    let store = seams.store.as_ref();
    let entries = store
        .cache_entries()?
        .into_iter()
        .map(|(build, listed)| {
            let fate = listed.and_then(|pushed| {
                let branches = named.newest.builds(&build);
                let recent = named.recent.get(&build);
                if !branches.is_empty() || recent.is_some() {
                    let landing = recent.filter(|_| branches.is_empty()).cloned();
                    return Ok(Fate::Named {
                        pushed: pushed.at,
                        branches,
                        landing,
                    });
                }
                if let Some(at) = pushed.at {
                    let until = at.saturating_add(keeping.seconds);
                    if until > ask.now {
                        return Ok(Fate::Kept { pushed: at, until });
                    }
                }
                if let Some(landing) = named.may_name(&build) {
                    return Ok(Fate::MayBeNamed {
                        pushed: pushed.at,
                        landing: landing.clone(),
                    });
                }
                match store.remove_cache_entry(&build, &pushed) {
                    Ok(()) => Ok(Fate::Removed { pushed: pushed.at }),
                    Err(SeamError::Absent(_)) => Ok(Fate::GoneAlready { pushed: pushed.at }),
                    Err(SeamError::Refused(Refusal {
                        why: Why::PushedAgain { at },
                        ..
                    })) => Ok(Fate::PushedAgain { pushed: at }),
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
        landings: named.newest.newest(),
        unknown_keys,
        entries,
        lost: named.lost,
        unread: named.unread,
    })
}
