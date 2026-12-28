//! A job's publish to the registry that staging's sign-in names, run on
//! GitHub on a real push, in the repository the host names in
//! `env.TIMBER_TOOLS_SIGN_IN_REPOSITORY` of its `devenv.local.nix`,
//! `<owner>/<name>`, a repository registered with a staging drive that no
//! channel depends on. `env.TIMBER_TOOLS_SIGN_IN_REGISTRY` names the
//! drive's registry as the sign-in names it, `<name>/<path>`, and
//! `env.TIMBER_TOOLS_SIGN_IN_TOKEN` the file of a token, which a person
//! makes, that may push to the repository, write its workflows, run its
//! actions and read its packages in that registry. The `gh` is the one
//! the tree pins, `TIMBER_TOOLS_GH_CLI`, never the `gh` on a person's
//! path, and git reads the token alone, none of the host's credentials.
//!
//! The test reads the repository's variable `TIMBER_DRIVE`, clones the
//! repository, and refuses one whose default branch holds timber's policy
//! file or workflow. On the default branch it commits a policy file that
//! declares nothing, so the one component is the repository, a file of
//! the run's own under `proof/` with a fix's subject, so the publish
//! derives a new version, and the workflow that the built binary's
//! `timber init actions --branch <default branch>` writes. It adds two
//! lines to the workflow by hand: the job's `TIMBER_CLOUD`, staging's
//! address, and the step's `registry`, which timber's action requires and
//! logs in to, a root under the registry's host that the account does not
//! name. It pushes, and waits for the push's run to complete.
//!
//! It passes only where the run concludes success, the publish's answer
//! that timber's action prints in the run's log names the store
//! `registry <name>/<path>` and a version's index, and the registry serves
//! that index in `<name>/<path>/<owner>/<name>`, read through timber's
//! registry profile with the token as the host's Docker credential. A
//! publish to the action's input, or to any registry but the sign-in's,
//! fails naming both
//! (timber-binds-the-registry-of-the-checkouts-drive,
//! a-change-of-registry-takes-effect-at-the-next-publish).
//!
//! Whatever the run answered, it pushes a commit that removes the three
//! files, saying where it could not. The published version stays where it
//! was published (a-published-version-stays-where-it-was-published), and
//! the test prints its version, its tag and its registry.
//!
//! Its token is a file a person makes, so it runs by hand under
//! `check-sign-in-registry` and in no gate task
//! (no-gate-check-needs-a-persons-sign-in), and it refuses to run, naming
//! each setting the host does not name, before anything reaches GitHub,
//! rather than pass without running.

use std::fs;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::{json, Value};
use timber_command::profiles::store::registry::Registry;
use timber_seams::{Digest, Held, Manifest, RepositoryName, Store, REPOSITORY_COMPONENT};

use super::github::{GitHub, ASKS, STARTS, WORKFLOW};
use crate::scratch::POLICY_FILE;

/// The settings a host names the check's repository, registry and token
/// by.
const REPOSITORY: &str = "TIMBER_TOOLS_SIGN_IN_REPOSITORY";
const REGISTRY: &str = "TIMBER_TOOLS_SIGN_IN_REGISTRY";
const TOKEN: &str = "TIMBER_TOOLS_SIGN_IN_TOKEN";

/// The repository's variable that names the drive its workflow publishes
/// to.
const DRIVE: &str = "TIMBER_DRIVE";

/// Staging's address, the cloud the job trades at.
const STAGING: &str = "https://timber.codecorral.dev";

/// The path, under the registry's host and the first part of its root,
/// that the action's `registry` input names.
const INPUT: &str = "timber-input";

/// The policy the test commits: no component, no channel pattern and no
/// installation, so the one component is the repository.
const POLICY: &str = "\
# timber's proof of a job's publish to its sign-in's registry, removed at
# the proof's end: it declares no component, no channel pattern and no
# installation.
";

/// How long the test waits for the push's run to complete.
const COMPLETES: Duration = Duration::from_secs(900);

/// The check's settings: the repository, `<owner>/<name>`; the drive's
/// registry as the sign-in names it, `<name>/<path>`; and the token's
/// file.
#[derive(Debug, PartialEq, Eq)]
struct Settings {
    repository: String,
    registry: String,
    token: PathBuf,
}

/// The check's settings as `var` answers each, or words naming each
/// setting that is missing, empty or of no form, and what it holds.
fn settings(var: impl Fn(&str) -> Option<String>) -> Result<Settings, String> {
    let read = |name: &str| {
        var(name)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    };
    let mut wanting = Vec::new();
    let repository = read(REPOSITORY).filter(|named| {
        named.split_once('/').is_some_and(|(owner, name)| {
            !owner.is_empty() && !name.is_empty() && !name.contains('/')
        })
    });
    if repository.is_none() {
        wanting.push(format!(
            "{REPOSITORY}, `<owner>/<name>`, a repository registered with a staging drive that \
             no channel depends on"
        ));
    }
    let registry = read(REGISTRY).filter(|named| Registry::new(named).is_ok());
    if registry.is_none() {
        wanting.push(format!(
            "{REGISTRY}, `<name>/<path>`, the drive's registry as staging's sign-in names it, \
             such as `ghcr.io/acme-inc/shop`"
        ));
    }
    let token = read(TOKEN);
    if token.is_none() {
        wanting.push(format!(
            "{TOKEN}, the file of a token that may push to the repository, write its \
             workflows, run its actions and read its packages in that registry"
        ));
    }
    match (repository, registry, token) {
        (Some(repository), Some(registry), Some(token)) => Ok(Settings {
            repository,
            registry,
            token: PathBuf::from(token),
        }),
        _ => Err(format!(
            "the proof of a job's publish to its sign-in's registry runs only where the host \
             names each of its settings: in devenv.local.nix, set env.{}",
            wanting.join("; set env.")
        )),
    }
}

/// The repository the proof stands on, the settings it was given, the
/// word of its own file under `proof/`, and the commit it pushed.
struct Proof {
    github: GitHub,
    settings: Settings,
    nonce: String,
    head: Option<String>,
}

impl Proof {
    /// The settings read, the repository's drive read, the repository
    /// cloned and its default branch read; a panic naming each setting
    /// the host does not name before anything reaches GitHub, naming the
    /// repository and `TIMBER_DRIVE` where it sets none, and where the
    /// branch holds no commit, or holds timber's policy file or workflow.
    fn new() -> Proof {
        let settings =
            settings(|name| std::env::var(name).ok()).unwrap_or_else(|words| panic!("{words}"));
        let mut github = GitHub::new(&settings.repository, &settings.token, TOKEN);
        let drive = drive(&github);
        println!("{} publishes to the drive {drive}", settings.repository);
        github.clone_default_branch();
        let nonce = nonce();
        github.holds_none(&[POLICY_FILE, WORKFLOW, &proof_file(&nonce)]);
        Proof {
            github,
            settings,
            nonce,
            head: None,
        }
    }

    /// The policy, the run's own file and the workflow, with its two lines
    /// added, committed on the default branch and pushed, answering the
    /// commit pushed.
    fn push(&mut self) -> String {
        let github = &self.github;
        let proof = proof_file(&self.nonce);
        fs::create_dir_all(github.clone.join(".config")).unwrap();
        fs::write(github.clone.join(POLICY_FILE), POLICY).unwrap();
        github.git(&["add", "--", POLICY_FILE]);
        github.git(&[
            "commit",
            "-q",
            "-m",
            "chore: timber's sign-in proof lands a policy",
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
            "chore: timber's sign-in proof adds the workflow timber writes",
        ]);
        let head = github.git(&["rev-parse", "HEAD"]);
        github.git(&["push", "-q", "origin", &github.branch]);
        self.head = Some(head.clone());
        head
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
                    "chore: timber's sign-in proof removes its files",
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
fn input(registry: &str) -> String {
    let mut parts = registry.split('/');
    let host = parts.next().unwrap_or_default();
    let first = parts.next().unwrap_or_default();
    format!("{host}/{first}/{INPUT}")
}

/// The workflow `written` with the job's `TIMBER_CLOUD`, staging's
/// address, and the step's `registry`, `input`, added; the words naming
/// what it does not hold once where it does not.
fn signed_in(written: &str, input: &str) -> Result<String, String> {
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
fn publish_answer(log: &str) -> Option<Value> {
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
fn repositorys(answer: &Value) -> Option<&Value> {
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

/// The Docker configuration in `dir` that gives `token` for `host`, which
/// timber's registry profile reads through `DOCKER_CONFIG`.
fn docker_config(dir: &Path, host: &str, token: &str) -> PathBuf {
    let config = dir.join("docker");
    fs::create_dir_all(&config).unwrap();
    let auth = STANDARD.encode(format!("x-access-token:{token}"));
    let file = json!({ "auths": { host: { "auth": auth } } });
    fs::write(config.join("config.json"), file.to_string()).unwrap();
    config
}

#[test]
fn a_jobs_publish_goes_to_the_registry_its_sign_in_names() {
    let mut proof = Proof::new();
    let head = proof.push();
    let (repository, registry) = (&proof.settings.repository, &proof.settings.registry);
    println!("pushed {head} to {repository}'s {}", proof.github.branch);

    let run = proof.github.run_of("push", &head, COMPLETES);
    proof.github.printed("the push", &run);
    let log = proof.log(&run);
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
        "the publish went to {went:?}, and the sign-in names {named:?}, the action's input being \
         {}",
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

    let (owner, name) = repository.split_once('/').unwrap();
    let host = registry.split('/').next().unwrap();
    let token = fs::read_to_string(&proof.settings.token).unwrap();
    let config = docker_config(proof.github.dir.path(), host, token.trim_end());
    std::env::set_var("DOCKER_CONFIG", &config);
    let served = Registry::new(registry)
        .expect("a registry's host and root")
        .for_repository(Ok(RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }));
    let held = served.read(&digest);
    assert!(
        matches!(held, Ok(Held::Manifest(Manifest::Index(_)))),
        "{registry}/{owner}/{name} answered {index} with {held:?}, where the publish put an \
         index"
    );
    println!(
        "the publish put {REPOSITORY_COMPONENT} {} ({}) at {index} in {registry}/{}",
        published["version"].as_str().unwrap_or("no version"),
        published["tag"].as_str().unwrap_or("no tag"),
        repository.to_lowercase()
    );
}

#[test]
fn each_missing_setting_is_named() {
    let of = |pairs: &[(&str, &str)]| {
        let map: std::collections::BTreeMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        settings(move |name| map.get(name).cloned())
    };
    let words = of(&[]).expect_err("no setting was named");
    for setting in [REPOSITORY, REGISTRY, TOKEN] {
        assert!(words.contains(setting), "{words}");
    }

    let words = of(&[(REPOSITORY, "acme/proof"), (TOKEN, " ")]).expect_err("two were named");
    assert!(!words.contains(REPOSITORY), "{words}");
    assert!(words.contains(REGISTRY) && words.contains(TOKEN), "{words}");

    let named = [
        (REPOSITORY, "acme/proof"),
        (REGISTRY, "ghcr.io/acme-inc/shop"),
        (TOKEN, "/tmp/token"),
    ];
    for (setting, value) in [
        (REPOSITORY, "acme"),
        (REPOSITORY, "acme/proof/more"),
        (REGISTRY, "ghcr.io"),
        (REGISTRY, "https://ghcr.io/acme-inc/shop"),
    ] {
        let mut one_wrong: Vec<(&str, &str)> = named
            .iter()
            .copied()
            .filter(|(n, _)| *n != setting)
            .collect();
        one_wrong.push((setting, value));
        let words = of(&one_wrong).expect_err(value);
        assert!(words.contains(setting), "{value}: {words}");
        for other in [REPOSITORY, REGISTRY, TOKEN]
            .iter()
            .filter(|o| **o != setting)
        {
            assert!(!words.contains(other), "{value}: {words}");
        }
    }

    assert_eq!(
        of(&named),
        Ok(Settings {
            repository: "acme/proof".into(),
            registry: "ghcr.io/acme-inc/shop".into(),
            token: PathBuf::from("/tmp/token"),
        })
    );
}

#[test]
fn the_publishs_answer_is_read_from_the_actions_log() {
    let step = "timber\tRun boomdrivedev/timber-action@v1";
    let answer = json!({
        "answer": "ok",
        "value": { "components": [{
            "component": REPOSITORY_COMPONENT,
            "answer": "ok",
            "value": {
                "published": "version",
                "store": { "seam": "store", "profile": "registry ghcr.io/acme-inc/shop" },
            },
        }]},
    });
    let mut log = vec![format!(
        "{step}\t2026-12-19T10:00:00.0000000Z timber publish abc --branch main --json"
    )];
    for line in serde_json::to_string_pretty(&answer).unwrap().lines() {
        log.push(format!("{step}\t2026-12-19T10:00:01.0000000Z {line}"));
    }
    log.push(format!(
        "{step}\t2026-12-19T10:00:02.0000000Z timber follow 0.1.1"
    ));
    let read = publish_answer(&log.join("\n")).expect("an answer");
    assert_eq!(read, answer);
    assert_eq!(
        repositorys(&read).unwrap()["value"]["store"]["profile"],
        "registry ghcr.io/acme-inc/shop"
    );
    assert_eq!(publish_answer(&log[1..].join("\n")), None);
}

#[test]
fn the_written_workflow_takes_the_sign_ins_two_lines() {
    let written = "jobs:\n  timber:\n    runs-on: x\n    steps:\n      - uses: a@v1\n        \
                   with:\n          drive: d\n";
    let signed = signed_in(written, &input("ghcr.io/acme-inc/shop")).unwrap();
    assert_eq!(
        signed,
        "jobs:\n  timber:\n    runs-on: x\n    env:\n      TIMBER_CLOUD: \
         https://timber.codecorral.dev\n    steps:\n      - uses: a@v1\n        with:\n          \
         registry: ghcr.io/acme-inc/timber-input\n          drive: d\n"
    );
    assert!(signed_in("jobs: {}\n", "r").is_err());
}
