//! The landing: the repository's own landing gate, read for what it
//! landed and the results it recorded, and asked to run a check at a
//! revision. Each read says how it was read: from the landing's remote,
//! or the repository itself where no remote is bound, or from the host's
//! copy as last fetched where the remote does not answer
//! (absent-refused-and-unreadable-are-three-answers,
//! a-read-of-what-timber-holds-reaches-no-signer-and-no-target). An ask
//! says where each check stands and is no result: a check counts by the
//! signed result that the landing records of it, and by nothing else
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{
    utc_text, Branch, BuildId, Check, Digest, Envelope, Outcome, Read, Revision, SeamError,
    SeamResult, SignerId, Source,
};

/// A verdict as the landing recorded it: its check, the build identity
/// it was reached on, its outcome and its signer, with the signed
/// envelope as the landing made it, carried and never re-signed, and
/// where the landing found it, in the landing's own words
/// (timber-signs-only-what-its-own-party-observed).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    pub check: Check,
    pub build: BuildId,
    pub outcome: Outcome,
    pub signer: SignerId,
    #[serde(with = "crate::envelope::text")]
    pub envelope: Envelope,
    pub found: String,
    /// The digest of each file that the check made, where its run pushed
    /// them to the cache: a reader takes the build's entry only at one of
    /// these. Empty where the run names none or pushed none
    /// (a-pass-names-the-digest-of-each-file-its-check-made).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<Digest>,
    /// Each result of the revision's own that answers this pass of another
    /// commit for it, on the pass's check, key and system. Empty for a
    /// result of the revision's own. A pass of another commit counts only
    /// where one of these counts too
    /// (a-replay-counts-only-through-a-trusted-pass-for-its-key).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replays: Vec<Replay>,
}

/// A signed result that answers a check from an earlier pass, as the
/// landing recorded it: the signer under whose name it was found, its
/// envelope as it was made, and where it was found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replay {
    pub signer: SignerId,
    #[serde(with = "crate::envelope::text")]
    pub envelope: Envelope,
    pub found: String,
}

/// Whether a branch has landed a revision, and how that was read. A yes
/// names the judging revision, the one whose gate judged the landing, on
/// the landed commit's first-parent line, or none where the landed commit
/// names none; a no names none
/// (the-policy-is-read-from-a-landed-revision). The JSON
/// leaves `judging` out where there is none, and reads back none where it
/// is left out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IsLanded {
    pub landed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judging: Option<Revision>,
    pub read: Read,
}

/// Every verdict the landing recorded for a revision, or every result
/// recorded at it, and how they were read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdicts {
    pub verdicts: Vec<Verdict>,
    /// Each record that could not be read, which is none of the verdicts. A
    /// publish and a sync go on without it where a pass counts, and a publish
    /// names it where none does. Where there is no verdict, one found under
    /// that revision ([`UnreadRecord::of_revision`]) stops a publish whose
    /// policy lists a signer of results, and one found under no revision
    /// stops no build of the publish's own; a check that a channel
    /// requires is unreadable where it names the record's signer
    /// (absent-refused-and-unreadable-are-three-answers).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unread: Vec<UnreadRecord>,
    /// Why there is no verdict, where the program that made the landing is too
    /// old for its results to be read, naming the one it takes: a push is
    /// refused with it, and a sync and a publish say it. None where there is a
    /// verdict, and where the landing records none by its nature
    /// (absent-refused-and-unreadable-are-three-answers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lacking: Option<SeamError>,
    pub read: Read,
}

/// A branch that the landing lands on and that the repository holds, and
/// the newest revision that the landing landed there
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewestLanding {
    pub branch: Branch,
    pub revision: Revision,
}

/// Each branch's newest landing, once each and ordered by branch, and how
/// they were read; empty where the landing has landed nothing, which is
/// neither absent nor unreadable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Newest {
    pub landings: Vec<NewestLanding>,
    pub read: Read,
}

/// A signed result that a landing commit names: the check it is of, the
/// system it ran on, and the digest of the result's bytes, which the store
/// holds under [`result_name`](crate::result_name).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandedResult {
    pub check: Check,
    pub system: String,
    pub digest: Digest,
}

/// A landing commit that names signed results, or that has a line of them
/// that cannot be read: its revision, the commit's date in seconds since the
/// Unix epoch, or none where the commit gives none that can be read, and the
/// results in its order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentLanding {
    pub revision: Revision,
    pub at: Option<u64>,
    /// Whether the branch asked about landed it.
    pub of_branch: bool,
    pub results: Vec<LandedResult>,
    /// Each of its lines that names no result and cannot be read.
    pub unread: Vec<UnreadLine>,
}

/// A line of a landing commit that is to name a signed result and cannot be
/// read, in the landing's own words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnreadLine {
    pub line: String,
    /// Whether the line has a form that the landing does not know, as one
    /// from a newer program can: it may name a result. A line that is not so
    /// is plainly broken, and names nothing.
    pub unknown_form: bool,
}

/// What a landing says of the signed results that let it land.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LandedResults {
    /// The results that its landing commit names, in its order; empty where
    /// it says that there is none.
    Named(Vec<LandedResult>),
    /// Neither it nor any landing of the branch before it says anything of
    /// results.
    Before,
    /// It says nothing of results, and `earlier`, the newest landing before
    /// it that does, says something.
    Silent { earlier: Revision },
    /// It names results, and none of a check that was asked about.
    OfOthers,
    /// It landed in one push with entries after it, and only the last of
    /// them says what the results are: `later`, where the repository holds
    /// it.
    LaterEntry { later: Option<Revision> },
    /// What it says is in no form of the landing's, `why` naming it as an
    /// unreadable answer: never that it says nothing, and an answer apart
    /// from the landing's own failure to be read, so a reader of every
    /// branch can tell the two. `named` is what its lines that can be read
    /// name, in its order.
    Unread {
        why: SeamError,
        named: Vec<LandedResult>,
    },
}

/// A check that ran in a signed run: its build identity, its outcome, and
/// the digest of each file that it made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RanCheck {
    pub check: Check,
    pub build: BuildId,
    pub outcome: Outcome,
    pub files: Vec<Digest>,
}

/// A signed result as the landing reads its bytes: its envelope whole, the
/// system it ran on, and each check that ran in it. Its signatures are
/// verified by no one yet: who made it is the policy's to say
/// (a-claim-counts-only-through-a-signer-the-policy-names).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedResult {
    #[serde(with = "crate::envelope::text")]
    pub envelope: Envelope,
    pub system: String,
    pub checks: Vec<RanCheck>,
}

/// A signed record that could not be read, under the name of `signer`, whose
/// it is by where it was found alone, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnreadRecord {
    pub signer: SignerId,
    /// Whether the landing found it under the revision asked for, so that it
    /// could be one of that revision's verdicts; false where what was found
    /// holds nothing under any revision.
    pub of_revision: bool,
    pub why: SeamError,
}

/// Which landing took an ask for checks, and where it says each stands,
/// each check once and in the order asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AsksAnswered {
    pub by: Source,
    pub checks: Vec<AskedCheck>,
}

/// One check asked for, and where the landing says it stands. The JSON
/// gives `check`, `state` and, where the landing gave one, `why`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedCheck {
    pub check: Check,
    #[serde(flatten)]
    pub state: AskState,
}

/// Where a landing says a check that it was asked for stands, with its own
/// words of why where it gave them. It is no verdict: one that the landing
/// says passed counts only by its signed result
/// (a-claim-counts-only-through-a-signer-the-policy-names).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum AskState {
    /// The check runs now.
    Running,
    /// The check waits to run.
    Waiting {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        why: Option<String>,
    },
    /// The check ran and passed.
    Passed,
    /// The check ran and failed.
    Failed {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        why: Option<String>,
    },
}

impl AskState {
    /// The state's name, as the JSON gives it.
    pub fn name(&self) -> &'static str {
        match self {
            AskState::Running => "running",
            AskState::Waiting { .. } => "waiting",
            AskState::Passed => "passed",
            AskState::Failed { .. } => "failed",
        }
    }

    /// The landing's own words of why, where it gave them.
    pub fn why(&self) -> Option<&str> {
        match self {
            AskState::Running | AskState::Passed => None,
            AskState::Waiting { why } | AskState::Failed { why } => why.as_deref(),
        }
    }
}

/// The newest landing of a branch that this host has read from the landing's
/// remote, and the moment that proves how new it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LastRead {
    pub revision: Revision,
    pub when: ProvenAt,
}

/// The moment that a host can prove of what it read from a remote, in seconds
/// since the Unix epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProvenAt {
    /// timber read it then, so nothing newer had landed.
    Read(#[serde(with = "utc_text")] u64),
    /// Its commit is from then. git read it, and keeps no moment of that.
    Merged(#[serde(with = "utc_text")] u64),
}

/// When a branch's landing runs a check of a merge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Runs {
    /// The merge waits for it.
    Before,
    /// It runs at the merged commit, and no merge waits for it
    /// (the-policy-names-the-checks-that-run-after-each-merge).
    After,
    /// The branch's policy names no such check.
    Never,
}

/// Each read says how it was read: [`Read::Source`] from the landing's
/// remote, or from the repository itself where no remote is bound; and
/// where the remote does not answer, [`Read::Kept`] from the host's copy
/// as last fetched, with when that copy was fetched and the remote's own
/// words of why it did not answer, the two ways a chain says it was read
/// (absent-refused-and-unreadable-are-three-answers,
/// a-read-of-what-timber-holds-reaches-no-signer-and-no-target). Where
/// the copy holds nothing to answer from, the answer is unreadable with
/// the remote's words, never not landed and never an empty set.
///
/// [`Landing::ask_checks`] alone asks the landing to do something. It is
/// answered by the landing itself and never from a copy.
pub trait Landing {
    /// Whether `branch` has landed `revision`; with a yes, the revision
    /// whose gate judged the landing, on the landed commit's first-parent
    /// line, or none where the commit names none, and with a no, none
    /// (the-policy-is-read-from-a-landed-revision); and with a yes, each
    /// signed result that the commit names.
    fn landed(&self, branch: &Branch, revision: &Revision) -> SeamResult<IsLanded>;

    /// Every verdict the landing recorded for `revision`, as it
    /// recorded them; empty when it recorded none, which is neither
    /// absent nor unreadable.
    fn verdicts_of(&self, revision: &Revision) -> SeamResult<Verdicts>;

    /// Each branch that the landing lands on and that the repository
    /// holds, once each and ordered by name, with the newest revision that
    /// landed answers landed there. A branch with no such revision, or one
    /// the repository no longer holds, is not answered (77, 61,
    /// prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn newest(&self) -> SeamResult<Newest>;

    /// The newest landing of `branch` that this host has read from the
    /// landing's remote, by the landing's own copy or by git's of that remote,
    /// whichever holds the other; nothing is asked of the remote. The
    /// repository's own branch is no read of a remote, since it can hold a
    /// commit that never landed. Absent where neither copy holds the branch, and
    /// refused where neither holds the other, since which is the newer is then
    /// not known (the-policy-is-read-from-a-landed-revision).
    ///
    /// Where the remote does not answer, [`Landing::landed`] says yes too to a
    /// revision that git's copy holds and the landing's own does not, read as
    /// [`Read::Merged`].
    fn last_read(&self, branch: &Branch) -> SeamResult<LastRead>;

    /// The repository's default branch, whose policy alone governs every
    /// installation but a bolt's own (the-policy-is-read-from-a-landed-revision):
    /// as the remote names it, and `main` where the remote names none. Where the
    /// remote does not answer, it is the one that the landing read there last, or
    /// that git's copy of the remote names where the landing read none. With no
    /// remote bound it is `main` where the repository holds that branch, and
    /// otherwise the one branch that it holds. Never answered from a branch's
    /// own files, nor by which one is checked out, which can be a bolt.
    /// Unreadable in the remote's words where none of them says, and where a
    /// repository with no remote holds several branches and no `main`.
    fn default_branch(&self) -> SeamResult<Branch>;

    /// Each landing commit dated after `since`, in seconds since the Unix
    /// epoch, that a branch or a tag of the repository's remote reaches, or of
    /// the repository itself where no remote is bound, and that names signed
    /// results or has a line of them that cannot be read: once each and the
    /// newest first, empty where there is none
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed). Each
    /// says whether `branch` landed it. One whose date cannot be read is
    /// answered too, after every other and with no date, since it may be
    /// after `since`.
    ///
    /// What a clone does not hold, a landing can still name. So this question
    /// alone is refused, saying what the clone lacks, in a shallow clone, in a
    /// partial one, and in one that lacks a branch of its remote. It answers
    /// nothing as last fetched: where the remote does not answer, it is
    /// unreadable in the remote's words
    /// (absent-refused-and-unreadable-are-three-answers).
    fn naming_since(&self, branch: &Branch, since: u64) -> SeamResult<Vec<RecentLanding>>;

    /// What the landing of `revision` says of its signed results, read from
    /// the branch's commits alone, so it says no way it was read; absent
    /// where the repository holds no such revision. A commit that names a
    /// result in no form of the landing's is answered as that
    /// ([`LandedResults::Unread`]), never as one that names no result
    /// (absent-refused-and-unreadable-are-three-answers). Where `of` is
    /// given, only what it says of those checks is read, so a result of
    /// another check is neither answered nor a reason not to answer.
    fn results_of(
        &self,
        revision: &Revision,
        of: Option<&BTreeSet<Check>>,
    ) -> SeamResult<LandedResults>;

    /// The signed result that `bytes` hold, with no signature verified;
    /// unreadable, with why, where they are in no form of
    /// the landing's.
    fn read_result(&self, bytes: &[u8]) -> SeamResult<SignedResult>;

    /// The whole command that makes the files and the signed result of
    /// `check` again, for `revision` as `branch` landed it: a refusal gives
    /// it as it is run, and the core names no landing's program.
    fn again(&self, branch: &Branch, revision: &Revision, check: &Check) -> SeamResult<String>;

    /// Every signed result recorded at `revision` itself, before or after
    /// it landed, such as a check's that was asked for once it had, each as
    /// it was recorded and by its own signer; empty when none is, which is
    /// neither absent nor unreadable. A verdict that the merge that landed
    /// the revision reached on another combination is none of them, and
    /// [`Landing::verdicts_of`] answers as it does without them, so a
    /// result recorded here never enters what a publish signs
    /// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    fn checks_at(&self, revision: &Revision) -> SeamResult<Verdicts>;

    /// When a merge into `branch` runs `check`, by the landing's own policy at
    /// `judging`, the revision whose gate judged the landing of `revision`,
    /// which holds the check's task. What the policy or the task does not
    /// settle is unreadable with why, and never [`Runs::Never`]; absent where
    /// the landing has no policy of checks
    /// (absent-refused-and-unreadable-are-three-answers).
    fn runs(
        &self,
        branch: &Branch,
        judging: &Revision,
        revision: &Revision,
        check: &Check,
    ) -> SeamResult<Runs>;

    /// Each signed record that this landing could not read, once, since it
    /// was bound: unreadable naming the record and why. Such a record counts
    /// for nothing and stops neither of the two reads above, which answer
    /// every record that they could read and give those of the revision itself
    /// beside them ([`Verdicts::unread`]). A command says each to a person.
    fn passed_over(&self) -> Vec<SeamError> {
        Vec::new()
    }

    /// `checks` asked for at `revision`, a revision of `branch`, in one ask:
    /// where each stands, once each and in the order asked, answered
    /// without waiting for any of them. A check that runs or waits already
    /// is answered as it stands. The answer is no result and changes none
    /// of [`Landing::checks_at`], where a result shows once its signer
    /// recorded it.
    ///
    /// An ask that the landing does not take is refused
    /// [`Why::NotAsked`](crate::Why::NotAsked), naming the revision, each
    /// check and why, and no check was then asked for; one that could not be
    /// made, or whose answer could not be read, is unreadable and never
    /// refused (absent-refused-and-unreadable-are-three-answers,
    /// timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    fn ask_checks(
        &self,
        branch: &Branch,
        revision: &Revision,
        checks: &[Check],
    ) -> SeamResult<AsksAnswered>;
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::{arbitrary, round_trip};

    proptest! {
        /// Each branch's newest landing, as the landing answers it with
        /// how it was read, reads back from its JSON.
        #[test]
        fn every_newest_answer_reads_back_from_its_json(newest in arbitrary::newest()) {
            round_trip(newest);
        }

        /// Every answer to an ask reads back from its JSON as made, each
        /// check beside its state's name, and `why` only where the landing
        /// gave one.
        #[test]
        fn every_answer_to_an_ask_reads_back_from_its_json(
            answered in arbitrary::asks_answered(),
        ) {
            let json = serde_json::to_value(&answered).unwrap();
            for (written, asked) in json["checks"].as_array().unwrap().iter().zip(&answered.checks) {
                prop_assert_eq!(&written["check"], asked.check.as_str());
                prop_assert_eq!(&written["state"], asked.state.name());
                prop_assert_eq!(written.get("why").and_then(|w| w.as_str()), asked.state.why());
            }
            prop_assert_eq!(serde_json::from_value::<AsksAnswered>(json).unwrap(), answered);
        }
    }

    #[test]
    fn a_landed_answer_reads_back_with_its_judging_revision() {
        let answer = IsLanded {
            landed: true,
            judging: Some(Revision::new("4f2a9c1")),
            read: Read::Source,
        };
        let written = serde_json::to_value(&answer).unwrap();
        assert_eq!(written["judging"], json!("4f2a9c1"), "{written}");
        assert_eq!(serde_json::from_value::<IsLanded>(written).unwrap(), answer);
    }

    #[test]
    fn an_answer_without_judging_reads_back_as_one_that_names_none() {
        let answer = IsLanded {
            landed: true,
            judging: None,
            read: Read::Source,
        };
        let written = serde_json::to_value(&answer).unwrap();
        assert_eq!(written.get("judging"), None, "{written}");
        assert_eq!(serde_json::from_value::<IsLanded>(written).unwrap(), answer);
    }
}
