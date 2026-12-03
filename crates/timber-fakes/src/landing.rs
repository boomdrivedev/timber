//! The fake landing: the revisions each branch landed and the verdicts
//! recorded for each, as a test scripts them, and what it held when it
//! last answered, which it answers as last fetched once made
//! unreachable.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;
use timber_seams::{
    Branch, IsLanded, Landing, Read, Revision, Seam, SeamError, SeamResult, Source, Verdict,
    Verdicts,
};

use crate::Fake;

/// The fake landing's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandingOp {
    Landed,
    VerdictsOf,
}

/// What each branch landed and the verdicts recorded for each revision.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Held {
    landed: BTreeMap<Branch, BTreeSet<Revision>>,
    verdicts: BTreeMap<Revision, Vec<Verdict>>,
}

impl Held {
    fn landed(&self, branch: &Branch, revision: &Revision) -> bool {
        self.landed
            .get(branch)
            .is_some_and(|l| l.contains(revision))
    }

    fn verdicts(&self, revision: &Revision) -> Vec<Verdict> {
        self.verdicts.get(revision).cloned().unwrap_or_default()
    }
}

/// What the landing holds; its copy, what it held when it last answered
/// and when, in seconds since the Unix epoch; and the words it answers
/// with once unreachable.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LandingState {
    held: Held,
    copy: Option<(Held, u64)>,
    unreachable: Option<String>,
}

impl LandingState {
    /// `answer` over what the landing holds, its copy remade from it,
    /// while it answers; once unreachable, over the copy, [`Read::Kept`]
    /// with its time and the words, or unreadable with them where it
    /// never answered.
    fn read<T>(
        &mut self,
        source: &Source,
        what: String,
        answer: impl Fn(&Held) -> T,
    ) -> SeamResult<(T, Read)> {
        match (&self.unreachable, &self.copy) {
            (None, _) => {
                self.copy = Some((self.held.clone(), now()));
                Ok((answer(&self.held), Read::Source))
            }
            (Some(words), Some((copy, at))) => Ok((
                answer(copy),
                Read::Kept {
                    at: *at,
                    said: words.clone(),
                },
            )),
            (Some(words), None) => Err(SeamError::unreadable(source, what, Some(words.clone()))),
        }
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// A landing in memory.
pub type FakeLanding = Fake<LandingState, LandingOp>;

impl Default for FakeLanding {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeLanding {
    pub fn new() -> Self {
        Fake::with(Seam::Landing, LandingState::default())
    }

    /// `branch` has landed `revision`.
    pub fn land(&self, branch: &Branch, revision: &Revision) {
        self.state()
            .held
            .landed
            .entry(branch.clone())
            .or_default()
            .insert(revision.clone());
    }

    /// `verdict` recorded for `revision`, after those recorded before.
    pub fn verdict(&self, revision: &Revision, verdict: Verdict) {
        self.state()
            .held
            .verdicts
            .entry(revision.clone())
            .or_default()
            .push(verdict);
    }

    /// The landing's remote no longer answers, for `words`, its own:
    /// every question is answered from what the landing held when it
    /// last answered, [`Read::Kept`] with the time of that answer and the
    /// words; where it never answered, unreadable with them.
    pub fn unreachable(&self, words: impl Into<String>) {
        self.state().unreachable = Some(words.into());
    }
}

impl Landing for FakeLanding {
    fn landed(&self, branch: &Branch, revision: &Revision) -> SeamResult<IsLanded> {
        let given = json!({ "branch": branch, "revision": revision });
        let what = format!("branch {branch}");
        self.ask(LandingOp::Landed, given, what.clone(), |s, source| {
            let (landed, read) = s.read(source, what, |h| h.landed(branch, revision))?;
            Ok(IsLanded { landed, read })
        })
    }

    fn verdicts_of(&self, revision: &Revision) -> SeamResult<Verdicts> {
        let given = json!({ "revision": revision });
        let what = format!("the verdicts of {revision}");
        self.ask(LandingOp::VerdictsOf, given, what.clone(), |s, source| {
            let (verdicts, read) = s.read(source, what, |h| h.verdicts(revision))?;
            Ok(Verdicts { verdicts, read })
        })
    }
}
