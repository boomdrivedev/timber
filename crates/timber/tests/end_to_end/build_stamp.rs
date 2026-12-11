//! The revision the binary stamps
//! (the-version-is-derived-from-history-after-the-landing): a build runs
//! its script again when a file the script watches is written or missing,
//! so every file a commit writes to move HEAD is one it watches, and no
//! build of a commit stamps the commit before it. Runs git, so it is in
//! the binary tier.

#[path = "../../build/revision.rs"]
mod revision;

use std::fs;
use std::path::PathBuf;

use crate::scratch::{Repo, Scratch, MAIN};

/// Each file the build watches in `repo`, and what it holds, `None` where
/// it is missing.
fn watched(repo: &Repo) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    revision::watched(&repo.path)
        .into_iter()
        .map(|path| {
            let held = fs::read(&path).ok();
            (path, held)
        })
        .collect()
}

/// Whether the build runs its script again after `before`: a file it
/// watched is missing, or holds something else now.
fn runs_again(before: &[(PathBuf, Option<Vec<u8>>)]) -> bool {
    before
        .iter()
        .any(|(path, held)| held.is_none() || fs::read(path).ok() != *held)
}

/// A commit in `repo` runs the build's script again, which stamps it.
fn a_commit_runs_the_script_again(repo: &Repo, message: &str) {
    let before = watched(repo);
    let commit = repo.commit(message);
    assert!(
        runs_again(&before),
        "the commit wrote none of the files the build watches: {before:?}"
    );
    assert_eq!(revision::head(&repo.path), Some(commit));
}

/// Each way git holds the branch HEAD names: a commit on a branch whose
/// ref is a file of its own, on one held only packed, which the build
/// watches as missing and so runs its script every time, and on a linked
/// worktree's branch.
#[test]
fn a_commit_runs_the_build_script_again_wherever_git_holds_the_branch() {
    let scratch = Scratch::new();
    a_commit_runs_the_script_again(&scratch.repo, "feat: the next commit");

    scratch.repo.git(&["pack-refs", "--all"]);
    let before = watched(&scratch.repo);
    assert!(
        before.iter().any(|(_, held)| held.is_none()),
        "the build watches no missing file: {before:?}"
    );
    a_commit_runs_the_script_again(&scratch.repo, "feat: the commit after the packing");

    let path = scratch.path().join("unit");
    scratch.repo.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "unit/the-next",
        path.to_str().unwrap(),
        MAIN,
    ]);
    a_commit_runs_the_script_again(&Repo { path }, "feat: the unit's commit");
}
