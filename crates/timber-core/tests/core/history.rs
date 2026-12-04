//! The repository's history as the core reads it.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::common::{landed, Fixture, Repo};
use semver::Version;
use timber_core::{paths_hold, History, ROOT_REF};
use timber_fakes::FakeSharedHistory;
use timber_seams::{
    Branch, PushedRef, RepositoryName, Revision, Seam, SeamError, SeamResult, SharedHistory, Why,
};

#[test]
fn a_path_that_is_not_a_repository_is_unreadable_with_gits_words() {
    let fixture = Fixture::new();
    let nowhere = fixture.path("nowhere");
    fs::create_dir_all(&nowhere).unwrap();
    let Err(SeamError::Unreadable(u)) = History::open(&nowhere) else {
        panic!("a directory with no repository opened")
    };
    assert_eq!(u.source.seam, Seam::History);
    assert_eq!(u.source.profile, "git, local");
    assert!(u.what.contains(nowhere.to_str().unwrap()), "{}", u.what);
    let said = u.said.unwrap();
    assert!(said.contains("could not find repository"), "{said}");
}

#[test]
fn a_file_is_read_from_the_revision_while_the_working_tree_holds_another() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let rev = repo.commit("chore: start", &[("notes.txt", "at the revision")]);
    fs::write(repo.path.join("notes.txt"), "in the working tree").unwrap();

    let history = repo.history();
    let at = landed(&rev);
    assert_eq!(history.blob(&at, "notes.txt").unwrap(), b"at the revision");
    assert!(matches!(
        history.blob(&at, "missing.txt"),
        Err(SeamError::Absent(a)) if a.what.contains("missing.txt")
    ));
}

#[test]
fn a_commit_outside_the_paths_is_not_listed() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let first = repo.touch("feat: lib", &["crates/lib"]);
    let site = repo.touch("feat: site", &["site"]);
    let lib = repo.touch("fix: lib", &["crates/lib"]);

    let history = repo.history();
    let at = landed(&lib);
    let revisions = |since: Option<&Revision>, paths: &[&str]| {
        let paths: Vec<String> = paths.iter().map(|p| p.to_string()).collect();
        history
            .commits(&at, since, &paths)
            .unwrap()
            .into_iter()
            .map(|c| (c.revision, c.message))
            .collect::<BTreeSet<_>>()
    };
    let commit = |rev: &Revision, message: &str| (rev.clone(), format!("{message}\n"));
    assert_eq!(
        revisions(None, &["crates/lib/**"]),
        BTreeSet::from([commit(&first, "feat: lib"), commit(&lib, "fix: lib")])
    );
    assert_eq!(
        revisions(Some(&first), &["crates/lib/**"]),
        BTreeSet::from([commit(&lib, "fix: lib")])
    );
    assert_eq!(
        revisions(Some(&first), &["**"]),
        BTreeSet::from([commit(&site, "feat: site"), commit(&lib, "fix: lib")])
    );
}

#[test]
fn a_commits_message_is_read_as_written_from_the_local_history() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let rev = repo.commit("feat: a call\n\nWith a body.", &[("lib.txt", "a call")]);
    let history = repo.history();
    assert_eq!(
        history.message(&rev).unwrap(),
        "feat: a call\n\nWith a body.\n"
    );
    let listed = history
        .commits(&landed(&rev), None, &["**".into()])
        .unwrap();
    assert_eq!(history.message(&rev).unwrap(), listed[0].message);
}

#[test]
fn a_commit_the_history_does_not_hold_is_absent_naming_it() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit("chore: start", &[("a.txt", "a")]);
    let history = repo.history();
    let gone = Revision::new("4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c");
    let Err(SeamError::Absent(a)) = history.message(&gone) else {
        panic!("a commit the history does not hold was read")
    };
    assert_eq!(a.source.seam, Seam::History);
    assert!(a.what.contains(gone.as_str()), "{}", a.what);
}

#[test]
fn an_annotated_and_a_lightweight_tag_both_peel_to_their_commit() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let one = repo.touch("feat: one", &["a"]);
    let two = repo.touch("feat: two", &["a"]);
    repo.annotated("v1.0.0", &one);
    repo.tag("v1.1.0", &two);
    repo.tag("v-not-a-version", &two);
    repo.tag("lib-v9.0.0", &two);

    let tags = repo.history().tags(&landed(&two), "v").unwrap();
    let named: Vec<_> = tags
        .iter()
        .map(|t| (t.name.as_str(), t.version.clone(), t.revision.clone()))
        .collect();
    assert_eq!(
        named,
        [
            ("v1.0.0", Version::new(1, 0, 0), one),
            ("v1.1.0", Version::new(1, 1, 0), two)
        ]
    );
}

#[test]
fn a_tag_on_a_revision_the_landed_one_does_not_reach_is_not_kept() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let base = repo.touch("feat: base", &["a"]);
    repo.tag("v1.0.0", &base);
    repo.branch("side", None);
    let side = repo.touch("feat: side", &["a"]);
    repo.tag("v2.0.0", &side);
    repo.checkout("main");
    let main = repo.touch("fix: main", &["a"]);

    let tags = repo.history().tags(&landed(&main), "v").unwrap();
    assert_eq!(
        tags.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        ["v1.0.0"]
    );
}

#[test]
fn a_tag_only_the_shared_history_holds_is_read() {
    let fixture = Fixture::new();
    let shared = fixture.bare("shared.git");
    let first = fixture.clone_of(&shared, "first");
    let rev = first.touch("feat: one", &["a"]);
    first.push(&["refs/heads/main"]);
    let second = fixture.clone_of(&shared, "second");
    first.annotated("v1.0.0", &rev);
    first.push(&["refs/tags/v1.0.0"]);
    first.delete_tag("v1.0.0");
    assert_eq!(second.tag_at("v1.0.0"), None);

    let history = second.history();
    assert_eq!(
        history.remote(&Branch::new("main")).unwrap().as_deref(),
        Some("origin")
    );
    let tags = history.tags(&landed(&rev), "v").unwrap();
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].name, "v1.0.0");
    assert_eq!(tags[0].revision, rev);
}

#[test]
fn a_shared_history_that_cannot_be_reached_makes_the_tags_unreadable() {
    let fixture = Fixture::new();
    let shared = fixture.bare("shared.git");
    let clone = fixture.clone_of(&shared, "clone");
    let rev = clone.touch("feat: one", &["a"]);
    clone.push(&["refs/heads/main"]);
    fs::remove_dir_all(&shared.path).unwrap();

    let Err(SeamError::Unreadable(u)) = clone.history().tags(&landed(&rev), "v") else {
        panic!("tags read with the shared history gone")
    };
    assert_eq!(u.source.profile, "git, origin");
    let said = u.said.unwrap();
    assert!(said.contains(&shared.path.display().to_string()), "{said}");
}

#[test]
fn a_branch_with_no_remote_shares_no_history() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.touch("feat: one", &["a"]);
    assert_eq!(repo.history().remote(&Branch::new("main")).unwrap(), None);
}

#[test]
fn a_short_id_and_head_resolve_to_the_full_id() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let first = repo.commit("chore: start", &[("a", "a")]);
    let second = repo.commit("feat: more", &[("b", "b")]);
    repo.tag("v0.1.0", &first);

    let history = repo.history();
    assert_eq!(history.resolve(&second.as_str()[..7]).unwrap(), second);
    assert_eq!(history.resolve("HEAD").unwrap(), second);
    assert_eq!(history.resolve("HEAD~1").unwrap(), first);
    assert_eq!(history.resolve("v0.1.0").unwrap(), first);
    assert_eq!(history.resolve(second.as_str()).unwrap(), second);
    assert_eq!(history.head(&Branch::new("main")).unwrap(), second);
}

#[test]
fn a_name_that_is_no_commit_is_absent_with_gits_words() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit("chore: start", &[("a", "a")]);

    let history = repo.history();
    let Err(SeamError::Absent(a)) = history.resolve("no-such-thing") else {
        panic!("a name that is no commit resolved")
    };
    assert_eq!(a.source.seam, Seam::History);
    let git = git2::Repository::open(&repo.path)
        .unwrap()
        .revparse_single("no-such-thing")
        .unwrap_err();
    assert_eq!(
        a.what,
        format!("commit named no-such-thing: {}", git.message())
    );
    let tree = repo.rev_parse("HEAD^{tree}");
    assert!(matches!(history.resolve(&tree), Err(SeamError::Absent(_))));
    assert!(matches!(
        history.head(&Branch::new("elsewhere")),
        Err(SeamError::Absent(a)) if a.what == "branch elsewhere"
    ));
}

#[test]
fn two_worktrees_of_one_repository_answer_one_common_directory() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit("chore: start", &[("a", "a")]);
    let other = fixture.path("other");
    repo.worktree("other", &other);

    let here = repo.history().common_dir();
    let there = History::open(&other).unwrap().common_dir();
    assert_eq!(here, there);
    assert_eq!(here, repo.path.join(".git").canonicalize().unwrap());

    let elsewhere = fixture.repo("elsewhere");
    elsewhere.commit("chore: start", &[("a", "a")]);
    assert_ne!(elsewhere.history().common_dir(), here);
}

#[test]
fn two_worktrees_of_one_repository_answer_two_git_directories() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit("chore: start", &[("a", "a")]);
    let other = fixture.path("other");
    repo.worktree("other", &other);

    let (here, there) = (repo.history(), History::open(&other).unwrap());
    assert_ne!(here.git_dir(), there.git_dir());
    assert_eq!(here.common_dir(), there.common_dir());
    assert_eq!(
        here.git_dir(),
        repo.path.join(".git").canonicalize().unwrap()
    );
    // Where git keeps a worktree's own directory, under the common one.
    let theirs = repo.path.join(".git/worktrees/other");
    assert_eq!(there.git_dir(), theirs.canonicalize().unwrap());
    assert!(
        there.git_dir().starts_with(here.common_dir()),
        "{} is not under the common directory",
        there.git_dir().display()
    );
}

#[test]
fn a_components_paths_hold_a_path_as_git_cliffs_filter_matches_it() {
    let holds = paths_hold(&["crates/fam/**".into(), "./site/**".into(), "docs/".into()]).unwrap();
    for path in [
        "crates/fam/Cargo.toml",
        "crates/fam/src/lib.rs",
        "site/index.html",
        "docs/guide/start.md",
    ] {
        assert!(holds(path), "{path}");
    }
    for path in [
        "crates/family/Cargo.toml",
        "crates/base/Cargo.toml",
        "Cargo.toml",
    ] {
        assert!(!holds(path), "{path}");
    }
    let Err(SeamError::Unreadable(u)) = paths_hold(&["crates/[".into()]) else {
        panic!("a path that is no glob was read")
    };
    assert_eq!(u.source.seam, Seam::History);
    assert!(u.what.contains("crates/["), "{u:?}");
}

fn root(owner: &str, name: &str) -> RepositoryName {
    RepositoryName {
        owner: owner.into(),
        name: name.into(),
    }
}

/// A clone of a new shared history, its `main` pushed at one commit, and
/// that commit landed.
fn shared_clone(fixture: &Fixture) -> (Repo, Repo, Revision) {
    let shared = fixture.bare("shared.git");
    let clone = fixture.clone_of(&shared, "clone");
    let rev = clone.touch("feat: one", &["a"]);
    clone.push(&["refs/heads/main"]);
    (shared, clone, rev)
}

/// The root `repo`'s ref of the record names at its tip, as git reads it.
fn root_at_tip(repo: &Repo) -> String {
    repo.blob(&format!("{ROOT_REF}:root"))
}

/// A commit of the record naming `named` on `parent`, written into `repo`
/// by the git command as another host would, and pushed to `refs/b/root`
/// of its remote; its id.
fn written_elsewhere(repo: &Repo, named: &str, parent: Option<&str>) -> String {
    let git = git2::Repository::open(&repo.path).unwrap();
    let blob = git.blob(format!("{named}\n").as_bytes()).unwrap();
    let mut tree = git.treebuilder(None).unwrap();
    tree.insert("root", blob, 0o100644).unwrap();
    let tree = git.find_tree(tree.write().unwrap()).unwrap();
    let parents: Vec<git2::Commit> = parent
        .iter()
        .map(|p| git.find_commit(git2::Oid::from_str(p).unwrap()).unwrap())
        .collect();
    let parents: Vec<&git2::Commit> = parents.iter().collect();
    let author = crate::common::author();
    let message = format!("{named}\n");
    let commit = git
        .commit(None, &author, &author, &message, &tree, &parents)
        .unwrap()
        .to_string();
    let pushed = FakeSharedHistory.push(&repo.path, "origin", &commit, "refs/b/root", "a write");
    assert_eq!(pushed, Ok(PushedRef::Held));
    commit
}

/// A hook in `shared` that, at the first push it is handed, moves the
/// record's ref to `refs/b/root` before the push's own update, as another
/// host's write landing first would.
#[derive(Default)]
struct Racing {
    raced: std::sync::atomic::AtomicBool,
}

impl SharedHistory for Racing {
    fn list(
        &self,
        at: &Path,
        remote: &str,
        pattern: &str,
        what: &str,
    ) -> SeamResult<Vec<(String, String)>> {
        FakeSharedHistory.list(at, remote, pattern, what)
    }

    /// The first push of the record's ref finds another publisher's
    /// record, `refs/b/root`, there before it.
    fn push(
        &self,
        at: &Path,
        remote: &str,
        from: &str,
        to: &str,
        what: &str,
    ) -> SeamResult<PushedRef> {
        if to == ROOT_REF && !self.raced.swap(true, std::sync::atomic::Ordering::SeqCst) {
            let ours = git2::Repository::open(at).unwrap();
            let url = ours.find_remote(remote).unwrap().url().unwrap().to_string();
            let theirs = git2::Repository::open(url).unwrap();
            let raced = theirs.refname_to_id("refs/b/root").unwrap();
            theirs.reference(ROOT_REF, raced, true, "raced").unwrap();
        }
        FakeSharedHistory.push(at, remote, from, to, what)
    }

    fn fetch(&self, at: &Path, remote: &str, name: &str, what: &str) -> SeamResult<()> {
        FakeSharedHistory.fetch(at, remote, name, what)
    }
}

#[test]
fn the_root_record_is_empty_where_no_ref_is_held() {
    let fixture = Fixture::new();
    let (_, clone, rev) = shared_clone(&fixture);
    assert_eq!(clone.history().roots(&landed(&rev)).unwrap(), []);
    let alone = fixture.repo("alone");
    let rev = alone.touch("feat: one", &["a"]);
    assert_eq!(alone.history().roots(&landed(&rev)).unwrap(), []);
}

#[test]
fn the_root_record_holds_the_first_root_written_and_pushed() {
    let fixture = Fixture::new();
    let (shared, clone, rev) = shared_clone(&fixture);
    let history = clone.history();
    history
        .record_root(&landed(&rev), &root("acme", "app"))
        .unwrap();

    assert_eq!(history.roots(&landed(&rev)).unwrap(), [root("acme", "app")]);
    assert_eq!(root_at_tip(&shared), "acme/app");
    assert_eq!(
        shared.rev_parse(ROOT_REF),
        clone.rev_parse(ROOT_REF),
        "the copy is not where the remote is"
    );
    assert_eq!(
        shared.commit_line(ROOT_REF),
        "timber <timber@localhost>|timber <timber@localhost>|acme/app|"
    );
    let other = fixture.clone_of(&shared, "other");
    assert_eq!(
        other.history().roots(&landed(&rev)).unwrap(),
        [root("acme", "app")]
    );
}

#[test]
fn the_root_record_appends_a_second_root_after_the_first() {
    let fixture = Fixture::new();
    let (shared, clone, rev) = shared_clone(&fixture);
    let history = clone.history();
    history
        .record_root(&landed(&rev), &root("acme", "app"))
        .unwrap();
    let first = shared.rev_parse(ROOT_REF);
    history
        .record_root(&landed(&rev), &root("acme", "site"))
        .unwrap();

    assert_eq!(
        history.roots(&landed(&rev)).unwrap(),
        [root("acme", "app"), root("acme", "site")]
    );
    assert_eq!(shared.rev_parse(&format!("{ROOT_REF}^")), first);
    assert_eq!(root_at_tip(&shared), "acme/site");
}

#[test]
fn the_root_record_written_lowercases_the_root() {
    let fixture = Fixture::new();
    let (shared, clone, rev) = shared_clone(&fixture);
    let history = clone.history();
    history
        .record_root(&landed(&rev), &root("Acme", "Site"))
        .unwrap();
    assert_eq!(root_at_tip(&shared), "acme/site");
    assert_eq!(
        history.roots(&landed(&rev)).unwrap(),
        [root("acme", "site")]
    );
}

#[test]
fn the_root_record_read_again_after_a_push_refused_is_done_where_it_names_the_root() {
    let fixture = Fixture::new();
    let (shared, clone, rev) = shared_clone(&fixture);
    let theirs = written_elsewhere(&clone, "acme/site", None);
    let history = History::reaching(&clone.path, std::sync::Arc::new(Racing::default())).unwrap();
    history
        .record_root(&landed(&rev), &root("acme", "site"))
        .unwrap();
    assert_eq!(shared.rev_parse(ROOT_REF), theirs);
    assert_eq!(
        history.roots(&landed(&rev)).unwrap(),
        [root("acme", "site")]
    );
}

#[test]
fn the_root_record_refused_where_another_root_was_written_first_names_gits_words() {
    let fixture = Fixture::new();
    let (shared, clone, rev) = shared_clone(&fixture);
    let theirs = written_elsewhere(&clone, "acme/web", None);
    let history = History::reaching(&clone.path, std::sync::Arc::new(Racing::default())).unwrap();
    let Err(SeamError::Refused(r)) = history.record_root(&landed(&rev), &root("acme", "site"))
    else {
        panic!("a root written over another's was recorded")
    };
    assert_eq!(r.source.profile, "git, origin");
    assert_eq!(r.why, Why::Said);
    let said = r.said.unwrap();
    assert!(said.contains(ROOT_REF), "{said}");
    assert!(said.contains("rejected"), "{said}");
    assert_eq!(shared.rev_parse(ROOT_REF), theirs);
    assert_eq!(history.roots(&landed(&rev)).unwrap(), [root("acme", "web")]);
}

#[test]
fn the_root_record_is_unreadable_where_the_remote_holds_less_than_the_copy() {
    let fixture = Fixture::new();
    let (shared, clone, rev) = shared_clone(&fixture);
    let history = clone.history();
    history
        .record_root(&landed(&rev), &root("acme", "app"))
        .unwrap();
    let first = shared.rev_parse(ROOT_REF);
    history
        .record_root(&landed(&rev), &root("acme", "site"))
        .unwrap();
    let second = shared.rev_parse(ROOT_REF);
    shared.update_ref(ROOT_REF, &first);

    let Err(SeamError::Unreadable(u)) = history.roots(&landed(&rev)) else {
        panic!("a remote holding less than the copy was read")
    };
    assert_eq!(u.source.profile, "git, origin");
    assert!(u.what.contains(&second), "{}", u.what);
    assert!(!u.what.contains(&first), "{}", u.what);
    assert_eq!(clone.rev_parse(ROOT_REF), second, "the copy moved back");

    shared.delete_ref(ROOT_REF);
    let Err(SeamError::Unreadable(u)) = history.roots(&landed(&rev)) else {
        panic!("a remote holding none of the copy was read")
    };
    assert!(
        u.what.contains(&first) && u.what.contains(&second),
        "{}",
        u.what
    );
}

#[test]
fn the_root_record_is_unreadable_where_the_remote_cannot_be_reached() {
    let fixture = Fixture::new();
    let (shared, clone, rev) = shared_clone(&fixture);
    let history = clone.history();
    history
        .record_root(&landed(&rev), &root("acme", "app"))
        .unwrap();
    fs::remove_dir_all(&shared.path).unwrap();

    for answer in [
        history.roots(&landed(&rev)).map(|_| ()),
        history.record_root(&landed(&rev), &root("acme", "site")),
    ] {
        let Err(SeamError::Unreadable(u)) = answer else {
            panic!("the record was read with its remote gone: {answer:?}")
        };
        assert_eq!(u.source.profile, "git, origin");
        let said = u.said.unwrap();
        assert!(said.contains(&shared.path.display().to_string()), "{said}");
    }
    assert_eq!(root_at_tip(&clone), "acme/app");
}

#[test]
fn the_root_record_of_a_branch_with_no_remote_is_the_own_ref() {
    let fixture = Fixture::new();
    let repo = fixture.repo("alone");
    let rev = repo.touch("feat: one", &["a"]);
    let history = repo.history();
    history
        .record_root(&landed(&rev), &root("acme", "app"))
        .unwrap();
    history
        .record_root(&landed(&rev), &root("acme", "site"))
        .unwrap();
    assert_eq!(
        history.roots(&landed(&rev)).unwrap(),
        [root("acme", "app"), root("acme", "site")]
    );
    assert_eq!(root_at_tip(&repo), "acme/site");
    assert_eq!(repo.remotes(), Vec::<String>::new());
}
