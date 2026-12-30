//! What the live checks on GitHub share: a repository cloned with a token
//! file alone under a sealed home, git and the `gh` the tree pins run at
//! the clone, the built binary run in it, the run of timber's workflow
//! that a push started found by its head commit, and a run's jobs, their
//! steps and GitHub's words printed. The `gh` is the one the tree pins,
//! `TIMBER_TOOLS_GH_CLI`, never the `gh` on a person's path, and git reads
//! the token alone, none of the host's credentials.
//!
//! And what the proofs of a job's publish on staging share, [`Proof`]:
//! their three settings read, each one missing named; the repository's
//! drive read and the repository cloned; a policy that declares nothing,
//! a file of the run's own and the workflow that `timber init actions`
//! writes, with the job's `TIMBER_CLOUD` and the step's `registry` added,
//! committed and pushed; the push's run waited for; the publish's answer
//! read from the run's log and held to the store the settings name; and
//! the three files removed by a commit pushed at the proof's end.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use tempfile::TempDir;
use timber_command::profiles::store::registry::Registry;
use timber_seams::{Digest, REPOSITORY_COMPONENT};

use crate::scratch::{git_command, HOME_ENV, POLICY_FILE};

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

    /// The built binary to run in the clone, its home and its configuration,
    /// state, cache and data folders in the test's directory, its landing
    /// the clone's own branches, and each of `env` set.
    pub(crate) fn command(&self, args: &[&str], env: &[(&str, String)]) -> Command {
        let file = self.dir.path().join("config/timber/config.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "[landing]\nbranch = {}\n").unwrap();
        let mut command = Command::new(crate::program::timber());
        command.args(args).current_dir(&self.clone);
        for (name, dir) in HOME_ENV {
            let at = self.dir.path().join(dir);
            fs::create_dir_all(&at).unwrap();
            command.env(name, at);
        }
        command
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .envs(env.iter().map(|(name, value)| (name, value)));
        command
    }

    /// [`GitHub::command`] run with nobody there: its exit code and what it
    /// printed.
    pub(crate) fn timber_with(&self, args: &[&str], env: &[(&str, String)]) -> (i32, String) {
        let out = self
            .command(args, env)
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

/// A setting a proof of a job's publish is given by, and what it holds.
pub(crate) struct Setting {
    pub(crate) name: &'static str,
    pub(crate) holds: &'static str,
}

/// A proof of a job's publish on staging: its word in its commits'
/// subjects, such as `sign-in` in `chore: timber's sign-in proof lands a
/// policy`; what it proves, as its policy file and its refusal name it;
/// and its three settings, the repository, `<owner>/<name>`, the drive's
/// registry as the sign-in names it, `<name>/<path>`, and the token's
/// file.
pub(crate) struct Check {
    pub(crate) word: &'static str,
    pub(crate) proves: &'static str,
    pub(crate) repository: Setting,
    pub(crate) registry: Setting,
    pub(crate) token: Setting,
}

/// The repository's variable that names the drive its workflow publishes
/// to.
const DRIVE: &str = "TIMBER_DRIVE";

/// Staging's address, the cloud the job trades at.
const STAGING: &str = "https://timber.codecorral.dev";

/// The path, under the registry's host and the first part of its root,
/// that the action's `registry` input names.
const INPUT: &str = "timber-input";

/// How long a proof waits for the push's run to complete.
const COMPLETES: Duration = Duration::from_secs(900);

/// A proof's settings: the repository, `<owner>/<name>`; the drive's
/// registry as the sign-in names it, `<name>/<path>`; and the token's
/// file.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    pub(crate) repository: String,
    pub(crate) registry: String,
    pub(crate) token: PathBuf,
}

/// `check`'s settings as `var` answers each, or words naming each setting
/// that is missing, empty or of no form, and what it holds.
pub(crate) fn settings(
    check: &Check,
    var: impl Fn(&str) -> Option<String>,
) -> Result<Settings, String> {
    let read = |name: &str| {
        var(name)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    };
    let mut wanting = Vec::new();
    let repository = read(check.repository.name).filter(|named| {
        named.split_once('/').is_some_and(|(owner, name)| {
            !owner.is_empty() && !name.is_empty() && !name.contains('/')
        })
    });
    if repository.is_none() {
        wanting.push(&check.repository);
    }
    let registry = read(check.registry.name).filter(|named| Registry::new(named).is_ok());
    if registry.is_none() {
        wanting.push(&check.registry);
    }
    let token = read(check.token.name);
    if token.is_none() {
        wanting.push(&check.token);
    }
    match (repository, registry, token) {
        (Some(repository), Some(registry), Some(token)) => Ok(Settings {
            repository,
            registry,
            token: PathBuf::from(token),
        }),
        _ => Err(format!(
            "the proof of {} runs only where the host names each of its settings: in \
             devenv.local.nix, set env.{}",
            check.proves,
            wanting
                .iter()
                .map(|setting| format!("{}, {}", setting.name, setting.holds))
                .collect::<Vec<_>>()
                .join("; set env.")
        )),
    }
}

/// The repository a proof of a job's publish stands on, the check, the
/// settings it was given, the word of its own file under `proof/`, and
/// the commit it pushed.
pub(crate) struct Proof {
    pub(crate) github: GitHub,
    check: &'static Check,
    pub(crate) settings: Settings,
    nonce: String,
    head: Option<String>,
}

/// What a job's publish answered: the repository's component's value,
/// and the index it names.
pub(crate) struct Answered {
    pub(crate) published: Value,
    pub(crate) digest: Digest,
}

impl Proof {
    /// `check`'s settings read, the repository's drive read, the
    /// repository cloned and its default branch read; a panic naming each
    /// setting the host does not name before anything reaches GitHub,
    /// naming the repository and `TIMBER_DRIVE` where it sets none, and
    /// where the branch holds no commit, or holds timber's policy file or
    /// workflow.
    pub(crate) fn new(check: &'static Check) -> Proof {
        let settings = settings(check, |name| std::env::var(name).ok())
            .unwrap_or_else(|words| panic!("{words}"));
        let mut github = GitHub::new(&settings.repository, &settings.token, check.token.name);
        let drive = drive(&github);
        println!("{} publishes to the drive {drive}", settings.repository);
        github.clone_default_branch();
        let nonce = nonce();
        github.holds_none(&[POLICY_FILE, WORKFLOW, &proof_file(&nonce)]);
        Proof {
            github,
            check,
            settings,
            nonce,
            head: None,
        }
    }

    /// The policy, the run's own file and the workflow, with its two lines
    /// added, committed on the default branch and pushed, answering the
    /// commit pushed.
    pub(crate) fn push(&mut self) -> String {
        let github = &self.github;
        let word = self.check.word;
        let proof = proof_file(&self.nonce);
        fs::create_dir_all(github.clone.join(".config")).unwrap();
        fs::write(github.clone.join(POLICY_FILE), policy(self.check)).unwrap();
        github.git(&["add", "--", POLICY_FILE]);
        github.git(&[
            "commit",
            "-q",
            "-m",
            &format!("chore: timber's {word} proof lands a policy"),
        ]);
        fs::create_dir_all(github.clone.join("proof")).unwrap();
        fs::write(github.clone.join(&proof), format!("{}\n", self.nonce)).unwrap();
        github.git(&["add", "--", &proof]);
        github.git(&["commit", "-q", "-m", &format!("fix(proof): {}", self.nonce)]);
        let (code, printed) = github.timber(&["init", "actions", "--branch", &github.branch]);
        assert_eq!(code, 0, "timber init actions: {printed}");
        println!("{printed}");
        let at = github.clone.join(WORKFLOW);
        let written = fs::read_to_string(&at).unwrap();
        let signed = signed_in(&written, &input(&self.settings.registry))
            .unwrap_or_else(|words| panic!("{words}: {written}"));
        fs::write(&at, signed).unwrap();
        github.git(&["add", "--", WORKFLOW]);
        github.git(&[
            "commit",
            "-q",
            "-m",
            &format!("chore: timber's {word} proof adds the workflow timber writes"),
        ]);
        let head = github.git(&["rev-parse", "HEAD"]);
        github.git(&["push", "-q", "origin", &github.branch]);
        self.head = Some(head.clone());
        println!(
            "pushed {head} to {}'s {}",
            self.settings.repository, github.branch
        );
        head
    }

    /// The publish of the push's run of `head`, once the run is complete:
    /// a panic where the run's log holds no publish's answer, where the
    /// answer names no repository's component, where it published no
    /// version, where it went to a store other than the registry the
    /// settings name, naming both and the action's input, where it names
    /// no index, and where the run did not conclude success.
    pub(crate) fn answered(&self, head: &str) -> Answered {
        let registry = &self.settings.registry;
        let run = self.github.run_of("push", head, COMPLETES);
        self.github.printed("the push", &run);
        let log = self.log(&run);
        let Some(answer) = publish_answer(&log) else {
            for line in steps_lines(&log) {
                println!("  {line}");
            }
            panic!(
                "the log of {} holds no publish's answer after a line `timber publish ...`",
                run["html_url"]
            );
        };
        let Some(component) = repositorys(&answer) else {
            panic!("the publish's answer names no component {REPOSITORY_COMPONENT}: {answer}");
        };
        let published = &component["value"];
        assert_eq!(
            component["answer"], "ok",
            "the publish of {REPOSITORY_COMPONENT} answered: {component}"
        );
        assert_eq!(
            published["published"], "version",
            "the publish of {REPOSITORY_COMPONENT} published no version: {component}"
        );
        let named = format!("registry {registry}");
        let went = published["store"]["profile"].as_str().unwrap_or_default();
        assert_eq!(
            went,
            named,
            "the publish went to {went:?}, and the sign-in names {named:?}, the action's input \
             being {}",
            input(registry)
        );
        let index = published["index"].as_str().unwrap_or_default();
        let digest = Digest::parse(index)
            .unwrap_or_else(|e| panic!("the publish names no index's digest ({index:?}): {e:?}"));
        assert_eq!(
            run["conclusion"], "success",
            "the push's run {} concluded {}",
            run["html_url"], run["conclusion"]
        );
        Answered {
            published: published.clone(),
            digest,
        }
    }

    /// What the publish put, printed: the repository's component's
    /// version, its tag, its index and where.
    pub(crate) fn print(&self, answered: &Answered) {
        let published = &answered.published;
        println!(
            "the publish put {REPOSITORY_COMPONENT} {} ({}) at {} in {}/{}",
            published["version"].as_str().unwrap_or("no version"),
            published["tag"].as_str().unwrap_or("no tag"),
            published["index"].as_str().unwrap_or("no index"),
            self.settings.registry,
            self.settings.repository.to_lowercase()
        );
    }

    /// The log of `run`, as `gh run view --log` prints it, asked again
    /// while GitHub does not yet give it.
    fn log(&self, run: &Value) -> String {
        let id = run["id"].to_string();
        let repository = &self.github.repository;
        let started = Instant::now();
        loop {
            let ran = self
                .github
                .gh(&["run", "view", &id, "--repo", repository, "--log"]);
            if ran.status.success() {
                return String::from_utf8_lossy(&ran.stdout).to_string();
            }
            assert!(
                started.elapsed() < STARTS,
                "GitHub gave no log of the run {id} within {}s: {}",
                STARTS.as_secs(),
                String::from_utf8_lossy(&ran.stderr)
            );
            sleep(ASKS);
        }
    }
}

impl Drop for Proof {
    /// The policy, the run's own file and the workflow removed by a commit
    /// pushed to the default branch, where the run pushed them, whatever
    /// the run answered; saying what was not removed, and never panicking,
    /// since a drop runs while a failed run unwinds.
    fn drop(&mut self) {
        if self.head.is_none() {
            return;
        }
        let github = &self.github;
        let proof = proof_file(&self.nonce);
        let removed = github
            .try_git(&["rm", "-q", "--", POLICY_FILE, WORKFLOW, &proof])
            .and_then(|_| {
                github.try_git(&[
                    "commit",
                    "-q",
                    "-m",
                    &format!(
                        "chore: timber's {} proof removes its files",
                        self.check.word
                    ),
                ])
            })
            .and_then(|_| github.try_git(&["push", "-q", "origin", &github.branch]));
        if let Err(words) = removed {
            eprintln!(
                "{POLICY_FILE}, {WORKFLOW} and {proof} were not removed from {}'s {}: {words}",
                github.repository, github.branch
            );
        }
    }
}

/// The policy a proof commits: no component, no channel pattern and no
/// installation, so the one component is the repository.
fn policy(check: &Check) -> String {
    format!(
        "# timber's proof of {}, removed at the proof's end.\n# It declares no component, no \
         channel pattern and no installation.\n",
        check.proves
    )
}

/// The drive the repository's variable `TIMBER_DRIVE` names; a panic
/// naming the repository and the variable where it names none.
fn drive(github: &GitHub) -> String {
    let ran = github.gh(&["variable", "get", DRIVE, "--repo", &github.repository]);
    let drive = String::from_utf8_lossy(&ran.stdout).trim().to_string();
    assert!(
        ran.status.success() && !drive.is_empty(),
        "{} sets no variable {DRIVE}, which names the drive its timber workflow publishes to: \
         register it with a staging drive and set {DRIVE} to the drive's id; gh said: {}",
        github.repository,
        String::from_utf8_lossy(&ran.stderr).trim()
    );
    drive
}

/// A word no earlier run's file carries.
fn nonce() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock after 1970")
        .as_secs();
    format!("run{now}-{}", std::process::id())
}

/// The file of the run's own, under `proof/`.
fn proof_file(nonce: &str) -> String {
    format!("proof/{nonce}")
}

/// The action's `registry` input for the sign-in's registry `registry`:
/// its host, the first part of its root, and `timber-input`, a root that
/// the account does not name.
pub(crate) fn input(registry: &str) -> String {
    let mut parts = registry.split('/');
    let host = parts.next().unwrap_or_default();
    let first = parts.next().unwrap_or_default();
    format!("{host}/{first}/{INPUT}")
}

/// The workflow `written` with the job's `TIMBER_CLOUD`, staging's
/// address, and the step's `registry`, `input`, added; the words naming
/// what it does not hold once where it does not.
pub(crate) fn signed_in(written: &str, input: &str) -> Result<String, String> {
    const STEPS: &str = "    steps:\n";
    const WITH: &str = "        with:\n";
    for line in [STEPS, WITH] {
        if written.matches(line).count() != 1 {
            return Err(format!(
                "the written workflow holds no one line `{}` to add the sign-in's lines at",
                line.trim()
            ));
        }
    }
    Ok(written
        .replacen(
            STEPS,
            &format!("    env:\n      TIMBER_CLOUD: {STAGING}\n{STEPS}"),
            1,
        )
        .replacen(WITH, &format!("{WITH}          registry: {input}\n"), 1))
}

/// A line of `gh run view --log`, with its job's name, its step's name
/// and its moment taken off.
fn text_of(line: &str) -> &str {
    let text = line.splitn(3, '\t').nth(2).unwrap_or(line);
    let text = text.trim_start_matches('\u{feff}');
    let (moment, rest) = text.split_once(' ').unwrap_or((text, ""));
    let a_moment = moment.len() >= 20
        && moment.ends_with('Z')
        && moment.as_bytes()[4] == b'-'
        && moment.contains('T');
    if a_moment {
        rest
    } else {
        text
    }
}

/// The publish's answer that timber's action printed in `log`, the text
/// of `gh run view --log`: the JSON document after the action's line
/// `timber publish ...`; none where the log holds no such line, or no
/// document after it.
pub(crate) fn publish_answer(log: &str) -> Option<Value> {
    let lines: Vec<&str> = log.lines().map(text_of).collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("timber publish "))?;
    let after = lines[at + 1..].join("\n");
    serde_json::Deserializer::from_str(&after)
        .into_iter::<Value>()
        .next()?
        .ok()
}

/// The answer of the repository's component in the publish's `answer`.
pub(crate) fn repositorys(answer: &Value) -> Option<&Value> {
    answer["value"]["components"]
        .as_array()?
        .iter()
        .find(|c| c["component"] == REPOSITORY_COMPONENT)
}

/// The lines of `log` of timber's action's step, or every line where none
/// names the action.
fn steps_lines(log: &str) -> Vec<&str> {
    let ours: Vec<&str> = log
        .lines()
        .filter(|l| {
            l.split('\t')
                .nth(1)
                .is_some_and(|s| s.contains("timber-action"))
        })
        .collect();
    if ours.is_empty() {
        log.lines().collect()
    } else {
        ours
    }
}
