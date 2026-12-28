//! The fake landing: the revisions each branch landed, the judging
//! revision and the signed results each landing names, the verdicts recorded for each and the
//! results recorded at each, as a test scripts them, and what it held when
//! it last answered, which it answers as last fetched once made
//! unreachable; and what it answers to an ask for a check, which it runs
//! none of.

use std::collections::BTreeMap;

use serde_json::json;
use timber_seams::{
    AskState, AskedCheck, AsksAnswered, Branch, Check, IsLanded, Landing, NamedResult, NoAsk, Read,
    Revision, Seam, SeamError, SeamResult, Source, UnreadRecord, Verdict, Verdicts, Why,
};

use crate::{Fake, NOW};

/// The fake landing's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandingOp {
    Landed,
    VerdictsOf,
    ChecksAt,
    AskChecks,
}

/// What each branch landed, each revision with the judging revision its
/// landing names, the signed results that each landing names, the verdicts
/// recorded for each revision, and apart from them the results recorded at
/// each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Held {
    landed: BTreeMap<Branch, BTreeMap<Revision, Option<Revision>>>,
    named: BTreeMap<(Branch, Revision), Vec<NamedResult>>,
    verdicts: BTreeMap<Revision, Vec<Verdict>>,
    checks: BTreeMap<Revision, Vec<Verdict>>,
    unread: BTreeMap<Revision, Vec<UnreadRecord>>,
}

impl Held {
    /// The judging revision `revision`'s landing on `branch` names, or
    /// none; `None` where the branch has not landed it.
    fn landed(&self, branch: &Branch, revision: &Revision) -> Option<Option<Revision>> {
        self.landed.get(branch)?.get(revision).cloned()
    }

    /// The signed results that `revision`'s landing on `branch` names.
    fn named(&self, branch: &Branch, revision: &Revision) -> Vec<NamedResult> {
        let landing = (branch.clone(), revision.clone());
        self.named.get(&landing).cloned().unwrap_or_default()
    }

    fn verdicts(&self, revision: &Revision) -> Vec<Verdict> {
        self.verdicts.get(revision).cloned().unwrap_or_default()
    }

    fn checks(&self, revision: &Revision) -> Vec<Verdict> {
        self.checks.get(revision).cloned().unwrap_or_default()
    }
}

/// What the landing holds; its copy, what it held when it last answered
/// and when, by the fakes' clock, [`NOW`]; the words it answers with once
/// unreachable; where it says each check asked for stands; and why it
/// refuses every ask, with its words, where it does.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LandingState {
    held: Held,
    copy: Option<(Held, u64)>,
    unreachable: Option<String>,
    asks: BTreeMap<Check, AskState>,
    refuses: Option<(NoAsk, Option<String>)>,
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

    /// The landing of `revision` on `branch` names `result`, after those it
    /// named before; asked of any other revision, or where `branch` has not
    /// landed this one, landed names none of it.
    pub fn names_result(&self, branch: &Branch, revision: &Revision, result: NamedResult) {
        let landing = (branch.clone(), revision.clone());
        let mut state = self.state();
        state.held.named.entry(landing).or_default().push(result);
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

    /// `result` recorded at `revision` itself, after those recorded before,
    /// and apart from the verdicts recorded for it.
    pub fn check(&self, revision: &Revision, result: Verdict) {
        self.state()
            .held
            .checks
            .entry(revision.clone())
            .or_default()
            .push(result);
    }

    /// `record`, one that cannot be read, among those of `revision`, whichever
    /// of its verdicts and its results are asked.
    pub fn unread(&self, revision: &Revision, record: UnreadRecord) {
        let mut state = self.state();
        let unread = state.held.unread.entry(revision.clone()).or_default();
        unread.push(record);
    }

    /// An ask for `check` is answered with `state`; for a check with none
    /// scripted, waiting with no words. It records no result, which a test
    /// scripts apart, with [`FakeLanding::check`].
    pub fn asked(&self, check: &Check, state: AskState) {
        self.state().asks.insert(check.clone(), state);
    }

    /// Every ask is refused for `because`, with `said`, the landing's own
    /// words where it has any.
    pub fn refuse_asks(&self, because: NoAsk, said: Option<&str>) {
        self.state().refuses = Some((because, said.map(Into::into)));
    }

    /// The landing's remote no longer answers, for `words`, its own:
    /// every read is answered from what the landing held when it
    /// last answered, [`Read::Kept`] with the time of that answer and the
    /// words; where it never answered, and for every ask, unreadable with
    /// them.
    pub fn unreachable(&self, words: impl Into<String>) {
        self.state().unreachable = Some(words.into());
    }
}

impl Landing for FakeLanding {
    fn landed(&self, branch: &Branch, revision: &Revision) -> SeamResult<IsLanded> {
        let given = json!({ "branch": branch, "revision": revision });
        let what = format!("branch {branch}");
        self.ask(LandingOp::Landed, given, what.clone(), |s, source| {
            let ((landed, results), read) = s.read(source, what, |h| {
                let landed = h.landed(branch, revision);
                let results = landed.as_ref().map(|_| h.named(branch, revision));
                (landed, results.unwrap_or_default())
            })?;
            Ok(IsLanded {
                landed: landed.is_some(),
                results,
                judging: landed.flatten(),
                read,
            })
        })
    }

    fn verdicts_of(&self, revision: &Revision) -> SeamResult<Verdicts> {
        let given = json!({ "revision": revision });
        let what = format!("the verdicts of {revision}");
        self.ask(LandingOp::VerdictsOf, given, what.clone(), |s, source| {
            let ((verdicts, unread), read) = s.read(source, what, |h| {
                let unread = h.unread.get(revision).cloned().unwrap_or_default();
                (h.verdicts(revision), unread)
            })?;
            Ok(Verdicts {
                verdicts,
                unread,
                read,
            })
        })
    }

    fn checks_at(&self, revision: &Revision) -> SeamResult<Verdicts> {
        let given = json!({ "revision": revision });
        let what = format!("the results at {revision}");
        self.ask(LandingOp::ChecksAt, given, what.clone(), |s, source| {
            let ((verdicts, unread), read) = s.read(source, what, |h| {
                let unread = h.unread.get(revision).cloned().unwrap_or_default();
                (h.checks(revision), unread)
            })?;
            Ok(Verdicts {
                verdicts,
                unread,
                read,
            })
        })
    }

    fn ask_checks(
        &self,
        branch: &Branch,
        revision: &Revision,
        checks: &[Check],
    ) -> SeamResult<AsksAnswered> {
        let given = json!({ "branch": branch, "revision": revision, "checks": checks });
        let what = format!("an ask for checks at {revision}");
        self.ask(LandingOp::AskChecks, given, what.clone(), |s, source| {
            if let Some(words) = &s.unreachable {
                return Err(SeamError::unreadable(source, what, Some(words.clone())));
            }
            if let Some((because, said)) = &s.refuses {
                let why = Why::NotAsked {
                    revision: revision.clone(),
                    checks: checks.to_vec(),
                    because: *because,
                };
                return Err(SeamError::refused(source, why, said.clone()));
            }
            let state = |check: &Check| AskedCheck {
                check: check.clone(),
                state: s
                    .asks
                    .get(check)
                    .cloned()
                    .unwrap_or(AskState::Waiting { why: None }),
            };
            Ok(AsksAnswered {
                by: source.clone(),
                checks: checks.iter().map(state).collect(),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::{BuildId, Check, Envelope, Outcome, Signature, SignerId, IN_TOTO};

    use super::*;

    fn passed(check: &str) -> Verdict {
        let signer = SignerId::new("forge");
        Verdict {
            check: Check::new(check),
            build: BuildId::new("b7e1"),
            outcome: Outcome::Pass,
            signer: signer.clone(),
            envelope: Envelope::signed(
                IN_TOTO,
                check.as_bytes().to_vec(),
                Signature {
                    signer,
                    keyid: String::new(),
                    sig: vec![1],
                    material: None,
                },
            ),
            found: "a test".into(),
            files: Vec::new(),
            replays: Vec::new(),
        }
    }

    /// The results recorded at a revision and the verdicts recorded for it
    /// are each answered by their own operation, each ask a call of its
    /// own; and once unreachable, the results are answered as last fetched,
    /// with the landing's words.
    #[test]
    fn results_at_a_revision_stand_apart_from_its_verdicts() {
        let landing = FakeLanding::new();
        let revision = Revision::new("4f2a9c1");
        landing.verdict(&revision, passed("lint"));
        landing.check(&revision, passed("cli:test-tools"));

        let verdicts = landing.verdicts_of(&revision).unwrap();
        assert_eq!(verdicts.verdicts, [passed("lint")]);
        let results = landing.checks_at(&revision).unwrap();
        assert_eq!(results.verdicts, [passed("cli:test-tools")]);
        assert_eq!(results.read, Read::Source);
        let ops: Vec<LandingOp> = landing.calls().into_iter().map(|c| c.op).collect();
        assert_eq!(ops, [LandingOp::VerdictsOf, LandingOp::ChecksAt]);

        landing.unreachable("no route");
        let kept = landing.checks_at(&revision).unwrap();
        assert_eq!(kept.verdicts, [passed("cli:test-tools")]);
        assert_eq!(
            kept.read,
            Read::Kept {
                at: NOW,
                said: "no route".into()
            }
        );
    }

    /// An ask answers each check as scripted, in the order asked, and
    /// waiting where none is, in one call, and leaves the results at the
    /// revision as they were; it is refused as scripted, naming each check;
    /// and once the landing is unreachable it is unreadable, never answered
    /// from the copy.
    #[test]
    fn asks_are_answered_as_scripted() {
        let landing = FakeLanding::new();
        let (main, revision) = (Branch::new("main"), Revision::new("4f1c9ae"));
        let checks = [
            Check::new("shop:load-test"),
            Check::new("shop:accessibility"),
        ];
        landing.asked(&checks[0], AskState::Running);

        let answered = landing.ask_checks(&main, &revision, &checks).unwrap();
        assert_eq!(answered.by, Source::new(Seam::Landing, "fake"));
        let states: Vec<(&Check, &AskState)> = answered
            .checks
            .iter()
            .map(|asked| (&asked.check, &asked.state))
            .collect();
        assert_eq!(
            states,
            [
                (&checks[0], &AskState::Running),
                (&checks[1], &AskState::Waiting { why: None }),
            ]
        );
        let calls = landing.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].op, LandingOp::AskChecks);
        assert_eq!(
            calls[0].given,
            json!({ "branch": "main", "revision": "4f1c9ae",
                "checks": ["shop:load-test", "shop:accessibility"] })
        );
        assert_eq!(landing.checks_at(&revision).unwrap().verdicts, []);

        landing.refuse_asks(NoAsk::Refused, Some("no task has shop:load-test"));
        let refused = landing.ask_checks(&main, &revision, &checks).unwrap_err();
        let why = Why::NotAsked {
            revision: revision.clone(),
            checks: checks.to_vec(),
            because: NoAsk::Refused,
        };
        assert_eq!(
            refused,
            SeamError::refused(
                &answered.by,
                why,
                Some("no task has shop:load-test".to_string())
            )
        );

        landing.unreachable("no route");
        match landing.ask_checks(&main, &revision, &checks) {
            Err(SeamError::Unreadable(u)) => assert_eq!(u.said.as_deref(), Some("no route")),
            other => panic!("answered {other:?}, not unreadable"),
        }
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
                results: vec![],
                read: Read::Kept {
                    at: NOW,
                    said: "connection refused".into()
                }
            }
        );
    }
}
