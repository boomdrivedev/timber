//! The landing: the repository's own landing gate, read for what it
//! landed and the verdicts it recorded, each answer saying how it was
//! read: from the landing's remote, or the repository itself where no
//! remote is bound, or from the host's copy as last fetched where the
//! remote does not answer
//! (absent-refused-and-unreadable-are-three-answers,
//! a-read-of-what-timber-holds-reaches-no-signer-and-no-target).

use serde::{Deserialize, Serialize};

use crate::{
    Branch, BuildId, Check, Digest, Envelope, Outcome, Read, Revision, SeamResult, SignerId,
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
    pub envelope: Envelope,
    pub found: String,
    /// The digest of each file that the check made, where its run pushed
    /// them to the cache: a reader takes the build's entry only at one of
    /// these. Empty where the run names none or pushed none
    /// (a-pass-names-the-digest-of-each-file-its-check-made).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<Digest>,
}

/// Whether a branch has landed a revision, and how that was read. A yes
/// names the judging revision, the one whose gate judged the landing, on
/// the landed commit's first-parent line, or none where the landed commit
/// names none; a no names none
/// (the-policy-is-read-from-a-landed-revision). The JSON leaves `judging`
/// out where it is none, and reads back none where it is left out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IsLanded {
    pub landed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judging: Option<Revision>,
    pub read: Read,
}

/// Every verdict the landing recorded for a revision, and how they were
/// read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdicts {
    pub verdicts: Vec<Verdict>,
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

/// A landing commit that names signed results: its revision, the commit's
/// date in seconds since the Unix epoch, and the results in its order, one at
/// least.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentLanding {
    pub revision: Revision,
    pub at: u64,
    pub results: Vec<LandedResult>,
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
/// verified by no one yet and name no signer: each has the empty
/// [`SignerId`], and who made it is the policy's to say
/// (a-claim-counts-only-through-a-signer-the-policy-names).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedResult {
    pub envelope: Envelope,
    pub system: String,
    pub checks: Vec<RanCheck>,
}

/// Each answer says how it was read: [`Read::Source`] from the landing's
/// remote, or from the repository itself where no remote is bound; and
/// where the remote does not answer, [`Read::Kept`] from the host's copy
/// as last fetched, with when that copy was fetched and the remote's own
/// words of why it did not answer, the two ways a chain says it was read
/// (absent-refused-and-unreadable-are-three-answers,
/// a-read-of-what-timber-holds-reaches-no-signer-and-no-target). Where
/// the copy holds nothing to answer from, the answer is unreadable with
/// the remote's words, never not landed and never an empty set.
pub trait Landing {
    /// Whether `branch` has landed `revision`; with a yes, the revision
    /// whose gate judged the landing, on the landed commit's first-parent
    /// line, or none where the commit names none, and with a no, none
    /// (the-policy-is-read-from-a-landed-revision).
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

    /// Each landing commit dated after `since`, in seconds since the Unix
    /// epoch, that a branch or a tag of the repository's remote reaches, or of
    /// the repository itself where no remote is bound, and that names signed
    /// results: once each and the newest first, empty where there is none
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    ///
    /// What a clone does not hold, a landing can still name. So this question
    /// alone is refused, saying what the clone lacks, in a shallow clone, in a
    /// partial one, and in one that lacks a branch of its remote. It answers
    /// nothing as last fetched: where the remote does not answer, it is
    /// unreadable in the remote's words
    /// (absent-refused-and-unreadable-are-three-answers).
    fn naming_since(&self, since: u64) -> SeamResult<Vec<RecentLanding>>;

    /// What the landing of `revision` says of its signed results, read from
    /// the branch's commits alone, so it says no way it was read; absent
    /// where the repository holds no such revision, and unreadable where its
    /// commit names a result in no form of the landing's, never no result
    /// (absent-refused-and-unreadable-are-three-answers).
    fn results_of(&self, revision: &Revision) -> SeamResult<LandedResults>;

    /// The signed result that `bytes` hold, with no signature verified and
    /// no signer named; unreadable, with why, where they are in no form of
    /// the landing's.
    fn read_result(&self, bytes: &[u8]) -> SeamResult<SignedResult>;

    /// The whole command that makes the files and the signed result of
    /// `check` again, for `revision` as `branch` landed it: a refusal gives
    /// it as it is run, and the core names no landing's program.
    fn again(&self, branch: &Branch, revision: &Revision, check: &Check) -> SeamResult<String>;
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
