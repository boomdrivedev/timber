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
//! shell's sh, git and shellcheck, so it is in the tools layer.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use serde_json::{json, Value};
use tempfile::TempDir;
use timber_command::profiles::store::layout::Layout;
use timber_command::profiles::target::adapter::{nix_cache, Adapter};
use timber_seams::{
    ChannelId, ChannelName, ComponentName, Installation, InstallationName, Seam, SeamError,
    SeamResult, Source, Target, Verified,
};

use crate::handed::given;
use crate::nix_cache::{adapter_of, adapter_over, definition_of_any_list, publish};
use crate::scratch::{self, on_path, Repo};

/// The component the version is of, and the installation applied.
const COMPONENT: &str = "flake";
const INSTALLATION: &str = "cache-darwin";

/// The output whose file is the version's list.
const LIST: &str = "set-aarch64-darwin";

/// The credential holding the Cachix token, and the token.
const CREDENTIAL: &str = "CACHIX_BOOMDRIVE";
const TOKEN: &str = "cachix-token-9c8d7e";

/// The paths the stand-in nix makes, a test's list among them.
const FLUME: &str = "/nix/store/aaa-flume";
const LAUNCHER: &str = "/nix/store/bbb-launcher";

/// The programs the script runs that a test stands in for.
const STAND_INS: [&str; 3] = ["nix", "attic", "cachix"];

/// A stand-in: its run recorded under `$ran/<n>/`, `n` counting every
/// stand-in's runs, as its name, its arguments one to a line, its folder
/// and its variables, and, where its first argument is `--config`, whether
/// the file it names, that file's folder, and the script's `made` in that
/// folder are there; then the answer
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
  if [ -f "$(dirname "$2")/made" ]; then echo made >> "$ran/$n/config"; fi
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

/// One run of a stand-in, as it recorded it.
#[derive(Debug)]
struct Ran {
    program: String,
    args: Vec<String>,
    dir: PathBuf,
    env: Vec<(String, String)>,
    /// Where its first argument is `--config`: what was there of `file`,
    /// the file it names, `folder`, that file's folder, and `made`, the
    /// script's list of the paths made, in that folder.
    config: Vec<String>,
}

impl Ran {
    /// The value of `name` in the run's variables.
    fn var(&self, name: &str) -> Option<&str> {
        self.env
            .iter()
            .find(|(held, _)| held == name)
            .map(|(_, value)| value.as_str())
    }
}

/// A test's own world: a scratch repository at one commit, the stand-ins'
/// folder and what they recorded, and the answers they give.
struct World {
    _dir: TempDir,
    at: PathBuf,
    checkout: Repo,
    revision: String,
    bin: PathBuf,
    ran: PathBuf,
}

impl World {
    /// The repository committed with one file, and the stand-ins written.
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

        World {
            _dir: dir,
            at,
            checkout,
            revision,
            bin,
            ran,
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
    /// target over timber's own definition, in the checkout, handed the
    /// credential the table names with a newline after the token, as a
    /// file ends.
    fn apply(&self, table: Value, version: &Verified) -> SeamResult<()> {
        let store = Layout::open(self.at.join("layout")).expect("the world's layout");
        self.apply_through(
            &adapter_over(&self.bin, &self.checkout.path, store),
            table,
            version,
        )
    }

    /// [`World::apply`], the script handed whatever `list` the table gives,
    /// which timber's own definition holds to an output's name before any
    /// run.
    fn apply_any_list(&self, table: Value, version: &Verified) -> SeamResult<()> {
        let store = Layout::open(self.at.join("layout")).expect("the world's layout");
        let definition = definition_of_any_list(&self.bin);
        self.apply_through(
            &adapter_of(definition, &self.checkout.path, store),
            table,
            version,
        )
    }

    fn apply_through(&self, target: &Adapter, table: Value, version: &Verified) -> SeamResult<()> {
        let installation = Installation {
            name: InstallationName::new(INSTALLATION),
            channel: ChannelId::new(
                Some(ComponentName::new(COMPONENT)),
                ChannelName::new("beta"),
            ),
            waits: false,
            settings: table,
        };
        let name = installation.settings["credentials"]["CACHIX_AUTH_TOKEN"].as_str();
        let given = name.map(|name| given(name, format!("{TOKEN}\n")));
        target.apply(&installation, version, &given.unwrap_or_default())
    }

    /// How many runs of a stand-in there were.
    fn runs(&self) -> usize {
        fs::read_dir(&self.ran).unwrap().count()
    }

    /// `kind`'s answer from a stand-in: `out` on its stdout, `err` on its
    /// stderr, and `code` its exit.
    fn answer(&self, kind: &str, out: &str, err: &str, code: i32) {
        let answers = self.at.join("answers");
        fs::write(answers.join(format!("{kind}.out")), out).unwrap();
        fs::write(answers.join(format!("{kind}.err")), err).unwrap();
        fs::write(answers.join(format!("{kind}.code")), code.to_string()).unwrap();
    }

    /// nix's answers for a machine of `aarch64-darwin` whose flake gives
    /// `flume` and `launcher` under `packages.aarch64-darwin`, made as
    /// [`FLUME`] and [`LAUNCHER`].
    fn makes_both(&self) {
        self.answer("system", "aarch64-darwin", "", 0);
        self.answer("names", "flume\nlauncher", "", 0);
        self.answer("build", &format!("{FLUME}\n{LAUNCHER}\n"), "", 0);
    }

    /// Every run of a stand-in, in order.
    fn ran(&self) -> Vec<Ran> {
        (1..=self.runs())
            .map(|n| {
                let at = self.ran.join(n.to_string());
                let read = |name: &str| fs::read_to_string(at.join(name)).unwrap();
                Ran {
                    program: read("program").trim().to_string(),
                    args: read("args").lines().map(str::to_string).collect(),
                    dir: PathBuf::from(read("dir").trim()),
                    env: read("env")
                        .lines()
                        .filter_map(|line| line.split_once('='))
                        .map(|(name, value)| (name.to_string(), value.to_string()))
                        .collect(),
                    config: fs::read_to_string(at.join("config"))
                        .map(|said| said.lines().map(str::to_string).collect())
                        .unwrap_or_default(),
                }
            })
            .collect()
    }

    /// The runs of `program`, in order.
    fn runs_of(&self, program: &str) -> Vec<Ran> {
        self.ran()
            .into_iter()
            .filter(|ran| ran.program == program)
            .collect()
    }
}

/// The program's words of an unreadable answer from the `nix_cache` adapter, which
/// timber's one line on `pass_env` follows.
fn unread(answer: SeamResult<()>) -> String {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, Source::new(Seam::Target, "nix_cache"), "{u:?}");
            let said = u.said.unwrap_or_default();
            let (words, timbers) = said.rsplit_once('\n').unwrap();
            assert!(timbers.contains("pass_env"), "{said}");
            words.to_string()
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// boomdrive's Cachix cache, its token the credential `CACHIX_BOOMDRIVE`.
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
        json!({ "CACHIX_AUTH_TOKEN": "ATTIC_FLEET" }),
    );
    assert_eq!(
        refused_before_any_run(table),
        "nix_cache: installation cache-darwin of flake names a credential in CACHIX_AUTH_TOKEN \
         beside attic, and attic reads its token from its own configuration on the host"
    );
}

// Requirement: A Cachix cache is named by its name, with the installation's credential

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
         CACHIX_AUTH_TOKEN in credentials: Cachix needs the installation's credential holding a token \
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

/// The answer of an apply of `table` over a version whose list is `list`,
/// and the world it ran in.
fn applied(table: Value, list: &str, answers: impl FnOnce(&World)) -> (SeamResult<()>, World) {
    let world = World::new();
    answers(&world);
    let version = world.publish(LIST, list);
    (world.apply(table, &version), world)
}

/// The answer of an apply that hands the script `list`, whatever its
/// words, over a version whose list is the output [`LIST`], and the world
/// it ran in.
fn applied_with_list(list: &str) -> (SeamResult<()>, World) {
    let world = World::new();
    let version = world.publish(LIST, &format!("{FLUME}\n"));
    let table = with(on_attic(), "list", json!(list));
    (world.apply_any_list(table, &version), world)
}

/// Every file named `name` under `dir`, links unfollowed.
fn named(dir: &std::path::Path, name: &str, into: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.file_name().is_some_and(|file| file == name) {
            into.push(path.clone());
        }
        if fs::symlink_metadata(&path).unwrap().is_dir() {
            named(&path, name, into);
        }
    }
}

// Requirement: Apply reads the version's list from its files

#[test]
fn a_list_the_version_lacks_is_refused() {
    let (answer, world) = applied_with_list("swancloud-srv");
    assert_eq!(
        unread(answer),
        "nix_cache: version 0.4.0 holds no file of the output swancloud-srv, which list names"
    );
    assert_eq!(world.runs(), 0, "a stand-in ran");
}

#[test]
fn a_list_outside_the_folder_of_files_is_refused() {
    let (answer, world) = applied_with_list("../swancloud-srv");
    assert_eq!(
        unread(answer),
        "nix_cache: list is ../swancloud-srv, and list is the name of one of the component's \
         outputs, whose file is the version's list"
    );
    assert_eq!(world.runs(), 0, "a stand-in ran");
}

// Requirement: Apply is one run of a script that takes its settings as arguments

/// A setting's words reach the script as one argument's value, never as
/// its code: a list naming a shell's command is refused naming it, and
/// the command never runs.
#[test]
fn a_list_holding_a_shells_words_runs_none_of_them() {
    let (answer, world) = applied_with_list("set; touch owned");
    assert_eq!(
        unread(answer),
        "nix_cache: version 0.4.0 holds no file of the output set; touch owned, which list names"
    );
    assert_eq!(world.runs(), 0, "a stand-in ran");
    let mut owned = Vec::new();
    named(&world.at, "owned", &mut owned);
    assert!(owned.is_empty(), "the setting's words ran: {owned:?}");
}

/// The same of a build, which timber hands the script as the table gives
/// it.
#[test]
fn a_build_holding_a_shells_words_runs_none_of_them() {
    let (answer, world) = applied(
        with(on_attic(), "build", json!("packages; touch owned")),
        &format!("{FLUME}\n"),
        |_| {},
    );
    assert_eq!(
        unread(answer),
        "nix_cache: build is packages; touch owned, which is no name: build is the name of one \
         attribute of the flake, such as packages"
    );
    assert_eq!(world.runs(), 0, "a stand-in ran");
    let mut owned = Vec::new();
    named(&world.at, "owned", &mut owned);
    assert!(owned.is_empty(), "the setting's words ran: {owned:?}");
}

// Requirement: The list's form is checked before Nix runs

#[test]
fn a_list_line_that_is_no_path_is_refused() {
    let (answer, world) = applied(on_cachix(), "result\n", |_| {});
    assert_eq!(
        unread(answer),
        "nix_cache: the list set-aarch64-darwin of version 0.4.0 holds the line result, which is \
         no absolute store path"
    );
    assert_eq!(world.runs(), 0, "a stand-in ran");
}

#[test]
fn an_empty_list_is_refused() {
    let (answer, world) = applied(on_cachix(), "", |_| {});
    assert_eq!(
        unread(answer),
        "nix_cache: the list set-aarch64-darwin of version 0.4.0 names no path"
    );
    assert_eq!(world.runs(), 0, "a stand-in ran");
}

// Requirement: Apply makes every package of the attribute for the machine's system

/// The machine's system read, the names of `packages.<system>` listed,
/// and every package made by one `nix build` of the checkout's own flake,
/// `.`, each run in the checkout, with the flake's own configuration and
/// its lock as it is.
#[test]
fn every_package_is_made_in_one_nix_build_of_the_checkouts_flake() {
    let (answer, world) = applied(
        on_attic(),
        &format!("{FLUME}\n{LAUNCHER}\n"),
        World::makes_both,
    );
    answer.unwrap();
    let nix = world.runs_of("nix");
    let asked: Vec<Vec<&str>> = nix
        .iter()
        .map(|ran| ran.args.iter().map(String::as_str).collect())
        .collect();
    let enabled = ["--extra-experimental-features", "nix-command flakes"];
    let expected: [Vec<&str>; 3] = [
        [
            &enabled[..],
            &[
                "eval",
                "--raw",
                "--impure",
                "--expr",
                "builtins.currentSystem",
            ],
        ]
        .concat(),
        [
            &enabled[..],
            &[
                "eval",
                "--raw",
                "--accept-flake-config",
                "--no-update-lock-file",
                ".#packages.aarch64-darwin",
                "--apply",
                "set: builtins.concatStringsSep \"\\n\" (builtins.attrNames set)",
            ],
        ]
        .concat(),
        [
            &enabled[..],
            &[
                "build",
                "--no-link",
                "--print-out-paths",
                "--accept-flake-config",
                "--no-update-lock-file",
                ".#packages.aarch64-darwin.\"flume\"",
                ".#packages.aarch64-darwin.\"launcher\"",
            ],
        ]
        .concat(),
    ];
    assert_eq!(asked, expected);
    for ran in &nix {
        assert_eq!(ran.dir, world.checkout.path, "nix ran outside the checkout");
    }
}

#[test]
fn an_attribute_with_no_package_is_refused() {
    let (answer, world) = applied(on_cachix(), &format!("{FLUME}\n"), |world| {
        world.answer("system", "aarch64-darwin", "", 0);
        world.answer("names", "", "", 0);
    });
    assert_eq!(
        unread(answer),
        "nix_cache: packages.aarch64-darwin of the flake at version 0.4.0 gives no package, and \
         the list is made from its packages"
    );
    assert_eq!(world.runs_of("nix").len(), 2, "nix build ran");
    assert!(world.runs_of("cachix").is_empty(), "cachix ran");
}

#[test]
fn nixs_words_on_a_failed_make_are_the_answer() {
    let words = "error: builder for '/nix/store/…-launcher.drv' failed with exit code 1";
    let (answer, world) = applied(on_cachix(), &format!("{FLUME}\n"), |world| {
        world.makes_both();
        world.answer("build", "", &format!("{words}\n"), 1);
    });
    assert_eq!(unread(answer), words);
    assert!(world.runs_of("cachix").is_empty(), "cachix ran");
}

// Requirement: Apply pushes only the version's list, made

#[test]
fn a_root_nix_did_not_make_is_refused_before_any_push() {
    let (answer, world) = applied(
        on_cachix(),
        &format!("{FLUME}\n/nix/store/ccc-other\n"),
        World::makes_both,
    );
    assert_eq!(
        unread(answer),
        "nix_cache: /nix/store/ccc-other: the list set-aarch64-darwin of version 0.4.0 names it, \
         and Nix did not make it from packages.aarch64-darwin"
    );
    assert!(world.runs_of("cachix").is_empty(), "cachix ran");
}

#[test]
fn a_path_made_that_the_list_does_not_name_is_refused() {
    let (answer, world) = applied(on_cachix(), &format!("{FLUME}\n"), World::makes_both);
    assert_eq!(
        unread(answer),
        "nix_cache: /nix/store/bbb-launcher: Nix made it from packages.aarch64-darwin, and the \
         list set-aarch64-darwin of version 0.4.0 does not name it"
    );
    assert!(world.runs_of("cachix").is_empty(), "cachix ran");
}

// Requirement: Apply pushes each root with its closure through attic
// Requirement: The push uses the installation's own credential

/// attic runs once, after the make, with `push`, the cache and the list's
/// paths in its order; neither an argument nor a variable timber set holds
/// a token, for attic reads its own from its configuration on the host.
#[test]
fn the_made_list_is_pushed_to_attic() {
    let (answer, world) = applied(
        on_attic(),
        &format!("{FLUME}\n{LAUNCHER}\n"),
        World::makes_both,
    );
    answer.unwrap();
    let ran = world.ran();
    let programs: Vec<&str> = ran.iter().map(|r| r.program.as_str()).collect();
    assert_eq!(programs, ["nix", "nix", "nix", "attic"]);
    let attic = &ran[3];
    assert_eq!(attic.args, ["push", "fleet:swancloud", FLUME, LAUNCHER]);
    assert_eq!(attic.var("CACHIX_AUTH_TOKEN"), None);
    for run in &ran {
        assert!(
            !run.args.iter().any(|arg| arg.contains(TOKEN))
                && !run.env.iter().any(|(_, value)| value.contains(TOKEN)),
            "{} was handed a token",
            run.program
        );
    }
}

// Requirement: Apply pushes each root with its closure through cachix
// Requirement: The token reaches cachix alone

/// cachix runs once, after the make, with `--config`, `push`, the cache
/// and both roots; it alone sees the credential's token, in
/// `CACHIX_AUTH_TOKEN`, and its `--config` names a file absent from the
/// operation's own folder, the folder the script wrote its paths made in;
/// and apply answers converged.
#[test]
fn the_made_list_is_pushed_to_cachix_with_the_token_alone() {
    let (answer, world) = applied(
        on_cachix(),
        &format!("{FLUME}\n{LAUNCHER}\n"),
        World::makes_both,
    );
    answer.unwrap();
    let ran = world.ran();
    let programs: Vec<&str> = ran.iter().map(|r| r.program.as_str()).collect();
    assert_eq!(programs, ["nix", "nix", "nix", "cachix"]);
    let cachix = &ran[3];
    let [config, rest @ ..] = &cachix.args[1..] else {
        panic!("cachix was run with {:?}", cachix.args)
    };
    assert_eq!(cachix.args[0], "--config");
    assert!(config.ends_with("/cachix.dhall"), "{config}");
    assert_eq!(rest, ["push", "boomdrive", FLUME, LAUNCHER]);
    assert_eq!(
        cachix.config,
        ["absent", "folder", "made"],
        "--config names no absent file in the operation's folder"
    );
    assert_eq!(cachix.var("CACHIX_AUTH_TOKEN"), Some(TOKEN));
    for nix in &ran[..3] {
        assert_eq!(nix.var("CACHIX_AUTH_TOKEN"), None, "nix saw the token");
    }
    for run in &ran {
        assert!(
            !run.args.iter().any(|arg| arg.contains(TOKEN)),
            "{}'s arguments hold the token",
            run.program
        );
    }
}

/// The folder cachix's `--config` names is gone once apply answers,
/// whether cachix succeeds or fails.
#[test]
fn the_config_folder_is_removed_after_the_push() {
    for code in [0, 1] {
        let (answer, world) = applied(on_cachix(), &format!("{FLUME}\n{LAUNCHER}\n"), |world| {
            world.makes_both();
            world.answer("cachix", "", "cachix failed\n", code);
        });
        assert_eq!(answer.is_ok(), code == 0, "{answer:?}");
        let cachix = world.runs_of("cachix").remove(0);
        let config = PathBuf::from(&cachix.args[1]);
        let folder = config.parent().unwrap();
        assert!(
            !folder.exists(),
            "{} outlived the apply, cachix exiting {code}",
            folder.display()
        );
    }
}

#[test]
fn cachixs_words_on_a_refused_push_are_the_answer() {
    let words = "Binary cache boomdrive doesn't exist or you're not authorized to access it.";
    let (answer, _world) = applied(on_cachix(), &format!("{FLUME}\n{LAUNCHER}\n"), |world| {
        world.makes_both();
        world.answer("cachix", "", &format!("{words}\n"), 1);
    });
    assert_eq!(unread(answer), words);
}

// Requirement: Apply is one run of a script that takes its settings as arguments

/// The script that timber's own definition holds passes shellcheck as a
/// POSIX sh script, since no lint task reads a script inside a TOML file.
#[test]
fn the_shipped_script_passes_shellcheck() {
    let file: toml::Table = toml::from_str(nix_cache::DEFINITION).unwrap();
    let script = file["adapters"][nix_cache::NAME]["apply"][0][2]
        .as_str()
        .expect("the apply's third word is the script");
    let mut shellcheck = std::process::Command::new(on_path("shellcheck"))
        .args(["--shell=sh", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("shellcheck starts");
    std::io::Write::write_all(&mut shellcheck.stdin.take().unwrap(), script.as_bytes()).unwrap();
    let out = shellcheck.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "shellcheck exited {}: {}{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
