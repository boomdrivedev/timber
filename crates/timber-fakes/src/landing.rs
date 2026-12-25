//! The fake landing: the revisions each branch landed, in the order a
//! test lands them, the judging revision each landing names, and the
//! verdicts recorded for each, as a test scripts them, and what it held
//! when it last answered, which it answers as last fetched once made
//! unreachable.

use std::collections::BTreeMap;

use serde_json::json;
use timber_seams::{
    Branch, IsLanded, Landing, Newest, NewestLanding, Read, Revision, Seam, SeamError, SeamResult,
    Source, Verdict, Verdicts,
};

use crate::{Fake, NOW};

/// The fake landing's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandingOp {
    Landed,
    VerdictsOf,
    Newest,
}

/// What each branch landed, in the order landed, each revision with the
/// judging revision its landing names, and the verdicts recorded for each
/// revision.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Held {
    landed: BTreeMap<Branch, Vec<(Revision, Option<Revision>)>>,
    verdicts: BTreeMap<Revision, Vec<Verdict>>,
}

impl Held {
    /// The judging revision `revision`'s landing on `branch` names, or
    /// none; `None` where the branch has not landed it.
    fn landed(&self, branch: &Branch, revision: &Revision) -> Option<Option<Revision>> {
        self.landed
            .get(branch)?
            .iter()
            .rev()
            .find(|(landed, _)| landed == revision)
            .map(|(_, judging)| judging.clone())
    }

    fn verdicts(&self, revision: &Revision) -> Vec<Verdict> {
        self.verdicts.get(revision).cloned().unwrap_or_default()
    }

    /// Each branch held, by name, at the revision landed there last.
    fn newest(&self) -> Vec<NewestLanding> {
        self.landed
            .iter()
            .filter_map(|(branch, landed)| {
                landed.last().map(|(revision, _)| NewestLanding {
                    branch: branch.clone(),
                    revision: revision.clone(),
                })
            })
            .collect()
    }
}

/// What the landing holds; its copy, what it held when it last answered
/// and when, by the fakes' clock, [`NOW`]; the words it answers with
/// once unreachable; and the operation whose next answer from the remote
/// is the last, with the words it is unreachable with from then on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LandingState {
    held: Held,
    copy: Option<(Held, u64)>,
    unreachable: Option<String>,
    unreachable_after: Option<(LandingOp, String)>,
}

impl LandingState {
    /// `answer` over what the landing holds, its copy remade from it,
    /// while it answers; once unreachable, over the copy, [`Read::Kept`]
    /// with its time and the words, or unreadable with them where it
    /// never answered.
    fn read<T>(
        &mut self,
        op: LandingOp,
        source: &Source,
        what: String,
        answer: impl Fn(&Held) -> T,
    ) -> SeamResult<(T, Read)> {
        match (&self.unreachable, &self.copy) {
            (None, _) => {
                self.copy = Some((self.held.clone(), NOW));
                if let Some((_, words)) = self.unreachable_after.take_if(|(last, _)| *last == op) {
                    self.unreachable = Some(words);
                }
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

    /// `branch` has landed `revision`, after the revisions landed there
    /// before, its landing naming no judging revision.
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
            .push((revision.clone(), judging));
    }

    /// `branch` deleted from the repository: the landing forgets what it
    /// landed there, so newest no longer answers it and nothing is landed
    /// on it.
    pub fn delete(&self, branch: &Branch) {
        self.state().held.landed.remove(branch);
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

    /// The landing's remote answers the next asking of `op`, and then no
    /// longer answers, for `words`, as [`FakeLanding::unreachable`] says:
    /// a remote that fails between two reads of one act.
    pub fn unreachable_after(&self, op: LandingOp, words: impl Into<String>) {
        self.state().unreachable_after = Some((op, words.into()));
    }

    /// The landing's remote answers again: every question is answered
    /// from what the landing holds.
    pub fn reachable(&self) {
        let mut state = self.state();
        state.unreachable = None;
        state.unreachable_after = None;
    }
}

impl Landing for FakeLanding {
    fn landed(&self, branch: &Branch, revision: &Revision) -> SeamResult<IsLanded> {
        let given = json!({ "branch": branch, "revision": revision });
        let what = format!("branch {branch}");
        self.ask(LandingOp::Landed, given, what.clone(), |s, source| {
            let (landed, read) = s.read(LandingOp::Landed, source, what, |h| {
                h.landed(branch, revision)
            })?;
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
            let (verdicts, read) = s.read(LandingOp::VerdictsOf, source, what, |h| {
                h.verdicts(revision)
            })?;
            Ok(Verdicts { verdicts, read })
        })
    }

    fn newest(&self) -> SeamResult<Newest> {
        let what = "each branch's newest landing".to_string();
        self.ask(LandingOp::Newest, json!({}), what.clone(), |s, source| {
            let (landings, read) = s.read(LandingOp::Newest, source, what, Held::newest)?;
            Ok(Newest { landings, read })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A test lands `r1` and then `r2` on `main` and `r3` on `bolt/x`,
    /// then deletes `bolt/x`: newest answers `main` at `r2` alone, read
    /// from the landing itself, and the call names newest; once
    /// unreachable, it answers the same from its copy, as last fetched.
    #[test]
    fn the_fake_landing_answers_each_branchs_newest_landing() {
        let landing = FakeLanding::new();
        let (main, bolt) = (Branch::new("main"), Branch::new("bolt/x"));
        let (r1, r2, r3) = (
            Revision::new("r1"),
            Revision::new("r2"),
            Revision::new("r3"),
        );
        assert_eq!(
            landing.newest().unwrap(),
            Newest {
                landings: vec![],
                read: Read::Source
            }
        );
        landing.land(&main, &r1);
        landing.land(&main, &r2);
        landing.land(&bolt, &r3);
        landing.delete(&bolt);
        let only_main = vec![NewestLanding {
            branch: main.clone(),
            revision: r2.clone(),
        }];
        assert_eq!(
            landing.newest().unwrap(),
            Newest {
                landings: only_main.clone(),
                read: Read::Source
            }
        );
        assert!(landing.landed(&main, &r1).unwrap().landed);
        assert!(!landing.landed(&bolt, &r3).unwrap().landed);
        assert_eq!(landing.calls()[0].op, LandingOp::Newest);
        assert_eq!(landing.calls()[0].given, json!({}));
        landing.unreachable("no route to host");
        assert_eq!(
            landing.newest().unwrap(),
            Newest {
                landings: only_main,
                read: Read::Kept {
                    at: NOW,
                    said: "no route to host".into()
                }
            }
        );
    }

    /// The remote answers newest and then no longer: the verdicts are
    /// answered from the copy; once it answers again, a revision landed
    /// meanwhile is answered from the landing itself.
    #[test]
    fn the_fake_landing_cut_off_after_one_answer_and_back() {
        let landing = landed();
        landing.unreachable_after(LandingOp::Newest, "remote hung up");
        assert!(answer(&landing, "4f2a9c1").landed);
        assert_eq!(landing.newest().unwrap().read, Read::Source);
        let kept = Read::Kept {
            at: NOW,
            said: "remote hung up".into(),
        };
        let of = Revision::new("7b0e3d9");
        assert_eq!(landing.verdicts_of(&of).unwrap().read, kept);
        landing.land(&Branch::new("main"), &Revision::new("b0172a"));
        assert!(!answer(&landing, "b0172a").landed);
        landing.reachable();
        assert!(answer(&landing, "b0172a").landed);
        assert_eq!(landing.newest().unwrap().read, Read::Source);
    }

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
