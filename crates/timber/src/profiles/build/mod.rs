//! The build seam's profiles, and the binding of the repository's.

pub mod moon;

use std::path::Path;

use timber_seams::Build;

use moon::Moon;

/// The build the repository at `repository` binds
/// (the-host-binds-its-seams-in-one-file): moon, the one build profile,
/// each output's task named in its policy file.
pub fn bind(repository: &Path) -> Box<dyn Build> {
    Box::new(Moon::new(repository))
}

/// The name of the build profile [`bind`] binds, which a store's cache
/// repository is named for, so no binding names the tool
/// (the-core-names-no-outside-system).
pub fn name() -> &'static str {
    "moon"
}
