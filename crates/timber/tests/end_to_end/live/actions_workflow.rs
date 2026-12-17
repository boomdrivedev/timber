//! The workflow that `timber init actions` writes, run on GitHub on a
//! real push and a real dispatch, in the repository the host names in
//! `env.TIMBER_TOOLS_ACTIONS_WORKFLOW` of its `devenv.local.nix`, as
//! `boomdrivedev/<name>#<token file>`: a repository of boomdrivedev that
//! no channel depends on, and a file holding only a token that may write
//! its contents and its workflows and run its actions, which a person
//! makes. The `gh` is the one the tree pins, `TIMBER_TOOLS_GH_CLI`, never
//! the `gh` on a person's path, and git reads the token alone, none of the
//! host's credentials.
//!
//! The test clones the repository and refuses one whose default branch
//! holds timber's policy file or workflow. On the default branch it
//! commits a policy file that declares nothing, runs the built binary's
//! `timber init actions --branch <default branch>` under a sealed home,
//! the clone's own branches its landing, commits the workflow written,
//! and pushes both commits; the workflow's `push` names that branch. It
//! then dispatches the workflow on that branch, naming the drive, the
//! component and the installation `timber-proof`, and the channel
//! `stable`.
//!
//! For each run it prints the run's address, status and conclusion, each
//! job with its runner and its steps, and what GitHub wrote of each job.
//! For the push it says whether GitHub took the job's blank name for its
//! set of secrets (every-merge-and-each-deploy-runs-one-timber-workflow@7f26827cd36a,
//! proposed): GitHub took it where the job reached a runner, since GitHub
//! resolves that name before a runner takes the job, and did not where
//! the job reached none and GitHub's words name the key. The test passes
//! with either answer, and fails where GitHub gives neither within its
//! waits. The repository sets no `TIMBER_DRIVE` and no
//! `TIMBER_CREDENTIALS`, so the action's step has no drive on the push
//! and no credential on either run, and its outcome is not what the test
//! reads.
//!
//! Whatever the run answered, it pushes a commit that removes the two
//! files, and removes the set of secrets `timber-proof` where the dispatch
//! made it, saying where it could not.
//!
//! Its token is a file a person makes, so it runs by hand under
//! `check-actions-workflow` and in no gate task
//! (no-gate-check-needs-a-persons-sign-in), and it refuses to run, naming
//! the setting, on a host that names no repository, rather than pass
//! without running.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::Value;
use tempfile::TempDir;

use crate::scratch::{git_command, HOME_ENV, POLICY_FILE};

/// The setting a host names the repository by.
const SETTING: &str = "TIMBER_TOOLS_ACTIONS_WORKFLOW";

/// The setting naming the `gh` the tree pins.
const CLI: &str = "TIMBER_TOOLS_GH_CLI";

/// The one owner whose repository the proof runs in.
const OWNER: &str = "boomdrivedev";

/// Where timber writes the workflow, under the checkout's root, and its
/// file's name, by which GitHub dispatches it.
const WORKFLOW: &str = ".github/workflows/timber.yml";
const WORKFLOW_FILE: &str = "timber.yml";

/// The key of the job that names its set of secrets, and of the dispatch's
/// input that gives that name.
const KEY: &str = "environment"; // boom: allow environment

/// The drive, the component and the installation the dispatch names.
const PROOF: &str = "timber-proof";

/// The channel the dispatch names.
const CHANNEL: &str = "stable";

/// The policy the test commits: no component, no channel pattern and no
/// installation.
const POLICY: &str = "\
# timber's proof of its written workflow, removed at the proof's end: it
# declares no component, no channel pattern and no installation.
";

/// How long the test waits for GitHub to start a run, and for a run to
/// complete, and how often it asks.
const STARTS: Duration = Duration::from_secs(180);
const COMPLETES: Duration = Duration::from_secs(1200);
const ASKS: Duration = Duration::from_secs(5);

/// The repository the host names, and the token's file; a panic naming
/// the setting where it names none, or one of another owner.
struct Setting {
    repository: String,
    token: PathBuf,
}

fn setting() -> Setting {
    let named = std::env::var(SETTING).unwrap_or_default();
    let read = named
        .trim()
        .split_once('#')
        .and_then(|(repository, token)| {
            let (owner, name) = repository.split_once('/')?;
            let named = !owner.is_empty() && !name.is_empty() && !name.contains('/');
            (named && !token.is_empty()).then(|| (owner.to_string(), repository, token))
        });
    let Some((owner, repository, token)) = read else {
        panic!(
            "the proof of the written workflow names no repository: set env.{SETTING} in \
             devenv.local.nix to `{OWNER}/<name>#<token file>`, a repository of {OWNER} that \
             no channel depends on, and a file holding only a token that may write its \
             contents and its workflows and run its actions"
        )
    };
    assert!(
        owner == OWNER,
        "{SETTING} names {repository}: the proof runs in a repository of {OWNER} alone"
    );
    Setting {
        repository: repository.to_string(),
        token: PathBuf::from(token),
    }
}

/// The `gh` the tree pins; a panic naming its setting where the shell
/// names none.
fn cli() -> PathBuf {
    match std::env::var_os(CLI) {
        Some(cli) if !cli.is_empty() => PathBuf::from(cli),
        _ => panic!("{CLI} names no gh: run the proof in the repository's devenv shell"),
    }
}

/// The repository the proof stands on: the setting and its token, the
/// clone and its default branch, the commit it pushed, and whether the
/// set of secrets `timber-proof` was there before it.
struct Proof {
    dir: TempDir,
    setting: Setting,
    token: String,
    clone: PathBuf,
    branch: String,
    head: Option<String>,
    had_set: Result<bool, String>,
}

impl Proof {
    /// The repository cloned, its default branch read, and the set of
    /// secrets `timber-proof` looked for; a panic where the branch holds
    /// no commit, or holds timber's policy file or workflow.
    fn new() -> Proof {
        let setting = setting();
        cli();
        let token = fs::read_to_string(&setting.token)
            .unwrap_or_else(|e| panic!("{SETTING} names {}: {e}", setting.token.display()))
            .trim_end()
            .to_string();
        let dir = TempDir::new().unwrap();
        let clone = dir.path().join("clone");
        let mut proof = Proof {
            dir,
            setting,
            token,
            clone,
            branch: String::new(),
            head: None,
            had_set: Ok(false),
        };
        let address = format!("https://github.com/{}.git", proof.setting.repository);
        let clone = proof.clone.to_str().unwrap().to_string();
        proof.git_at(proof.dir.path(), &["clone", "-q", &address, &clone]);
        proof.branch = proof.git(&["symbolic-ref", "--short", "HEAD"]);
        assert!(
            proof
                .try_git(&["rev-parse", "--verify", "-q", "HEAD"])
                .is_ok(),
            "{}'s {} holds no commit: the proof commits on a branch that holds one",
            proof.setting.repository,
            proof.branch
        );
        for file in [POLICY_FILE, WORKFLOW] {
            assert!(
                !proof.clone.join(file).exists(),
                "{}'s {} holds {file}: the proof runs in a repository that no channel \
                 depends on, and removes the files it adds; remove it if a run of the proof \
                 left it",
                proof.setting.repository,
                proof.branch
            );
        }
        proof.had_set = proof.set();
        proof
    }

    /// The policy and the workflow committed on the default branch and
    /// pushed, answering the commit pushed.
    fn push(&mut self) -> String {
        fs::create_dir_all(self.clone.join(".config")).unwrap();
        fs::write(self.clone.join(POLICY_FILE), POLICY).unwrap();
        self.git(&["add", "--", POLICY_FILE]);
        self.git(&["commit", "-q", "-m", "chore: timber's proof lands a policy"]);
        let (code, printed) = self.timber(&["init", "actions", "--branch", &self.branch]);
        assert_eq!(code, 0, "timber init actions: {printed}");
        println!("{printed}");
        self.git(&["add", "--", WORKFLOW]);
        self.git(&[
            "commit",
            "-q",
            "-m",
            "chore: timber's proof adds the workflow timber writes",
        ]);
        let head = self.git(&["rev-parse", "HEAD"]);
        self.git(&["push", "-q", "origin", &self.branch]);
        self.head = Some(head.clone());
        head
    }

    /// The workflow dispatched on the default branch, as the cloud
    /// dispatches it, asked again while GitHub does not yet know it.
    fn dispatch(&self) {
        let path = format!(
            "repos/{}/actions/workflows/{WORKFLOW_FILE}/dispatches",
            self.setting.repository
        );
        let fields = [
            format!("ref={}", self.branch),
            format!("inputs[drive]={PROOF}"),
            format!("inputs[component]={PROOF}"),
            format!("inputs[{KEY}]={PROOF}"),
            format!("inputs[channel]={CHANNEL}"),
        ];
        let mut args = vec![
            "api",
            "--hostname",
            "github.com",
            "-X",
            "POST",
            path.as_str(),
        ];
        for field in &fields {
            args.extend(["-f", field.as_str()]);
        }
        let started = Instant::now();
        loop {
            let ran = self.gh(&args);
            if ran.status.success() {
                return;
            }
            assert!(
                started.elapsed() < STARTS,
                "GitHub did not take the dispatch of {WORKFLOW_FILE} within {}s: {}",
                STARTS.as_secs(),
                String::from_utf8_lossy(&ran.stderr)
            );
            sleep(ASKS);
        }
    }

    /// The run of the workflow that `event` started at the pushed commit,
    /// once it is complete; a panic where GitHub starts none, or completes
    /// none, within the waits.
    fn run_of(&self, event: &str) -> Value {
        let head = self.head.as_deref().expect("the proof pushed");
        let path = format!(
            "repos/{}/actions/runs?event={event}&head_sha={head}",
            self.setting.repository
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
        let path = format!("repos/{}/actions/runs/{id}", self.setting.repository);
        println!("waiting for the {event} run {id} to complete");
        let started = Instant::now();
        loop {
            let run = self.json(&path);
            if run["status"].as_str() == Some("completed") {
                return run;
            }
            assert!(
                started.elapsed() < COMPLETES,
                "the {event} run {} did not complete within {}s",
                run["html_url"],
                COMPLETES.as_secs()
            );
            sleep(ASKS);
        }
    }

    /// The jobs of `run`, as GitHub holds them.
    fn jobs(&self, run: &Value) -> Vec<Value> {
        let path = format!(
            "repos/{}/actions/runs/{}/jobs",
            self.setting.repository, run["id"]
        );
        self.json(&path)["jobs"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    }

    /// What GitHub wrote of `run`: each check run of its check suite, by
    /// its title, summary and annotations, which hold the words of a job
    /// GitHub did not run, and of a run with no job; and, where the token
    /// may not read them, why.
    fn words(&self, run: &Value) -> Vec<String> {
        let repository = &self.setting.repository;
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

    /// Whether the repository holds the set of secrets `timber-proof`, or
    /// why that was not read.
    fn set(&self) -> Result<bool, String> {
        let path = format!("repos/{}/{KEY}s/{PROOF}", self.setting.repository);
        match self.read(&path) {
            Ok(_) => Ok(true),
            Err(why) if why.contains("HTTP 404") => Ok(false),
            Err(why) => Err(why),
        }
    }

    /// What GitHub answers at `path`, as JSON, or `gh`'s words where it
    /// answers none.
    fn read(&self, path: &str) -> Result<Value, String> {
        let ran = self
            .try_gh(&["api", "--hostname", "github.com", path])
            .map_err(|e| format!("gh could not be started: {e}"))?;
        if !ran.status.success() {
            return Err(String::from_utf8_lossy(&ran.stderr).trim().to_string());
        }
        serde_json::from_slice(&ran.stdout).map_err(|e| format!("gh answered no JSON: {e}"))
    }

    /// The built binary run in the clone, its home and its configuration,
    /// state, cache and data folders in the test's directory, and its
    /// landing the clone's own branches; its exit code and what it printed.
    fn timber(&self, args: &[&str]) -> (i32, String) {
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
    fn git(&self, args: &[&str]) -> String {
        self.git_at(&self.clone, args)
    }

    /// git at `dir`, as [`Proof::try_git_at`] runs it; a panic with its
    /// words where it fails.
    fn git_at(&self, dir: &Path, args: &[&str]) -> String {
        self.try_git_at(dir, args)
            .unwrap_or_else(|words| panic!("git {}: {words}", args.join(" ")))
    }

    /// git in the clone, answering git's words where it fails.
    fn try_git(&self, args: &[&str]) -> Result<String, String> {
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
            .env("TIMBER_PROOF_TOKEN", &self.setting.token)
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
    fn gh(&self, args: &[&str]) -> Output {
        self.try_gh(args)
            .unwrap_or_else(|e| panic!("{} could not be started: {e}", cli().display()))
    }

    /// [`Proof::gh`], answering why where `gh` could not be started.
    fn try_gh(&self, args: &[&str]) -> std::io::Result<Output> {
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

    /// What GitHub answers at `path`, as JSON; a panic with `gh`'s words
    /// where it answers none.
    fn json(&self, path: &str) -> Value {
        self.read(path)
            .unwrap_or_else(|why| panic!("gh api {path}: {why}"))
    }
}

impl Drop for Proof {
    /// The policy and the workflow removed by a commit pushed to the
    /// default branch, where the run pushed them, and the set of secrets
    /// `timber-proof` removed where the run made it, whatever the run
    /// answered; saying what was not removed, and never panicking, since a
    /// drop runs while a failed run unwinds.
    fn drop(&mut self) {
        if self.head.is_none() {
            return;
        }
        let removed = self
            .try_git(&["rm", "-q", "--", POLICY_FILE, WORKFLOW])
            .and_then(|_| {
                self.try_git(&[
                    "commit",
                    "-q",
                    "-m",
                    "chore: timber's proof removes its policy and workflow",
                ])
            })
            .and_then(|_| self.try_git(&["push", "-q", "origin", &self.branch]));
        if let Err(words) = removed {
            eprintln!(
                "{POLICY_FILE} and {WORKFLOW} were not removed from {}'s {}: {words}",
                self.setting.repository, self.branch
            );
        }
        if self.had_set == Ok(false) && self.set() == Ok(true) {
            let path = format!("repos/{}/{KEY}s/{PROOF}", self.setting.repository);
            match self.try_gh(&["api", "--hostname", "github.com", "-X", "DELETE", &path]) {
                Ok(ran) if ran.status.success() => {}
                Ok(ran) => eprintln!(
                    "the set of secrets {PROOF} was not removed: {}",
                    String::from_utf8_lossy(&ran.stderr)
                ),
                Err(e) => eprintln!(
                    "the set of secrets {PROOF} was not removed: gh could not be started: {e}"
                ),
            }
        }
    }
}

/// What GitHub did with `run`, printed: its address, status and
/// conclusion, each job with its runner and its steps, and GitHub's words.
/// Answers whether a job of the run reached a runner, and GitHub's words.
fn printed(proof: &Proof, what: &str, run: &Value) -> (bool, Vec<String>) {
    println!("{what}: {}", run["html_url"].as_str().unwrap_or("a run"));
    println!(
        "  {}, {}",
        run["status"].as_str().unwrap_or("no status"),
        run["conclusion"].as_str().unwrap_or("no conclusion")
    );
    let jobs = proof.jobs(run);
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
    let words = proof.words(run);
    for word in &words {
        println!("  {word}");
    }
    (reached, words)
}

#[test]
fn the_written_workflow_on_a_push_and_a_dispatch() {
    let mut proof = Proof::new();
    let head = proof.push();
    println!(
        "pushed {head} to {}'s {}",
        proof.setting.repository, proof.branch
    );

    let run = proof.run_of("push");
    let (reached, words) = printed(&proof, "the push", &run);
    if reached {
        println!("GitHub took the job's blank `{KEY}` name on the push: the job reached a runner");
    } else {
        let named: Vec<&String> = words.iter().filter(|w| w.contains(KEY)).collect();
        assert!(
            !named.is_empty(),
            "the push's job reached no runner, and GitHub's words name no `{KEY}`, so the \
             run does not say whether GitHub took the job's blank `{KEY}` name: {}",
            run["html_url"]
        );
        println!(
            "GitHub did not take the job's blank `{KEY}` name on the push: the job reached \
             no runner, and GitHub's words name the key:"
        );
        for word in named {
            println!("  {word}");
        }
    }

    proof.dispatch();
    let run = proof.run_of("workflow_dispatch");
    let (reached, _) = printed(&proof, "the dispatch", &run);
    println!(
        "the dispatch's job {} a runner",
        if reached { "reached" } else { "reached no" }
    );
    match (&proof.had_set, proof.set()) {
        (Ok(before), Ok(after)) => println!(
            "the repository held {}the `{KEY}` {PROOF} before the push, and holds {}it after \
             the dispatch",
            if *before { "" } else { "no " },
            if after { "" } else { "no " }
        ),
        (before, after) => println!(
            "the `{KEY}` {PROOF} was not read: before the push, {before:?}; after the \
             dispatch, {after:?}"
        ),
    }
}
