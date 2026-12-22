//! A stand-in for 1Password's `op`, which the setup and SecretSpec run: a
//! script that keeps its vaults, their items and the accounts it makes in
//! a scratch folder, and logs the arguments of each run. It answers the
//! commands they run and fails on any other, and every account it makes
//! has the one token [`TOKEN`]. No test reaches 1Password.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::json;

/// The token of every service account the stand-in makes.
pub const TOKEN: &str = "ops_the_stand_ins_token";

/// `op` keeping its vaults in the folder `OP_STAND_IN` names: a folder for
/// each vault, whose id is its name, and in it a file for each item.
const SCRIPT: &str = r#"#!/bin/sh
set -eu
s=$OP_STAND_IN
printf '%s\n' "$*" >> "$s/log"
case "$1 $2" in
  "vault list")
    for v in "$s"/vaults/*/; do
      [ -d "$v" ] || continue
      jq -n --arg n "$(basename "$v")" '{id: $n, name: $n}'
    done | jq -s . ;;
  "vault create")
    mkdir "$s/vaults/$3"
    jq -n --arg n "$3" '{id: $n, name: $n}' ;;
  "service-account create")
    [ "$4 $6" = "--vault --raw" ]
    printf '%s of %s\n' "$3" "$5" >> "$s/accounts"
    printf '%s\n' "$OP_STAND_IN_TOKEN" ;;
  "item list")
    for i in "$s/vaults/$4"/*.json; do
      [ -f "$i" ] || continue
      jq '{id, title}' "$i"
    done | jq -s . ;;
  "item get")
    [ "$3" = - ]
    jq -r '.[].id' | while read -r id; do cat "$s/vaults/$5/$id.json"; done ;;
  *)
    echo "the stand-in op runs no $*" >&2
    exit 1 ;;
esac
"#;

/// `script` at `bin/name`, which a run finds on its `PATH`.
pub fn program(bin: &Path, name: &str, script: &str) {
    fs::create_dir_all(bin).unwrap();
    let at = bin.join(name);
    fs::write(&at, script).unwrap();
    fs::set_permissions(&at, fs::Permissions::from_mode(0o755)).unwrap();
}

/// The stand-in, its state in a folder of the test's own.
pub struct StandInOp {
    state: PathBuf,
}

impl StandInOp {
    /// `op` at `bin/op`, holding no vault, its state in `state`.
    pub fn new(bin: &Path, state: PathBuf) -> StandInOp {
        fs::create_dir_all(state.join("vaults")).unwrap();
        program(bin, "op", SCRIPT);
        StandInOp { state }
    }

    /// The variables each run of timber's gives the stand-in.
    pub fn env(&self) -> [(&'static str, String); 2] {
        [
            ("OP_STAND_IN", self.state.display().to_string()),
            ("OP_STAND_IN_TOKEN", TOKEN.to_string()),
        ]
    }

    /// `key` held in `vault` with `value`, as SecretSpec files it.
    pub fn hold(&self, vault: &str, key: &str, value: &str) {
        let item = json!({
            "id": key,
            "title": format!("secretspec/timber/default/{key}"),
            "fields": [{ "id": "f1", "type": "CONCEALED", "label": "value", "value": value }],
        });
        let at = self.state.join("vaults").join(vault);
        fs::write(at.join(format!("{key}.json")), item.to_string()).unwrap();
    }

    /// The names of its vaults, in order.
    pub fn vaults(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.state.join("vaults"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// Each account it made, as `<its name> of <what it may do>`.
    pub fn accounts(&self) -> Vec<String> {
        lines(&self.state.join("accounts"))
    }

    /// The arguments of each run.
    pub fn log(&self) -> Vec<String> {
        lines(&self.state.join("log"))
    }
}

/// The lines of the file at `at`; none where there is no file.
pub fn lines(at: &Path) -> Vec<String> {
    let text = fs::read_to_string(at).unwrap_or_default();
    text.lines().map(str::to_string).collect()
}
