//! The scratch repositories the profiles' tests run over: a repository in
//! a temporary directory, made with the git command under a fixed author,
//! committer and date and none of the host's configuration, as the
//! suite's fixture is made; a bare remote and a second clone of it; and a
//! moon workspace in it whose shell tasks write their declared outputs,
//! or declare none, and exit as they are told.

pub mod gate;
pub mod recorder;

use crate::ports;

use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::LazyLock;

use tempfile::TempDir;

/// Who writes every commit, and when.
pub const AUTHOR: &str = "A. Uthor";
pub const EMAIL: &str = "author@example.com";
pub const DATE: &str = "2026-01-01T00:00:00+00:00";

/// The branch every scratch repository lands on.
pub const MAIN: &str = "main";

/// The policy file, as the core reads it.
pub const POLICY_FILE: &str = ".config/timber.toml";

/// The variables that would point git at another repository than the one
/// a test names.
const GIT_REPOSITORY_ENV: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_PREFIX",
];

/// The variables that place a program's home, configuration, state,
/// cache and data, each with the directory of the scratch home it names.
pub const HOME_ENV: &[(&str, &str)] = &[
    ("HOME", "home"),
    ("XDG_CONFIG_HOME", "config"),
    ("XDG_STATE_HOME", "state"),
    ("XDG_CACHE_HOME", "cache"),
    ("XDG_DATA_HOME", "data"),
];

/// The directory of the scratch home that git copies into each repository
/// that it makes or clones.
const GIT_TEMPLATE: &str = "git-template";

/// The configuration that each scratch repository starts with: git's
/// background work off. A commit, a fetch and the receive-pack of a push
/// each start `git maintenance run --auto --detach`, which holds
/// `objects/maintenance.lock` after the command has returned, where a test
/// that compares a repository's files finds it. It is in the repository's
/// own configuration, so that it holds for the git that timber, moon and
/// sluice run there too.
const QUIET: &str = "[maintenance]\n\tauto = false\n[gc]\n\tauto = 0\n";

/// The scratch home: a directory of this test process's own under the
/// target directory, holding a home, a configuration, a state, a cache and
/// a data directory as the gate's sluice has. The process runs under it
/// from its first scratch git on, so nothing it starts reads the host's:
/// not the scratch git and the hooks it runs, sluice's among them, nor a
/// profile's tools, which a test runs in its own process.
static HOME: LazyLock<PathBuf> = LazyLock::new(|| {
    let home = TempDir::new_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("a temporary directory")
        .keep();
    for (name, dir) in HOME_ENV {
        fs::create_dir_all(home.join(dir)).expect("the home is writable");
        std::env::set_var(name, home.join(dir));
    }
    let template = home.join(GIT_TEMPLATE);
    for dir in ["hooks", "info"] {
        fs::create_dir_all(template.join(dir)).expect("the home is writable");
    }
    fs::write(template.join("config"), QUIET).expect("the home is writable");
    home
});

/// The scratch home, the process running under it from here on.
pub fn home() -> &'static Path {
    &HOME
}

/// The git command, under the fixed author, committer and date, the
/// scratch home and none of the host's configuration; a repository that it
/// makes or clones starts with [`QUIET`].
pub fn git_command() -> Command {
    let mut command = Command::new("git");
    for name in GIT_REPOSITORY_ENV {
        command.env_remove(name);
    }
    for (name, dir) in HOME_ENV {
        command.env(name, home().join(dir));
    }
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TEMPLATE_DIR", home().join(GIT_TEMPLATE))
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_AUTHOR_NAME", AUTHOR)
        .env("GIT_AUTHOR_EMAIL", EMAIL)
        .env("GIT_AUTHOR_DATE", DATE)
        .env("GIT_COMMITTER_NAME", AUTHOR)
        .env("GIT_COMMITTER_EMAIL", EMAIL)
        .env("GIT_COMMITTER_DATE", DATE);
    command
}

/// git at `dir`; panics with git's words when it fails.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = git_command()
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?} in {} failed: {}",
        dir.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .expect("git answers text")
        .trim_end()
        .to_string()
}

/// What git says to stderr when `args` fail at `dir`, trimmed, as a
/// profile carries it.
pub fn git_fails(dir: &Path, args: &[&str]) -> String {
    let out = git_command()
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("git runs");
    assert!(!out.status.success(), "git {args:?} succeeded");
    String::from_utf8_lossy(&out.stderr).trim().to_string()
}

/// The program `name` as the shell finds it on `PATH`; panics naming it
/// when the shell holds none, as on a system it is not built for.
pub fn on_path(name: &str) -> PathBuf {
    std::env::var_os("PATH")
        .iter()
        .flat_map(std::env::split_paths)
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
        .unwrap_or_else(|| {
            panic!("{name} is not on PATH: the tools layer runs in the devenv shell, which pins it")
        })
}

/// An address for one test's serving process, given to no other test of
/// this program, of a range of the serving processes' own
/// ([`ports::SERVING`]). A port that answers is another run's, and is
/// passed over. Nothing binds a port to see it free: a git that a test
/// runs at that moment could inherit the socket and hold the port.
pub fn free() -> SocketAddr {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let first = u64::from(std::process::id() % 70) * 100;
    loop {
        let n = first + NEXT.fetch_add(1, Ordering::Relaxed);
        let port = ports::nth(&ports::SERVING, n);
        let address = SocketAddr::from(([127, 0, 0, 1], port));
        if TcpStream::connect(address).is_err() {
            return address;
        }
    }
}

/// A script at `dir/bin/cargo` running the shell's cargo with `CARGO_HOME`
/// and `HOME` under `dir`, so nothing of the host's home is read.
pub fn sealed_cargo(dir: &Path) -> PathBuf {
    let home = dir.join("home");
    fs::create_dir_all(home.join("cargo")).unwrap();
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let script = bin.join("cargo");
    fs::write(
        &script,
        format!(
            "#!/bin/sh\nCARGO_HOME='{home}/cargo' HOME='{home}' exec '{cargo}' \"$@\"\n",
            home = home.display(),
            cargo = on_path("cargo").display()
        ),
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    script
}

/// The pinned tool the devenv shell names in `variable`; panics naming it
/// when the shell names none, as on a system sluice releases nothing for.
pub fn pinned(variable: &str, tool: &str) -> PathBuf {
    match std::env::var_os(variable) {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => panic!(
            "{tool} is not in the shell ({variable} is unset): the tools layer runs in the \
             devenv shell, which pins it where its release has a build for the system"
        ),
    }
}

/// The pinned sluice.
pub fn sluice() -> PathBuf {
    pinned("TIMBER_TOOLS_SLUICE", "sluice")
}

/// The pinned ssh-keygen.
pub fn ssh_keygen() -> PathBuf {
    pinned("TIMBER_TOOLS_SSH_KEYGEN", "ssh-keygen")
}

/// One repository with a working tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repo {
    pub path: PathBuf,
}

impl Repo {
    pub fn git(&self, args: &[&str]) -> String {
        git(&self.path, args)
    }

    /// `contents` written at `file` in the working tree, nothing
    /// committed.
    pub fn write(&self, file: &str, contents: &str) {
        let at = self.path.join(file);
        fs::create_dir_all(at.parent().expect("a file is under the tree"))
            .expect("the tree is writable");
        fs::write(&at, contents).expect("the tree is writable");
    }

    /// Everything written, committed with `message`; answers the commit.
    pub fn commit(&self, message: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", message]);
        self.head()
    }

    /// git's own copy of the remote's branches taken away, which each push from
    /// here moved: what stands on the remote is then as another clone put it.
    pub fn forget_gits_copy(&self) {
        let held = self.git(&["for-each-ref", "--format=%(refname)", "refs/remotes/"]);
        for name in held.lines() {
            self.git(&["update-ref", "--no-deref", "-d", name]);
        }
    }

    pub fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"])
    }

    /// `main` pushed to the remote.
    pub fn push(&self) {
        self.git(&["push", "-q", "origin", MAIN]);
    }
}

/// A scratch directory holding a bare remote, the repository a publisher
/// works in, a clone of it, and whatever else a test keeps there.
pub struct Scratch {
    _dir: TempDir,
    pub remote: PathBuf,
    pub repo: Repo,
}

impl Scratch {
    /// A repository on `main` with one commit, and a bare remote holding
    /// it as `origin`.
    pub fn new() -> Scratch {
        let dir = TempDir::new().expect("a temporary directory");
        // The canonical path, as git and moon name it back.
        let root = dir.path().canonicalize().expect("the directory is there");
        let remote = root.join("remote.git");
        git(&root, &["init", "-q", "--bare", "-b", MAIN, "remote.git"]);
        git(&root, &["init", "-q", "-b", MAIN, "repo"]);
        let repo = Repo {
            path: root.join("repo"),
        };
        repo.write(".gitignore", ".moon/cache\n");
        repo.commit("chore: the repository");
        repo.git(&["remote", "add", "origin", remote.to_str().unwrap()]);
        repo.push();
        Scratch {
            _dir: dir,
            remote,
            repo,
        }
    }

    /// The repository's `origin` named by an address that names
    /// `owner_name`, `<owner>/<name>`, git reaching the bare remote there
    /// ([`reached_by_ssh`]): the drive store keeps a repository's records
    /// by the owner and name its landing's remote names
    /// (timbers-records-are-events-of-its-store-for-each-drive).
    pub fn named(&self, owner_name: &str) {
        named_origin(&self.repo, &self.remote, owner_name);
    }

    /// The scratch directory itself.
    pub fn path(&self) -> PathBuf {
        self.repo.path.parent().unwrap().to_path_buf()
    }

    /// A repository at `name` whose `origin` is the remote, holding the
    /// objects of the remote's `main` and no other, as a release job's
    /// checkout does; a clone of a path would hold them all.
    pub fn checkout_of_main(&self, name: &str) -> Repo {
        git(&self.path(), &["init", "-q", "-b", MAIN, name]);
        let repo = Repo {
            path: self.path().join(name),
        };
        repo.git(&["remote", "add", "origin", self.remote.to_str().unwrap()]);
        repo.git(&["fetch", "-q", "origin", MAIN]);
        repo
    }

    /// A program that stands in for git: it writes a line to `looks` in
    /// the scratch directory at each `ls-remote`, runs the shell `before`
    /// ahead of each `fetch`, after the listing timber read and in the
    /// remote's directory, and then runs git as it was asked.
    pub fn git_before_a_fetch(&self, before: &str) -> PathBuf {
        self.stand_in_git(&format!(
            "case \"$asked\" in\n\
             ls-remote) echo look >> '{looks}' ;;\n\
             fetch) (cd '{remote}' && {before}) || exit 99 ;;\n\
             esac",
            looks = self.path().join("looks").display(),
            remote = self.remote.display(),
        ))
    }

    /// A program that stands in for git: the shell `body`, with what git
    /// is asked in `$asked` where that is `ls-remote` or `fetch`, and then
    /// git as it was asked.
    pub fn stand_in_git(&self, body: &str) -> PathBuf {
        let program = self.path().join("git-stand-in");
        let script = format!(
            "#!/bin/sh\n\
             asked=\n\
             for arg in \"$@\"; do\n\
             case \"$arg\" in ls-remote | fetch) asked=$arg; break ;; esac\n\
             done\n\
             {body}\n\
             exec git \"$@\"\n"
        );
        fs::write(&program, script).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        program
    }

    /// How many times a stand-in for git was asked to list the remote.
    pub fn looks(&self) -> usize {
        fs::read_to_string(self.path().join("looks"))
            .unwrap_or_default()
            .lines()
            .count()
    }

    /// A clone of the remote at `name`, as a second host keeps one.
    pub fn clone_as(&self, name: &str) -> Repo {
        git(
            &self.path(),
            &["clone", "-q", self.remote.to_str().unwrap(), name],
        );
        Repo {
            path: self.path().join(name),
        }
    }

    /// A clone of the remote at `name`, made with `args`, as a job makes one:
    /// by a URL, since git takes every object of a remote named by its path.
    pub fn clone_with(&self, name: &str, args: &[&str]) -> Repo {
        git(&self.remote, &["config", "uploadpack.allowFilter", "true"]);
        let address = format!("file://{}", self.remote.display());
        let mut all = vec!["clone", "-q"];
        all.extend(args);
        all.extend([address.as_str(), name]);
        git(&self.path(), &all);
        Repo {
            path: self.path().join(name),
        }
    }

    /// A directory `name` in the scratch directory holding a link to each
    /// of `programs` as the shell finds it on `PATH`, to stand as the
    /// `PATH` of a run of the binary that finds no other program, moon
    /// among them.
    pub fn path_of(&self, name: &str, programs: &[&str]) -> PathBuf {
        let dir = self.path().join(name);
        fs::create_dir_all(&dir).unwrap();
        for program in programs {
            std::os::unix::fs::symlink(on_path(program), dir.join(program)).unwrap();
        }
        dir
    }

    /// A link at `name` in the scratch directory to `program` as the
    /// shell finds it, so a test can take the program away.
    pub fn link(&self, name: &str, program: &str) -> PathBuf {
        let bin = self.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        let link = bin.join(name);
        std::os::unix::fs::symlink(on_path(program), &link).unwrap();
        link
    }
}

/// `repo`'s `origin` named by an address that names `owner_name`, git
/// reaching the bare remote at `remote` there, as [`Scratch::named`]
/// names a scratch repository's.
pub fn named_origin(repo: &Repo, remote: &Path, owner_name: &str) {
    let address = format!("ssh://git@example.com/{owner_name}.git");
    reached_by_ssh(&repo.path, remote, &address, "example.com");
}

/// `origin` of the checkout at `checkout` named by the SSH address `address`,
/// whose host is `host`, git reaching the bare repository at `remote` there: a
/// program that stands in for ssh says the host's settings and runs what git
/// asks of the host on `remote`. No rewrite of the address would do, since
/// timber signs nothing for a repository that git goes past.
pub fn reached_by_ssh(checkout: &Path, remote: &Path, address: &str, host: &str) {
    let ssh = remote.with_extension("ssh");
    let script = format!(
        "#!/bin/sh\n\
         for asked do\n\
         [ \"$asked\" = -G ] && {{ printf 'hostname {host}\\nport 22\\n'; exit; }}\n\
         done\n\
         service=${{asked%% *}}\n\
         exec git \"${{service#git-}}\" '{}'\n",
        remote.display()
    );
    fs::write(&ssh, script).unwrap();
    fs::set_permissions(&ssh, fs::Permissions::from_mode(0o755)).unwrap();
    git(checkout, &["remote", "set-url", "origin", address]);
    let command = format!("'{}'", ssh.display());
    git(checkout, &["config", "core.sshCommand", &command]);
}

/// A shell task of the scratch moon workspace, `<project>:<task>`,
/// declaring `dist/<file>` as its output, or declaring none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub project: String,
    pub task: String,
    pub file: String,
    /// Whether it writes its declared file.
    pub writes: bool,
    /// What it exits with.
    pub exit: i32,
    /// Whether it declares `dist/<file>` as its output.
    pub declares: bool,
}

impl Task {
    pub fn new(project: &str, task: &str, file: &str, writes: bool, exit: i32) -> Task {
        Task {
            project: project.into(),
            task: task.into(),
            file: file.into(),
            writes,
            exit,
            declares: true,
        }
    }

    /// A task declaring no output, which prints its target and exits with
    /// `exit`.
    pub fn without_output(project: &str, task: &str, exit: i32) -> Task {
        Task {
            project: project.into(),
            task: task.into(),
            file: String::new(),
            writes: false,
            exit,
            declares: false,
        }
    }

    pub fn target(&self) -> String {
        format!("{}:{}", self.project, self.task)
    }
}

/// The moon workspace `tasks` make, written in `repo` and nothing
/// committed: `.moon/workspace.yml` naming each project and git as its
/// version control, and each project's `moon.yml`, whose tasks read
/// their own `moon.yml` alone, so a task's hash is the same in every
/// checkout of one revision.
pub fn moon_workspace(repo: &Repo, tasks: &[Task]) {
    let mut projects: Vec<&str> = tasks.iter().map(|t| t.project.as_str()).collect();
    projects.sort_unstable();
    projects.dedup();
    let mut workspace = String::from("projects:\n");
    for project in &projects {
        workspace.push_str(&format!("  {project}: '{project}'\n"));
    }
    workspace.push_str("vcs:\n  client: 'git'\n  defaultBranch: 'main'\ntelemetry: false\n");
    repo.write(".moon/workspace.yml", &workspace);
    for project in &projects {
        let mut config = String::from("tasks:\n");
        for t in tasks.iter().filter(|t| t.project == *project) {
            if !t.declares {
                config.push_str(&format!(
                    "  {}:\n    command: 'sh -c \"echo {}; exit {}\"'\n    inputs: ['moon.yml']\n    options: {{shell: false}}\n",
                    t.task,
                    t.target(),
                    t.exit
                ));
                continue;
            }
            let write = if t.writes {
                format!(
                    "mkdir -p dist && printf {} > dist/{} && ",
                    t.target(),
                    t.file
                )
            } else {
                String::new()
            };
            config.push_str(&format!(
                "  {}:\n    command: 'sh -c \"{write}exit {}\"'\n    inputs: ['moon.yml']\n    outputs: ['dist/{}']\n    options: {{shell: false}}\n",
                t.task, t.exit, t.file
            ));
        }
        repo.write(&format!("{project}/moon.yml"), &config);
    }
}

/// The policy file naming the task that makes each of `outputs`, as
/// `(output, target)`, and declaring them the repository's outputs,
/// written in `repo` and nothing committed; `extra` follows it, for the
/// tables a test adds.
pub fn policy_file(repo: &Repo, outputs: &[(&str, &str)], extra: &str) {
    let names: Vec<String> = outputs.iter().map(|(o, _)| format!("\"{o}\"")).collect();
    let mut text = format!("outputs = [{}]\n", names.join(", "));
    text.push_str(extra);
    text.push_str(&build_outputs(outputs));
    repo.write(POLICY_FILE, &text);
}

/// The policy file's `[build.outputs."<output>"]` table naming the task of
/// each `(output, target)`, each key quoted so an output named with a dot
/// is one key.
pub fn build_outputs(outputs: &[(&str, &str)]) -> String {
    outputs
        .iter()
        .map(|(output, target)| format!("\n[build.outputs.\"{output}\"]\ntask = \"{target}\"\n"))
        .collect()
}

/// moon run over `targets` in `dir` itself in one `moon exec`,
/// continuing past a task that fails, as a check job runs a candidate's
/// checks, with none of the `MOON_*` variables of a moon task that may be
/// running these tests; panics where moon left no run report.
pub fn moon_exec(dir: &Path, targets: &[&str]) {
    moon_exec_with(dir, targets, &[]);
}

/// [`moon_exec`] with each variable of `set` in moon's environment.
pub fn moon_exec_with(dir: &Path, targets: &[&str], set: &[(&str, &str)]) {
    let mut command = Command::new(on_path("moon"));
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("MOON_") {
            command.env_remove(&name);
        }
    }
    for name in GIT_REPOSITORY_ENV {
        command.env_remove(name);
    }
    let out = command
        .arg("exec")
        .args(targets)
        .args(["--on-failure", "continue"])
        .envs(set.iter().copied())
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("moon runs");
    assert!(
        dir.join(".moon/cache/runReport.json").is_file(),
        "moon left no run report: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The hash moon gives `target` when it runs it in `dir` itself, read
/// from its run report: what the profile's build identity must be. moon
/// runs with none of the `MOON_*` variables of a moon task that may be
/// running these tests, as the profile runs it.
pub fn moon_hash(dir: &Path, target: &str) -> String {
    let mut command = Command::new(on_path("moon"));
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("MOON_") {
            command.env_remove(&name);
        }
    }
    for name in GIT_REPOSITORY_ENV {
        command.env_remove(name);
    }
    let out = command
        .args(["exec", target, "--on-failure", "continue"])
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("moon runs");
    let report: serde_json::Value = serde_json::from_slice(
        &fs::read(dir.join(".moon/cache/runReport.json")).unwrap_or_else(|e| {
            panic!(
                "moon left no run report ({e}): {}",
                String::from_utf8_lossy(&out.stderr)
            )
        }),
    )
    .unwrap();
    report["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["label"] == format!("RunTask({target})"))
        .and_then(|a| {
            a["operations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|o| o["meta"]["type"] == "hash-generation")
        })
        .and_then(|o| o["meta"]["hash"].as_str())
        .unwrap_or_else(|| panic!("moon's run report holds no hash of {target}: {report}"))
        .to_string()
}

/// `script` at `bin/name`, which a run finds on its `PATH`.
pub fn program(bin: &Path, name: &str, script: &str) {
    fs::create_dir_all(bin).unwrap();
    let at = bin.join(name);
    fs::write(&at, script).unwrap();
    fs::set_permissions(&at, fs::Permissions::from_mode(0o755)).unwrap();
}
