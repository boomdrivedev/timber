//! The components the authors declare, each output's build task, the
//! version rule and the projection each output is packed by, as the
//! policy seam answers them at a landed revision. The core reads no file
//! for them and no checkout (the-policy-is-read-from-a-landed-revision,
//! a-version-belongs-to-a-declared-component;
//! `the-policy-seam-answers-the-repositorys-declarations`,
//! `the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).

use timber_seams::{Declarations, Policy, Revision, SeamResult, Seams, UnknownKey};

use crate::{History, Landed};

/// What the one component of a repository that declares none is named.
pub use timber_seams::REPOSITORY_COMPONENT as REPOSITORY;

/// The spaces of the store's names no component's tag may enter
/// (an-artifacts-name-points-at-its-versions-index).
pub use timber_seams::RESERVED;

/// What the repository declares at the landed revision, as `policy`, the
/// one in force or an older revision's as its caller reads it, answers it;
/// asked only of a revision the landing has said is landed, which
/// [`Landed`] proves (a-version-belongs-to-a-declared-component). The
/// policy's absent, refused or unreadable answer is the whole answer.
pub fn declared(policy: &dyn Policy, landed: &Landed) -> SeamResult<Declarations> {
    policy.declarations(landed.revision())
}

/// The policy at the landed revision that a command was asked for: the one
/// in force where the revision is its branch's head in the host's history
/// or that head cannot be read, and an older revision's otherwise, which
/// reads without the keys that timber does not know and names them
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
pub struct AskedPolicy<'a> {
    policy: Box<dyn Policy + 'a>,
    revision: Revision,
    older: bool,
}

impl<'a> AskedPolicy<'a> {
    pub fn of(seams: &'a Seams, history: &History, landed: &Landed) -> AskedPolicy<'a> {
        let older = history
            .head(landed.branch())
            .is_ok_and(|head| head != *landed.revision());
        AskedPolicy {
            policy: if older {
                seams.policy.older()
            } else {
                Box::new(seams.policy.as_ref())
            },
            revision: landed.revision().clone(),
            older,
        }
    }

    pub fn policy(&self) -> &dyn Policy {
        self.policy.as_ref()
    }

    /// Whether the policy is read as an older revision's.
    pub fn is_older(&self) -> bool {
        self.older
    }

    /// Each key that the policy was read without; none for the one in
    /// force, which is unreadable for such a key.
    pub fn unknown_keys(&self) -> SeamResult<Vec<UnknownKey>> {
        if self.older {
            self.policy.unknown_keys(&self.revision)
        } else {
            Ok(Vec::new())
        }
    }
}

/// `more` added to `keys`, each key of a revision once.
pub(crate) fn also(keys: &mut Vec<UnknownKey>, more: Vec<UnknownKey>) {
    for key in more {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
}
