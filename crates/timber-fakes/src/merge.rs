//! git's merge of two revisions, made in the test's own process with
//! libgit2 and answering as the git command does. libgit2 finds renames
//! in another way than git, so a merge that holds one is no merge of this
//! fake's: it panics, saying so, and such a test runs git in `end_to_end`.

use std::path::Path;

use git2::{Delta, MergeOptions, Oid, Repository};
use timber_seams::{MergedTree, Revision, SeamError, SeamResult, Source, TreeMerge};

/// git's merge in process, or a git that cannot merge.
#[derive(Clone, Debug, Default)]
pub struct FakeTreeMerge {
    cannot: Option<String>,
}

impl FakeTreeMerge {
    /// A git that answers every merge unreadable in the words `said`.
    pub fn unable(said: &str) -> Self {
        FakeTreeMerge {
            cannot: Some(said.to_string()),
        }
    }
}

/// Panics where `side` renamed a file of `base`, as git would find it.
fn no_rename(repo: &Repository, base: Oid, side: Oid) -> Result<(), git2::Error> {
    let tree = |oid| repo.find_commit(oid)?.tree();
    let mut diff = repo.diff_tree_to_tree(Some(&tree(base)?), Some(&tree(side)?), None)?;
    diff.find_similar(None)?;
    if let Some(renamed) = diff.deltas().find(|d| d.status() == Delta::Renamed) {
        panic!(
            "the fake merges no rename, and {side} renames {:?} to {:?}: test this merge where git runs",
            renamed.old_file().path(),
            renamed.new_file().path()
        );
    }
    Ok(())
}

fn merge(repo: &Repository, first: &str, second: &str) -> Result<MergedTree, git2::Error> {
    let (first, second) = (Oid::from_str(first)?, Oid::from_str(second)?);
    let base = repo.merge_base(first, second)?;
    no_rename(repo, base, first)?;
    no_rename(repo, base, second)?;
    let mut index = repo.merge_commits(
        &repo.find_commit(first)?,
        &repo.find_commit(second)?,
        Some(MergeOptions::new().find_renames(false)),
    )?;
    let mut conflicts = std::collections::BTreeSet::new();
    for conflict in index.conflicts()? {
        let conflict = conflict?;
        let entry = conflict.our.or(conflict.their).or(conflict.ancestor);
        let entry = entry.expect("a conflict names a side");
        conflicts.insert(String::from_utf8_lossy(&entry.path).into_owned());
    }
    for path in &conflicts {
        index.conflict_remove(Path::new(path))?;
    }
    Ok(MergedTree {
        tree: index.write_tree_to(repo)?.to_string(),
        conflicts,
    })
}

impl TreeMerge for FakeTreeMerge {
    fn merged(
        &self,
        repository: &Path,
        first: &Revision,
        second: &Revision,
    ) -> SeamResult<MergedTree> {
        let unreadable = |said: String| {
            SeamError::unreadable(
                &Source::history("local"),
                format!("the merge of {first} and {second}"),
                Some(said),
            )
        };
        if let Some(said) = &self.cannot {
            return Err(unreadable(said.clone()));
        }
        Repository::open(repository)
            .and_then(|repo| merge(&repo, first.as_str(), second.as_str()))
            .map_err(|e| unreadable(e.message().to_string()))
    }
}
