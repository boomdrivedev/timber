//! The fake landing: the revisions each branch landed, in the order a
//! test lands them, the judging revision each landing names, the verdicts
//! recorded for each and the results recorded at each, as a test scripts
//! them, and what it held when it last answered, which it answers as last
//! fetched once made unreachable; the signed results that a test says a
//! landing names, which it reads in a form of its own, with the date that a
//! test gives the landing; and what it answers to an ask for a check, which it
//! runs none of.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;
use timber_seams::{
    canonical, AskState, AskedCheck, AsksAnswered, Branch, BuildId, Check, Digest, IsLanded,
    LandedResult, LandedResults, Landing, LastRead, Newest, NewestLanding, NoAsk, Outcome,
    ProvenAt, Read, RecentLanding, Revision, Runs, Seam, SeamError, SeamResult, SignedResult,
    Source, UnreadLine, UnreadRecord, Verdict, Verdicts, Why,
};

use crate::{Fake, NOW};

/// The fake landing's operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandingOp {
    Landed,
    VerdictsOf,
    Newest,
    LastRead,
    DefaultBranch,
    NamingSince,
    ResultsOf,
    ReadResult,
    Again,
    ChecksAt,
    Runs,
    AskChecks,
}

/// What each branch landed, in the order landed, each revision with the
/// judging revision its landing names, the verdicts recorded for each
/// revision, and apart from them the results recorded at each; and the file
/// that the run of a build pushed, where a test says so.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Held {
    landed: BTreeMap<Branch, Vec<(Revision, Option<Revision>)>>,
    verdicts: BTreeMap<Revision, Vec<Verdict>>,
    checks: BTreeMap<Revision, Vec<Verdict>>,
    unread: BTreeMap<Revision, Vec<UnreadRecord>>,
    pushed: BTreeMap<BuildId, Digest>,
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

    /// The verdicts of `revision`, each pass that names no file naming the one
    /// that its build's run pushed, where a test says that it pushed one.
    fn verdicts(&self, revision: &Revision) -> Vec<Verdict> {
        let mut verdicts = self.verdicts.get(revision).cloned().unwrap_or_default();
        for verdict in &mut verdicts {
            if verdict.outcome == Outcome::Pass && verdict.files.is_empty() {
                verdict
                    .files
                    .extend(self.pushed.get(&verdict.build).cloned());
            }
        }
        verdicts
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

    fn checks(&self, revision: &Revision) -> Vec<Verdict> {
        self.checks.get(revision).cloned().unwrap_or_default()
    }
}

/// What the landing holds; its copy, what it held when it last answered
/// and when, by the fakes' clock, [`NOW`]; the head of each branch that git
/// last read by itself, and the date of its commit; the words it answers with
/// once unreachable; the operation whose next answer from the remote
/// is the last, with the words it is unreachable with from then on, and
/// whether that answer names what the copy does not then hold; what
/// each landing says of its signed results, which is in the commit and so
/// answered whether the remote answers or not; the date of each landing that
/// a test dates, or none where it cannot be read, and the lines of each that
/// cannot be read; those that a branch or a tag reaches though their own branch
/// is deleted, and what the clone lacks where it is not whole; where it says
/// each check asked for stands, and when it says that each runs; and why it
/// refuses every ask, with its words, where it does; the default branch,
/// `main` where a test names none; and each record that it passed over.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LandingState {
    held: Held,
    copy: Option<(Held, u64)>,
    by_git: BTreeMap<Branch, (Revision, u64)>,
    unreachable: Option<String>,
    unreachable_after: Option<(LandingOp, String)>,
    lists_alone: bool,
    results: BTreeMap<Revision, LandedResults>,
    signed: BTreeMap<Digest, SignedResult>,
    dates: BTreeMap<Revision, Option<u64>>,
    unread: BTreeMap<Revision, Vec<UnreadLine>>,
    reached: BTreeSet<Revision>,
    older: BTreeSet<Revision>,
    lacks: Option<String>,
    asks: BTreeMap<Check, AskState>,
    runs: BTreeMap<Check, Runs>,
    refuses: Option<(NoAsk, Option<String>)>,
    default: Option<Branch>,
    passed_over: Vec<SeamError>,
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
                if !self.lists_alone {
                    self.copy = Some((self.held.clone(), NOW));
                }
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

    /// Whether `branch` landed `revision` at git's own copy of it, whose date
    /// is then the answer, the judging revision beside it.
    fn landed_by_git(
        &self,
        branch: &Branch,
        revision: &Revision,
    ) -> Option<(u64, Option<Revision>)> {
        let (head, at) = self.by_git.get(branch)?;
        let landed = self.held.landed.get(branch)?;
        let to = landed.iter().position(|(r, _)| r == head)?;
        let found = landed[..=to].iter().find(|(r, _)| r == revision)?;
        Some((*at, found.1.clone()))
    }

    /// The newer of the copy's newest landing of `branch` and git's own, by the
    /// order landed; a head of git's that never landed holds no other.
    fn last_read(&self, branch: &Branch, source: &Source) -> SeamResult<LastRead> {
        let copied = self.copy.as_ref().and_then(|(copy, at)| {
            let (revision, _) = copy.landed.get(branch)?.last()?;
            Some(LastRead {
                revision: revision.clone(),
                when: ProvenAt::Read(*at),
            })
        });
        let by_git = self.by_git.get(branch).map(|(revision, at)| LastRead {
            revision: revision.clone(),
            when: ProvenAt::Merged(*at),
        });
        let (copied, by_git) = match (copied, by_git) {
            (Some(copied), Some(by_git)) => (copied, by_git),
            (Some(one), None) | (None, Some(one)) => return Ok(one),
            (None, None) => {
                let what = format!("branch {branch} as last read");
                return Err(SeamError::absent(source, what));
            }
        };
        let place = |of: &LastRead| {
            let landed = self.held.landed.get(branch).into_iter().flatten();
            landed.map(|(r, _)| r).position(|r| *r == of.revision)
        };
        match (place(&copied), place(&by_git)) {
            (Some(copy), Some(git)) if git > copy => Ok(by_git),
            (Some(_), Some(_)) => Ok(copied),
            _ => Err(SeamError::refused(
                source,
                Why::Said,
                Some(format!(
                    "{} and {}: neither holds the other",
                    copied.revision, by_git.revision
                )),
            )),
        }
    }

    /// The landings dated after `since`, or with a date that cannot be read,
    /// that name results or have a line that cannot be read, and that a branch
    /// held or a test's word reaches, the newest first.
    fn naming_since(&self, branch: &Branch, since: u64) -> Vec<RecentLanding> {
        let of_branch = |revision: &Revision| {
            let mut landed = self.held.landed.get(branch).into_iter().flatten();
            landed.any(|(landed, _)| landed == revision)
        };
        let held = |revision: &Revision| {
            let mut landed = self.held.landed.values().flatten();
            landed.any(|(landed, _)| landed == revision)
        };
        let mut recent: Vec<RecentLanding> = self
            .dates
            .iter()
            .filter(|(revision, at)| {
                at.is_none_or(|at| at > since)
                    && (self.reached.contains(*revision) || held(revision))
            })
            .filter_map(|(revision, at)| {
                let results = match self.results.get(revision) {
                    Some(LandedResults::Named(results)) => results.clone(),
                    _ => Vec::new(),
                };
                let unread = self.unread.get(revision).cloned().unwrap_or_default();
                (!results.is_empty() || !unread.is_empty()).then(|| RecentLanding {
                    revision: revision.clone(),
                    at: *at,
                    of_branch: of_branch(revision),
                    results,
                    unread,
                })
            })
            .collect();
        recent.sort_by_key(|landing| Reverse(landing.at));
        recent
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

    /// The landing of `revision` names `result`, after those it named before.
    pub fn names_result(&self, revision: &Revision, result: LandedResult) {
        let mut state = self.state();
        let none = LandedResults::Named(Vec::new());
        let said = state.results.entry(revision.clone()).or_insert(none);
        match said {
            LandedResults::Named(named) => named.push(result),
            other => *other = LandedResults::Named(vec![result]),
        }
    }

    fn landing(&self, branch: &Branch, revision: &Revision, judging: Option<Revision>) {
        self.state()
            .held
            .landed
            .entry(branch.clone())
            .or_default()
            .push((revision.clone(), judging));
    }

    /// The repository's default branch is `branch`, and `main` where a test
    /// says nothing of it.
    pub fn defaults_to(&self, branch: &Branch) {
        self.state().default = Some(branch.clone());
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

    /// The run that made `build` pushed `file`: each pass of it, recorded
    /// before or after, names that file where it names none of its own.
    pub fn pushed(&self, build: &BuildId, file: &Digest) {
        let mut state = self.state();
        state.held.pushed.insert(build.clone(), file.clone());
    }

    /// `revision`'s landing says `results` of its signed results; a
    /// landing that a test says nothing of is one from before any landing
    /// said something of them.
    pub fn results(&self, revision: &Revision, results: LandedResults) {
        self.state().results.insert(revision.clone(), results);
    }

    /// `revision`'s landing commit is dated `at`, in seconds since the Unix
    /// epoch; one that a test does not date is no recent landing.
    pub fn dated(&self, revision: &Revision, at: u64) {
        self.state().dates.insert(revision.clone(), Some(at));
    }

    /// A merge queue too old for timber to read its results made `revision`'s
    /// landing, so its verdicts, where it has none, say so.
    pub fn older(&self, revision: &Revision) {
        self.state().older.insert(revision.clone());
    }

    /// `revision`'s landing commit has a date that cannot be read.
    pub fn undated(&self, revision: &Revision) {
        self.state().dates.insert(revision.clone(), None);
    }

    /// `revision`'s landing has `lines` that cannot be read, beside what
    /// [`FakeLanding::results`] has it name, as a recent landing answers it.
    pub fn unread_lines(&self, revision: &Revision, lines: Vec<UnreadLine>) {
        self.state().unread.insert(revision.clone(), lines);
    }

    /// A branch or a tag reaches `revision`, whatever becomes of the branch
    /// that landed it.
    pub fn reached(&self, revision: &Revision) {
        self.state().reached.insert(revision.clone());
    }

    /// The clone is not whole, for `lacks`, as `the clone is shallow`: the
    /// recent landings are refused with it, and no other question.
    pub fn not_whole(&self, lacks: impl Into<String>) {
        self.state().lacks = Some(lacks.into());
    }

    /// `result` in the fake's own form, as [`Landing::read_result`] reads
    /// it back.
    pub fn written(result: &SignedResult) -> Vec<u8> {
        canonical(result)
    }

    /// `result` kept by the digest of its envelope, and the envelope's own
    /// bytes, which [`Landing::read_result`] reads back as `result`: the
    /// form in which a provenance carries a signed result whole.
    pub fn signed(&self, result: &SignedResult) -> Vec<u8> {
        let bytes = result.envelope.written().to_vec();
        let mut state = self.state();
        state.signed.insert(Digest::of(&bytes), result.clone());
        bytes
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

    /// `record`, one that could not be read, is among those that the landing passed
    /// over.
    pub fn passes_over(&self, record: SeamError) {
        self.state().passed_over.push(record);
    }

    /// An ask for `check` is answered with `state`; for a check with none
    /// scripted, waiting with no words. It records no result, which a test
    /// scripts apart, with [`FakeLanding::check`].
    pub fn asked(&self, check: &Check, state: AskState) {
        self.state().asks.insert(check.clone(), state);
    }

    /// A merge runs `check` as `runs` says; one with none scripted, before it
    /// lands.
    pub fn runs_check(&self, check: &Check, runs: Runs) {
        self.state().runs.insert(check.clone(), runs);
    }

    /// Every ask is refused for `because`, with `said`, the landing's own
    /// words where it has any.
    pub fn refuse_asks(&self, because: NoAsk, said: Option<&str>) {
        self.state().refuses = Some((because, said.map(Into::into)));
    }

    /// git read `branch` from the remote by itself, as a pull does, at
    /// `revision`, whose commit is dated `at`; the landing's copy stays as it
    /// is.
    pub fn read_by_git(&self, branch: &Branch, revision: &Revision, at: u64) {
        let read = (revision.clone(), at);
        self.state().by_git.insert(branch.clone(), read);
    }

    /// The landing's remote no longer answers, for `words`, its own:
    /// every read is answered from what the landing held when it
    /// last answered, [`Read::Kept`] with the time of that answer and the
    /// words; where it never answered, and for every ask, unreadable with
    /// them.
    pub fn unreachable(&self, words: impl Into<String>) {
        self.state().unreachable = Some(words.into());
    }

    /// The landing's remote answers the next asking of `op`, and then no
    /// longer answers, for `words`, as [`FakeLanding::unreachable`] says:
    /// a remote that fails between two reads of one act.
    pub fn unreachable_after(&self, op: LandingOp, words: impl Into<String>) {
        self.state().unreachable_after = Some((op, words.into()));
    }

    /// The landing's remote names each branch's newest landing once more, and
    /// gives none of them: it no longer answers, for `words`, and the copy is
    /// what it was, as where a fetch fails after the listing.
    pub fn names_and_gives_nothing(&self, words: impl Into<String>) {
        self.unreachable_after(LandingOp::Newest, words);
        self.state().lists_alone = true;
    }

    /// The landing's remote answers again: every question is answered
    /// from what the landing holds.
    pub fn reachable(&self) {
        let mut state = self.state();
        state.unreachable = None;
        state.unreachable_after = None;
        state.lists_alone = false;
    }
}

impl Landing for FakeLanding {
    fn passed_over(&self) -> Vec<SeamError> {
        self.state().passed_over.clone()
    }

    fn landed(&self, branch: &Branch, revision: &Revision) -> SeamResult<IsLanded> {
        let given = json!({ "branch": branch, "revision": revision });
        let what = format!("branch {branch}");
        self.ask(LandingOp::Landed, given, what.clone(), |s, source| {
            let answer = s.read(LandingOp::Landed, source, what, |h| {
                h.landed(branch, revision)
            });
            let said = match &answer {
                Ok((None, Read::Kept { said, .. })) => Some(said.clone()),
                Err(_) => s.unreachable.clone(),
                Ok(_) => None,
            };
            let by_git = said.zip(s.landed_by_git(branch, revision));
            if let Some((said, (at, judging))) = by_git {
                return Ok(IsLanded {
                    landed: true,
                    judging,
                    read: Read::Merged { at, said },
                });
            }
            let (landed, read) = answer?;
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
            let older = s.older.contains(revision);
            let ((verdicts, unread), read) = s.read(LandingOp::VerdictsOf, source, what, |h| {
                let unread = h.unread.get(revision).cloned().unwrap_or_default();
                (h.verdicts(revision), unread)
            })?;
            let lacking = (verdicts.is_empty() && older).then(|| {
                let landing = revision.clone();
                SeamError::refused(source, Why::OlderSluice { landing }, None)
            });
            Ok(Verdicts {
                verdicts,
                unread,
                lacking,
                read,
            })
        })
    }

    fn newest(&self) -> SeamResult<Newest> {
        let what = "each branch's newest landing".to_string();
        self.ask(LandingOp::Newest, json!({}), what.clone(), |s, source| {
            let (landings, read) = s.read(LandingOp::Newest, source, what, Held::newest)?;
            Ok(Newest { landings, read })
        })
    }

    fn last_read(&self, branch: &Branch) -> SeamResult<LastRead> {
        let given = json!({ "branch": branch });
        let what = format!("branch {branch} as last read");
        self.ask(LandingOp::LastRead, given, what, |s, source| {
            s.last_read(branch, source)
        })
    }

    fn default_branch(&self) -> SeamResult<Branch> {
        let what = "the default branch";
        self.ask(LandingOp::DefaultBranch, json!({}), what, |s, _| {
            Ok(s.default.clone().unwrap_or_else(|| Branch::new("main")))
        })
    }

    fn naming_since(&self, branch: &Branch, since: u64) -> SeamResult<Vec<RecentLanding>> {
        let op = LandingOp::NamingSince;
        let what = "the recent landings".to_string();
        let given = json!({ "branch": branch, "since": since });
        self.ask(op, given, what.clone(), |s, source| {
            if let Some(lacks) = &s.lacks {
                return Err(SeamError::refused(source, Why::Said, Some(lacks.clone())));
            }
            if let Some(words) = &s.unreachable {
                return Err(SeamError::unreadable(source, what, Some(words.clone())));
            }
            if let Some((_, words)) = s.unreachable_after.take_if(|(last, _)| *last == op) {
                s.unreachable = Some(words);
            }
            Ok(s.naming_since(branch, since))
        })
    }

    fn results_of(
        &self,
        revision: &Revision,
        of: Option<&BTreeSet<Check>>,
    ) -> SeamResult<LandedResults> {
        let given = json!({ "revision": revision });
        let what = format!("the results of {revision}");
        self.ask(LandingOp::ResultsOf, given, what, |s, _| {
            let said = s.results.get(revision).cloned();
            Ok(match (said.unwrap_or(LandedResults::Before), of) {
                (LandedResults::Named(all), Some(of)) if !all.is_empty() => {
                    let named: Vec<_> = all.into_iter().filter(|n| of.contains(&n.check)).collect();
                    if named.is_empty() {
                        LandedResults::OfOthers
                    } else {
                        LandedResults::Named(named)
                    }
                }
                (said, _) => said,
            })
        })
    }

    /// The result as [`FakeLanding::written`] wrote it.
    fn read_result(&self, bytes: &[u8]) -> SeamResult<SignedResult> {
        let digest = Digest::of(bytes);
        let what = format!("the signed result {digest}");
        self.ask(
            LandingOp::ReadResult,
            json!({ "digest": digest }),
            what.clone(),
            |s, source| {
                if let Some(signed) = s.signed.get(&digest) {
                    return Ok(signed.clone());
                }
                serde_json::from_slice(bytes)
                    .map_err(|e| SeamError::unreadable(source, what, Some(e.to_string())))
            },
        )
    }

    fn again(&self, branch: &Branch, revision: &Revision, check: &Check) -> SeamResult<String> {
        let given = json!({ "branch": branch, "revision": revision, "check": check });
        let what = format!("the command for {check}");
        self.ask(LandingOp::Again, given, what, |_, _| {
            Ok(format!("fake again {branch} {revision} {check}"))
        })
    }

    fn checks_at(&self, revision: &Revision) -> SeamResult<Verdicts> {
        let given = json!({ "revision": revision });
        let what = format!("the results at {revision}");
        self.ask(LandingOp::ChecksAt, given, what.clone(), |s, source| {
            let ((verdicts, unread), read) = s.read(LandingOp::ChecksAt, source, what, |h| {
                let unread = h.unread.get(revision).cloned().unwrap_or_default();
                (h.checks(revision), unread)
            })?;
            Ok(Verdicts {
                verdicts,
                unread,
                lacking: None,
                read,
            })
        })
    }

    fn runs(
        &self,
        branch: &Branch,
        judging: &Revision,
        revision: &Revision,
        check: &Check,
    ) -> SeamResult<Runs> {
        let given = json!({
            "branch": branch, "judging": judging, "revision": revision, "check": check,
        });
        let what = format!("when a merge runs {check}");
        self.ask(LandingOp::Runs, given, what, |s, _| {
            Ok(s.runs.get(check).copied().unwrap_or(Runs::Before))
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
    use super::*;
    use timber_seams::{BuildId, Envelope, Outcome, Signature, SignerId, IN_TOTO};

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

    #[test]
    fn a_result_that_a_test_sets_is_answered_read_and_made_again() {
        let landing = FakeLanding::new();
        let (at, check) = (Revision::new("4f2a9c1"), Check::new("app:build"));
        let result = SignedResult {
            envelope: Envelope::signed(
                IN_TOTO,
                b"a run".to_vec(),
                Signature {
                    signer: SignerId::new("box"),
                    keyid: "b0x".into(),
                    sig: vec![1],
                    material: None,
                },
            ),
            system: "linux-x64".into(),
            checks: vec![],
        };
        let bytes = FakeLanding::written(&result);
        let named = LandedResults::Named(vec![LandedResult {
            check: check.clone(),
            system: "linux-x64".into(),
            digest: Digest::of(&bytes),
        }]);
        landing.results(&at, named.clone());
        assert_eq!(landing.results_of(&at, None), Ok(named));

        assert_eq!(landing.read_result(&bytes), Ok(result));
        assert!(matches!(
            landing.read_result(b"not a result"),
            Err(SeamError::Unreadable(_))
        ));
        assert_eq!(
            landing.again(&Branch::new("bolt/x"), &at, &check),
            Ok("fake again bolt/x 4f2a9c1 app:build".into())
        );
        let asked: Vec<LandingOp> = landing.calls().iter().map(|c| c.op).collect();
        assert_eq!(
            asked,
            [
                LandingOp::ResultsOf,
                LandingOp::ReadResult,
                LandingOp::ReadResult,
                LandingOp::Again
            ]
        );
    }

    /// One result of `app:build`, as a landing names it.
    fn one_result() -> Vec<LandedResult> {
        vec![LandedResult {
            check: Check::new("app:build"),
            system: "linux-x64".into(),
            digest: Digest::of(b"a result"),
        }]
    }

    /// `r1` landed on `bolt/x` naming a result, at the date 100.
    fn dated() -> (FakeLanding, RecentLanding) {
        let landing = FakeLanding::new();
        let revision = Revision::new("r1");
        landing.land(&Branch::new("bolt/x"), &revision);
        landing.results(&revision, LandedResults::Named(one_result()));
        landing.dated(&revision, 100);
        let results = one_result();
        let recent = RecentLanding {
            revision,
            at: Some(100),
            of_branch: true,
            results,
            unread: vec![],
        };
        (landing, recent)
    }

    /// A branch that is deleted has no landings of its own, so the landing is
    /// answered as another branch's, which stops no prune.
    #[test]
    fn a_dated_landing_of_a_deleted_branch_is_recent_while_it_is_reached() {
        let (landing, recent) = dated();
        let recent = RecentLanding {
            of_branch: false,
            ..recent
        };
        landing.delete(&Branch::new("bolt/x"));
        assert_eq!(landing.naming_since(&Branch::new("bolt/x"), 99), Ok(vec![]));
        landing.reached(&recent.revision);
        assert_eq!(
            landing.naming_since(&Branch::new("bolt/x"), 99),
            Ok(vec![recent])
        );
        assert_eq!(
            landing.naming_since(&Branch::new("bolt/x"), 100),
            Ok(vec![])
        );
        assert_eq!(landing.calls()[0].op, LandingOp::NamingSince);
        assert_eq!(
            landing.calls()[0].given,
            json!({ "branch": "bolt/x", "since": 99 })
        );
    }

    #[test]
    fn the_recent_landings_are_newest_first_and_name_results() {
        let (landing, first) = dated();
        let land = |revision: &str, at: u64, results: Option<Vec<LandedResult>>| {
            let revision = Revision::new(revision);
            landing.land(&Branch::new("main"), &revision);
            landing.dated(&revision, at);
            if let Some(results) = results {
                landing.results(&revision, LandedResults::Named(results));
            }
        };
        land("r0", 101, Some(one_result()));
        land("none", 102, Some(vec![]));
        land("silent", 103, None);
        let recent = landing.naming_since(&Branch::new("bolt/x"), 0).unwrap();
        let second = RecentLanding {
            revision: Revision::new("r0"),
            at: Some(101),
            of_branch: false,
            ..first.clone()
        };
        assert_eq!(recent, [second, first]);
    }

    #[test]
    fn a_landing_with_no_date_or_an_unread_line_is_answered_as_a_test_sets_it() {
        let (landing, dated) = dated();
        let main = Branch::new("main");
        let [undated, unread] = ["r1", "r2"].map(Revision::new);
        landing.undated(&undated);
        landing.land(&main, &unread);
        landing.dated(&unread, 101);
        let lines = vec![UnreadLine {
            line: "another".into(),
            unknown_form: true,
        }];
        landing.unread_lines(&unread, lines.clone());
        assert_eq!(
            landing.naming_since(&main, 100),
            Ok(vec![
                RecentLanding {
                    revision: unread,
                    at: Some(101),
                    of_branch: true,
                    results: vec![],
                    unread: lines,
                },
                RecentLanding {
                    at: None,
                    of_branch: false,
                    ..dated
                },
            ])
        );
    }

    #[test]
    fn a_clone_that_is_not_whole_refuses_the_recent_landings_alone() {
        let (landing, _) = dated();
        let before = landing.newest();
        landing.not_whole("the clone is shallow");
        let Err(SeamError::Refused(refused)) = landing.naming_since(&Branch::new("bolt/x"), 0)
        else {
            panic!("a shallow clone answered its recent landings")
        };
        assert_eq!(refused.said.as_deref(), Some("the clone is shallow"));
        assert_eq!(landing.newest(), before);
    }

    #[test]
    fn a_silent_remote_answers_no_recent_landing_as_last_fetched() {
        let (landing, recent) = dated();
        landing.unreachable_after(LandingOp::NamingSince, "remote hung up");
        assert_eq!(
            landing.naming_since(&Branch::new("bolt/x"), 0),
            Ok(vec![recent])
        );
        let Err(SeamError::Unreadable(unread)) = landing.naming_since(&Branch::new("bolt/x"), 0)
        else {
            panic!("a silent remote answered its recent landings")
        };
        assert_eq!(unread.said.as_deref(), Some("remote hung up"));
    }

    #[test]
    fn a_landing_that_a_test_sets_no_result_for_is_from_before_any() {
        let landing = landed();
        assert_eq!(
            landing.results_of(&Revision::new("7b0e3d9"), None),
            Ok(LandedResults::Before)
        );
    }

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
                read: Read::Kept {
                    at: NOW,
                    said: "connection refused".into()
                }
            }
        );
    }
}
