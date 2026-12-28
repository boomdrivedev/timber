//! The repository's history as the core reads it: a file at a revision,
//! the commits under a component's paths, the tags the landed revision
//! reaches, its own and the shared history's, a revision by any name,
//! the git directories of worktrees, and the record of the roots a
//! repository's store has had, written and read through its remote
//! (the-version-is-derived-and-claimed-before-anything-is-packed,
//! each-repository-keeps-its-own-root-in-the-store).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::common::{landed, Fixture, Repo};
use proptest::prelude::*;
use semver::Version;
use timber_core::{mark_ref, paths_hold, History, ROOT_REF};
use timber_fakes::{FakeSharedHistory, FakeTreeMerge};
use timber_seams::{
    Branch, ComponentName, Mark, PushedRef, RepositoryName, Revision, Seam, SeamError, SeamResult,
    SharedHistory, TreeMerge, Why,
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

/// A hook in `shared` that, at the first push of the ref `of`, moves it
/// to `refs/b/root` before the push's own update, as another host's write
/// landing first would.
struct Racing {
    of: String,
    raced: std::sync::atomic::AtomicBool,
}

impl Racing {
    fn over(of: &str) -> std::sync::Arc<Racing> {
        std::sync::Arc::new(Racing {
            of: of.into(),
            raced: Default::default(),
        })
    }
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

    /// The first push of the ref finds another publisher's record, `refs/b/root`, there before it.
    fn push(
        &self,
        at: &Path,
        remote: &str,
        from: &str,
        to: &str,
        what: &str,
    ) -> SeamResult<PushedRef> {
        if to == self.of && !self.raced.swap(true, std::sync::atomic::Ordering::SeqCst) {
            let ours = git2::Repository::open(at).unwrap();
            let url = ours.find_remote(remote).unwrap().url().unwrap().to_string();
            let theirs = git2::Repository::open(url).unwrap();
            let raced = theirs.refname_to_id("refs/b/root").unwrap();
            theirs.reference(&self.of, raced, true, "raced").unwrap();
        }
        FakeSharedHistory.push(at, remote, from, to, what)
    }

    fn fetch(&self, at: &Path, remote: &str, name: &str, what: &str) -> SeamResult<()> {
        FakeSharedHistory.fetch(at, remote, name, what)
    }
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
    let other = fixture.clone_of(&shared, "other");
    assert_eq!(
        other.history().roots(&landed(&rev)).unwrap(),
        [root("acme", "app")]
    );
}

#[test]
fn the_root_record_read_again_after_a_push_refused_is_done_where_it_names_the_root() {
    let fixture = Fixture::new();
    let (shared, clone, rev) = shared_clone(&fixture);
    let theirs = written_elsewhere(&clone, "acme/site", None);
    let history = History::reaching(&clone.path, Racing::over(ROOT_REF), merges()).unwrap();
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
    let history = History::reaching(&clone.path, Racing::over(ROOT_REF), merges()).unwrap();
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

/// A revision reaches itself and each revision it descends from, and no
/// revision on another branch or after it; a revision the history lacks
/// is absent, naming it
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[test]
fn a_revision_reaches_itself_and_each_it_descends_from() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let a = repo.commit("chore: a", &[("a.txt", "a")]);
    let b = repo.commit("chore: b", &[("b.txt", "b")]);
    repo.branch("side", Some(&a));
    let side = repo.commit("chore: side", &[("side.txt", "side")]);
    let history = repo.history();
    assert_eq!(history.reaches(&b, &b), Ok(true));
    assert_eq!(history.reaches(&b, &a), Ok(true));
    assert_eq!(history.reaches(&a, &b), Ok(false));
    assert_eq!(history.reaches(&side, &a), Ok(true));
    assert_eq!(history.reaches(&b, &side), Ok(false));
    assert_eq!(history.reaches(&side, &b), Ok(false));
    let missing = Revision::new("0000000000000000000000000000000000000001");
    for answer in [history.reaches(&missing, &a), history.reaches(&b, &missing)] {
        match answer {
            Err(SeamError::Absent(a)) => assert!(a.what.contains(missing.as_str()), "{}", a.what),
            other => panic!("a revision the history lacks answered {other:?}"),
        }
    }
}

/// The line after a revision is each revision on the later one's
/// first-parent line that reaches it, from the later one back: a merge
/// that brings in a side branch's revision is on it, and the revisions
/// before that merge are not; a revision reaches nothing after itself; a
/// revision the history lacks is absent, naming it
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[test]
fn the_line_after_a_revision_is_the_first_parent_line_that_reaches_it() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let a = repo.commit("chore: a", &[("a.txt", "a")]);
    repo.branch("side", Some(&a));
    let side = repo.commit("chore: side", &[("side.txt", "side")]);
    repo.checkout("main");
    let b = repo.commit("chore: b", &[("b.txt", "b")]);
    let merged = repo.merge("chore: merge side", &side);
    let c = repo.commit("chore: c", &[("c.txt", "c")]);
    let history = repo.history();
    assert_eq!(
        history.line_after(&c, &a),
        Ok(vec![c.clone(), merged.clone(), b])
    );
    assert_eq!(history.line_after(&c, &side), Ok(vec![c.clone(), merged]));
    assert_eq!(history.line_after(&c, &c), Ok(vec![]));
    assert_eq!(history.line_after(&a, &c), Ok(vec![]));
    let missing = Revision::new("0000000000000000000000000000000000000001");
    for answer in [
        history.line_after(&missing, &a),
        history.line_after(&c, &missing),
    ] {
        match answer {
            Err(SeamError::Absent(a)) => assert!(a.what.contains(missing.as_str()), "{}", a.what),
            other => panic!("a revision the history lacks answered {other:?}"),
        }
    }
}

fn lib() -> ComponentName {
    ComponentName::new("lib")
}

fn mark(byte: u8) -> Mark {
    Mark::of([byte; 16])
}

/// The first mark offered is the component's for good, whichever clone
/// offers another; a second component's is its own, and a repository with
/// no remote records it in itself
/// (each-version-carries-the-path-of-what-caused-it).
#[test]
fn a_mark_is_recorded_once_and_read_by_another_clone() {
    let fixture = Fixture::new();
    let (shared, clone, rev) = shared_clone(&fixture);
    let at = landed(&rev);
    assert_eq!(clone.history().mark(&at, &lib(), &mark(1)), Ok(mark(1)));
    let recorded = shared.rev_parse(&mark_ref(&lib()));
    assert_eq!(shared.blob(&format!("{recorded}:mark")), mark(1).as_str());

    let other = fixture.clone_of(&shared, "other");
    assert_eq!(other.history().mark(&at, &lib(), &mark(2)), Ok(mark(1)));
    assert_eq!(shared.rev_parse(&mark_ref(&lib())), recorded);
    let web = ComponentName::new("web");
    assert_eq!(other.history().mark(&at, &web, &mark(3)), Ok(mark(3)));

    let alone = fixture.repo("alone");
    let rev = alone.touch("feat: one", &["a"]);
    for offered in [mark(4), mark(5)] {
        let held = alone.history().mark(&landed(&rev), &lib(), &offered);
        assert_eq!(held, Ok(mark(4)));
    }
}

#[test]
fn a_mark_another_publish_recorded_first_is_the_one_used() {
    let fixture = Fixture::new();
    let (shared, clone, rev) = shared_clone(&fixture);
    let name = mark_ref(&lib());
    let other = fixture.clone_of(&shared, "other");
    other
        .history()
        .mark(&landed(&rev), &lib(), &mark(1))
        .unwrap();
    let theirs = shared.rev_parse(&name);
    shared.update_ref("refs/b/root", &theirs);
    shared.delete_ref(&name);

    let history = History::reaching(&clone.path, Racing::over(&name), merges()).unwrap();
    let used = history.mark(&landed(&rev), &lib(), &mark(2));
    assert_eq!(used, Ok(mark(1)));
    assert_eq!(shared.rev_parse(&name), theirs);
}

/// A shared history that takes no push, in words of its own.
struct TakesNone;

impl SharedHistory for TakesNone {
    fn list(
        &self,
        at: &Path,
        remote: &str,
        pattern: &str,
        what: &str,
    ) -> SeamResult<Vec<(String, String)>> {
        FakeSharedHistory.list(at, remote, pattern, what)
    }

    fn push(&self, _: &Path, _: &str, _: &str, _: &str, _: &str) -> SeamResult<PushedRef> {
        Ok(PushedRef::Rejected("this ref may not be made".into()))
    }

    fn fetch(&self, at: &Path, remote: &str, name: &str, what: &str) -> SeamResult<()> {
        FakeSharedHistory.fetch(at, remote, name, what)
    }
}

#[test]
fn a_refused_mark_answers_the_remotes_words() {
    let fixture = Fixture::new();
    let (_, clone, rev) = shared_clone(&fixture);
    let history = History::reaching(&clone.path, std::sync::Arc::new(TakesNone), merges()).unwrap();
    let Err(SeamError::Refused(r)) = history.mark(&landed(&rev), &lib(), &mark(1)) else {
        panic!("a mark the remote refused was used")
    };
    assert_eq!(r.source.profile, "git, origin");
    assert_eq!(r.said.as_deref(), Some("this ref may not be made"));
}

proptest! {
    /// Any component's name makes a ref git takes, and two names never
    /// make one (each-version-carries-the-path-of-what-caused-it).
    #[test]
    fn two_component_names_never_share_a_ref(
        one in "([a-zA-Z0-9_/. -]|\\PC){1,8}",
        other in "([a-zA-Z0-9_/. -]|\\PC){1,8}",
    ) {
        let name = |text: &str| mark_ref(&ComponentName::new(text));
        prop_assert!(git2::Reference::is_valid_name(&name(&one)), "{}", name(&one));
        prop_assert_eq!(name(&one) == name(&other), one == other);
        // A name that writes another's escape is still its own.
        prop_assert_ne!(name("a_2eb"), name("a.b"));
    }
}

fn merges() -> std::sync::Arc<dyn TreeMerge> {
    std::sync::Arc::new(FakeTreeMerge::default())
}

/// A file whose first and last lines are far enough apart to merge.
fn lines(first: &str, last: &str) -> String {
    format!("{first}\n2\n3\n4\n5\n6\n{last}\n")
}

/// `lib/f` changed at its top on `main` and on the branch `side` as
/// `side` says, `main` checked out; the revision before both, and the two.
fn two_sides(repo: &Repo, side: &str) -> (Revision, Revision, Revision) {
    let base = repo.commit("feat: base", &[("lib/f", &lines("1", "7"))]);
    repo.branch("side", None);
    let theirs = repo.commit("feat: side", &[("lib/f", side)]);
    repo.checkout("main");
    let ours = repo.commit("feat: main", &[("lib/f", &lines("one", "7"))]);
    (base, ours, theirs)
}

/// Each commit from `last` to HEAD that changed a file of `lib` of its
/// own, with those files.
fn changed(repo: &Repo, last: &Revision) -> Vec<(Revision, Vec<String>)> {
    repo.history()
        .changes_since(&landed(&repo.head()), last, &["lib/**".into()])
        .unwrap()
        .into_iter()
        .inspect(|change| assert_eq!(change.unmerged, None))
        .map(|change| (change.commit.revision, change.paths.into_iter().collect()))
        .collect()
}

fn f() -> Vec<String> {
    vec!["lib/f".to_string()]
}

#[test]
fn a_clean_merge_of_one_file_changed_on_both_sides_changes_nothing_of_its_own() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let (base, ours, theirs) = two_sides(&repo, &lines("1", "seven"));
    let tree = repo.tree_merging(&theirs, &[]);
    repo.commit_tree("chore: land side", &tree, Some(&theirs));
    assert_eq!(repo.blob("HEAD:lib/f"), lines("one", "seven").trim_end());
    let found = BTreeSet::from_iter(changed(&repo, &base));
    assert_eq!(found, BTreeSet::from([(ours, f()), (theirs, f())]));
}

#[test]
fn an_edit_inside_a_merge_is_the_merges_own() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let (_, ours, theirs) = two_sides(&repo, &lines("1", "seven"));
    let edits = [
        ("lib/new", "of the merge's own"),
        ("docs/new", "no file of lib's"),
    ];
    let tree = repo.tree_merging(&theirs, &edits);
    let merge = repo.commit_tree("chore: land side", &tree, Some(&theirs));
    assert_eq!(
        changed(&repo, &ours),
        [(theirs, f()), (merge, vec!["lib/new".to_string()])]
    );
}

#[test]
fn a_conflict_resolved_is_the_merges_own() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let (_, ours, theirs) = two_sides(&repo, &lines("uno", "7"));
    let tree = repo.tree_merging(&theirs, &[("lib/f", &lines("one, uno", "7"))]);
    let merge = repo.commit_tree("chore: merge side", &tree, Some(&theirs));
    assert_eq!(changed(&repo, &ours), [(theirs, f()), (merge, f())]);
}

/// A merge that keeps one side of a conflict holds the file as a parent
/// does, and so adds nothing.
#[test]
fn a_merge_that_takes_one_side_changes_nothing_of_its_own() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let (_, ours, theirs) = two_sides(&repo, &lines("uno", "7"));
    let tree = repo.tree_merging(&theirs, &[("lib/f", &lines("uno", "7"))]);
    repo.commit_tree("chore: merge side", &tree, Some(&theirs));
    assert_eq!(changed(&repo, &ours), [(theirs, f())]);
}

#[test]
fn a_merge_git_cannot_make_is_the_merges_own_with_its_words() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let (_, ours, theirs) = two_sides(&repo, &lines("1", "seven"));
    let tree = repo.tree_merging(&theirs, &[]);
    let merge = repo.commit_tree("chore: land side", &tree, Some(&theirs));
    let unable = std::sync::Arc::new(FakeTreeMerge::unable("no such option"));
    let shared = std::sync::Arc::new(FakeSharedHistory);
    let history = History::reaching(&repo.path, shared, unable).unwrap();
    let changes = history
        .changes_since(&landed(&merge), &ours, &["lib/**".into()])
        .unwrap();
    let last = changes.last().unwrap();
    assert_eq!((&last.commit.revision, last.paths.len()), (&merge, 1));
    let Some(SeamError::Unreadable(u)) = &last.unmerged else {
        panic!("a merge git could not make kept no answer: {last:?}")
    };
    assert_eq!(u.said.as_deref(), Some("no such option"));
}
