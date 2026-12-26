//! The build seam's profiles, and the binding of the repository's.

pub mod moon;

use std::path::Path;

use timber_seams::{Build, BuildId};

use super::projection::moon_cache::is_task_hash;
use moon::Moon;

/// The build the repository at `repository` binds
/// (the-host-binds-its-seams-in-one-file): moon, the one build profile,
/// each output's task named in its policy file.
pub fn bind(repository: &Path) -> Box<dyn Build> {
    Box::new(Moon::new(repository))
}

/// The build identity that the copy of a build's archive is named by, as
/// the merge queue names it: moon's task hash, alone or followed by `.` and
/// an ending; none for any other name.
pub fn identity_of(file: &str) -> Option<BuildId> {
    let (hash, ending) = match file.split_once('.') {
        Some((hash, ending)) => (hash, Some(ending)),
        None => (file, None),
    };
    (is_task_hash(hash) && ending != Some("")).then(|| BuildId::new(hash))
}

/// The name of the build profile [`bind`] binds, which a store's cache
/// repository is named for, so no binding names the tool
/// (the-core-names-no-outside-system).
pub fn name() -> &'static str {
    "moon"
}
