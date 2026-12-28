//! git's own merge of two revisions, as the core's history asks it of the
//! repository beside [`SharedHistory`](crate::SharedHistory): the tree git
//! makes of them, which tells what a merge changed of its own
//! (each-version-carries-the-path-of-what-caused-it). It reaches no
//! remote and is no seam: timber takes git as given. The core merges with
//! the git command, as a merge queue does, so a landing equals what it
//! answers; the fakes merge in their own process.

use std::collections::BTreeSet;
use std::path::Path;

use crate::{Revision, SeamResult};

/// What git makes of two revisions merged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergedTree {
    /// The id of the merged tree, which the repository holds after. At a
    /// path in conflict it says nothing.
    pub tree: String,
    /// Each path git could not merge.
    pub conflicts: BTreeSet<String>,
}

/// git's merge of two revisions of a repository, with no commit made and
/// no ref, index or working tree touched.
pub trait TreeMerge: Send + Sync {
    /// `first` and `second` of the repository at `repository` merged;
    /// unreadable with git's own words where git cannot merge them. A
    /// conflict is an answer.
    fn merged(
        &self,
        repository: &Path,
        first: &Revision,
        second: &Revision,
    ) -> SeamResult<MergedTree>;
}
