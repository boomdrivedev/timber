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

use serde::{Deserialize, Serialize};

use crate::{
    Branch, BuildId, Check, Digest, Envelope, Outcome, Read, Revision, SeamError, SeamResult,
    SignerId, Source,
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
/// (the-policy-is-read-from-a-landed-revision). A yes names too each signed
/// result that the landing commit names, none where it names none
/// (timber-reads-each-landing-from-its-landing-commit-alone). The JSON
/// leaves `judging` and `results` out where there is none, and reads back
/// none where they are left out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IsLanded {
    pub landed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judging: Option<Revision>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub results: Vec<NamedResult>,
    pub read: Read,
}

/// A signed result as a landing commit names it: its check, the system it
/// ran on, and the digest of the whole signed result, by which alone it is
/// known.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedResult {
    pub check: Check,
    pub system: String,
    pub digest: Digest,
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
    pub read: Read,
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

    /// Every signed result recorded at `revision` itself, before or after
    /// it landed, such as a check's that was asked for once it had, each as
    /// it was recorded and by its own signer; empty when none is, which is
    /// neither absent nor unreadable. A verdict that the merge that landed
    /// the revision reached on another combination is none of them, and
    /// [`Landing::verdicts_of`] answers as it does without them, so a
    /// result recorded here never enters what a publish signs
    /// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    fn checks_at(&self, revision: &Revision) -> SeamResult<Verdicts>;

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
    use crate::arbitrary;

    proptest! {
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
            results: vec![],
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
            results: vec![],
            read: Read::Source,
        };
        let written = serde_json::to_value(&answer).unwrap();
        assert_eq!(written.get("judging"), None, "{written}");
        assert_eq!(serde_json::from_value::<IsLanded>(written).unwrap(), answer);
    }

    #[test]
    fn a_landed_answer_reads_back_with_its_results() {
        let digest = Digest::of(b"a signed result of site:release");
        let answer = IsLanded {
            landed: true,
            judging: None,
            results: vec![NamedResult {
                check: Check::new("site:release"),
                system: "darwin-arm64".into(),
                digest: digest.clone(),
            }],
            read: Read::Source,
        };
        let written = serde_json::to_value(&answer).unwrap();
        assert_eq!(
            written["results"],
            json!([{ "check": "site:release", "system": "darwin-arm64", "digest": digest }]),
            "{written}"
        );
        assert_eq!(serde_json::from_value::<IsLanded>(written).unwrap(), answer);
    }

    #[test]
    fn an_answer_without_results_reads_back_as_none() {
        let answer = IsLanded {
            landed: true,
            judging: None,
            results: vec![],
            read: Read::Source,
        };
        let written = serde_json::to_value(&answer).unwrap();
        assert_eq!(written.get("results"), None, "{written}");
        assert_eq!(serde_json::from_value::<IsLanded>(written).unwrap(), answer);
    }
}
