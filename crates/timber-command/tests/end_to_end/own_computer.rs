//! One computer end to end, with no forge: the built binary, bound by a
//! bindings file that names a host key, publishes a landed revision of a
//! scratch repository whose site moon builds, moves `beta` to the version by
//! `timber follow`, and applies `production`, which follows `beta`, through a
//! definition that puts the site's archive in a folder. The policy lists that
//! one key, `studio`, for provenance, promotion and reports, and names no
//! workflow; the repository's remote is a bare repository on a computer; and
//! no variable of a CI service is set
//! (a-channels-policy-says-which-executors-it-trusts,
//! a-policys-move-counts-only-for-a-version-that-landed-on-its-branch). Then
//! a second landing is published by `laptop`, a key that the policy does not
//! list: it moves nothing, and `production` stays at the first version. The
//! landing that names a signed result is [the unit tests' of sluice's
//! landing](timber_command::profiles::landing). The binary runs with its
//! home, its configuration and its state in the scratch directory. Needs
//! moon and ssh-keygen, so it is in the tools layer.

use crate::scratch;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::CommandFactory;
use scratch::{
    git_command, moon_workspace, policy_file, reached_by_ssh, ssh_keygen, Scratch, Task,
};
use serde_json::Value;

/// The computer that the policy lists by its host key.
const STUDIO: &str = "studio";

/// A computer whose key the policy does not list.
const LAPTOP: &str = "laptop";

/// The start of the name of each variable that a CI service, or a gate that
/// may be running this test, sets.
const JOBS: [&str; 6] = [
    "GITHUB_", "ACTIONS_", "RUNNER_", "SLUICE_", "MOON_", "TIMBER_",
];

/// The definition's apply: the version's site put in the folder that it is
/// handed, and the version's index and moment written beside it.
const DEPLOY: &str = "set -e\n\
                      mkdir -p \"$1\"\n\
                      cp \"$TIMBER_FILES\"/* \"$1\"\n\
                      printf '%s\\n%s\\n' \"$TIMBER_INDEX\" \"$TIMBER_AT\" > \"$1.state\"\n";

/// The definition's read: the index and the moment that the apply wrote, or
/// the words of a folder never written.
const READ: &str = "[ -f \"$1.state\" ] || { echo \"no site at $1\" >&2; exit 1; }\n\
                    { read -r index; read -r at; } < \"$1.state\"\n\
                    printf '{\"index\": \"%s\", \"at\": \"%s\"}\\n' \"$index\" \"$at\"\n";

/// An SSH key made by ssh-keygen at `path`; its public half as a policy
/// lists it.
fn keygen(path: &Path, comment: &str) -> String {
    let out = Command::new(ssh_keygen())
        .args(["-q", "-t", "ed25519", "-N", "", "-C", comment, "-f"])
        .arg(path)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let public = fs::read_to_string(path.with_extension("pub")).unwrap();
    public.trim().to_string()
}

/// The computer and its scratch repository, landed on a plain branch.
struct Host {
    scratch: Scratch,
    folder: PathBuf,
}

impl Host {
    fn new() -> Host {
        let scratch = Scratch::new();
        let repo = &scratch.repo;
        // A bare repository on a computer, reached by SSH, and no forge.
        let address = "studio:sites/shop.git";
        reached_by_ssh(&repo.path, &scratch.remote, address, "studio");
        repo.git(&["config", "branch.main.remote", "origin"]);
        repo.git(&["config", "branch.main.merge", "refs/heads/main"]);

        let studio = keygen(&scratch.path().join(STUDIO), "host@studio");
        keygen(&scratch.path().join(LAPTOP), "host@laptop");
        let folder = scratch.path().join("production");
        moon_workspace(repo, &[Task::new("web", "build", "site.txt", true, 0)]);
        repo.write("deploy.sh", DEPLOY);
        repo.write("read.sh", READ);
        policy_file(
            repo,
            &[("site", "web:build")],
            &format!(
                "\n[projections]\nsite = \"file\"\n\n\
                 [signers.{STUDIO}]\nssh = \"{studio}\"\n\
                 kinds = [\"provenance\", \"promotion\", \"report\"]\n\n\
                 [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{STUDIO}\"] }}]\n\n\
                 [adapters.folder]\n\
                 apply = [[\"sh\", \"deploy.sh\", \"{{{{path}}}}\"]]\n\n\
                 [adapters.folder.settings]\npath = {{}}\n\n\
                 [adapters.folder.read]\nrun = [[\"sh\", \"read.sh\", \"{{{{path}}}}\"]]\n\
                 index = \"/index\"\nat = \"/at\"\n\n\
                 [installations.production]\nchannel = \"beta\"\n\n\
                 [installations.production.target.folder]\npath = \"{}\"\n",
                folder.display()
            ),
        );
        Host { scratch, folder }
    }

    /// The host's bindings file names `signer` and its key.
    fn signs_as(&self, signer: &str) {
        let file = self.scratch.path().join("config/timber/config.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let key = self.scratch.path().join(signer);
        let text = format!(
            "[store]\nlayout = \"~/.local/share/timber/layout\"\n\n\
             [landing]\nbranch = {{ remote = \"origin\" }}\n\n\
             [signing]\nsigner = \"{signer}\"\nkey = \"{}\"\n",
            key.display()
        );
        fs::write(file, text).unwrap();
    }

    /// Everything written committed with `message` and pushed: landed on the
    /// plain branch; the commit.
    fn land(&self, message: &str) -> String {
        let revision = self.scratch.repo.commit(message);
        self.scratch.repo.push();
        revision
    }

    /// The built binary run in the repository with `args` and `--json`, with
    /// no variable of a CI service: its exit and the one JSON document that
    /// it printed.
    fn timber(&self, args: &[&str]) -> (Option<i32>, Value) {
        let (code, json, _) = self.timber_said(args);
        (code, json)
    }

    /// [`Host::timber`], and what the binary said on standard error.
    fn timber_said(&self, args: &[&str]) -> (Option<i32>, Value, String) {
        let mut command = Command::new(crate::program::timber());
        for (name, _) in std::env::vars_os() {
            let text = name.to_string_lossy();
            if text == "CI" || JOBS.iter().any(|start| text.starts_with(start)) {
                command.env_remove(&name);
            }
        }
        // git as the scratch repositories are made: none of the host's
        // configuration, a fixed author.
        for (name, value) in git_command().get_envs() {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let root = self.scratch.path();
        let out = command
            .args(args)
            .arg("--json")
            .current_dir(&self.scratch.repo.path)
            .env("HOME", root.join("home"))
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_STATE_HOME", root.join("state"))
            .output()
            .expect("the binary runs");
        let json = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "timber {args:?} printed no JSON document ({e}): {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        (out.status.code(), json, said)
    }

    /// The computer's own `host.toml`, whose drive `d1` keeps the scratch
    /// repository.
    fn keeps_the_repository_in_d1(&self) {
        let folder = self.scratch.path().join("config/flume");
        fs::create_dir_all(&folder).unwrap();
        let text = "format = \"weir-host-drives/1\"\n\n\
                    [[drives]]\nid = \"d1\"\nrepositories = [\"sites/shop\"]\n";
        fs::write(folder.join("host.toml"), text).unwrap();
    }

    /// Whether timber's state folder holds a store of `drive`.
    fn holds_a_store_of(&self, drive: &str) -> bool {
        let stores = self.scratch.path().join("state/timber/stores");
        stores.join(format!("timber_{drive}")).is_dir()
    }

    /// `landed` published: the version offered and its index.
    fn published(&self, landed: &str) -> (String, String) {
        let (code, json) = self.timber(&["publish", landed]);
        assert_eq!(code, Some(0), "{json}");
        let component = &json["value"]["components"][0];
        assert_eq!(component["value"]["published"], "version", "{json}");
        let text = |name: &str| component["value"][name].as_str().unwrap().to_string();
        (text("version"), text("index"))
    }

    /// The index that the folder's state names.
    fn runs(&self) -> String {
        let state = fs::read_to_string(self.folder.with_extension("state")).unwrap();
        state.lines().next().unwrap().to_string()
    }
}

/// The one channel's answer of `timber follow`, which must be `beta`'s.
fn beta_of(json: &Value) -> &Value {
    let channels = json["value"]["channels"].as_array().unwrap();
    assert_eq!(channels.len(), 1, "{json}");
    &channels[0]
}

#[test]
fn one_computer_releases_a_site_with_no_forge_and_a_key_not_listed_moves_nothing() {
    let host = Host::new();
    host.signs_as(STUDIO);
    let (version, index) = host.published(&host.land("feat: the site"));
    assert_eq!(version, "0.1.0");

    let (code, json) = host.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(beta_of(&json)["value"]["promoted"], "moved", "{json}");

    let (code, json) = host.timber(&["apply", "production"]);
    assert_eq!(code, Some(0), "{json}");
    let applied = &json["value"];
    assert_eq!(applied["version"], version.as_str(), "{json}");
    assert_eq!(applied["applied"], true, "{json}");
    assert_eq!(applied["asker"], "ci", "{json}");
    assert_eq!(applied["signer"], STUDIO, "{json}");
    assert!(applied["member"].is_null(), "{json}");
    assert_eq!(host.runs(), index);
    let deployed: Vec<PathBuf> = fs::read_dir(&host.folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    let [site] = deployed.as_slice() else {
        panic!("the folder holds other than the site: {deployed:?}")
    };
    assert_eq!(fs::read_to_string(site).unwrap(), "web:build");

    // A second landing, by a key that the policy does not list: any host may
    // offer, and its move counts for nothing.
    host.signs_as(LAPTOP);
    host.scratch.repo.write("web/more.txt", "more");
    let (second, _) = host.published(&host.land("feat: the site grows"));
    assert_eq!(second, "0.2.0");
    let (code, json) = host.timber(&["follow", &second]);
    assert_eq!(code, Some(1), "{json}");
    let refused = beta_of(&json);
    assert_eq!(refused["error"]["kind"], "refused", "{json}");
    let words = refused.to_string();
    assert!(words.contains(LAPTOP) && words.contains(STUDIO), "{words}");

    host.signs_as(STUDIO);
    let (code, json) = host.timber(&["apply", "production"]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(json["value"]["version"], version.as_str(), "{json}");
    assert_eq!(json["value"]["applied"], false, "{json}");
    assert_eq!(host.runs(), index);
}

#[test]
fn a_repository_that_a_drive_keeps_is_published_there_and_not_in_local() {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.keeps_the_repository_in_d1();
    let landed = host.land("feat: the site");
    let (code, json) = host.timber(&["publish", &landed]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(json["drive"], "d1", "{json}");
    assert!(host.holds_a_store_of("d1"));
    assert!(!host.holds_a_store_of("local"));
}

#[test]
fn a_history_in_local_is_not_begun_again_in_the_drive_that_keeps_the_repository() {
    let host = Host::new();
    host.signs_as(STUDIO);
    let (version, _) = host.published(&host.land("feat: the site"));
    assert_eq!(version, "0.1.0");
    assert!(host.holds_a_store_of("local"));

    host.keeps_the_repository_in_d1();
    host.scratch.repo.write("web/more.txt", "more");
    let second = host.land("feat: the site grows");
    let (code, json) = host.timber(&["publish", &second]);
    assert_eq!(code, Some(1), "{json}");
    let words = json.to_string();
    assert!(words.contains("--drive local"), "{words}");
    assert!(words.contains("timber rebuild --drive d1"), "{words}");
    assert!(!host.holds_a_store_of("d1"), "the refusal made a store");

    let (code, json) = host.timber(&["rebuild", "--drive", "d1"]);
    assert_eq!(code, Some(0), "{json}");
    let (code, json) = host.timber(&["publish", &second]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(json["drive"], "d1", "{json}");
    assert_eq!(
        json["value"]["components"][0]["value"]["version"], "0.2.0",
        "{json}"
    );
}

/// Each command that takes both `--drive` and `--json`, as the command line
/// declares them.
fn takes_a_drive_and_json() -> Vec<String> {
    let line = timber_command::Cli::command();
    let mut names: Vec<String> = line
        .get_subcommands()
        .filter(|command| {
            ["drive", "json"]
                .iter()
                .all(|flag| command.get_arguments().any(|a| a.get_long() == Some(flag)))
        })
        .map(|command| command.get_name().to_string())
        .collect();
    names.sort();
    names
}

/// Whatever a command answers, its standard output is one JSON text, and the
/// line that says which drive it takes is on standard error.
#[test]
fn each_command_with_a_drive_prints_one_json_text_and_says_its_drive_on_standard_error() {
    let host = Host::new();
    host.signs_as(STUDIO);
    let landed = host.land("feat: the site");
    let table: [&[&str]; 9] = [
        &["publish", &landed],
        &["follow", "0.1.0"],
        &["promote", "0.1.0", "--to", "beta"],
        &["apply", "production"],
        &["rebuild"],
        &["status"],
        &["qualify", "0.1.0", "--for", "beta"],
        &["policy"],
        &["init"],
    ];
    let mut named: Vec<&str> = table.iter().map(|args| args[0]).collect();
    named.sort_unstable();
    assert_eq!(named, takes_a_drive_and_json(), "the table's commands");

    for args in table {
        // `timber_said` reads the whole of standard output as one JSON text.
        let (_, json, said) = host.timber_said(&[args, &["--drive", "d1"]].concat());
        assert!(
            json.get("answer").is_some() != json.get("error").is_some(),
            "{args:?}: {json}"
        );
        assert!(
            said.lines()
                .any(|line| line == "drive d1, which --drive names"),
            "{args:?} said on standard error: {said}"
        );
    }
}
