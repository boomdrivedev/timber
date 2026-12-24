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
//! writes a policy file that declares nothing, runs the built binary's
//! `timber init actions --branch <default branch>` under a sealed home,
//! the clone's own branches its landing, and commits the policy and the
//! workflow written from it in one commit, as a new repository does
//! (the-policy-is-read-from-a-landed-revision), and pushes it; the
//! workflow's `push` names that branch. It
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
//! waits. The repository sets no `TIMBER_DRIVE` and its set of secrets no
//! `SECRETSPEC_PROVIDER`, so the action's step has no drive on the push
//! and no store of credentials on either run, and its outcome is not what
//! the test reads.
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
use std::path::PathBuf;
use std::thread::sleep;
use std::time::{Duration, Instant};

use super::github::{GitHub, ASKS, STARTS, WORKFLOW};
use crate::scratch::POLICY_FILE;

/// The setting a host names the repository by.
const SETTING: &str = "TIMBER_TOOLS_ACTIONS_WORKFLOW";

/// The one owner whose repository the proof runs in.
const OWNER: &str = "boomdrivedev";

/// The workflow's file's name, by which GitHub dispatches it.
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

/// How long the test waits for a run to complete.
const COMPLETES: Duration = Duration::from_secs(1200);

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

/// The repository the proof stands on, cloned, the commit it pushed, and
/// whether the set of secrets `timber-proof` was there before it.
struct Proof {
    github: GitHub,
    head: Option<String>,
    had_set: Result<bool, String>,
}

impl Proof {
    /// The repository cloned, its default branch read, and the set of
    /// secrets `timber-proof` looked for; a panic where the branch holds
    /// no commit, or holds timber's policy file or workflow.
    fn new() -> Proof {
        let setting = setting();
        let github = GitHub::cloned(&setting.repository, &setting.token, SETTING);
        github.holds_none(&[POLICY_FILE, WORKFLOW]);
        let mut proof = Proof {
            github,
            head: None,
            had_set: Ok(false),
        };
        proof.had_set = proof.set();
        proof
    }

    /// The policy and the workflow committed on the default branch in one
    /// commit and pushed, answering the commit pushed.
    fn push(&mut self) -> String {
        let github = &self.github;
        fs::create_dir_all(github.clone.join(".config")).unwrap();
        fs::write(github.clone.join(POLICY_FILE), POLICY).unwrap();
        let (code, printed) = github.timber(&["init", "actions", "--branch", &github.branch]);
        assert_eq!(code, 0, "timber init actions: {printed}");
        println!("{printed}");
        github.git(&["add", "--", POLICY_FILE, WORKFLOW]);
        github.git(&[
            "commit",
            "-q",
            "-m",
            "chore: timber's proof adds its policy and the workflow timber writes",
        ]);
        let head = github.git(&["rev-parse", "HEAD"]);
        github.git(&["push", "-q", "origin", &github.branch]);
        self.head = Some(head.clone());
        head
    }

    /// The workflow dispatched on the default branch, as the cloud
    /// dispatches it, asked again while GitHub does not yet know it.
    fn dispatch(&self) {
        let path = format!(
            "repos/{}/actions/workflows/{WORKFLOW_FILE}/dispatches",
            self.github.repository
        );
        let fields = [
            format!("ref={}", self.github.branch),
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
            let ran = self.github.gh(&args);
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
    /// once it is complete.
    fn run_of(&self, event: &str) -> serde_json::Value {
        let head = self.head.as_deref().expect("the proof pushed");
        self.github.run_of(event, head, COMPLETES)
    }

    /// Whether the repository holds the set of secrets `timber-proof`, or
    /// why that was not read.
    fn set(&self) -> Result<bool, String> {
        let path = format!("repos/{}/{KEY}s/{PROOF}", self.github.repository);
        match self.github.read(&path) {
            Ok(_) => Ok(true),
            Err(why) if why.contains("HTTP 404") => Ok(false),
            Err(why) => Err(why),
        }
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
        let github = &self.github;
        let removed = github
            .try_git(&["rm", "-q", "--", POLICY_FILE, WORKFLOW])
            .and_then(|_| {
                github.try_git(&[
                    "commit",
                    "-q",
                    "-m",
                    "chore: timber's proof removes its policy and workflow",
                ])
            })
            .and_then(|_| github.try_git(&["push", "-q", "origin", &github.branch]));
        if let Err(words) = removed {
            eprintln!(
                "{POLICY_FILE} and {WORKFLOW} were not removed from {}'s {}: {words}",
                github.repository, github.branch
            );
        }
        if self.had_set == Ok(false) && self.set() == Ok(true) {
            let path = format!("repos/{}/{KEY}s/{PROOF}", github.repository);
            match github.try_gh(&["api", "--hostname", "github.com", "-X", "DELETE", &path]) {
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

#[test]
fn the_written_workflow_on_a_push_and_a_dispatch() {
    let mut proof = Proof::new();
    let head = proof.push();
    println!(
        "pushed {head} to {}'s {}",
        proof.github.repository, proof.github.branch
    );

    let run = proof.run_of("push");
    let (reached, words) = proof.github.printed("the push", &run);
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
    let (reached, _) = proof.github.printed("the dispatch", &run);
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
