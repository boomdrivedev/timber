//! The address that `timber init` kept for an installation where its
//! deploy runs, which an apply compares with the policy's before it reads
//! a key, so a change of the policy alone sends no sign-in to another
//! server (a-repository-names-once-where-its-deploys-keys-are).

use crate::{Installation, SeamResult};

/// What the binding answers of the addresses kept where it runs. It is no
/// seam of the statement's: its answers name the host.
pub trait KeptAddresses {
    /// The address kept for `installation`; none where none is, and
    /// unreadable in the source's own words where it cannot be read. It
    /// reads no key and no sign-in.
    fn address(&self, installation: &Installation) -> SeamResult<Option<String>>;

    /// The variable that shows that this runs in a CI job, whichever service's:
    /// one that a service sets, or one of `sign_ins`, the names of what opens the
    /// policy's store, which a job alone holds as a variable; none on a computer.
    fn job(&self, sign_ins: &[String]) -> Option<String>;
}
