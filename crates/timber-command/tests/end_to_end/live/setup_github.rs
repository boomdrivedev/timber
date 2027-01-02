//! `timber init` run against GitHub, in the repository the host names in
//! `env.TIMBER_TOOLS_SETUP_GITHUB` of its `devenv.local.nix`, as
//! `<owner>/<name>#<token file>`: a repository on github.com that no
//! channel depends on, and a file holding only a token that may administer
//! it and write its secrets and variables, which a person makes. The `gh`
//! is the one the tree pins, `TIMBER_TOOLS_GH_CLI`, never the `gh` on a
//! person's path, and the keys are in a file of the test's own scratch
//! folder, so no provider's service is reached
//! (timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->
//!
//! The test clones the repository and refuses one whose default branch
//! holds timber's policy file, or one that holds a place of either name it
//! uses or any with timber's mark, which the setup would remove. It makes
//! one place with no mark. In the clone alone, whose own branches are the
//! landing, it commits a policy that declares the installation
//! `timber-proof-setup`, and pushes nothing. The built binary's `timber
//! init` then makes the installation's place, and GitHub is read: its
//! mark, the default branch alone and the address, and no secret, since
//! the file opens with no sign-in.
//! A second run changes none of it; with a policy without the installation, a
//! run with nobody there leaves it, and one in a terminal removes it after the
//! yes; and the place with no mark is as the test made it, until
//! the test removes it. Whatever the run answered, both are removed at its
//! end, saying where one could not be.
//!
//! Its token is a file a person makes, so it runs by hand under
//! `check-setup-github` and in no gate task
//! (no-gate-check-needs-a-persons-sign-in), and it refuses to run, naming
//! the setting, on a host that names no repository, rather than pass
//! without running.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::github::{cli, GitHub};
use crate::scratch::POLICY_FILE;
use crate::terminal::Terminal;

/// The setting a host names the repository by.
const SETTING: &str = "TIMBER_TOOLS_SETUP_GITHUB";

/// GitHub's word for a place, in the paths of its API.
const PLACES: &str = "environments"; // boom: allow environment

/// The installation the policy declares, and the place with no mark.
const PROOF: &str = "timber-proof-setup";
/// The installation's mark, and the name of its place on GitHub.
const MARK: &str = "repository/timber-proof-setup";
const PLACE: &str = "repository-timber-proof-setup";
const UNMARKED: &str = "timber-proof-unmarked";

/// The key the installation's target names, and its value.
const KEY: &str = "TIMBER_PROOF_KEY";
const VALUE: &str = "timber-proof-value";

/// The policy that declares the installation, whose keys are in a file
/// under `keys`.
fn policy(keys: &Path) -> String {
    format!(
        "[secrets]\n\
         store = \"dotenv://{}/{{installation}}\"\n\
         sign_in = []\n\n\
         [installations.{PROOF}]\n\
         channel = \"stable\"\n\
         runs = {{ ci = \"github-actions\" }}\n\n\
         [installations.{PROOF}.target.nix_cache]\n\
         cachix = \"timber-proof\"\n\
         build = \"packages\"\n\
         list = \"set\"\n\
         credentials = {{ CACHIX_AUTH_TOKEN = \"{KEY}\" }}\n",
        keys.display()
    )
}

/// The repository the host names, `<owner>/<name>`, and the token's file;
/// a panic naming the setting where it names none.
fn setting() -> (String, PathBuf) {
    let named = std::env::var(SETTING).unwrap_or_default();
    let read = named
        .trim()
        .split_once('#')
        .and_then(|(repository, token)| {
            let (owner, name) = repository.split_once('/')?;
            let named = !owner.is_empty() && !name.is_empty() && !name.contains('/');
            (named && !token.is_empty()).then(|| (repository.to_string(), PathBuf::from(token)))
        });
    read.unwrap_or_else(|| {
        panic!(
            "the proof of timber init names no repository: set env.{SETTING} in \
             devenv.local.nix to `<owner>/<name>#<token file>`, a repository on github.com \
             that no channel depends on, and a file holding only a token that may administer \
             it and write its secrets and variables"
        )
    })
}

/// The repository the proof stands on, cloned.
struct Proof {
    github: GitHub,
}

impl Proof {
    fn new() -> Proof {
        let (repository, token) = setting();
        let github = GitHub::cloned(&repository, &token, SETTING);
        github.holds_none(&[POLICY_FILE]);
        let places = github.json(&format!("repos/{repository}/{PLACES}?per_page=100"));
        for place in places[PLACES].as_array().into_iter().flatten() {
            let name = place["name"].as_str().expect("a place has a name");
            assert!(
                name != PLACE && name != UNMARKED,
                "{repository} holds {name}: remove it if a run of the proof left it"
            );
            let path = format!("repos/{repository}/{PLACES}/{name}/variables/TIMBER_INSTALLATION");
            assert!(
                github.read(&path).is_err(),
                "{repository} holds {name} with timber's mark, which the proof would remove: \
                 the proof runs in a repository that no channel depends on"
            );
        }
        let bin = github.dir.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        symlink(cli(), bin.join("gh")).unwrap();
        let proof = Proof { github };
        fs::create_dir_all(proof.keys()).unwrap();
        fs::write(proof.keys().join(PLACE), "").unwrap();
        proof.write("PUT", &proof.at(UNMARKED, ""));
        proof
    }

    /// The folder that holds each place's keys, a file for each.
    fn keys(&self) -> PathBuf {
        self.github.dir.path().join("keys")
    }

    /// The path of `rest` of the place `name`.
    fn at(&self, name: &str, rest: &str) -> String {
        format!("repos/{}/{PLACES}/{name}{rest}", self.github.repository)
    }

    /// `method` at `path`, which GitHub must take.
    fn write(&self, method: &str, path: &str) {
        let ran = self
            .github
            .gh(&["api", "--hostname", "github.com", "-X", method, path]);
        assert!(
            ran.status.success(),
            "{method} {path}: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
    }

    /// `policy` committed on the clone's default branch, and not pushed.
    fn land(&self, policy: &str) {
        let github = &self.github;
        fs::create_dir_all(github.clone.join(".config")).unwrap();
        fs::write(github.clone.join(POLICY_FILE), policy).unwrap();
        github.git(&["add", "--", POLICY_FILE]);
        github.git(&["commit", "-q", "-m", "chore: timber's proof lands a policy"]);
    }

    /// `timber init` for the drive `local`, which names no drive on
    /// GitHub: its exit and what it printed, which holds no value of a key.
    fn init(&self) -> (i32, String) {
        let (args, env) = self.run();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let (code, printed) = self.github.timber_with(&args, &env);
        assert!(!printed.contains(VALUE), "{printed}");
        println!("{printed}");
        (code, printed)
    }

    /// [`Proof::init`] in a terminal, whose one question, of the removal, is
    /// answered yes.
    fn removes(&self) -> (Option<i32>, String) {
        let (args, env) = self.run();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let mut command = self.github.command(&args, &env);
        command.env("TERM", "xterm").env_remove("GITHUB_ACTIONS");
        let mut terminal = Terminal::run(command);
        terminal.waits_for("remove what is named?");
        terminal.pastes("y\r");
        terminal.ended()
    }

    /// The arguments and the variables of `timber init`.
    fn run(&self) -> (Vec<String>, Vec<(&'static str, String)>) {
        let bin = self.github.dir.path().join("bin");
        let path = std::env::var("PATH").unwrap_or_default();
        let env = vec![
            ("PATH", format!("{}:{path}", bin.display())),
            ("GH_TOKEN", self.github.token().to_string()),
            (
                "GH_CONFIG_DIR",
                self.github.dir.path().join("gh").display().to_string(),
            ),
        ];
        let branch = &self.github.branch;
        let args = ["init", "--drive", "local", "--branch", branch.as_str()];
        (args.map(str::to_string).to_vec(), env)
    }

    /// What GitHub holds of the installation's place: its rule, its
    /// patterns, its variables and its secrets, each with when it was last
    /// written where GitHub says.
    fn held(&self) -> [Value; 4] {
        ["", "/deployment-branch-policies", "/variables", "/secrets"]
            .map(|rest| self.github.json(&self.at(PLACE, rest)))
    }
}

impl Drop for Proof {
    /// Both places removed, whatever the run answered; saying what was
    /// not, and never panicking, since a drop runs while a failed run
    /// unwinds.
    fn drop(&mut self) {
        for name in [PLACE, UNMARKED] {
            let path = self.at(name, "");
            if self.github.read(&path).is_err() {
                continue;
            }
            let args = ["api", "--hostname", "github.com", "-X", "DELETE", &path];
            match self.github.try_gh(&args) {
                Ok(ran) if ran.status.success() => {}
                Ok(ran) => eprintln!(
                    "{name} was not removed: {}",
                    String::from_utf8_lossy(&ran.stderr)
                ),
                Err(e) => eprintln!("{name} was not removed: gh could not be started: {e}"),
            }
        }
    }
}

/// The text at `key` of each entry of `list`.
fn each<'v>(list: &'v Value, key: &str) -> Vec<&'v str> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry[key].as_str())
        .collect()
}

#[test]
fn an_installations_place_is_made_left_and_removed() {
    let proof = Proof::new();
    let keys = proof.keys().join(PLACE);
    proof.land(&policy(&proof.keys()));

    let (code, printed) = proof.init();
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.contains(&format!("{KEY} for {MARK} is missing")),
        "{printed}"
    );
    let held = proof.held();
    let [rule, patterns, variables, secrets] = &held;
    assert_eq!(
        rule["deployment_branch_policy"]["custom_branch_policies"], true,
        "{rule}"
    );
    assert_eq!(
        each(&patterns["branch_policies"], "name"),
        [proof.github.branch.as_str()]
    );
    let variable = |name: &str| {
        let list = variables["variables"].as_array().into_iter().flatten();
        list.filter(|v| v["name"] == name)
            .find_map(|v| v["value"].as_str())
    };
    assert_eq!(variable("TIMBER_INSTALLATION"), Some(MARK));
    let address = format!("dotenv://{}", keys.display());
    assert_eq!(variable("SECRETSPEC_PROVIDER"), Some(address.as_str()));
    assert!(each(&secrets["secrets"], "name").is_empty(), "{secrets}");

    let made = fs::read_to_string(&keys).unwrap();
    assert!(made.contains("TIMBER_FINGERPRINT_KEY="));
    fs::write(&keys, format!("{made}\n{KEY}={VALUE}\n")).unwrap();
    let (code, printed) = proof.init();
    assert_eq!(code, 0, "{printed}");
    assert_eq!(proof.held(), held, "the second run changed GitHub");

    proof.land("");
    let (code, printed) = proof.init();
    assert_eq!(code, 0, "{printed}");
    assert_eq!(proof.held(), held, "a run with nobody there changed GitHub");
    let (code, shown) = proof.removes();
    assert_eq!(code, Some(0), "{shown}");
    let gone = proof.github.read(&proof.at(PLACE, ""));
    assert!(
        gone.as_ref().is_err_and(|why| why.contains("HTTP 404")),
        "{gone:?}"
    );
    proof.github.json(&proof.at(UNMARKED, ""));
}
