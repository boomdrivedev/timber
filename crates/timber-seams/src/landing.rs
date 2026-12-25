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

/// Every verdict the landing recorded for a revision, or every result
/// recorded at it, and how they were read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdicts {
    pub verdicts: Vec<Verdict>,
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

    /// Every signed result recorded at `revision` itself, before or after
    /// it landed, such as a slow check's that ran once it had, each as it
    /// was recorded and by its own signer; empty when none is, which is
    /// neither absent nor unreadable. A verdict that the merge that landed
    /// the revision reached on another combination is none of them, and
    /// [`Landing::verdicts_of`] answers as it does without them, so a
    /// result recorded here never enters what a publish signs
    /// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    fn checks_at(&self, revision: &Revision) -> SeamResult<Verdicts>;
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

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
