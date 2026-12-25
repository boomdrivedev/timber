//! The fake landing: the revisions each branch landed, the judging
//! revision each landing names, and the verdicts recorded for each, as a
//! test scripts them, and what it held when it
//! last answered, which it answers as last fetched once made
//! unreachable.

use std::collections::BTreeMap;

use serde_json::json;
use timber_seams::{
    Branch, IsLanded, Landing, Read, Revision, Seam, SeamError, SeamResult, Source, Verdict,
    Verdicts,
};

use crate::{Fake, NOW};

/// The fake landing's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandingOp {
    Landed,
    VerdictsOf,
}

/// What each branch landed, each revision with the judging revision its
/// landing names, and the verdicts recorded for each revision.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Held {
    landed: BTreeMap<Branch, BTreeMap<Revision, Option<Revision>>>,
    verdicts: BTreeMap<Revision, Vec<Verdict>>,
}

impl Held {
    /// The judging revision `revision`'s landing on `branch` names, or
    /// none; `None` where the branch has not landed it.
    fn landed(&self, branch: &Branch, revision: &Revision) -> Option<Option<Revision>> {
        self.landed.get(branch)?.get(revision).cloned()
    }

    fn verdicts(&self, revision: &Revision) -> Vec<Verdict> {
        self.verdicts.get(revision).cloned().unwrap_or_default()
    }
}

/// What the landing holds; its copy, what it held when it last answered
/// and when, by the fakes' clock, [`NOW`]; and the words it answers with
/// once unreachable.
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
                self.copy = Some((self.held.clone(), NOW));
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

    /// `branch` has landed `revision`, its landing naming no judging
    /// revision.
    pub fn land(&self, branch: &Branch, revision: &Revision) {
        self.landing(branch, revision, None);
    }

    /// `branch` has landed `revision`, its landing naming `judging` as the
    /// revision whose gate judged it, which a test chooses and no history
    /// is asked of (the-policy-is-read-from-a-landed-revision).
    pub fn land_judged(&self, branch: &Branch, revision: &Revision, judging: &Revision) {
        self.landing(branch, revision, Some(judging.clone()));
    }

    fn landing(&self, branch: &Branch, revision: &Revision, judging: Option<Revision>) {
        self.state()
            .held
            .landed
            .entry(branch.clone())
            .or_default()
            .insert(revision.clone(), judging);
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
            Ok(IsLanded {
                landed: landed.is_some(),
                judging: landed.flatten(),
                read,
            })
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

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(landing: &FakeLanding, revision: &str) -> IsLanded {
        landing
            .landed(&Branch::new("main"), &Revision::new(revision))
            .unwrap()
    }

    /// `7b0e3d9` landed on `main`, naming `4f2a9c1`, which `main` landed
    /// naming none.
    fn landed() -> FakeLanding {
        let landing = FakeLanding::new();
        let (main, first) = (Branch::new("main"), Revision::new("4f2a9c1"));
        landing.land(&main, &first);
        landing.land_judged(&main, &Revision::new("7b0e3d9"), &first);
        landing
    }

    #[test]
    fn a_landing_scripted_with_its_judging_revision() {
        let answer = answer(&landed(), "7b0e3d9");
        assert!(answer.landed);
        assert_eq!(answer.judging, Some(Revision::new("4f2a9c1")));
    }

    #[test]
    fn a_landing_scripted_with_none() {
        let answer = answer(&landed(), "4f2a9c1");
        assert!(answer.landed);
        assert_eq!(answer.judging, None);
    }

    #[test]
    fn the_judging_revision_as_last_fetched() {
        let landing = landed();
        answer(&landing, "7b0e3d9");
        landing.unreachable("connection refused");
        assert_eq!(
            answer(&landing, "7b0e3d9"),
            IsLanded {
                landed: true,
                judging: Some(Revision::new("4f2a9c1")),
                read: Read::Kept {
                    at: NOW,
                    said: "connection refused".into()
                }
            }
        );
    }
}
