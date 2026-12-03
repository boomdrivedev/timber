//! The components the authors declare, each output's build task, the
//! version rule and the projection each output is packed by, as the
//! policy seam answers them at a landed revision. The core reads no file
//! for them and no checkout (the-policy-is-read-from-a-landed-revision,
//! a-version-belongs-to-a-declared-component;
//! `the-policy-seam-answers-the-repositorys-declarations`,
//! `the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).

use timber_seams::{Declarations, SeamResult, Seams};

use crate::Landed;

/// What the one component of a repository that declares none is named.
pub use timber_seams::REPOSITORY_COMPONENT as REPOSITORY;

/// The spaces of the store's names no component's tag may enter
/// (an-artifacts-name-points-at-its-versions-index).
pub use timber_seams::RESERVED;

/// What the repository declares at the landed revision, as the policy
/// seam answers it; asked only of a revision the landing has said is
/// landed, which [`Landed`] proves
/// (a-version-belongs-to-a-declared-component). The policy's absent,
/// refused or unreadable answer is the whole answer.
pub fn declared(seams: &Seams, landed: &Landed) -> SeamResult<Declarations> {
    seams.policy.declarations(landed.revision())
}
