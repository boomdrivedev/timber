//! `timber init` as the built binary, over a scratch repository whose
//! landing is its own `main` and whose remote names `Acme/shop` on GitHub,
//! under a sealed home, with a stand-in for `gh` ahead of the host's on
//! `PATH`, which keeps what it is given in a scratch folder and logs its
//! arguments, so nothing reaches GitHub. The policy's store is a file of
//! the scratch folder, which SecretSpec reads itself and opens with no
//! sign-in, and it names no installation that a host runs, so weir's store
//! is never reached.
//!
//! The first run makes the place on GitHub and the fingerprint key, keeps
//! the address and names the key that is missing; once the file holds the
//! key, the second exits 0 and writes nothing; and once the policy lands
//! without the installation, the third removes its place on GitHub and
//! leaves the file. In a terminal, what is typed before the hidden question
//! is never shown, and the terminal is put back at each end of the run. No
//! output and no argument holds a value
//! (timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->

use std::fs;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use tempfile::TempDir;

use crate::scratch::{git, program, HOME_ENV, MAIN, POLICY_FILE};
use crate::terminal::{Stands, Terminal};

/// The value of the key `CACHIX_KEY`.
const VALUE: &str = "the_keys_value";

/// What a person pastes before they are asked.
const EARLY: &str = "pasted_too_early";

/// The hidden question of the key that the place lacks.
const QUESTION: &str = "CACHIX_KEY for repository/live:";

/// The name on GitHub of the policy's one installation.
const PLACE: &str = "repository-live";

/// The policy: `live`, whose deploy GitHub Actions runs and whose target
/// names the one key `CACHIX_KEY`, held in a file under `keys`.
fn policy(keys: &Path) -> String {
    format!(
        "[secrets]\n\
         store = \"dotenv://{}/{{installation}}\"\n\
         sign_in = []\n\n\
         [installations.live]\n\
         channel = \"stable\"\n\
         runs = {{ ci = \"github-actions\" }}\n\n\
         [installations.live.target.nix_cache]\n\
         cachix = \"acme\"\n\
         build = \"packages\"\n\
         list = \"set\"\n\
         credentials = {{ CACHIX_AUTH_TOKEN = \"CACHIX_KEY\" }}\n",
        keys.display()
    )
}

/// `gh` keeping the repository in the folder `GH_STAND_IN` names: a folder
/// for each place, with its rule, and a file for each pattern, variable
/// and secret it holds, by its name. It answers nothing while the file
/// `hold` is there.
const GH: &str = r#"#!/bin/sh
set -eu
s=$GH_STAND_IN
printf '%s\n' "$*" >> "$s/log"
while [ -e "$s/hold" ]; do sleep 0.05; done
if [ "$1 $2" = "secret set" ]; then
  [ "$4 $6 $7" = "--env --repo github.com/Acme/shop" ]
  cat > "$s/places/$5/secrets/$3"
  exit
fi
[ "$1 $2 $3" = "api --hostname github.com" ]
shift 3
method=GET
case $1 in
  --paginate) shift 2 ;;
  --method) method=$2; shift 2 ;;
esac
path=${1%%\?*}
path=${path#repos/Acme/shop}
variables() {
  for v in "$1"/*; do
    [ -f "$v" ] || continue
    jq -n --arg n "$(basename "$v")" --rawfile v "$v" '{name: $n, value: $v}'
  done
}
case "$method $path" in
  "GET ") echo '{"default_branch": "main"}'; exit ;;
  "GET /actions/variables/"*)
    v=$s/variables/${path##*/}
    if [ -f "$v" ]; then jq -n --rawfile v "$v" '{name: "", value: $v}'; exit; fi
    echo 'gh: Not Found (HTTP 404)' >&2
    exit 1 ;;
  "POST /actions/variables")
    b=$(cat); printf %s "$b" | jq -j .value > "$s/variables/$(printf %s "$b" | jq -r .name)"; exit ;;
  "GET /environments") # boom: allow environment
    for p in "$s"/places/*/; do
      [ -d "$p" ] || continue
      jq --arg n "$(basename "$p")" '{name: $n, deployment_branch_policy}' "$p/rule"
    done | jq -s '[{environments: .}]' # boom: allow environment
    exit ;;
esac
rest=${path#/environments/} # boom: allow environment
place=$s/places/${rest%%/*}
rest=${rest#"${rest%%/*}"}
case "$method $rest" in
  "PUT ") mkdir -p "$place/patterns" "$place/variables" "$place/secrets"; cat > "$place/rule" ;;
  "DELETE ") rm -r "$place" ;;
  "GET /variables") variables "$place/variables" | jq -s '[{variables: .}]' ;;
  "GET /secrets") variables "$place/secrets" | jq -s '[{secrets: map({name})}]' ;;
  "GET /deployment-branch-policies")
    variables "$place/patterns" | jq -s '[{branch_policies: map({id: 1, name})}]' ;;
  "POST /deployment-branch-policies") : > "$place/patterns/$(jq -r .name)" ;;
  "POST /variables")
    b=$(cat); printf %s "$b" | jq -j .value > "$place/variables/$(printf %s "$b" | jq -r .name)" ;;
  *) echo "the stand-in gh runs no $method $path" >&2; exit 1 ;;
esac
"#;

/// The lines of the file at `at`; none where there is no file.
fn lines(at: &Path) -> Vec<String> {
    let text = fs::read_to_string(at).unwrap_or_default();
    text.lines().map(str::to_string).collect()
}

/// The repository, the stand-in, the keys and the sealed home, each under
/// a scratch directory of the test's own.
struct Host {
    root: TempDir,
    repo: PathBuf,
}

impl Host {
    fn new() -> Host {
        let root = TempDir::new().unwrap();
        let repo = root.path().join("repo");
        fs::create_dir_all(repo.join(".config")).unwrap();
        git(&repo, &["init", "-q", "-b", MAIN]);
        let address = "https://github.com/Acme/shop.git";
        git(&repo, &["remote", "add", "origin", address]);
        git(&repo, &["config", "branch.main.remote", "origin"]);
        program(&root.path().join("bin"), "gh", GH);
        for folder in ["gh/places", "gh/variables", "keys"] {
            fs::create_dir_all(root.path().join(folder)).unwrap();
        }
        let host = Host { root, repo };
        fs::write(host.keys(), "").unwrap();
        host.land(&policy(&host.root.path().join("keys")), "chore: the policy");
        let file = host.root.path().join("config/timber/config.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "[landing]\nbranch = {}\n").unwrap();
        host
    }

    /// The file that is the installation's place.
    fn keys(&self) -> PathBuf {
        self.root.path().join("keys").join(PLACE)
    }

    /// The fingerprint key the place holds.
    fn fingerprint_key(&self) -> String {
        let held = lines(&self.keys());
        let line = held
            .iter()
            .find_map(|line| line.strip_prefix("TIMBER_FINGERPRINT_KEY="));
        let key = line.expect("the place holds a fingerprint key");
        key.trim_matches(['"', '\'']).to_string()
    }

    /// `policy` committed on `main`, which lands it.
    fn land(&self, policy: &str, message: &str) {
        fs::write(self.repo.join(POLICY_FILE), policy).unwrap();
        git(&self.repo, &["add", "--", POLICY_FILE]);
        git(&self.repo, &["commit", "-q", "-m", message]);
    }

    /// The built binary with `args` in the repository, outside a CI job.
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(crate::program::timber());
        command.args(args).current_dir(&self.repo);
        for (name, dir) in HOME_ENV {
            let at = self.root.path().join(dir);
            fs::create_dir_all(&at).unwrap();
            command.env(name, at);
        }
        let bin = self.root.path().join("bin");
        let path = std::env::var("PATH").unwrap_or_default();
        command
            .env("PATH", format!("{}:{path}", bin.display()))
            .env("GH_STAND_IN", self.root.path().join("gh"))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("TERM", "xterm")
            .env_remove("GITHUB_ACTIONS");
        command
    }

    /// [`Host::command`] run with no terminal: its exit, its standard output
    /// and its standard error, each of which holds no value.
    fn timber(&self, args: &[&str]) -> (i32, String, String) {
        let out = self
            .command(args)
            .stdin(Stdio::null())
            .output()
            .expect("the binary runs");
        let printed = String::from_utf8_lossy(&out.stdout).into_owned();
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        for value in [VALUE.to_string(), self.fingerprint_key()] {
            assert!(!printed.contains(&value), "{printed}");
            assert!(!said.contains(&value), "{said}");
        }
        (out.status.code().unwrap_or(-1), printed, said)
    }

    /// `timber init` in a terminal, held at its first look at GitHub, before
    /// it asks anything, and how the terminal stood before it began.
    fn looking(&self) -> (Terminal, Stands) {
        fs::write(self.hold(), "").unwrap();
        // The program waits for a line, so the terminal is read before it.
        let mut begun = Command::new("/bin/sh");
        begun.args(["-c", "read -r begin && exec \"$@\"", "sh"]);
        let command = self.command(&["init", "--drive", "d1"]);
        begun.arg(command.get_program()).args(command.get_args());
        begun.current_dir(&self.repo);
        for (name, value) in command.get_envs() {
            match value {
                Some(value) => begun.env(name, value),
                None => begun.env_remove(name),
            };
        }
        let mut terminal = Terminal::run(begun);
        let before = terminal.stands();
        assert!(before.shows_what_is_typed());
        terminal.types("");
        let until = Instant::now() + Duration::from_secs(120);
        while self.runs().is_empty() {
            assert!(Instant::now() < until, "{}", terminal.shown());
            std::thread::sleep(Duration::from_millis(20));
        }
        (terminal, before)
    }

    /// The file that holds the stand-in for `gh`.
    fn hold(&self) -> PathBuf {
        self.root.path().join("gh/hold")
    }

    /// The stand-in for `gh` let go on.
    fn let_go(&self) {
        fs::remove_file(self.hold()).unwrap();
    }

    /// What GitHub holds at `path` of the installation's place.
    fn held(&self, path: &str) -> String {
        let at = self.root.path().join("gh/places").join(PLACE).join(path);
        fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()))
    }

    /// The arguments of each run of `gh`.
    fn runs(&self) -> Vec<String> {
        lines(&self.root.path().join("gh/log"))
    }

    /// Each run of `gh` that writes.
    fn writes(&self) -> Vec<String> {
        let mut runs = self.runs();
        runs.retain(|run| run.contains("--method") || run.contains("secret set"));
        runs
    }
}

#[test]
fn init_setup_makes_keeps_and_removes_an_installations_place() {
    let host = Host::new();

    let (code, printed, said) = host.timber(&["init", "--drive", "d1"]);
    assert_eq!(code, 1, "{printed}{said}");
    for line in [
        "repository/live runs in github-actions: its place holds 0 of 1 key, it needs no sign-in, and its address is in the GitHub environment repository-live", // boom: allow environment
        "CACHIX_KEY for repository/live is missing",
        "the repository's TIMBER_DRIVE is set to d1",
    ] {
        assert!(printed.lines().any(|l| l == line), "{line} is not in\n{printed}");
    }
    let fingerprint_key = host.fingerprint_key();
    assert_eq!(fingerprint_key.len(), 64);
    assert_eq!(
        host.held("variables/TIMBER_INSTALLATION"),
        "repository/live"
    );
    assert_eq!(
        host.held("variables/SECRETSPEC_PROVIDER"),
        format!("dotenv://{}", host.keys().display())
    );
    assert_eq!(host.held("patterns/main"), "");
    let secrets = host
        .root
        .path()
        .join("gh/places")
        .join(PLACE)
        .join("secrets");
    assert_eq!(fs::read_dir(secrets).unwrap().count(), 0);

    let mut held = fs::read_to_string(host.keys()).unwrap();
    held.push_str(&format!("\nCACHIX_KEY={VALUE}\n"));
    fs::write(host.keys(), &held).unwrap();
    let writes = host.writes();
    let (code, printed, said) = host.timber(&["init", "--drive", "d1"]);
    assert_eq!(code, 0, "{printed}{said}");
    assert!(printed.contains("its place holds 1 of 1 key"), "{printed}");
    assert_eq!(host.writes(), writes, "the second run wrote on GitHub");
    assert_eq!(fs::read_to_string(host.keys()).unwrap(), held);

    host.land("", "chore: the policy declares no installation");
    let (code, printed, said) = host.timber(&["init", "--drive", "d1", "--json"]);
    assert_eq!(code, 0, "{printed}{said}");
    let drive = "drive d1, which --drive names";
    assert!(said.lines().any(|line| line == drive), "{said}");
    let answer: serde_json::Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(
        answer["value"]["removed"],
        serde_json::json!([{ "name": PLACE, "installation": "repository/live" }]),
        "{printed}"
    );
    assert!(!host.root.path().join("gh/places").join(PLACE).exists());
    assert_eq!(fs::read_to_string(host.keys()).unwrap(), held);

    for run in host.runs() {
        assert!(
            !run.contains(VALUE) && !run.contains(&fingerprint_key),
            "{run}"
        );
    }
    let state = git(&host.repo, &["status", "--porcelain"]);
    assert_eq!(state, "", "timber init wrote in the checkout");
}

#[test]
fn what_is_pasted_before_the_hidden_question_is_never_shown_nor_taken() {
    let host = Host::new();
    let (mut terminal, before) = host.looking();
    terminal.types(EARLY);
    host.let_go();
    terminal.waits_for(QUESTION);
    terminal.pastes(&format!("{VALUE}\r"));
    let code = terminal.exit().code();
    assert_eq!(terminal.stands(), before);
    let (_, shown) = terminal.ended();
    assert_eq!(code, Some(0), "{shown}");
    assert!(!shown.contains(EARLY), "{shown}");
    assert!(!shown.contains(VALUE), "{shown}");
    let held = fs::read_to_string(host.keys()).unwrap();
    assert!(held.contains(VALUE) && !held.contains(EARLY));
}

#[test]
fn the_terminal_is_put_back_where_the_hidden_question_is_cancelled() {
    let host = Host::new();
    let (mut terminal, before) = host.looking();
    host.let_go();
    terminal.waits_for(QUESTION);
    terminal.pastes("\x1b");
    let code = terminal.exit().code();
    assert_eq!(terminal.stands(), before);
    let (_, shown) = terminal.ended();
    assert_eq!(code, Some(1), "{shown}");
}

/// What was pasted goes with the run, since the shell that reads the
/// terminal next would show it.
#[test]
fn the_terminal_is_put_back_where_the_run_is_killed_before_or_at_the_question() {
    for asked in [false, true] {
        let host = Host::new();
        let (mut terminal, before) = host.looking();
        assert!(!terminal.stands().shows_what_is_typed());
        if asked {
            host.let_go();
            terminal.waits_for(QUESTION);
        }
        terminal.types(EARLY);
        terminal.signals(libc::SIGTERM);
        let status = terminal.exit();
        assert_eq!(terminal.stands(), before, "asked: {asked}");
        if !asked {
            host.let_go();
        }
        let (_, shown) = terminal.ended();
        assert_eq!(status.signal(), Some(libc::SIGTERM), "{shown}");
        assert!(!shown.contains(EARLY), "{shown}");
    }
}
