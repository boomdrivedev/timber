//! What the live checks on GitHub share: a repository cloned with a token
//! file alone under a sealed home, git and the `gh` the tree pins run at
//! the clone, the built binary run in it, the run of timber's workflow
//! that a push started found by its head commit, and a run's jobs, their
//! steps and GitHub's words printed. The `gh` is the one the tree pins,
//! `TIMBER_TOOLS_GH_CLI`, never the `gh` on a person's path, and git reads
//! the token alone, none of the host's credentials.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::Value;
use tempfile::TempDir;

use crate::scratch::{git_command, HOME_ENV};

/// The setting naming the `gh` the tree pins.
pub(crate) const CLI: &str = "TIMBER_TOOLS_GH_CLI";

/// Where timber writes its workflow, under the checkout's root.
pub(crate) const WORKFLOW: &str = ".github/workflows/timber.yml";

/// How long a check waits for GitHub to start a run or take a dispatch,
/// and how often it asks.
pub(crate) const STARTS: Duration = Duration::from_secs(180);
pub(crate) const ASKS: Duration = Duration::from_secs(5);

/// The `gh` the tree pins; a panic naming its setting where the shell
/// names none.
pub(crate) fn cli() -> PathBuf {
    match std::env::var_os(CLI) {
        Some(cli) if !cli.is_empty() => PathBuf::from(cli),
        _ => panic!("{CLI} names no gh: run the proof in the repository's devenv shell"),
    }
}

/// A repository on GitHub that a check stands on: the test's directory,
/// the repository, `<owner>/<name>`, the file of its token and the token,
/// and the clone and its default branch.
pub(crate) struct GitHub {
    pub(crate) dir: TempDir,
    pub(crate) repository: String,
    token_file: PathBuf,
    token: String,
    pub(crate) clone: PathBuf,
    pub(crate) branch: String,
}

impl GitHub {
    /// `repository`, with the token in `token_file` read and the test's
    /// directory made, and nothing reached; a panic where the tree pins no
    /// `gh`, and where the file is not read, naming `setting`, the setting
    /// that named it.
    pub(crate) fn new(repository: &str, token_file: &Path, setting: &str) -> GitHub {
        cli();
        let token = fs::read_to_string(token_file)
            .unwrap_or_else(|e| panic!("{setting} names {}: {e}", token_file.display()))
            .trim_end()
            .to_string();
        let dir = TempDir::new().unwrap();
        let clone = dir.path().join("clone");
        GitHub {
            dir,
            repository: repository.to_string(),
            token_file: token_file.to_path_buf(),
            token,
            clone,
            branch: String::new(),
        }
    }

    /// `repository` cloned with the token in `token_file` alone, as
    /// [`GitHub::new`] and [`GitHub::clone_default_branch`] make it.
    pub(crate) fn cloned(repository: &str, token_file: &Path, setting: &str) -> GitHub {
        let mut github = GitHub::new(repository, token_file, setting);
        github.clone_default_branch();
        github
    }

    /// The repository cloned with the token alone, and its default branch
    /// read; a panic where the branch holds no commit.
    pub(crate) fn clone_default_branch(&mut self) {
        let address = format!("https://github.com/{}.git", self.repository);
        let clone = self.clone.to_str().unwrap().to_string();
        self.git_at(self.dir.path(), &["clone", "-q", &address, &clone]);
        self.branch = self.git(&["symbolic-ref", "--short", "HEAD"]);
        assert!(
            self.try_git(&["rev-parse", "--verify", "-q", "HEAD"])
                .is_ok(),
            "{}'s {} holds no commit: the proof commits on a branch that holds one",
            self.repository,
            self.branch
        );
    }

    /// A panic where the default branch holds one of `files`, which a
    /// proof adds and removes.
    pub(crate) fn holds_none(&self, files: &[&str]) {
        for file in files {
            assert!(
                !self.clone.join(file).exists(),
                "{}'s {} holds {file}: the proof runs in a repository that no channel \
                 depends on, and removes the files it adds; remove it if a run of the proof \
                 left it",
                self.repository,
                self.branch
            );
        }
    }

    /// The run of timber's workflow that `event` started at the commit
    /// `head`, once it is complete; a panic where GitHub starts none within
    /// [`STARTS`], or completes none within `completes`.
    pub(crate) fn run_of(&self, event: &str, head: &str, completes: Duration) -> Value {
        let path = format!(
            "repos/{}/actions/runs?event={event}&head_sha={head}",
            self.repository
        );
        println!("waiting for GitHub to start the {event} run of {head}");
        let started = Instant::now();
        let id = loop {
            let runs = self.json(&path);
            let ours = runs["workflow_runs"].as_array().and_then(|runs| {
                runs.iter()
                    .find(|run| {
                        run["path"]
                            .as_str()
                            .is_some_and(|p| p.starts_with(WORKFLOW))
                    })
                    .cloned()
            });
            if let Some(run) = ours {
                break run["id"].as_u64().expect("a run has an id");
            }
            assert!(
                started.elapsed() < STARTS,
                "GitHub started no {event} run of {WORKFLOW} at {head} within {}s",
                STARTS.as_secs()
            );
            sleep(ASKS);
        };
        let path = format!("repos/{}/actions/runs/{id}", self.repository);
        println!("waiting for the {event} run {id} to complete");
        let started = Instant::now();
        loop {
            let run = self.json(&path);
            if run["status"].as_str() == Some("completed") {
                return run;
            }
            assert!(
                started.elapsed() < completes,
                "the {event} run {} did not complete within {}s",
                run["html_url"],
                completes.as_secs()
            );
            sleep(ASKS);
        }
    }

    /// The jobs of `run`, as GitHub holds them.
    pub(crate) fn jobs(&self, run: &Value) -> Vec<Value> {
        let path = format!("repos/{}/actions/runs/{}/jobs", self.repository, run["id"]);
        self.json(&path)["jobs"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    }

    /// What GitHub wrote of `run`: each check run of its check suite, by
    /// its title, summary and annotations, which hold the words of a job
    /// GitHub did not run, and of a run with no job; and, where the token
    /// may not read them, why.
    pub(crate) fn words(&self, run: &Value) -> Vec<String> {
        let repository = &self.repository;
        let path = format!(
            "repos/{repository}/check-suites/{}/check-runs",
            run["check_suite_id"]
        );
        let mut words = Vec::new();
        let checks = match self.read(&path) {
            Ok(checks) => checks,
            Err(why) => return vec![format!("the run's checks were not read: {why}")],
        };
        for check in checks["check_runs"].as_array().into_iter().flatten() {
            let name = check["name"].as_str().unwrap_or("a check");
            for part in ["title", "summary", "text"] {
                if let Some(text) = check["output"][part].as_str().filter(|t| !t.is_empty()) {
                    words.push(format!("{name}, its {part}: {text}"));
                }
            }
            let path = format!("repos/{repository}/check-runs/{}/annotations", check["id"]);
            let annotations = match self.read(&path) {
                Ok(annotations) => annotations,
                Err(why) => {
                    words.push(format!("{name}, its annotations were not read: {why}"));
                    continue;
                }
            };
            for annotation in annotations.as_array().into_iter().flatten() {
                words.push(format!(
                    "{name}, {}: {}",
                    annotation["annotation_level"].as_str().unwrap_or("a note"),
                    annotation["message"].as_str().unwrap_or_default()
                ));
            }
        }
        words
    }

    /// What GitHub did with `run`, printed: its address, status and
    /// conclusion, each job with its runner and its steps, and GitHub's
    /// words. Answers whether a job of the run reached a runner, and
    /// GitHub's words.
    pub(crate) fn printed(&self, what: &str, run: &Value) -> (bool, Vec<String>) {
        println!("{what}: {}", run["html_url"].as_str().unwrap_or("a run"));
        println!(
            "  {}, {}",
            run["status"].as_str().unwrap_or("no status"),
            run["conclusion"].as_str().unwrap_or("no conclusion")
        );
        let jobs = self.jobs(run);
        if jobs.is_empty() {
            println!("  GitHub holds no job of the run");
        }
        let mut reached = false;
        for job in &jobs {
            let runner = job["runner_name"].as_str().filter(|r| !r.is_empty());
            let steps = job["steps"].as_array().cloned().unwrap_or_default();
            reached |= runner.is_some() || !steps.is_empty();
            println!(
                "  job {}: {}, {}, {}",
                job["name"].as_str().unwrap_or("with no name"),
                job["status"].as_str().unwrap_or("no status"),
                job["conclusion"].as_str().unwrap_or("no conclusion"),
                runner.map_or("on no runner".to_string(), |r| format!("on the runner {r}"))
            );
            for step in &steps {
                println!(
                    "    step {}: {}",
                    step["name"].as_str().unwrap_or("with no name"),
                    step["conclusion"].as_str().unwrap_or("no conclusion")
                );
            }
        }
        let words = self.words(run);
        for word in &words {
            println!("  {word}");
        }
        (reached, words)
    }

    /// What GitHub answers at `path`, as JSON, or `gh`'s words where it
    /// answers none.
    pub(crate) fn read(&self, path: &str) -> Result<Value, String> {
        let ran = self
            .try_gh(&["api", "--hostname", "github.com", path])
            .map_err(|e| format!("gh could not be started: {e}"))?;
        if !ran.status.success() {
            return Err(String::from_utf8_lossy(&ran.stderr).trim().to_string());
        }
        serde_json::from_slice(&ran.stdout).map_err(|e| format!("gh answered no JSON: {e}"))
    }

    /// What GitHub answers at `path`, as JSON; a panic with `gh`'s words
    /// where it answers none.
    pub(crate) fn json(&self, path: &str) -> Value {
        self.read(path)
            .unwrap_or_else(|why| panic!("gh api {path}: {why}"))
    }

    /// The token itself, for a run that takes it in a variable.
    pub(crate) fn token(&self) -> &str {
        &self.token
    }

    /// The built binary run in the clone, as [`GitHub::timber_with`] runs
    /// it with no variable beside.
    pub(crate) fn timber(&self, args: &[&str]) -> (i32, String) {
        self.timber_with(args, &[])
    }

    /// The built binary run in the clone, its home and its configuration,
    /// state, cache and data folders in the test's directory, its landing
    /// the clone's own branches, and each of `env` set; its exit code and
    /// what it printed.
    pub(crate) fn timber_with(&self, args: &[&str], env: &[(&str, String)]) -> (i32, String) {
        let file = self.dir.path().join("config/timber/config.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "[landing]\nbranch = {}\n").unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_timber"));
        command.args(args).current_dir(&self.clone);
        for (name, dir) in HOME_ENV {
            let at = self.dir.path().join(dir);
            fs::create_dir_all(&at).unwrap();
            command.env(name, at);
        }
        let out = command
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .envs(env.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::null())
            .output()
            .expect("the binary runs");
        (
            out.status.code().unwrap_or(-1),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        )
    }

    /// git in the clone; a panic with its words where it fails.
    pub(crate) fn git(&self, args: &[&str]) -> String {
        self.git_at(&self.clone, args)
    }

    /// git at `dir`, as [`GitHub::try_git_at`] runs it; a panic with its
    /// words where it fails.
    fn git_at(&self, dir: &Path, args: &[&str]) -> String {
        self.try_git_at(dir, args)
            .unwrap_or_else(|words| panic!("git {}: {words}", args.join(" ")))
    }

    /// git in the clone, answering git's words where it fails.
    pub(crate) fn try_git(&self, args: &[&str]) -> Result<String, String> {
        self.try_git_at(&self.clone, args)
    }

    /// git at `dir` under the scratch home and none of the host's
    /// configuration, at the time of the run, reading the token from its
    /// file as its one credential, through a helper that answers it to
    /// git alone; what it printed, or its words where it fails.
    fn try_git_at(&self, dir: &Path, args: &[&str]) -> Result<String, String> {
        let helper = "!f() { test \"$1\" = get || exit 0; echo username=x-access-token; \
                      printf 'password=%s\\n' \"$(cat \"$TIMBER_PROOF_TOKEN\")\"; }; f";
        let out = git_command()
            .env_remove("GIT_AUTHOR_DATE")
            .env_remove("GIT_COMMITTER_DATE")
            .env("GIT_CONFIG_COUNT", "2")
            .env("GIT_CONFIG_KEY_0", "credential.helper")
            .env("GIT_CONFIG_VALUE_0", "")
            .env("GIT_CONFIG_KEY_1", "credential.helper")
            .env("GIT_CONFIG_VALUE_1", helper)
            .env("TIMBER_PROOF_TOKEN", &self.token_file)
            .arg("-C")
            .arg(dir)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("git could not be started: {e}"))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }

    /// The `gh` the tree pins run with `args`: an empty configuration
    /// folder of its own, no `GH_*` or `GITHUB_*` variable of the host's,
    /// and the token in `GH_TOKEN`.
    pub(crate) fn gh(&self, args: &[&str]) -> Output {
        self.try_gh(args)
            .unwrap_or_else(|e| panic!("{} could not be started: {e}", cli().display()))
    }

    /// [`GitHub::gh`], answering why where `gh` could not be started.
    pub(crate) fn try_gh(&self, args: &[&str]) -> std::io::Result<Output> {
        let config = TempDir::new()?;
        let mut command = Command::new(cli());
        for (name, _) in std::env::vars_os() {
            let text = name.to_string_lossy();
            if text.starts_with("GH_") || text.starts_with("GITHUB_") {
                command.env_remove(&name);
            }
        }
        command
            .args(args)
            .env("GH_CONFIG_DIR", config.path())
            .env("GH_TOKEN", &self.token)
            .env("GH_PROMPT_DISABLED", "1")
            .env("GH_NO_UPDATE_NOTIFIER", "1")
            .stdin(Stdio::null())
            .output()
    }
}
