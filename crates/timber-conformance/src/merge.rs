//! git's merge as its contract: one walk over merges in a repository,
//! which every way the core merges answers as the git command does. The
//! fake answers it in the suite's own tests and the git command in the
//! command line's `end_to_end`, so a unit test can trust the fake
//! (a-fake-is-proved-by-its-seams-suite-alone).

use git2::{Oid, Repository, Signature, Time};
use timber_seams::{Revision, SeamError, TreeMerge};

use crate::fixture::Fixture;

/// A file whose first and last lines are far enough apart to merge.
fn lines(first: &str, last: &str) -> String {
    format!("{first}\n2\n3\n4\n5\n6\n{last}\n")
}

/// A commit on `parents` of the files `files` alone, on no branch.
fn commit(repo: &Repository, parents: &[&Revision], files: &[(&str, &str)]) -> Revision {
    let mut tree = repo.treebuilder(None).expect("a tree is made");
    for (name, contents) in files {
        let blob = repo.blob(contents.as_bytes()).expect("the file is held");
        tree.insert(name, blob, 0o100644)
            .expect("the file is added");
    }
    let tree = tree.write().and_then(|oid| repo.find_tree(oid));
    let parents: Vec<git2::Commit> = parents
        .iter()
        .map(|p| Oid::from_str(p.as_str()).and_then(|oid| repo.find_commit(oid)))
        .collect::<Result<_, _>>()
        .expect("each parent is held");
    let who = Signature::new("A. Uthor", "author@example.com", &Time::new(0, 0));
    let who = who.expect("a signature");
    let parents: Vec<&git2::Commit> = parents.iter().collect();
    let made = repo.commit(None, &who, &who, "a", &tree.expect("the tree"), &parents);
    Revision::new(made.expect("the commit is made").to_string())
}

/// That `merges` answers a clean merge of one file changed on both sides,
/// a conflict beside a file it merges, a merge that takes one side of
/// each file, and two histories with no revision in common as the git
/// command does.
pub fn merges_as_git(merges: &dyn TreeMerge) {
    let fixture = Fixture::new();
    let path = &fixture.repo.path;
    let repo = Repository::open(path).expect("the fixture's repository opens");
    // What a merge came to: each file of the tree but those in conflict,
    // and the paths in conflict.
    let merged = |one: &Revision, two: &Revision| match merges.merged(path, one, two) {
        Ok(merged) => {
            let tree = Oid::from_str(&merged.tree).and_then(|oid| repo.find_tree(oid));
            let tree = tree.expect("the repository holds the merged tree");
            let mut files = Vec::new();
            for entry in &tree {
                let name = entry.name().expect("a name").to_string();
                let blob = entry.to_object(&repo).expect("held").into_blob();
                let text = String::from_utf8(blob.expect("a file").content().to_vec());
                if !merged.conflicts.contains(&name) {
                    files.push((name, text.expect("text")));
                }
            }
            Some((files, merged.conflicts.into_iter().collect::<Vec<_>>()))
        }
        Err(SeamError::Unreadable(u)) => {
            assert!(u.said.is_some_and(|said| !said.is_empty()), "{}", u.what);
            None
        }
        Err(other) => panic!("a merge answered {other:?}"),
    };
    let file = |name: &str, text: &str| (name.to_string(), text.to_string());

    let start = lines("1", "7");
    let (top, bottom) = (lines("one", "7"), lines("1", "seven"));
    let base = commit(&repo, &[], &[("f", &start), ("g", "g\n")]);
    let ours = commit(&repo, &[&base], &[("f", &top), ("g", "g\n")]);
    let theirs = commit(&repo, &[&base], &[("f", &bottom), ("g", "g\n")]);
    let both = vec![file("f", &lines("one", "seven")), file("g", "g\n")];
    assert_eq!(merged(&ours, &theirs), Some((both, vec![])), "clean");

    let other = lines("uno", "7");
    let conflicting = commit(&repo, &[&base], &[("f", &other), ("g", "theirs\n")]);
    let left = vec![file("g", "theirs\n")];
    assert_eq!(
        merged(&ours, &conflicting),
        Some((left, vec!["f".to_string()])),
        "a conflict"
    );

    let aside = commit(&repo, &[&base], &[("f", &start), ("g", "theirs\n")]);
    let sides = vec![file("f", &top), file("g", "theirs\n")];
    assert_eq!(merged(&ours, &aside), Some((sides, vec![])), "one side");

    let apart = commit(&repo, &[], &[("h", "h\n")]);
    assert_eq!(merged(&ours, &apart), None, "nothing in common");
}
