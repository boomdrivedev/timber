//! The landing: the repository's own landing gate, read for what it
//! landed and the verdicts it recorded, each answer saying how it was
//! read: from the landing's remote, or the repository itself where no
//! remote is bound, or from the host's copy as last fetched where the
//! remote does not answer
//! (absent-refused-and-unreadable-are-three-answers,
//! a-read-of-what-timber-holds-reaches-no-signer-and-no-target).

use serde::{Deserialize, Serialize};

use crate::{Branch, BuildId, Check, Envelope, Outcome, Read, Revision, SeamResult, SignerId};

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
}

/// Whether a branch has landed a revision, and how that was read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IsLanded {
    pub landed: bool,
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
    /// Whether `branch` has landed `revision`.
    fn landed(&self, branch: &Branch, revision: &Revision) -> SeamResult<IsLanded>;

    /// Every verdict the landing recorded for `revision`, as it
    /// recorded them; empty when it recorded none, which is neither
    /// absent nor unreadable.
    fn verdicts_of(&self, revision: &Revision) -> SeamResult<Verdicts>;

    /// Each branch that the landing lands on and that the repository
    /// holds, once each and ordered by name, with the newest revision that
    /// the landing landed there. A branch it never landed on, or one the
    /// repository no longer holds, is not answered (77, 61,
    /// prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    fn newest(&self) -> SeamResult<Newest>;
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use crate::{arbitrary, round_trip};

    proptest! {
        /// Each branch's newest landing, as the landing answers it with
        /// how it was read, reads back from its JSON.
        #[test]
        fn every_newest_answer_reads_back_from_its_json(newest in arbitrary::newest()) {
            round_trip(newest);
        }
    }
}
