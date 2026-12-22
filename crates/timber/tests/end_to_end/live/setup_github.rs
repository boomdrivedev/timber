//! `timber init` run against GitHub, in the repository the host names in
//! `env.TIMBER_TOOLS_SETUP_GITHUB` of its `devenv.local.nix`, as
//! `<owner>/<name>#<token file>`: a repository on github.com that no
//! channel depends on, and a file holding only a token that may administer
//! it and write its secrets and variables, which a person makes. The `gh`
//! is the one the tree pins, `TIMBER_TOOLS_GH_CLI`, never the `gh` on a
//! person's path, and `op` is the stand-in, so no vault is made
//! (timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->
//!
//! The test clones the repository and refuses one whose default branch
//! holds timber's policy file, or one that holds a place of either name it
//! uses or any with timber's mark, which the setup would remove. It makes
//! one place with no mark. In the clone alone, whose own branches are the
//! landing, it commits a policy that declares the installation
//! `timber-proof-setup`, and pushes nothing. The built binary's `timber
//! init` then makes the installation's place, and GitHub is read: its
//! mark, the default branch alone, the one secret and the vault's address.
//! A second run changes none of it; a policy without the installation
//! removes it; and the place with no mark is as the test made it, until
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
use std::path::PathBuf;

use serde_json::Value;

use super::github::{cli, GitHub};
use crate::scratch::op::{StandInOp, TOKEN};
use crate::scratch::POLICY_FILE;

/// The setting a host names the repository by.
const SETTING: &str = "TIMBER_TOOLS_SETUP_GITHUB";

/// GitHub's word for a place, in the paths of its API.
const PLACES: &str = "environments"; // boom: allow environment

/// The installation the policy declares, and the place with no mark.
const PROOF: &str = "timber-proof-setup";
const UNMARKED: &str = "timber-proof-unmarked";

/// The key the installation's target names.
const KEY: &str = "TIMBER_PROOF_KEY";

/// The policy that declares the installation.
fn policy() -> String {
    format!(
        "[installations.{PROOF}]\n\
         channel = \"stable\"\n\
         runs = {{ ci = \"github-actions\" }}\n\n\
         [installations.{PROOF}.target.nix_cache]\n\
         cachix = \"timber-proof\"\n\
         build = \"packages\"\n\
         list = \"set\"\n\
         credentials = {{ CACHIX_AUTH_TOKEN = \"{KEY}\" }}\n"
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

/// The repository the proof stands on, cloned, and the stand-in `op`.
struct Proof {
    github: GitHub,
    op: StandInOp,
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
                name != PROOF && name != UNMARKED,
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
        let op = StandInOp::new(&bin, github.dir.path().join("op"));
        symlink(cli(), bin.join("gh")).unwrap();
        let proof = Proof { github, op };
        proof.write("PUT", &proof.at(UNMARKED, ""));
        proof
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
    /// GitHub: its exit and what it printed, which holds no token.
    fn init(&self) -> (i32, String) {
        let bin = self.github.dir.path().join("bin");
        let path = std::env::var("PATH").unwrap_or_default();
        let mut env = vec![
            ("PATH", format!("{}:{path}", bin.display())),
            ("GH_TOKEN", self.github.token().to_string()),
            (
                "GH_CONFIG_DIR",
                self.github.dir.path().join("gh").display().to_string(),
            ),
            ("OP_SERVICE_ACCOUNT_TOKEN", String::new()),
        ];
        env.extend(self.op.env());
        let branch = &self.github.branch;
        let args = ["init", "--drive", "local", "--branch", branch.as_str()];
        let (code, printed) = self.github.timber_with(&args, &env);
        assert!(!printed.contains(TOKEN), "{printed}");
        println!("{printed}");
        (code, printed)
    }

    /// What GitHub holds of the installation's place: its rule, its
    /// patterns, its variables and its secrets, each with when it was last
    /// written where GitHub says.
    fn held(&self) -> [Value; 4] {
        ["", "/deployment-branch-policies", "/variables", "/secrets"]
            .map(|rest| self.github.json(&self.at(PROOF, rest)))
    }
}

impl Drop for Proof {
    /// Both places removed, whatever the run answered; saying what was
    /// not, and never panicking, since a drop runs while a failed run
    /// unwinds.
    fn drop(&mut self) {
        for name in [PROOF, UNMARKED] {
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
    let vault = format!(
        "{}._.{PROOF}",
        proof.github.repository.to_lowercase().replace('/', ".")
    );
    proof.land(&policy());

    let (code, printed) = proof.init();
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.contains(&format!("{KEY} for {PROOF} is missing")),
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
    assert_eq!(variable("TIMBER_INSTALLATION"), Some(PROOF));
    let address = format!("onepassword+token://{vault}");
    assert_eq!(variable("SECRETSPEC_PROVIDER"), Some(address.as_str()));
    assert_eq!(
        each(&secrets["secrets"], "name"),
        ["OP_SERVICE_ACCOUNT_TOKEN"]
    );
    assert_eq!(proof.op.accounts().len(), 1);

    proof.op.hold(&vault, KEY, "timber-proof");
    let (code, printed) = proof.init();
    assert_eq!(code, 0, "{printed}");
    assert_eq!(proof.held(), held, "the second run changed GitHub");
    assert_eq!(proof.op.accounts().len(), 1);

    proof.land("");
    let (code, printed) = proof.init();
    assert_eq!(code, 0, "{printed}");
    let gone = proof.github.read(&proof.at(PROOF, ""));
    assert!(
        gone.as_ref().is_err_and(|why| why.contains("HTTP 404")),
        "{gone:?}"
    );
    proof.github.json(&proof.at(UNMARKED, ""));
}
