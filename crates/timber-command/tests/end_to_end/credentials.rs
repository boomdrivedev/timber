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
//! The place of each installation's keys is what the policy's `[secrets]`
//! gives: a `dotenv://` file of its own, which nothing opens, or a
//! 1Password vault that one sign-in opens, whose `op` is a stand-in that
//! `SECRETSPEC_OPCLI_PATH` names, which holds a folder of values, takes no
//! write and records what it was asked and the token it saw. Each apply
//! runs as a job, where the address that `timber init` kept and the
//! sign-in are the job's variables: a host's are in weir's store, which is
//! this machine's keychain, and the unit tests of `credentials::sign_in`
//! prove that with a store in memory. The binary runs with its home, its
//! configuration and its state in the test's folder. Needs moon.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::Value;
use timber_command::profiles::drive_store::drive::client::Client;

use crate::keyless::StandIn;
use crate::masks;
use crate::scratch::{git_command, moon_workspace, on_path, policy_file, Scratch, Task};
use crate::starts;

/// The identity main's CI job signs as by its workflow identity.
const MAIN: &str = "main";

/// The credential's name, its value, and timber's own key's name.
pub const NAME: &str = "SITE_TOKEN";
pub const VALUE: &str = "tok_1f2e3d";
const KEY: &str = "TIMBER_FINGERPRINT_KEY";

/// The policy's `[secrets]` of a file for each installation, in the test's
/// folder `AT`, which nothing opens.
pub const FILES: &str = "dotenv://AT/{installation}.env";

/// The policy's `[secrets]` of a 1Password vault for each installation, and
/// the vault of `live`.
const VAULTS: &str = "onepassword+token://scratch-{installation}";
const VAULT: &str = "scratch-repository-live";

/// The sign-in that opens the vault, and the job's variable it comes in.
const TOKEN: &str = "ops_9a8b7c";
const SIGN_IN: &str = "TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN";

/// 1Password's own variable, which a job may set to another token.
const THE_JOBS_OWN: (&str, &str) = ("OP_SERVICE_ACCOUNT_TOKEN", "ops_the_jobs_own");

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

/// A repository with a version `beta` holds, its two installations, the
/// store its policy names, where it names one, and what this machine and
/// its programs recorded.
pub struct World {
    scratch: Scratch,
    stand_in: StandIn,
    pub at: PathBuf,
    kept: Option<String>,
}

impl World {
    /// The world whose policy names `store`, `AT` in it the test's folder,
    /// opened by `sign_in`; no `[secrets]` where it names none.
    fn new(store: Option<&str>, sign_in: &[&str]) -> World {
        World::with(store, sign_in, "", &[])
    }

    /// The world of [`World::new`] whose policy holds `tables` too, `files`
    /// beside it, each a path and its text, `SCRATCH` in it the test's folder.
    pub fn with(
        store: Option<&str>,
        sign_in: &[&str],
        tables: &str,
        files: &[(&str, &str)],
    ) -> World {
        let scratch = Scratch::new();
        scratch.named("acme/site");
        let repo = &scratch.repo;
        let at = scratch.path();
        let stand_in = StandIn::start();
        let store = store.map(|store| store.replace("AT", path(&at)));
        let secrets = store.as_ref().map_or(String::new(), |store| {
            format!("\n[secrets]\nstore = \"{store}\"\nsign_in = {sign_in:?}\n")
        });

        moon_workspace(repo, &[Task::new("web", "build", "site.txt", true, 0)]);
        repo.write("deploy.sh", DEPLOY);
        repo.write("read.sh", READ);
        repo.write("secretspec.toml", CHECKOUTS);
        for (file, text) in files {
            repo.write(file, &text.replace("SCRATCH", path(&at)));
        }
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
                 index = \"/timber/index\"\nat = \"/timber/at\"\n{}{}{secrets}{tables}",
                installation("live"),
                installation("other"),
            ),
        );

        let world = World {
            scratch,
            stand_in,
            at,
            kept: store,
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
                "{{ env; echo \"$*\"; }} >> '{}'\nexec '{}' \"$@\"\n",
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

    pub fn read(&self, file: &str) -> String {
        fs::read_to_string(self.at.join(file)).unwrap_or_default()
    }

    /// The `sh` script `text` at `file`, which a person may run.
    pub fn program(&self, file: &str, text: &str) -> PathBuf {
        let path = self.write(file, &format!("#!/bin/sh\n{text}"));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    /// The built binary run in the repository with `args`, with no
    /// variable of a job or of SecretSpec's but `variables`: its exit and
    /// the one JSON document it printed.
    fn timber(&self, args: &[&str], variables: &[(&str, &str)]) -> (Option<i32>, Value) {
        let (code, json, _) = self.ran(args, variables);
        (code, json)
    }

    /// What [`timber`](World::timber) answers, and what the binary printed
    /// on standard error.
    fn ran(&self, args: &[&str], variables: &[(&str, &str)]) -> (Option<i32>, Value, String) {
        let mut command = Command::new(crate::program::timber());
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
        if variables.contains(&("GITHUB_ACTIONS", "true")) {
            masks::answered(&mut command);
        }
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
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        (out.status.code(), json, said)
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

    /// `file` changed to `text` by a later landing, of which no version is made.
    pub fn moves_on(&self, file: &str, text: &str) {
        self.scratch.repo.write(file, text);
        self.scratch.repo.commit("chore: a later landing");
        self.scratch.repo.push();
    }

    /// The file of `installation`'s keys, holding `text`.
    pub fn holds(&self, installation: &str, text: &str) {
        self.write(&format!("repository-{installation}.env"), text);
    }

    /// The drive's store, which this holds until it is dropped.
    pub fn store(&self) -> Client {
        let state = self.at.join("state/timber");
        starts::store(&state, None, &self.scratch.repo.path)
    }

    /// The binary applying `installation` in a job, under a start that the
    /// job's dispatch names, whose variables are the address that the setup
    /// kept for it and `variables`.
    fn apply(&self, installation: &str, variables: &[(&str, &str)]) -> (Option<i32>, Value) {
        let (code, json, _) = self.applied(installation, variables);
        (code, json)
    }

    /// What [`apply`](World::apply) answers, and what the binary printed on
    /// standard error.
    pub fn applied(
        &self,
        installation: &str,
        variables: &[(&str, &str)],
    ) -> (Option<i32>, Value, String) {
        let kept = self
            .kept
            .as_ref()
            .map(|store| store.replace("{installation}", &format!("repository-{installation}")));
        let mut job = vec![("GITHUB_ACTIONS", "true")];
        job.extend(kept.as_deref().map(|kept| ("SECRETSPEC_PROVIDER", kept)));
        job.extend(variables);
        let start = starts::started(&self.store(), "repository", installation);
        self.ran(&["apply", installation, "--start", &start], &job)
    }

    /// `installation` applied anew, whatever it runs, with `variables`:
    /// the fingerprint its report names of the credential, the tool having
    /// been handed its value, and nothing timber answered holding it.
    fn applies(&self, installation: &str, variables: &[(&str, &str)]) -> String {
        let _ = fs::remove_file(self.at.join(installation));
        let before = self.runs(installation);
        let (code, applied) = self.apply(installation, variables);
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
        assert!(!handed.contains(masks::MASKS), "deploy.sh saw the socket");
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
        let payload = STANDARD.decode(payload.as_str().unwrap()).unwrap();
        serde_json::from_slice(&payload).unwrap()
    }

    /// What an apply of `live` with `variables` says where it cannot read
    /// its credentials: unreadable, as [`stopped`](World::stopped) has it.
    fn unread(&self, variables: &[(&str, &str)], names: &[&str]) {
        self.stopped("unreadable", variables, names);
    }

    /// An apply of `live` with `variables` answered `answer`, its tool never
    /// run, holding no credential and no token, and naming each of `names`.
    fn stopped(&self, answer: &str, variables: &[(&str, &str)], names: &[&str]) {
        let _ = fs::remove_file(self.at.join("live"));
        let before = self.runs("live");
        let (code, answered) = self.apply("live", variables);
        let said = answered.to_string();
        assert_ne!(code, Some(0), "{said}");
        assert_eq!(answered["error"]["kind"], answer, "{said}");
        for name in names {
            assert!(said.contains(name), "no {name} in {said}");
        }
        for held in [VALUE, TOKEN] {
            assert!(!said.contains(held), "{said}");
        }
        assert_eq!(self.runs("live"), before, "deploy.sh ran: {said}");
    }

    /// How many times `deploy.sh` ran for `installation`.
    fn runs(&self, installation: &str) -> usize {
        self.read(&format!("{installation}.runs")).lines().count()
    }
}

/// Two applies from one file: SecretSpec makes the key once and both
/// reports name one fingerprint, and neither SecretSpec's other variables
/// nor the checkout's `secretspec.toml` changes what is read. SecretSpec's
/// audit log keeps the credential's name, the reason and the caller, and no
/// value.
#[test]
fn a_place_is_read_under_one_key_whatever_else_names_a_store() {
    let world = World::new(Some(FILES), &[]);
    world.holds("live", &format!("{NAME}={VALUE}\n"));

    let first = world.applies("live", &[]);
    let made = world.read("repository-live.env");
    assert_eq!(made.matches(KEY).count(), 1, "the key was not kept");

    let another = [
        ("SECRETSPEC_PROFILE", "another"),
        ("SECRETSPEC_SCOPE", "another"),
    ];
    let second = world.applies("live", &another);
    assert_eq!(first, second);
    assert_eq!(
        world.read("repository-live.env"),
        made,
        "the key was made again"
    );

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

/// Two installations whose places hold one value: their fingerprints of it
/// differ, since each place has its own key.
#[test]
fn two_places_of_one_value_have_two_fingerprints() {
    let world = World::new(Some(FILES), &[]);
    for installation in ["live", "other"] {
        world.holds(installation, &format!("{NAME}={VALUE}\n"));
    }
    assert_ne!(world.applies("live", &[]), world.applies("other", &[]));
}

/// A place with no such credential, and one with an empty one: each answers
/// unreadable, naming what was looked for and where, and nothing is applied.
#[test]
fn a_credential_that_its_place_lacks_applies_nothing() {
    let world = World::new(Some(FILES), &[]);
    for text in ["ANOTHER=a\n".to_string(), format!("{NAME}=\"\\n\"\n")] {
        world.holds("live", &text);
        world.unread(&[], &[NAME, "live", "repository-live.env"]);
    }
    assert!(
        !world.read("repository-live.env").contains(KEY),
        "a read that failed made the key"
    );
}

/// A policy with no `[secrets]`: an apply that reads a key is refused,
/// naming the table and what to run.
#[test]
fn a_policy_that_names_no_store_is_refused() {
    let world = World::new(None, &[]);
    world.stopped(
        "refused",
        &[],
        &["repository/live", "[secrets]", "timber init"],
    );
}

/// In a job, SecretSpec's own file is not read, at its place or at the
/// older one that SecretSpec moves it from on macOS: a malformed file at
/// each stops no read and stays as it was, and SecretSpec's audit log is
/// kept where the job keeps it.
#[test]
fn a_job_never_opens_secretspecs_own_file() {
    let world = World::new(Some(FILES), &[]);
    world.holds("live", &format!("{NAME}={VALUE}\n"));
    let malformed = "[defaults\n";
    let own = "config/secretspec/config.toml";
    let older = "home/Library/Application Support/secretspec/config.toml";
    for file in [older, own] {
        world.write(file, malformed);
        world.applies("live", &[]);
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

/// A place that a sign-in opens, a 1Password vault: `op` is run with the
/// sign-in the job was handed and never with the job's own token of
/// 1Password's, and neither the target's tool nor git sees the sign-in, in
/// a variable or an argument. A vault that lacks the key and whose token
/// takes no write, a job whose sign-in is empty or unset, and one with no
/// `op`: each answers unreadable, and nothing is applied.
#[test]
fn a_vault_is_opened_by_a_sign_in_that_op_alone_sees() {
    let world = World::new(Some(VAULTS), &["service_account_token"]);
    let asked = world.at.join("op.asked");
    let op = OP
        .replace("ASKED", path(&asked))
        .replace("VAULT", path(&world.at.join("vault")));
    let op = world.program("op", &op);
    world.write(&format!("vault/{NAME}"), VALUE);
    let job = [
        ("SECRETSPEC_OPCLI_PATH", path(&op)),
        THE_JOBS_OWN,
        (SIGN_IN, TOKEN),
    ];

    world.unread(&job, &[KEY, VAULT]);
    assert!(world.read("op.asked").contains("item create"));

    world.write(&format!("vault/{KEY}"), "5f");
    fs::remove_file(&asked).unwrap();
    fs::remove_file(world.at.join("git.variables")).unwrap();
    world.applies("live", &job);
    let asks = world.read("op.asked");
    assert!(!asks.is_empty(), "op was not run");
    for ask in asks.lines() {
        let arguments = ask.strip_prefix(&format!("{TOKEN} "));
        let arguments = arguments.expect("op was asked with another token");
        assert!(!arguments.contains(TOKEN), "op's arguments hold its token");
    }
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
            !seen.contains(TOKEN) && !seen.contains(SIGN_IN),
            "{program} saw the sign-in"
        );
    }

    fs::remove_file(&asked).unwrap();
    for variables in [&job[..2], &[job[0], job[1], (SIGN_IN, "")]] {
        world.unread(variables, &[NAME, SIGN_IN, "timber init"]);
        assert_eq!(world.read("op.asked"), "", "op was run with no sign-in");
    }

    let nowhere = world.at.join("no-op");
    let absent = [("SECRETSPEC_OPCLI_PATH", path(&nowhere)), job[2]];
    world.unread(&absent, &[NAME, VAULT, "1Password CLI"]);

    let unmasked = [job[0], job[1], job[2], (masks::MASKS, "")];
    world.stopped("absent", &unmasked, &[NAME, masks::MASKS]);
    assert_eq!(world.read("op.asked"), "", "op was run with no one to mask");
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
