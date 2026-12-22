//! `timber init` as the built binary, over a scratch repository whose
//! landing is its own `main` and whose remote names `Acme/shop` on GitHub,
//! under a sealed home, with stand-ins for `op` and `gh` ahead of the
//! host's on `PATH`: each keeps what it is given in a scratch folder and
//! logs its arguments, so nothing reaches 1Password or GitHub. The policy
//! names no installation that a host runs, so weir's store is never
//! reached.
//!
//! The first run makes the vault, the place on GitHub and the token, and
//! names the key that the vault lacks; once the vault holds the key, the
//! second exits 0 and writes nothing; and once the policy lands without
//! the installation, the third removes its place and leaves its vault. No
//! output and no argument holds the token or the key's value
//! (timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use tempfile::TempDir;

use crate::scratch::op::{lines, program, StandInOp, TOKEN};
use crate::scratch::{git, HOME_ENV, MAIN, POLICY_FILE};

/// The policy: `live`, whose deploy GitHub Actions runs and whose target
/// names the one key `CACHIX_KEY`.
const POLICY: &str = "\
[installations.live]
channel = \"stable\"
runs = { ci = \"github-actions\" }

[installations.live.target.nix_cache]
cachix = \"acme\"
build = \"packages\"
list = \"set\"
credentials = { CACHIX_AUTH_TOKEN = \"CACHIX_KEY\" }
";

const VAULT: &str = "acme.shop._.live";
const VALUE: &str = "the_keys_value";

/// `gh` keeping the repository in the folder `GH_STAND_IN` names: a folder
/// for each place, with its rule, and a file for each pattern, variable
/// and secret it holds, by its name.
const GH: &str = r#"#!/bin/sh
set -eu
s=$GH_STAND_IN
printf '%s\n' "$*" >> "$s/log"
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

/// The repository, the stand-ins and the sealed home, each under a scratch
/// directory of the test's own.
struct Host {
    root: TempDir,
    repo: PathBuf,
    op: StandInOp,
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
        let bin = root.path().join("bin");
        program(&bin, "gh", GH);
        for folder in ["gh/places", "gh/variables"] {
            fs::create_dir_all(root.path().join(folder)).unwrap();
        }
        let op = StandInOp::new(&bin, root.path().join("op"));
        let host = Host { root, repo, op };
        host.land(POLICY, "chore: the policy");
        let file = host.root.path().join("config/timber/config.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "[landing]\nbranch = {}\n").unwrap();
        host
    }

    /// `policy` committed on `main`, which lands it.
    fn land(&self, policy: &str, message: &str) {
        fs::write(self.repo.join(POLICY_FILE), policy).unwrap();
        git(&self.repo, &["add", "--", POLICY_FILE]);
        git(&self.repo, &["commit", "-q", "-m", message]);
    }

    /// The built binary run in the repository with no terminal: its exit
    /// and what it printed, both streams, which hold neither secret.
    fn timber(&self, args: &[&str]) -> (i32, String) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_timber"));
        command.args(args).current_dir(&self.repo);
        for (name, dir) in HOME_ENV {
            let at = self.root.path().join(dir);
            fs::create_dir_all(&at).unwrap();
            command.env(name, at);
        }
        let bin = self.root.path().join("bin");
        let path = std::env::var("PATH").unwrap_or_default();
        let out = command
            .env("PATH", format!("{}:{path}", bin.display()))
            .env("GH_STAND_IN", self.root.path().join("gh"))
            .envs(self.op.env())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("OP_SERVICE_ACCOUNT_TOKEN")
            .env_remove("SECRETSPEC_OPCLI_PATH")
            .stdin(Stdio::null())
            .output()
            .expect("the binary runs");
        let printed = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        for secret in [TOKEN, VALUE] {
            assert!(!printed.contains(secret), "{printed}");
        }
        (out.status.code().unwrap_or(-1), printed)
    }

    /// What GitHub holds at `path` of the installation's place.
    fn held(&self, path: &str) -> String {
        let at = self.root.path().join("gh/places/live").join(path);
        fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()))
    }

    /// Each run of the stand-ins that writes.
    fn writes(&self) -> Vec<String> {
        let mut runs = self.op.log();
        runs.extend(lines(&self.root.path().join("gh/log")));
        runs.retain(|run| {
            ["create", "edit", "--method", "secret set"]
                .iter()
                .any(|write| run.contains(write))
        });
        runs
    }
}

#[test]
fn init_setup_makes_keeps_and_removes_an_installations_place() {
    let host = Host::new();

    let (code, printed) = host.timber(&["init", "--drive", "d1"]);
    assert_eq!(code, 1, "{printed}");
    for line in [
        "live runs in github-actions: its vault acme.shop._.live is made and holds 0 of 1 key, its token was put in the GitHub environment live", // boom: allow environment
        "CACHIX_KEY for live is missing",
        "the repository's TIMBER_DRIVE is set to d1",
    ] {
        assert!(printed.lines().any(|l| l == line), "{line} is not in\n{printed}");
    }
    assert_eq!(host.op.vaults(), [VAULT]);
    assert_eq!(
        host.op.accounts(),
        ["acme.shop._.live github of acme.shop._.live:read_items"]
    );
    assert_eq!(host.held("variables/TIMBER_INSTALLATION"), "live");
    assert_eq!(
        host.held("variables/SECRETSPEC_PROVIDER"),
        "onepassword+token://acme.shop._.live"
    );
    assert_eq!(host.held("secrets/OP_SERVICE_ACCOUNT_TOKEN"), TOKEN);
    assert_eq!(host.held("patterns/main"), "");

    host.op.hold(VAULT, "CACHIX_KEY", VALUE);
    let writes = host.writes();
    let (code, printed) = host.timber(&["init", "--drive", "d1"]);
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed.contains("is there and holds 1 of 1 key"),
        "{printed}"
    );
    assert_eq!(host.writes(), writes, "the second run wrote");

    host.land("", "chore: the policy declares no installation");
    let (code, printed) = host.timber(&["init", "--drive", "d1", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let answer: serde_json::Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(
        answer["value"]["removed"],
        serde_json::json!([{ "name": "live", "installation": "live" }]),
        "{printed}"
    );
    assert!(!host.root.path().join("gh/places/live").exists());
    assert_eq!(host.op.vaults(), [VAULT]);

    for run in host.op.log().iter().chain(&host.writes()) {
        assert!(!run.contains(TOKEN) && !run.contains(VALUE), "{run}");
    }
    let state = git(&host.repo, &["status", "--porcelain"]);
    assert_eq!(state, "", "timber init wrote in the checkout");
}
