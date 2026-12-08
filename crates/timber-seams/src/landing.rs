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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{round_trip, Signature, IN_TOTO};

    fn verdict() -> Verdict {
        Verdict {
            check: Check::new("test"),
            build: BuildId::new("b7e1"),
            outcome: Outcome::Pass,
            signer: SignerId::new("landing"),
            envelope: crate::Envelope::signed(
                IN_TOTO,
                b"{}".to_vec(),
                Signature {
                    signer: SignerId::new("landing"),
                    keyid: "SHA256:l4nd".into(),
                    sig: vec![7],
                    material: None,
                },
            ),
            found: "the landing's record of run 12".into(),
        }
    }

    fn kept() -> Read {
        Read::Kept {
            at: 1_793_000_000,
            said: "fatal: '/srv/remote.git' does not appear to be a git repository\n".into(),
        }
    }

    #[test]
    fn a_verdict_round_trips_through_json() {
        round_trip(verdict());
    }

    #[test]
    fn each_answer_round_trips_through_json_with_how_it_was_read() {
        for read in [Read::Source, kept()] {
            round_trip(IsLanded {
                landed: true,
                read: read.clone(),
            });
            round_trip(IsLanded {
                landed: false,
                read: read.clone(),
            });
            round_trip(Verdicts {
                verdicts: vec![verdict()],
                read: read.clone(),
            });
            round_trip(Verdicts {
                verdicts: vec![],
                read,
            });
        }
        let json = serde_json::to_value(IsLanded {
            landed: false,
            read: kept(),
        })
        .unwrap();
        assert_eq!(json["landed"], false, "{json}");
        assert_eq!(json["read"]["kept"]["at"], 1_793_000_000, "{json}");
        let json = serde_json::to_value(Verdicts {
            verdicts: vec![],
            read: Read::Source,
        })
        .unwrap();
        assert_eq!(json["read"], "source", "{json}");
    }
}
