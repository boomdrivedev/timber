//! The git fixture the core's groups run over: a bare repository standing
//! for the history every publisher shares and a clone of it, in a
//! temporary directory, made with the git command under no configuration
//! of the host's and a fixed author, committer and date, so the same
//! steps give the same revisions on every run (design D4).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;
use timber_seams::Revision;

/// The policy file's path, the policy file profile's, which a fixture
/// commits where a group reads git history; the core reads it never.
pub const POLICY_FILE: &str = ".config/timber.toml";

/// Who writes every commit, and when.
pub const AUTHOR: &str = "A. Uthor";
pub const EMAIL: &str = "author@example.com";
pub const DATE: &str = "2026-01-01T00:00:00+00:00";

/// The branch every repository of the fixture lands on.
pub const MAIN: &str = "main";

/// The git command at `dir`, under the fixed author, committer and date
/// and none of the host's configuration; panics with git's words when it
/// fails.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", AUTHOR)
        .env("GIT_AUTHOR_EMAIL", EMAIL)
        .env("GIT_AUTHOR_DATE", DATE)
        .env("GIT_COMMITTER_NAME", AUTHOR)
        .env("GIT_COMMITTER_EMAIL", EMAIL)
        .env("GIT_COMMITTER_DATE", DATE)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .expect("git answers text")
        .trim_end()
        .to_string()
}

/// One repository of the fixture: the shared history, or a clone of it
/// with a working tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repo {
    pub path: PathBuf,
}

impl Repo {
    pub fn git(&self, args: &[&str]) -> String {
        git(&self.path, args)
    }

    /// No git command in this repository leaves a process behind. A
    /// commit, a fetch, and the receive-pack a push runs here each start
    /// `git maintenance run --auto --detach`, which holds
    /// `objects/maintenance.lock` after the command has returned and
    /// removes it later, so a snapshot's walk could list the lock and
    /// find it gone. The setting is in the repository's own config, so a
    /// push's receive-pack, which runs with none of the pusher's `-c`,
    /// and a fixture made from a snapshot keep it.
    fn quiet(&self) {
        self.git(&["config", "maintenance.auto", "false"]);
    }

    /// A commit with `message` writing each of `files`, and its revision.
    pub fn commit(&self, files: &[(&str, &str)], message: &str) -> Revision {
        for (file, contents) in files {
            self.write(file, contents);
            self.git(&["add", "--", file]);
        }
        self.git(&["commit", "-q", "--allow-empty", "-m", message]);
        self.head()
    }

    /// `main` and every tag pushed to the shared history, in one push.
    pub fn push(&self) {
        self.git(&["push", "-q", "origin", MAIN, "--tags"]);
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
        self.git(&["tag", name, at.as_str()]);
    }

    pub fn head(&self) -> Revision {
        Revision::new(self.git(&["rev-parse", "HEAD"]))
    }

    /// Every tag this repository holds, by name.
    pub fn tags(&self) -> Vec<String> {
        self.git(&["tag", "-l"])
            .lines()
            .map(str::to_string)
            .collect()
    }

    /// The revision the tag `name` names here, or none.
    pub fn tag_at(&self, name: &str) -> Option<Revision> {
        let names = self.git(&["tag", "-l", name]);
        (!names.is_empty()).then(|| {
            Revision::new(self.git(&["rev-parse", &format!("refs/tags/{name}^{{commit}}")]))
        })
    }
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
        git(
            root.path(),
            &["init", "-q", "--bare", "-b", MAIN, "shared.git"],
        );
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
        git(self.root.path(), &["clone", "-q", "shared.git", name]);
        let repo = Repo {
            path: self.root.path().join(name),
        };
        repo.quiet();
        // A clone of an empty history sets no upstream; one of a history
        // holding `main` would.
        repo.git(&["config", &format!("branch.{MAIN}.remote"), "origin"]);
        repo.git(&[
            "config",
            &format!("branch.{MAIN}.merge"),
            &format!("refs/heads/{MAIN}"),
        ]);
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
    /// again without running git.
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
    /// branches, made in a fraction of the time git takes.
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
