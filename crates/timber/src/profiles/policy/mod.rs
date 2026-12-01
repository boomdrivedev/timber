//! The policy seam's profiles, and the binding of the repository's.

pub mod file;

use std::path::Path;

use timber_seams::Policy;

use file::PolicyFile;

/// The policy the repository at `repository` binds: its policy file,
/// read at the revision asked.
pub fn bind(repository: &Path) -> Box<dyn Policy> {
    Box::new(PolicyFile::new(repository))
}
