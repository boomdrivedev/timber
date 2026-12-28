//! The executor that a claim states: which one made it, and whether it was
//! confined, in the one form that a provenance and a policy's move hold
//! (a-channels-policy-says-which-executors-it-trusts).

use serde::{Deserialize, Serialize};

use crate::SignerId;

/// The executor that made a claim, as the claim's signed body states it: the
/// name of the signer that it signs as, by which alone a policy trusts an
/// executor, and whether it was confined. The body names no host and no kind
/// of machine. It is a statement and no proof: a check tells who made a
/// claim by its signature and the policy, and counts none by this
/// (a-claim-counts-only-through-a-signer-the-policy-names). A body that
/// states none reads as an open executor's, and is written back as it was.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Executor {
    pub name: SignerId,
    pub confined: bool,
}

impl Executor {
    /// The executor that signs as `signer`, stated as not confined: the one
    /// statement that timber writes, whatever machine it runs on, and no
    /// setting changes it.
    pub fn open(signer: &SignerId) -> Executor {
        Executor {
            name: signer.clone(),
            confined: false,
        }
    }
}
