//! timber's own `nix_cache` script, run with the real `sh` against
//! stand-in programs: `nix`, `attic` and `cachix`, each a `#!/bin/sh`
//! script in a `bin` folder of the test's own, found first on the run's
//! `PATH`, which records its arguments, its folder and its variables in a
//! folder of the test's own and answers what the test sets. Each test
//! commits a scratch repository of its own, under the scratch home,
//! publishes into a layout of its own a version of that commit whose file
//! output is the list the test writes, and applies it through the target
//! over timber's own definition, the checkout at the revision, as the
//! attic proof (`nix_cache.rs`) applies it. So the script's refusals of
//! the settings and of the list, its one make, its check of the paths
//! made and its push are each proven here, and what timber does around
//! the script by the library's unit tests
//! (timber-meets-each-system-through-an-adapter,
//! timbers-unit-tests-answer-each-program-with-a-stand-in). Needs the
//! shell's sh and git, so it is in the tools layer.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use serde_json::{json, Value};
use tempfile::TempDir;
use timber::bindings::Credentials;
use timber::profiles::store::layout::Layout;
use timber_seams::{
    ChannelId, ChannelName, ComponentName, Installation, InstallationName, Seam, SeamError,
    SeamResult, Source, Target, Verified,
};

use crate::nix_cache::{adapter_over, publish};
use crate::scratch::{self, Repo};

/// The component the version is of, and the installation applied.
const COMPONENT: &str = "flake";
const INSTALLATION: &str = "cache-darwin";

/// The output whose file is the version's list.
const LIST: &str = "set-aarch64-darwin";

/// The host's credential holding the Cachix token, and the token.
const CREDENTIAL: &str = "cachix-boomdrive";
const TOKEN: &str = "cachix-token-9c8d7e";

/// The programs the script runs that a test stands in for.
const STAND_INS: [&str; 3] = ["nix", "attic", "cachix"];

/// A stand-in: its run recorded under `$ran/<n>/`, `n` counting every
/// stand-in's runs, as its name, its arguments one to a line, its folder
/// and its variables, and, where its first argument is `--config`, whether
/// the file it names and that file's folder are there; then the answer
/// the test set for its kind of run, under `$answers/<kind>.`: `out` on
/// its stdout, `err` on its stderr, and `code` its exit, 0 where none is
/// set. nix's kind is `system`, `names` or `build`; attic's and cachix's
/// is their name.
const STAND_IN: &str = r#"#!/bin/sh
n=1
while [ -e "$ran/$n" ]; do n=$((n + 1)); done
mkdir "$ran/$n"
printf '%s\n' "$program" > "$ran/$n/program"
for arg in "$@"; do printf '%s\n' "$arg"; done > "$ran/$n/args"
pwd > "$ran/$n/dir"
env > "$ran/$n/env"
if [ "${1-}" = --config ]; then
  if [ -e "$2" ]; then echo file > "$ran/$n/config"; else echo absent > "$ran/$n/config"; fi
  if [ -d "$(dirname "$2")" ]; then echo folder >> "$ran/$n/config"; fi
fi
kind=$program
if [ "$program" = nix ]; then
  case " $* " in
    *" builtins.currentSystem "*) kind=system ;;
    *" --apply "*) kind=names ;;
    *" build "*) kind=build ;;
  esac
fi
if [ -f "$answers/$kind.out" ]; then cat "$answers/$kind.out"; fi
if [ -f "$answers/$kind.err" ]; then cat "$answers/$kind.err" >&2; fi
if [ -f "$answers/$kind.code" ]; then exit "$(cat "$answers/$kind.code")"; fi
exit 0
"#;

/// A test's own world: a scratch repository at one commit, the stand-ins'
/// folder and what they recorded, the answers they give, and the host's
/// credentials.
struct World {
    _dir: TempDir,
    at: PathBuf,
    checkout: Repo,
    revision: String,
    bin: PathBuf,
    ran: PathBuf,
    credentials: Credentials,
}

impl World {
    /// The repository committed with one file, the stand-ins written, and
    /// the host's credentials `cachix-boomdrive` and `attic-fleet`, each
    /// a file holding the token and a newline.
    fn new() -> World {
        let dir = TempDir::new().expect("a temporary directory");
        // The canonical path, as the checkout's folder names it back.
        let at = fs::canonicalize(dir.path()).unwrap();
        let checkout = Repo {
            path: at.join("checkout"),
        };
        fs::create_dir_all(&checkout.path).unwrap();
        checkout.git(&["init", "-q", "-b", scratch::MAIN]);
        checkout.write("flake.nix", "{ outputs = { self }: { }; }\n");
        let revision = checkout.commit("feat: a flake");

        let bin = at.join("bin");
        let ran = at.join("ran");
        let answers = at.join("answers");
        for folder in [&bin, &ran, &answers] {
            fs::create_dir_all(folder).unwrap();
        }
        for program in STAND_INS {
            let script = bin.join(program);
            fs::write(
                &script,
                STAND_IN.replacen(
                    "#!/bin/sh\n",
                    &format!(
                        "#!/bin/sh\nprogram='{program}'\nran='{}'\nanswers='{}'\n",
                        ran.display(),
                        answers.display()
                    ),
                    1,
                ),
            )
            .unwrap();
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        }

        let secrets = at.join("secrets");
        fs::create_dir_all(&secrets).unwrap();
        let mut paths = std::collections::BTreeMap::new();
        for name in [CREDENTIAL, "attic-fleet"] {
            fs::write(secrets.join(name), format!("{TOKEN}\n")).unwrap();
            paths.insert(name.to_string(), secrets.join(name));
        }
        World {
            _dir: dir,
            at,
            checkout,
            revision,
            bin,
            ran,
            credentials: Credentials {
                file: PathBuf::from("/home/a/.config/timber/config.toml"),
                paths,
            },
        }
    }

    /// A version of the commit whose output `output` is a file holding
    /// `list`, published into a layout of the world's own.
    fn publish(&self, output: &str, list: &str) -> Verified {
        let file = self.at.join("list");
        publish(
            &self.at.join("layout"),
            COMPONENT,
            output,
            &file,
            list,
            Some(&self.revision),
        )
    }

    /// The installation of `table` applied with `version` through the
    /// target over timber's own definition, in the checkout.
    fn apply(&self, table: Value, version: &Verified) -> SeamResult<()> {
        let store = Layout::open(self.at.join("layout")).expect("the world's layout");
        let target = adapter_over(
            &self.bin,
            &self.checkout.path,
            Box::new(store),
            &self.credentials,
        );
        let installation = Installation {
            name: InstallationName::new(INSTALLATION),
            channel: ChannelId::new(
                Some(ComponentName::new(COMPONENT)),
                ChannelName::new("beta"),
            ),
            waits: false,
            settings: table,
        };
        target.apply(&installation, version)
    }

    /// How many runs of a stand-in there were.
    fn runs(&self) -> usize {
        fs::read_dir(&self.ran).unwrap().count()
    }
}

/// The words of an unreadable answer from the `nix_cache` adapter.
fn unread(answer: SeamResult<()>) -> String {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, Source::new(Seam::Target, "nix_cache"), "{u:?}");
            u.said.unwrap_or_default()
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// boomdrive's Cachix cache, its token the host's `cachix-boomdrive`.
fn on_cachix() -> Value {
    json!({
        "cachix": "boomdrive",
        "build": "packages",
        "list": LIST,
        "credentials": { "CACHIX_AUTH_TOKEN": CREDENTIAL },
    })
}

/// The fleet's attic cache `fleet:swancloud`.
fn on_attic() -> Value {
    json!({ "attic": "fleet:swancloud", "build": "packages", "list": LIST })
}

/// `table` with `key` set to `value`, or removed where `value` is null.
fn with(mut table: Value, key: &str, value: Value) -> Value {
    if value.is_null() {
        table.as_object_mut().unwrap().remove(key);
    } else {
        table[key] = value;
    }
    table
}

/// The answer of an apply of `table`, over a version whose list names one
/// path, which runs no stand-in.
fn refused_before_any_run(table: Value) -> String {
    let world = World::new();
    let version = world.publish(LIST, "/nix/store/aaa-flume\n");
    let said = unread(world.apply(table, &version));
    assert_eq!(world.runs(), 0, "a stand-in ran");
    said
}

// Requirement: The target's table names the cache, the build and the list, and nothing else

#[test]
fn no_cache_named_is_refused() {
    assert_eq!(
        refused_before_any_run(json!({ "build": "packages", "list": LIST })),
        "nix_cache: installation cache-darwin of flake names no cache, by attic or by cachix"
    );
}

#[test]
fn both_caches_are_refused_naming_cachix() {
    assert_eq!(
        refused_before_any_run(with(on_cachix(), "attic", json!("fleet:swancloud"))),
        "nix_cache: installation cache-darwin of flake names attic fleet:swancloud and cachix \
         boomdrive, and the table names one cache, by attic or by cachix"
    );
}

#[test]
fn an_attic_with_no_server_is_refused() {
    assert_eq!(
        refused_before_any_run(with(on_attic(), "attic", json!("swancloud"))),
        "nix_cache: attic is swancloud, and attic is <server>:<cache>, the cache as attic's own \
         command names it, its server beginning with no -"
    );
}

#[test]
fn a_credential_beside_attic_is_refused() {
    let table = with(
        on_attic(),
        "credentials",
        json!({ "CACHIX_AUTH_TOKEN": "attic-fleet" }),
    );
    assert_eq!(
        refused_before_any_run(table),
        "nix_cache: installation cache-darwin of flake names a credential in CACHIX_AUTH_TOKEN \
         beside attic, and attic reads its token from its own configuration on the host"
    );
}

// Requirement: A Cachix cache is named by its name, with the host's credential

#[test]
fn a_cachix_address_is_refused() {
    assert_eq!(
        refused_before_any_run(with(
            on_cachix(),
            "cachix",
            json!("https://boomdrive.cachix.org")
        )),
        "nix_cache: cachix is https://boomdrive.cachix.org, and cachix is the cache's name on \
         Cachix: lowercase letters, digits and -, beginning with no -"
    );
}

#[test]
fn cachix_with_no_credential_is_refused() {
    assert_eq!(
        refused_before_any_run(with(on_cachix(), "credentials", Value::Null)),
        "nix_cache: cachix is boomdrive, and installation cache-darwin of flake maps no \
         CACHIX_AUTH_TOKEN in credentials: Cachix needs the host's credential holding a token \
         that may push to the cache"
    );
}

// Requirement: The table's build is one attribute of the flake

#[test]
fn a_build_naming_a_system_is_refused() {
    assert_eq!(
        refused_before_any_run(with(on_cachix(), "build", json!("packages.aarch64-darwin"))),
        "nix_cache: build is packages.aarch64-darwin, and build is one attribute of the flake \
         with no system: the system is the applying machine's own"
    );
}

#[test]
fn a_build_that_is_no_name_is_refused() {
    assert_eq!(
        refused_before_any_run(with(on_cachix(), "build", json!("1packages"))),
        "nix_cache: build is 1packages, which is no name: build is the name of one attribute of \
         the flake, such as packages"
    );
}
