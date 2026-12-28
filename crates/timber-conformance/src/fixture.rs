//! The git fixture the core's groups run over: a bare repository standing
//! for the history every publisher shares and a clone of it, in a
//! temporary directory, made with libgit2 in the process, so a test that
//! makes one starts no program
//! (logic-is-tested-as-units-and-few-tests-run-the-binary), under a fixed
//! author, committer and date, so the same steps give the same revisions
//! on every run.

use std::fs;
use std::path::{Path, PathBuf};

use git2::{IndexAddOption, Oid, Repository, RepositoryInitOptions, Signature, Time};
use tempfile::TempDir;
use timber_seams::Revision;

/// The policy file's path, the policy file profile's, which a fixture
/// commits where a group reads git history; the core reads it never.
pub const POLICY_FILE: &str = ".config/timber.toml";

/// Who writes every commit, and when.
pub const AUTHOR: &str = "A. Uthor";
pub const EMAIL: &str = "author@example.com";
pub const DATE: &str = "2026-01-01T00:00:00+00:00";

/// [`DATE`] in seconds since the Unix epoch.
const SECONDS: i64 = 1_767_225_600;

/// The branch every repository of the fixture lands on.
pub const MAIN: &str = "main";

/// One repository of the fixture: the shared history, or a clone of it
/// with a working tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repo {
    pub path: PathBuf,
}

impl Repo {
    fn open(&self) -> Repository {
        Repository::open(&self.path).expect("the fixture's repository opens")
    }

    /// No git command a profile runs in this repository leaves a process
    /// behind. A commit, a fetch, and the receive-pack a push runs here
    /// each start `git maintenance run --auto --detach`, which holds
    /// `objects/maintenance.lock` after the command has returned and
    /// removes it later, so a snapshot's walk could list the lock and
    /// find it gone. The setting is in the repository's own config, so a
    /// push's receive-pack, which runs with none of the pusher's `-c`,
    /// and a fixture made from a snapshot keep it.
    fn quiet(&self) {
        self.set("maintenance.auto", "false");
    }

    fn set(&self, name: &str, value: &str) {
        self.open()
            .config()
            .and_then(|mut config| config.set_str(name, value))
            .expect("the repository's config is writable");
    }

    /// A commit with `message` writing each of `files`, and its revision.
    pub fn commit(&self, files: &[(&str, &str)], message: &str) -> Revision {
        let repo = self.open();
        let mut index = repo.index().expect("the clone has an index");
        for (file, contents) in files {
            self.write(file, contents);
            index
                .add_all([*file], IndexAddOption::DEFAULT, None)
                .expect("the file is added");
        }
        index.write().expect("the index is written");
        let tree = repo
            .find_tree(index.write_tree().expect("the tree is written"))
            .expect("the tree is held");
        let who = Signature::new(AUTHOR, EMAIL, &Time::new(SECONDS, 0)).expect("a signature");
        let parent = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
        let parents: Vec<&git2::Commit> = parent.iter().collect();
        let message = git2::message_prettify(message, None).expect("a message");
        let oid = repo
            .commit(Some("HEAD"), &who, &who, &message, &tree, &parents)
            .expect("the commit is made");
        Revision::new(oid.to_string())
    }

    /// A commit on the head with `message` that changes no file and that no
    /// branch names, and its revision.
    pub fn commit_unnamed(&self, message: &str) -> Revision {
        let repo = self.open();
        let head = repo
            .head()
            .and_then(|h| h.peel_to_commit())
            .expect("the repository has a head");
        let tree = head.tree().expect("the head has a tree");
        let who = Signature::new(AUTHOR, EMAIL, &Time::new(SECONDS, 0)).expect("a signature");
        let oid = repo
            .commit(None, &who, &who, message, &tree, &[&head])
            .expect("the commit is made");
        Revision::new(oid.to_string())
    }

    /// `main` and every tag pushed to the shared history, in one push.
    pub fn push(&self) {
        let repo = self.open();
        let mut refs = vec![format!("refs/heads/{MAIN}")];
        refs.extend(self.tags().iter().map(|tag| format!("refs/tags/{tag}")));
        push(&repo, &refs);
    }

    /// The reference `name` alone pushed to the shared history.
    pub fn push_ref(&self, name: &str) {
        push(&self.open(), &[name.to_string()]);
    }

    /// `contents` written at `file` in the working tree, and nothing
    /// committed.
    pub fn write(&self, file: &str, contents: &str) {
        let at = self.path.join(file);
        fs::create_dir_all(at.parent().expect("a file is under the tree"))
            .expect("the tree is writable");
        fs::write(&at, contents).expect("the tree is writable");
    }

    /// The policy file committed with `text`, and its revision.
    pub fn policy_file(&self, text: &str) -> Revision {
        self.commit(&[(POLICY_FILE, text)], "chore: the policy")
    }

    /// A lightweight tag `name` at `at`, in this repository alone.
    pub fn tag(&self, name: &str, at: &Revision) {
        let oid = Oid::from_str(at.as_str()).expect("a revision");
        self.open()
            .reference(&format!("refs/tags/{name}"), oid, false, "tag")
            .expect("the tag is made");
    }

    /// An annotated tag `name` at `at`, its message its name, in this
    /// repository alone.
    pub fn annotated(&self, name: &str, at: &Revision) {
        let repo = self.open();
        let target = repo
            .find_object(Oid::from_str(at.as_str()).expect("a revision"), None)
            .expect("the revision is held");
        let who = Signature::new(AUTHOR, EMAIL, &Time::new(SECONDS, 0)).expect("a signature");
        let message = git2::message_prettify(name, None).expect("a message");
        repo.tag(name, &target, &who, &message, false)
            .expect("the tag is made");
    }

    pub fn head(&self) -> Revision {
        self.at("HEAD").expect("the repository has a head")
    }

    /// The commit `reference` names here, or none.
    pub fn at(&self, reference: &str) -> Option<Revision> {
        let repo = self.open();
        let commit = repo
            .revparse_single(reference)
            .ok()?
            .peel_to_commit()
            .ok()?;
        Some(Revision::new(commit.id().to_string()))
    }

    /// Whether this repository holds the commit `at`.
    pub fn holds(&self, at: &Revision) -> bool {
        let repo = self.open();
        let held = Oid::from_str(at.as_str()).and_then(|oid| repo.find_commit(oid).map(|_| ()));
        held.is_ok()
    }

    /// Every tag this repository holds, by name.
    pub fn tags(&self) -> Vec<String> {
        let names = self.open().tag_names(None).expect("the tags are listed");
        let mut tags: Vec<String> = names
            .iter()
            .filter_map(|name| name.ok().flatten().map(str::to_string))
            .collect();
        tags.sort();
        tags
    }

    /// The revision the tag `name` names here, or none.
    pub fn tag_at(&self, name: &str) -> Option<Revision> {
        self.at(&format!("refs/tags/{name}"))
    }

    /// The URL of this clone's remote `origin`.
    pub fn origin(&self) -> String {
        let repo = self.open();
        let remote = repo.find_remote("origin").expect("the clone has origin");
        remote.url().expect("origin has a URL").to_string()
    }

    /// Each path of the working tree that differs from the head or is
    /// untracked, as `git status` would list it; ignored ones left out.
    pub fn changes(&self) -> Vec<String> {
        let repo = self.open();
        let mut options = git2::StatusOptions::new();
        options.include_untracked(true).include_ignored(false);
        let statuses = repo
            .statuses(Some(&mut options))
            .expect("the status is read");
        statuses
            .iter()
            .filter_map(|entry| entry.path().ok().map(str::to_string))
            .collect()
    }
}

/// `refs` pushed from `repo` to its remote `origin`, each to the same
/// name; panics with libgit2's words where the shared history refuses one.
fn push(repo: &Repository, refs: &[String]) {
    let mut remote = repo.find_remote("origin").expect("the clone has origin");
    let refused = std::cell::RefCell::new(Vec::new());
    let mut callbacks = git2::RemoteCallbacks::new();
    callbacks.push_update_reference(|name, status| {
        if let Some(why) = status {
            refused.borrow_mut().push(format!("{name}: {why}"));
        }
        Ok(())
    });
    let mut options = git2::PushOptions::new();
    options.remote_callbacks(callbacks);
    let specs: Vec<String> = refs.iter().map(|r| format!("{r}:{r}")).collect();
    remote
        .push(&specs, Some(&mut options))
        .expect("the shared history takes the push");
    let refused = refused.borrow();
    assert!(refused.is_empty(), "the push was refused: {refused:?}");
}

/// A shared history and a clone of it, in a directory of their own that
/// is removed with the fixture.
pub struct Fixture {
    root: TempDir,
    pub shared: Repo,
    pub repo: Repo,
}

impl Default for Fixture {
    fn default() -> Self {
        Self::new()
    }
}

impl Fixture {
    /// An empty shared history on `main`, and a clone whose `main`
    /// follows it.
    pub fn new() -> Fixture {
        let root = TempDir::new().expect("a temporary directory");
        Repository::init_opts(
            root.path().join("shared.git"),
            RepositoryInitOptions::new().bare(true).initial_head(MAIN),
        )
        .expect("the shared history is made");
        let shared = Repo {
            path: root.path().join("shared.git"),
        };
        shared.quiet();
        let fixture = Fixture {
            repo: Repo {
                path: root.path().join("repo"),
            },
            root,
            shared,
        };
        fixture.clone_into("repo");
        fixture
    }

    fn clone_into(&self, name: &str) -> Repo {
        let path = self.root.path().join(name);
        let shared = self.root.path().join("shared.git");
        let cloned = git2::build::RepoBuilder::new()
            .clone(&shared.display().to_string(), &path)
            .expect("the shared history is cloned");
        // A clone of an empty history has no branch to check out; its
        // head names `main`, as git's would.
        cloned
            .set_head(&format!("refs/heads/{MAIN}"))
            .expect("the head names main");
        let repo = Repo { path };
        repo.quiet();
        // A clone of an empty history sets no upstream; one of a history
        // holding `main` would.
        repo.set(&format!("branch.{MAIN}.remote"), "origin");
        repo.set(
            &format!("branch.{MAIN}.merge"),
            &format!("refs/heads/{MAIN}"),
        );
        repo
    }

    /// A second clone of the shared history as it stands, for a second
    /// publisher.
    pub fn clone_again(&self) -> Repo {
        let mut n = 2;
        while self.root.path().join(format!("clone-{n}")).exists() {
            n += 1;
        }
        self.clone_into(&format!("clone-{n}"))
    }

    /// The directory the fixture's repositories are in.
    pub fn root(&self) -> &Path {
        self.root.path()
    }

    /// Every file of the fixture as it stands, to make the same fixture
    /// again without making its history again.
    pub fn snapshot(&self) -> Snapshot {
        fn walk(root: &Path, dir: &Path, files: &mut Vec<(PathBuf, Vec<u8>)>) {
            for entry in fs::read_dir(dir).expect("the fixture is readable") {
                let path = entry.expect("the fixture is readable").path();
                if path.is_dir() {
                    walk(root, &path, files);
                } else {
                    let bytes = fs::read(&path).expect("the fixture is readable");
                    let relative = path.strip_prefix(root).expect("under the root");
                    files.push((relative.to_path_buf(), bytes));
                }
            }
        }
        let mut files = Vec::new();
        walk(self.root.path(), self.root.path(), &mut files);
        Snapshot {
            root: self.root.path().display().to_string(),
            canonical: canonical(self.root.path()),
            files,
        }
    }

    /// A fixture of its own holding every file `snapshot` held, the
    /// clone's remote its own shared history: the same revisions, tags and
    /// branches, made in a fraction of the time making them takes.
    pub fn from(snapshot: &Snapshot) -> Fixture {
        let root = TempDir::new().expect("a temporary directory");
        for (relative, bytes) in &snapshot.files {
            let path = root.path().join(relative);
            fs::create_dir_all(path.parent().expect("a file is under the root"))
                .expect("the fixture is writable");
            fs::write(&path, bytes).expect("the fixture is writable");
        }
        // The clone names its remote by the path git read it at, which
        // may be the root's canonical path.
        let config = root.path().join("repo/.git/config");
        let mut text = fs::read_to_string(&config).expect("the clone has a config");
        for (was, now) in [
            (snapshot.canonical.clone(), canonical(root.path())),
            (snapshot.root.clone(), root.path().display().to_string()),
        ] {
            text = text.replace(&was, &now);
        }
        fs::write(&config, text).expect("the fixture is writable");
        Fixture {
            shared: Repo {
                path: root.path().join("shared.git"),
            },
            repo: Repo {
                path: root.path().join("repo"),
            },
            root,
        }
    }
}

/// Every file of a fixture, by its path under the fixture's root, and the
/// root it was read from, as given and canonical.
pub struct Snapshot {
    root: String,
    canonical: String,
    files: Vec<(PathBuf, Vec<u8>)>,
}

fn canonical(path: &Path) -> String {
    path.canonicalize()
        .expect("the root exists")
        .display()
        .to_string()
}
