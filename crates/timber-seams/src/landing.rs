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
