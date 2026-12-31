//! `timber init` as the built binary, from nothing to a whole place in one run
//! at a terminal, over [`crate::init_setup`]'s scratch repository, whose
//! installation GitHub Actions runs, so no store of this computer's is
//! reached. 1Password's `op` is a stand-in that holds one account, and answers
//! both timber's runs and SecretSpec's; `npm` is one that puts a stand-in for
//! Cloudflare's `cf` where it is told to. So nothing reaches either, and no one
//! signs in.
//!
//! The first run asks one question, and makes the vault, the key in it, the
//! fingerprint key and the sign-in. The second asks nothing and starts none of
//! what made them. No output, no argument and no file that timber writes holds
//! a value (timber-keeps-no-credential).

use std::fs;
use std::path::{Path, PathBuf};

use crate::init_setup::{lines, Host};
use crate::scratch::program;
use crate::terminal::Terminal;

/// The key that `cf` makes, and the token that `op` prints.
const KEY: &str = "the_made_cloudflare_key";
const TOKEN: &str = "ops_the_made_token";

/// The one account at 1Password, and the one at Cloudflare.
const ACCOUNT: &str = "ACMEACCOUNT";
const CLOUDFLARE: &str = "0123456789abcdef";

/// What the shell holds for other uses, which no run that makes a thing sees.
const SHELLS: [&str; 3] = ["CLOUDFLARE_API_TOKEN", "CF_API_TOKEN", "GH_TOKEN"];
const OLD: &str = "the_shells_own_token";

const VAULT: &str = "acme-repository-live";

fn policy(_: &Path) -> String {
    "[secrets]\n\
     store = \"onepassword+token://acme-{installation}\"\n\
     sign_in = [\"service_account_token\"]\n\n\
     [installations.live]\n\
     channel = \"stable\"\n\
     runs = { ci = \"github-actions\" }\n\n\
     [installations.live.target.cloudflare_workers]\n\
     credentials = { CLOUDFLARE_API_TOKEN = \"CLOUDFLARE_KEY\" }\n"
        .to_string()
}

/// `op` 2, keeping each vault in a folder of the bench's stand-ins, with its
/// name, its description and its items. A run that no terminal of its own has,
/// and no account, is SecretSpec's.
const OP: &str = r#"#!/bin/sh
set -eu
s='@STAND_INS@'
printf 'op %s\n' "$*" >> "$s/log"
case "$*" in
  "item "* | "--account "* | *"--format json"*) ;; # SecretSpec's, which sees the shell as it is.
  *) if env | grep -q '=@OLD@$'; then echo 'op sees a token of the shell' >&2; exit 1; fi ;;
esac
if env | grep -q '^OP_SERVICE_ACCOUNT_TOKEN='; then echo 'a token is in the shell' >&2; exit 1; fi
n=$#
while [ "$n" -gt 0 ]; do
  a=$1; shift; n=$((n - 1))
  if [ "$a" = --account ]; then
    [ "$1" = "@ACCOUNT@" ] || { echo "no account $1" >&2; exit 1; }
    shift; n=$((n - 1))
  else
    set -- "$@" "$a"
  fi
done
vault() {
  for v in "$s"/vaults/*/; do
    [ -d "$v" ] || continue
    if [ "$(cat "$v/name")" = "$1" ] || [ "$(basename "$v")" = "$1" ]; then printf %s "$v"; return; fi
  done
  echo "[ERROR] \"$1\" isn't a vault in this account" >&2
  exit 1
}
case "$1 ${2:-}" in
  "--version ") echo 2.34.0 ;;
  "account list") echo '[{"account_uuid":"@ACCOUNT@","url":"acme.1password.com"}]' ;;
  "vault list")
    for v in "$s"/vaults/*/; do
      [ -d "$v" ] || continue
      jq -n --arg id "$(basename "$v")" --rawfile name "$v/name" '{$id, $name}'
    done | jq -s . ;;
  "vault get")
    v=$(vault "$3")
    jq -n --arg id "$(basename "$v")" --rawfile d "$v/description" '{$id, description: $d}' ;;
  "vault create")
    [ "$4" = --description ]
    id=vault$(ls "$s/vaults" | wc -l | tr -d ' ')
    mkdir -p "$s/vaults/$id/items"
    printf %s "$3" > "$s/vaults/$id/name"
    printf %s "$5" > "$s/vaults/$id/description"
    jq -n --arg id "$id" '{$id}' ;;
  "service-account create")
    [ "$4 $5 $6" = "--vault @VAULT@:read_items --raw" ]
    vault @VAULT@ > /dev/null
    echo @TOKEN@ ;;
  "item list")
    v=$(vault "$4")
    for i in "$v"/items/*; do [ -f "$i" ] && cat "$i"; done | jq -s 'map({id, title})' ;;
  "item get")
    v=$(vault "$5")
    if [ "$3" = - ]; then
      for id in $(jq -r '.[].id'); do cat "$v/items/$id"; done
      exit
    fi
    for i in "$v"/items/*; do
      [ -f "$i" ] || continue
      if [ "$(jq -r .title "$i")" = "$3" ] || [ "$(jq -r .id "$i")" = "$3" ]; then cat "$i"; exit; fi
    done
    echo "[ERROR] \"$3\" isn't an item in the \"$5\" vault" >&2
    exit 1 ;;
  "item create")
    v=$(vault "$4")
    id=item$(ls "$v/items" | wc -l | tr -d ' ')
    jq --arg id "$id" '. + {$id} | .fields |= map(. + {id: .label})' > "$v/items/$id" ;;
  *) echo "the stand-in op runs no $*" >&2; exit 1 ;;
esac
"#;

/// `npm`, which installs the stand-in for `cf` and nothing else.
const NPM: &str = r#"#!/bin/sh
set -eu
printf 'npm %s\n' "$*" >> '@STAND_INS@/log'
if env | grep -q '=@OLD@$'; then echo 'npm sees a token of the shell' >&2; exit 1; fi
[ "$1 $2" = "install --prefix" ]
case "$*" in *" --ignore-scripts "*" cf@1.4.0") ;; *) exit 1 ;; esac
mkdir -p "$3/node_modules/.bin"
cp '@STAND_INS@/cf' "$3/node_modules/.bin/cf"
"#;

/// `cf`, which keeps each profile as a file of `sessions`, opened at a terminal
/// alone. As the real one does, it signs in over a profile that is there and
/// fails to delete one that is not.
const CF: &str = r#"#!/bin/sh
set -eu
s='@STAND_INS@'
printf 'cf %s\n' "$*" >> "$s/log"
if env | grep -q '=@OLD@$'; then echo 'cf sees a token of the shell' >&2; exit 1; fi
signed_in() { [ -e "$s/sessions/$1" ] && [ -z "${CLOUDFLARE_API_TOKEN:-}" ]; }
case "$*" in
  "auth create timber-init-"*" --scopes "*) [ -t 0 ] && echo timber > "$s/sessions/$3" ;;
  "auth list") for p in "$s"/sessions/*; do jq -n --arg name "$(basename "$p")" '{$name}'; done | jq -s . ;;
  "auth delete timber-init-"*) rm "$s/sessions/$3" ;;
  "accounts list --profile timber-init-"*) signed_in "$4" && echo '[{"id":"@CLOUDFLARE@","name":"Acme"}]' ;;
  "accounts tokens create --profile timber-init-"*" --name "*"api.account.@CLOUDFLARE@"*)
    signed_in "$5" && echo '{"id":"t1","value":"@KEY@"}' ;;
  "workers scripts search")
    [ "$CLOUDFLARE_API_TOKEN $CLOUDFLARE_ACCOUNT_ID" = "@KEY@ @CLOUDFLARE@" ] ;;
  *) echo "the stand-in cf runs no $*" >&2; exit 1 ;;
esac
"#;

fn filled(script: &str) -> String {
    [
        ("@ACCOUNT@", ACCOUNT),
        ("@VAULT@", VAULT),
        ("@TOKEN@", TOKEN),
        ("@CLOUDFLARE@", CLOUDFLARE),
        ("@KEY@", KEY),
        ("@OLD@", OLD),
    ]
    .iter()
    .fold(script.to_string(), |script, (name, value)| {
        script.replace(name, value)
    })
}

/// The scratch host with the stand-ins, and nothing at either provider.
struct Bench {
    host: Host,
}

impl Bench {
    fn new() -> Bench {
        let bench = Bench {
            host: Host::of(policy),
        };
        for folder in ["vaults", "sessions"] {
            fs::create_dir_all(bench.stand_ins().join(folder)).unwrap();
        }
        // The person's own, which no run of timber's touches.
        fs::write(
            bench.stand_ins().join("sessions/timber-init"),
            "the person's",
        )
        .unwrap();
        let bin = bench.host.bin();
        let at = bench.stand_ins().display().to_string();
        let filled = |script: &str| filled(script).replace("@STAND_INS@", &at);
        program(&bin, "op", &filled(OP));
        program(&bin, "npm", &filled(NPM));
        program(&bench.stand_ins(), "cf", &filled(CF));
        bench
    }

    fn stand_ins(&self) -> PathBuf {
        self.host.root.path().join("stand-ins")
    }

    /// Every run of a stand-in but `gh`'s so far, and none kept.
    fn runs(&self) -> Vec<String> {
        let log = self.stand_ins().join("log");
        let runs = lines(&log);
        let _ = fs::remove_file(log);
        runs
    }

    /// Each profile of `cf`'s, by its name, with who made it.
    fn sessions(&self) -> Vec<(String, String)> {
        let entries = fs::read_dir(self.stand_ins().join("sessions")).unwrap();
        let entries = entries.map(|entry| {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().into_owned();
            (name, fs::read_to_string(entry.path()).unwrap())
        });
        entries.collect()
    }

    /// `timber init` in a terminal of its own.
    fn init(&self) -> Terminal {
        let mut command = self.host.command(&["init", "--drive", "d1"]);
        for name in ["OP_SERVICE_ACCOUNT_TOKEN", "OP_ACCOUNT"] {
            // SecretSpec's own runs of `op` would sign in by either.
            command.env_remove(name);
        }
        for name in SHELLS {
            command.env(name, OLD);
        }
        Terminal::run(command)
    }

    /// The value of the item for `key` in the vault.
    fn item(&self, key: &str) -> Option<String> {
        let items = fs::read_dir(self.stand_ins().join("vaults/vault0/items")).unwrap();
        let mut items = items.map(|item| {
            let item = fs::read(item.unwrap().path()).unwrap();
            serde_json::from_slice::<serde_json::Value>(&item).unwrap()
        });
        let title = format!("secretspec/timber/default/{key}");
        let item = items.find(|item| item["title"] == title)?;
        let mut fields = item["fields"].as_array()?.iter();
        let value = fields.find(|field| field["label"] == "value")?;
        value["value"].as_str().map(str::to_string)
    }
}

/// Every file below `at`.
fn files(at: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(at).into_iter().flatten().flatten() {
        match entry.file_type().unwrap().is_dir() {
            true => files(&entry.path(), found),
            false => found.push(entry.path()),
        }
    }
}

// Requirement: The setup makes a thing only by a definition that timber ships

#[test]
fn whole_place_is_made_in_one_run_and_the_second_makes_and_asks_nothing() {
    let bench = Bench::new();
    let mut terminal = bench.init();
    terminal.waits_for("make them?");
    let vaults = fs::read_dir(bench.stand_ins().join("vaults")).unwrap();
    assert_eq!(vaults.count(), 0, "a vault was made before the yes");
    terminal.pastes("y\r");
    let (code, first) = terminal.ended();
    assert_eq!(code, Some(0), "{first}");
    for words in [
        "repository/live lacks:",
        "the vault acme-repository-live, in 1Password, account acme.1password.com",
        "CLOUDFLARE_KEY, a key of Cloudflare's, into the vault",
        "a sign-in for GitHub, which reads that vault alone",
        "made the vault acme-repository-live",
        "made CLOUDFLARE_KEY for repository/live, in Cloudflare, account Acme",
        "its place holds 1 of 1 key",
    ] {
        assert!(first.contains(words), "{words} is not in\n{first}");
    }

    let description = bench.stand_ins().join("vaults/vault0/description");
    let mark = fs::read_to_string(description).unwrap();
    assert_eq!(mark.to_lowercase(), "made by timber init for acme/shop");
    assert_eq!(bench.item("CLOUDFLARE_KEY").as_deref(), Some(KEY));
    let fingerprint_key = bench.item("TIMBER_FINGERPRINT_KEY").unwrap();
    assert_eq!(fingerprint_key.len(), 64);
    let secret = "secrets/TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN";
    assert_eq!(bench.host.held(secret), TOKEN);
    assert_eq!(
        bench.host.held("variables/SECRETSPEC_PROVIDER"),
        "onepassword+token://acme-repository-live"
    );
    assert_eq!(
        bench.sessions(),
        [("timber-init".to_string(), "the person's".to_string())]
    );
    let runs = bench.runs();
    let writes = bench.host.writes();

    let (code, second) = bench.init().ended();
    assert_eq!(code, Some(0), "{second}");
    assert!(!second.contains("make them?"), "{second}");
    let again = bench.runs();
    for run in &again {
        let reads = ["op vault list", "op item list", "op item get"];
        let command = run.replace(&format!("--account {ACCOUNT} "), "");
        assert!(reads.iter().any(|it| command.starts_with(it)), "{run}");
    }
    assert_eq!(
        bench.host.writes(),
        writes,
        "the second run wrote on GitHub"
    );

    let mut said = vec![first, second, bench.host.runs().join("\n")];
    said.extend(runs);
    said.extend(again);
    let mut found = Vec::new();
    for folder in ["home", "config", "state", "cache", "data", "repo"] {
        files(&bench.host.root.path().join(folder), &mut found);
    }
    assert!(!found.is_empty());
    for file in found {
        let held = fs::read(&file).unwrap_or_default();
        said.push(format!(
            "{}: {}",
            file.display(),
            String::from_utf8_lossy(&held)
        ));
    }
    for words in said {
        for value in [KEY, TOKEN, &fingerprint_key] {
            assert!(!words.contains(value), "{words}");
        }
    }
}
