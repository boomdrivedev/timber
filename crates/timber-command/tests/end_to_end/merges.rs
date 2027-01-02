//! Merges made by the git command, with the shell's git: it answers the
//! suite's walk as the fake does, so the core's tests can trust the fake
//! (a-fake-is-proved-by-its-seams-suite-alone), and it follows a rename,
//! which the fake refuses, so a landing that carries one is told here
//! (each-version-carries-the-path-of-what-caused-it).

use std::fs;

use timber_conformance::merge::merges_as_git;
use timber_core::{GitCommand, History, Landed};
use timber_fakes::FakeLanding;
use timber_seams::{Branch, Revision};

use crate::scratch::git;

#[test]
fn the_git_command_merges_as_the_suite_says() {
    merges_as_git(&GitCommand::default());
}

/// A branch renames a file that its base changed meanwhile, and is landed
/// as a merge queue lands it: the file under its new name is as neither
/// parent holds it, and as git merges it, so the landing is no change.
#[test]
fn a_landing_that_carries_a_rename_changes_nothing_of_its_own() {
    let dir = tempfile::TempDir::new().unwrap();
    let repo = dir.path();
    let git = |args: &[&str]| git(repo, args).trim().to_string();
    let written = |first: &str| format!("{first}\n2\n3\n4\n5\n6\n7\n");
    let committed = |message: &str| {
        git(&["add", "--all"]);
        git(&["commit", "-q", "-m", message]);
        Revision::new(git(&["rev-parse", "HEAD"]))
    };
    git(&["init", "-q", "-b", "main"]);
    fs::write(repo.join("before"), written("1")).unwrap();
    let start = committed("feat: start");
    git(&["checkout", "-q", "-b", "side"]);
    git(&["mv", "before", "after"]);
    let renamed = committed("refactor: rename");
    git(&["checkout", "-q", "main"]);
    fs::write(repo.join("before"), written("one")).unwrap();
    let edited = committed("fix: edit");
    let tree = git(&["merge-tree", "--write-tree", "main", "side"]);
    let landing = Revision::new(git(&[
        "commit-tree",
        &tree,
        "-p",
        "main",
        "-p",
        "side",
        "-m",
        "chore: land side",
    ]));
    assert_eq!(
        git(&["show", &format!("{landing}:after")]),
        written("one").trim()
    );

    let (landings, main) = (FakeLanding::new(), Branch::new("main"));
    landings.land(&main, &landing);
    let landed = Landed::check(&landings, &main, &landing).unwrap();
    let changes = History::open(repo)
        .unwrap()
        .changes_since(&landed, &start, &["**".into()])
        .unwrap();
    let mut found: Vec<&Revision> = changes.iter().map(|c| &c.commit.revision).collect();
    let mut expected = vec![&renamed, &edited];
    found.sort();
    expected.sort();
    assert_eq!(found, expected);
}
