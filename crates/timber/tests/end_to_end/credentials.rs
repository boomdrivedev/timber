//! An installation's credentials read through SecretSpec, by the built
//! binary (timber-gets-each-credential-through-secretspec): a scratch
//! repository whose policy file defines `[adapters.scripted]`, whose
//! apply runs `sh deploy.sh` with the credential `SITE_TOKEN` in
//! `DEPLOY_TOKEN`, and two installations of it, `live` and `other`,
//! following `beta`, which one `timber publish` and one `timber follow`
//! moved to a version. `deploy.sh` writes the version it applied and
//! every variable it was handed; a `git` found first on the run's `PATH`
//! writes the variables it was handed and runs the real one.
//!
//! On a host, the store is a `dotenv://` file that SecretSpec's own file
//! names, in the test's own configuration folder. In a job, it is the
//! job's own variables, or 1Password, whose `op` is a stand-in that
//! `SECRETSPEC_OPCLI_PATH` names, which holds a folder of values, takes no
//! write and records what it was asked and the token it saw. No test
//! names a store on a host that a token opens, since its token is read
//! from weir's store, which is this machine's keychain: the unit tests of
//! `credentials::store` prove that with a store in memory. The binary runs
//! with its home, its configuration and its state in the test's folder.
//! Needs moon.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::keyless::StandIn;
use crate::scratch::{git_command, moon_workspace, on_path, policy_file, Scratch, Task};

/// The identity main's CI job signs as by its workflow identity.
const MAIN: &str = "main";

/// The credential's name, its value, and timber's own key's name.
const NAME: &str = "SITE_TOKEN";
const VALUE: &str = "tok_1f2e3d";
const KEY: &str = "TIMBER_FINGERPRINT_KEY";

/// The 1Password vault a job names, and the token that opens it.
const VAULT: &str = "scratch-live";
const TOKEN: &str = "ops_9a8b7c";
const TOKEN_VARIABLE: &str = "OP_SERVICE_ACCOUNT_TOKEN";

/// 1Password's `op` over the folder `VAULT`, each item's file named by
/// its credential and holding its value: each ask kept in `ASKED` after
/// the token it came with, items listed and got one by one or by their ids
/// on its input, as SecretSpec asks, and every write refused.
const OP: &str = r#"env > 'ASKED.variables'
printf '%s %s\n' "$OP_SERVICE_ACCOUNT_TOKEN" "$*" >> 'ASKED'
case "$1 $2" in
'vault list') echo '[]' ;;
'item list')
  items=
  for value in 'VAULT'/*; do
    name=${value##*/}
    items="$items${items:+,}{\"id\":\"$name\",\"title\":\"secretspec/timber/default/$name\"}"
  done
  echo "[$items]"
  ;;
'item get')
  names=${3##*/}
  [ "$3" != - ] || names=$(tr -c 'A-Z_' ' ')
  for name in $names; do
    [ -f 'VAULT'/"$name" ] || { echo "\"$3\" isn't an item in the vault" >&2; exit 1; }
    field="{\"id\":\"v\",\"type\":\"CONCEALED\",\"label\":\"value\",\"value\":\"$(cat 'VAULT'/"$name")\"}"
    echo "{\"id\":\"$name\",\"fields\":[$field]}"
  done
  ;;
*) echo 'this token may only read' >&2; exit 1 ;;
esac
"#;

/// The definition's apply: the version and its moment written to the
/// state file, each run counted beside it, and every variable the run was
/// handed.
const DEPLOY: &str = "env > \"$1.variables\"\n\
                      echo deployed >> \"$1.runs\"\n\
                      printf '%s\\n%s\\n' \"$TIMBER_INDEX\" \"$TIMBER_AT\" > \"$1\"\n";

/// The definition's read of the state file.
const READ: &str = "[ -f \"$1\" ] || { echo \"no state at $1\" >&2; exit 1; }\n\
                    { read -r index; read -r at; } < \"$1\"\n\
                    printf '{\"timber\": {\"index\": \"%s\", \"at\": \"%s\"}}\\n' \"$index\" \"$at\"\n";

/// The checkout's own `secretspec.toml`, of another project, whose every
/// name and store would fail a read that used it.
const CHECKOUTS: &str = "[project]\nname = \"another\"\nrevision = \"1.0\"\n\n\
                         [profiles.default]\nSITE_TOKEN = { description = \"another\", \
                         default = \"the-checkouts\" }\n";

/// A repository with a version `beta` holds, its two installations, and
/// what this machine and its programs recorded.
struct World {
    scratch: Scratch,
    stand_in: StandIn,
    at: PathBuf,
}

impl World {
    fn new() -> World {
        let scratch = Scratch::new();
        scratch.named("acme/site");
        let repo = &scratch.repo;
        repo.git(&["config", "branch.main.remote", "origin"]);
        repo.git(&["config", "branch.main.merge", "refs/heads/main"]);
        let at = scratch.path();
        let stand_in = StandIn::start();

        moon_workspace(repo, &[Task::new("web", "build", "site.txt", true, 0)]);
        repo.write("deploy.sh", DEPLOY);
        repo.write("read.sh", READ);
        repo.write("secretspec.toml", CHECKOUTS);
        let main = StandIn::identity_on("refs/heads/main");
        let installation = |name: &str| {
            format!(
                "\n[installations.{name}]\nchannel = \"beta\"\n\n\
                 [installations.{name}.target.scripted]\nstate = \"{}\"\n\
                 credentials = {{ DEPLOY_TOKEN = \"{NAME}\" }}\n",
                at.join(name).display()
            )
        };
        policy_file(
            repo,
            &[("site", "web:build")],
            &format!(
                "\n[projections]\nsite = \"file\"\n\n\
                 [signers.{MAIN}]\nworkflow = \"{main}\"\n\
                 kinds = [\"provenance\", \"promotion\", \"report\"]\n\n\
                 [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{MAIN}\"] }}]\n\n\
                 [adapters.scripted]\ncredentials = \"value\"\n\
                 apply = [[\"sh\", \"deploy.sh\", \"{{{{state}}}}\"]]\n\n\
                 [adapters.scripted.settings]\nstate = {{}}\n\n\
                 [adapters.scripted.read]\nrun = [[\"sh\", \"read.sh\", \"{{{{state}}}}\"]]\n\
                 index = \"/timber/index\"\nat = \"/timber/at\"\n{}{}",
                installation("live"),
                installation("other"),
            ),
        );

        let world = World {
            scratch,
            stand_in,
            at,
        };
        world.write(
            "config/timber/config.toml",
            &format!(
                "[store]\nlayout = \"~/.local/share/timber/layout\"\n\n\
                 [landing]\nbranch = {{ remote = \"origin\" }}\n\n\
                 [signing]\nsigner = \"{MAIN}\"\nworkflow = \"github-actions\"\n\n\
                 [sigstore]\nroot = \"{}\"\nsigning = \"{}\"\n",
                world.stand_in.root.display(),
                world.stand_in.signing.display(),
            ),
        );
        world.program(
            "bin/git",
            &format!(
                "env >> '{}'\nexec '{}' \"$@\"\n",
                world.at.join("git.variables").display(),
                on_path("git").display()
            ),
        );
        world.offers();
        world
    }

    fn write(&self, file: &str, text: &str) -> PathBuf {
        let path = self.at.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.at.join(file)).unwrap_or_default()
    }

    /// The `sh` script `text` at `file`, which a person may run.
    fn program(&self, file: &str, text: &str) -> PathBuf {
        let path = self.write(file, &format!("#!/bin/sh\n{text}"));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    /// The built binary run in the repository with `args`, with no
    /// variable of a job or of SecretSpec's but `variables`: its exit and
    /// the one JSON document it printed.
    fn timber(&self, args: &[&str], variables: &[(&str, &str)]) -> (Option<i32>, Value) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_timber"));
        for (name, _) in std::env::vars_os() {
            let text = name.to_string_lossy();
            if ["SLUICE_", "MOON_", "GITHUB_", "SECRETSPEC_", "OP_"]
                .iter()
                .any(|start| text.starts_with(start))
            {
                command.env_remove(&name);
            }
        }
        for (name, value) in git_command().get_envs() {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let path = std::env::var("PATH").unwrap();
        let out = command
            .args(args)
            .arg("--json")
            .current_dir(&self.scratch.repo.path)
            .envs(self.stand_in.settings())
            .env("PATH", format!("{}:{path}", self.at.join("bin").display()))
            .env("HOME", self.at.join("home"))
            .env("XDG_CONFIG_HOME", self.at.join("config"))
            .env("XDG_STATE_HOME", self.at.join("state"))
            .envs(variables.iter().copied())
            .output()
            .expect("the binary runs");
        let json = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "timber {args:?} printed no JSON document ({e}): {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.code(), json)
    }

    /// The version of the repository's head offered, and `beta` moved to
    /// it by the policy's move.
    fn offers(&self) {
        let revision = self.scratch.repo.commit("feat: the site and its adapter");
        self.scratch.repo.push();
        self.stand_in.run_on("refs/heads/main", &revision);
        let (code, published) = self.timber(&["publish", &revision], &[]);
        assert_eq!(code, Some(0), "{published}");
        let version = published["value"]["components"][0]["value"]["version"]
            .as_str()
            .unwrap()
            .to_string();
        let (code, followed) = self.timber(&["follow", &version], &[]);
        assert_eq!(code, Some(0), "{followed}");
    }

    /// SecretSpec's own file, naming the store of each of `entries`.
    fn stores(&self, entries: &[(&str, &str)]) {
        let entries: String = entries
            .iter()
            .map(|(name, address)| format!("{name} = \"{address}\"\n"))
            .collect();
        self.write(
            "config/secretspec/config.toml",
            &format!("[defaults.providers]\n{entries}"),
        );
    }

    /// A `dotenv://` file `file` of `text`, by its address.
    fn dotenv(&self, file: &str, text: &str) -> String {
        format!("dotenv://{}", self.write(file, text).display())
    }

    /// `installation` applied anew, whatever it runs, with `variables`:
    /// the fingerprint its report names of the credential, the tool having
    /// been handed its value, and nothing timber answered holding it.
    fn applies(&self, installation: &str, variables: &[(&str, &str)]) -> String {
        let _ = fs::remove_file(self.at.join(installation));
        let before = self.runs(installation);
        let (code, applied) = self.timber(&["apply", installation], variables);
        assert_eq!(code, Some(0), "{applied}");
        assert_eq!(applied["value"]["applied"], true, "{applied}");
        assert_eq!(self.runs(installation), before + 1, "{applied}");
        assert!(!applied.to_string().contains(VALUE), "{applied}");
        let handed = self.read(&format!("{installation}.variables"));
        assert!(
            handed
                .lines()
                .any(|line| line == format!("DEPLOY_TOKEN={VALUE}")),
            "deploy.sh was not handed the credential"
        );
        let report = applied["value"]["report"]["value"].as_str().unwrap();
        let claim = self.claim(report);
        let fingerprints = within(&claim, "credentials").and_then(Value::as_object);
        let fingerprints = fingerprints.unwrap_or_else(|| panic!("no credentials in {claim}"));
        assert_eq!(fingerprints.len(), 1, "{claim}");
        let fingerprint = fingerprints[NAME].as_str().unwrap();
        assert!(fingerprint.starts_with("hmac-sha256:"), "{fingerprint}");
        fingerprint.to_string()
    }

    /// What the claim signed in `envelope`, by its digest in the store,
    /// says.
    fn claim(&self, envelope: &str) -> Value {
        let blob = |digest: &str| -> Value {
            let digest = digest.replace(':', "/");
            let text = self.read(&format!("home/.local/share/timber/layout/blobs/{digest}"));
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{digest}: {e}"))
        };
        let envelope = blob(envelope);
        let payload = within(&envelope, "payload").expect("an envelope's payload");
        let payload: Vec<u8> = serde_json::from_value(payload.clone()).unwrap();
        serde_json::from_slice(&payload).unwrap()
    }

    /// What an apply of `live` with `variables` says where it cannot read
    /// its credentials: unreadable, its tool never run, holding no
    /// credential and no token, and naming each of `names`.
    fn unread(&self, variables: &[(&str, &str)], names: &[&str]) -> String {
        let _ = fs::remove_file(self.at.join("live"));
        let before = self.runs("live");
        let (code, answered) = self.timber(&["apply", "live"], variables);
        let said = answered.to_string();
        assert_ne!(code, Some(0), "{said}");
        assert_eq!(answered["error"]["kind"], "unreadable", "{said}");
        for name in names {
            assert!(said.contains(name), "no {name} in {said}");
        }
        for held in [VALUE, TOKEN] {
            assert!(!said.contains(held), "{said}");
        }
        assert_eq!(self.runs("live"), before, "deploy.sh ran: {said}");
        said
    }

    /// How many times `deploy.sh` ran for `installation`.
    fn runs(&self, installation: &str) -> usize {
        self.read(&format!("{installation}.runs")).lines().count()
    }
}

/// Two applies from one `dotenv://` store: SecretSpec makes the key once
/// and both reports name one fingerprint, and neither the host's own
/// `SECRETSPEC_*` variables nor the checkout's `secretspec.toml` changes
/// what is read. SecretSpec's audit log keeps the credential's name, the
/// reason and the caller, and no value.
#[test]
fn a_hosts_store_is_read_under_one_key_whatever_else_names_a_store() {
    let world = World::new();
    let store = world.dotenv("live.env", &format!("{NAME}={VALUE}\n"));
    world.stores(&[("repository-live", &store)]);

    let first = world.applies("live", &[]);
    let made = world.read("live.env");
    assert_eq!(made.matches(KEY).count(), 1, "the key was not kept");

    let another = world.dotenv("another.env", &format!("{NAME}=another\n"));
    let second = world.applies(
        "live",
        &[
            ("SECRETSPEC_PROFILE", "another"),
            ("SECRETSPEC_PROVIDER", &another),
        ],
    );
    assert_eq!(first, second);
    assert_eq!(world.read("live.env"), made, "the key was made again");

    let log = world.read("state/secretspec/audit.log");
    let read = log
        .lines()
        .find(|line| line.contains(NAME))
        .unwrap_or_else(|| panic!("the audit log names no {NAME}: {log}"));
    for named in ["timber apply repository/live", "\"timber\"", "\"apply\""] {
        assert!(read.contains(named), "no {named} in {read}");
    }
    assert!(!log.contains(VALUE), "the audit log holds the credential");
}

/// Two installations whose stores hold one value: their fingerprints of it
/// differ, since each store has its own key.
#[test]
fn two_stores_of_one_value_have_two_fingerprints() {
    let world = World::new();
    let text = format!("{NAME}={VALUE}\n");
    let (live, other) = (
        world.dotenv("live.env", &text),
        world.dotenv("other.env", &text),
    );
    world.stores(&[("repository-live", &live), ("repository-other", &other)]);
    assert_ne!(world.applies("live", &[]), world.applies("other", &[]));
}

/// A host whose file names no store for the installation, a store with no
/// such credential, one with an empty one, and SecretSpec's keychain
/// store, which timber is built without: each answers unreadable, naming
/// what was looked for and where, and nothing is applied.
#[test]
fn a_hosts_credential_that_cannot_be_read_applies_nothing() {
    let world = World::new();
    let file = world.at.join("config/secretspec/config.toml");
    let file = file.to_str().unwrap();
    world.unread(&[], &[NAME, file, "repository-live"]);

    let elsewhere = world.dotenv("elsewhere.env", &format!("{NAME}={VALUE}\n"));
    world.write(
        "config/secretspec/config.toml",
        &format!(
            "[defaults]\nprovider = \"{elsewhere}\"\n\n\
             [defaults.providers]\nrepository-other = \"{elsewhere}\"\n"
        ),
    );
    world.unread(&[], &[NAME, file, "repository-live"]);

    let store = world.dotenv("live.env", "ANOTHER=a\n");
    world.stores(&[("repository-live", &store)]);
    world.unread(&[], &[NAME, "live", "live.env"]);
    world.dotenv("live.env", &format!("{NAME}=\"\\n\"\n"));
    world.unread(&[], &[NAME, "live", "live.env"]);
    assert!(
        !world.read("live.env").contains(KEY),
        "a read that failed made the key"
    );

    world.stores(&[("repository-live", "keyring://")]);
    world.unread(&[], &[NAME, "live", "keyring"]);
}

/// In a job whose store is its own variables: the credential is read with
/// a key made for the run where they hold none, and by the one they hold,
/// which gives one fingerprint in two jobs. The target's tool sees the
/// credential by the name its table gives alone, and never the key's.
/// With no store named, nothing is read, SecretSpec's own file included.
#[test]
fn a_job_reads_its_own_variables() {
    let world = World::new();
    let store = world.dotenv("live.env", &format!("{NAME}={VALUE}\n"));
    world.stores(&[("repository-live", &store)]);
    let job = [
        ("GITHUB_ACTIONS", "true"),
        ("SECRETSPEC_PROVIDER", "env://"),
        (NAME, VALUE),
    ];
    let unkeyed = world.applies("live", &job);

    let keyed = [&job[..], &[(KEY, "5f")]].concat();
    let first = world.applies("live", &keyed);
    let handed = world.read("live.variables");
    for name in [NAME, KEY] {
        assert!(
            !handed.contains(&format!("{name}=")),
            "deploy.sh saw {name}"
        );
    }
    assert_eq!(first, world.applies("live", &keyed));
    assert_ne!(first, unkeyed);

    for variables in [&job[..1], &[job[0], ("SECRETSPEC_PROVIDER", ""), job[2]]] {
        world.unread(variables, &[NAME, "SECRETSPEC_PROVIDER"]);
    }
}

/// In a job, SecretSpec's own file is not read, at its place or at the
/// older one that SecretSpec moves it from on macOS: a malformed file at
/// each stops no read and stays as it was, and SecretSpec's audit log is
/// kept where the job keeps it.
#[test]
fn a_job_never_opens_secretspecs_own_file() {
    let world = World::new();
    let malformed = "[defaults\n";
    let job = [
        ("GITHUB_ACTIONS", "true"),
        ("SECRETSPEC_PROVIDER", "env://"),
        (NAME, VALUE),
    ];
    let own = "config/secretspec/config.toml";
    let older = "home/Library/Application Support/secretspec/config.toml";
    for file in [older, own] {
        world.write(file, malformed);
        world.applies("live", &job);
        assert_eq!(world.read(file), malformed, "{file} was moved");
        fs::remove_file(world.at.join(file)).unwrap();
        assert!(
            !world.at.join(own).exists(),
            "SecretSpec's own file was made"
        );
    }
    let log = world.read("state/secretspec/audit.log");
    assert!(log.contains(NAME), "the audit log names no {NAME}: {log}");
}

/// In a job whose store is a 1Password vault: `op` alone sees the store's
/// token, which neither the target's tool nor git does. A vault that lacks
/// the key and whose token takes no write, a job with no token, and one
/// with no `op`: each answers unreadable, and nothing is applied.
#[test]
fn a_jobs_vault_is_opened_by_a_token_that_op_alone_sees() {
    let world = World::new();
    let asked = world.at.join("op.asked");
    let op = OP
        .replace("ASKED", path(&asked))
        .replace("VAULT", path(&world.at.join("vault")));
    let op = world.program("op", &op);
    world.write(&format!("vault/{NAME}"), VALUE);
    let store = format!("onepassword+token://{VAULT}");
    let job = [
        ("GITHUB_ACTIONS", "true"),
        ("SECRETSPEC_PROVIDER", store.as_str()),
        ("SECRETSPEC_OPCLI_PATH", op.to_str().unwrap()),
        (TOKEN_VARIABLE, TOKEN),
    ];

    world.unread(&job, &[KEY, VAULT]);
    assert!(world.read("op.asked").contains("item create"));

    world.write(&format!("vault/{KEY}"), "5f");
    fs::remove_file(&asked).unwrap();
    fs::remove_file(world.at.join("git.variables")).unwrap();
    world.applies("live", &job);
    let asks = world.read("op.asked");
    assert!(
        !asks.is_empty() && asks.lines().all(|ask| ask.starts_with(TOKEN)),
        "op was asked without its token"
    );
    assert!(!asks.contains("item create"), "{asks}");
    let seen = world.read("op.asked.variables");
    for (name, folder) in [("HOME", "home"), ("XDG_CONFIG_HOME", "config")] {
        let own = format!("{name}={}", world.at.join(folder).display());
        assert!(seen.lines().any(|line| line == own), "op saw no {own}");
    }
    for (program, file) in [("deploy.sh", "live.variables"), ("git", "git.variables")] {
        let seen = world.read(file);
        assert!(!seen.is_empty(), "{program} was not run");
        assert!(
            !seen.contains(TOKEN) && !seen.contains(TOKEN_VARIABLE),
            "{program} saw the store's token"
        );
    }

    fs::remove_file(&asked).unwrap();
    world.unread(&job[..3], &[NAME, TOKEN_VARIABLE]);
    assert_eq!(world.read("op.asked"), "", "op was run with no token");

    let nowhere = world.at.join("no-op");
    let absent = [
        job[0],
        job[1],
        job[3],
        ("SECRETSPEC_OPCLI_PATH", path(&nowhere)),
    ];
    world.unread(&absent, &[NAME, VAULT, "1Password CLI"]);
}

/// The first value under `key` anywhere in `value`.
fn within<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(fields) => fields
            .get(key)
            .or_else(|| fields.values().find_map(|field| within(field, key))),
        Value::Array(items) => items.iter().find_map(|item| within(item, key)),
        _ => None,
    }
}

fn path(path: &Path) -> &str {
    path.to_str().unwrap()
}
