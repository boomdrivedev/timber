use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde_json::{json, Value};
use tempfile::TempDir;
use timber_fakes::FakeStore;
use timber_seams::{
    Artifact, ArtifactMeta, ChannelId, ChannelName, ComponentName, Ecosystem, EcosystemName,
    IndexMeta, InstallationName, Manifest, Revision, Version,
};

use super::*;
use crate::profiles::run::stand_in::StandIn;
use crate::profiles::run::{under_env, Call, Ran};

const VERSION: &str = "0.4.0";
const COMPONENT: &str = "swancloud-srv";

/// The one commit the checkout holds.
const COMMIT: &str = "4f2a9c1d8e0b7a6c5f4e3d2c1b0a998877665544";

/// The system the machine's Nix answers.
const SYSTEM: &str = "aarch64-darwin";

/// A root of the machine's closure, under this host's store directory.
fn root() -> String {
    format!(
        "{}/0c7yzjm6jy3dxfyb8zd6x0fv1r6l1sbm-nixos-system-srv-25.05",
        nix_closure::store_dir()
    )
}

/// A second root, of another closure.
fn other_root() -> String {
    format!(
        "{}/9kn2wd8q1ycx0l6hzm4fjrb3gv5sap7i-hello-2.12.1",
        nix_closure::store_dir()
    )
}

fn cache(settings: Value) -> Installation {
    Installation {
        name: InstallationName::new("cache"),
        channel: ChannelId::new(
            Some(ComponentName::new(COMPONENT)),
            ChannelName::new("beta"),
        ),
        waits: false,
        settings,
    }
}

fn swancloud() -> Installation {
    cache(json!({ "attic": "fleet:swancloud", "closures": [COMPONENT] }))
}

/// What the stand-ins kept of their runs, and what the test set them to
/// answer.
#[derive(Default)]
struct Kept {
    ran: Vec<String>,
    args: BTreeMap<String, Vec<String>>,
    lines: BTreeMap<&'static str, Vec<String>>,
    invalid: String,
    fails: BTreeMap<String, String>,
    /// Every run of nix's arguments, in the order they ran.
    nix: Vec<Vec<String>>,
    /// What nix answers: the system, the names of the packages as JSON,
    /// and the paths `nix build` prints.
    system: String,
    names: String,
    made: Vec<String>,
}

/// Stand-ins for attic, cachix, git, nix and nix-store, as the target
/// names them, each keeping the arguments it was given, and its name in
/// `ran` in the order they ran; attic and cachix keep their environment,
/// and cachix whether the file its `--config` names exists and what that
/// file's folder holds, as the run finds them; nix-store prints the paths
/// of `invalid` as `--print-invalid` does; git plays the checkout, which
/// holds the one commit [`COMMIT`]; nix keeps every run's arguments and
/// answers the system, the names and the paths the test sets; and each
/// fails with the words of its `fails` where the test sets one, nix's
/// build by `nix build`
/// (logic-is-tested-as-units-and-few-tests-run-the-binary).
struct Programs {
    kept: Rc<RefCell<Kept>>,
    /// The test's own folder, the target's checkout.
    checkout: TempDir,
    _stand_ins: [StandIn; 5],
}

/// git played by a stand-in for the checkout at `checkout`, which holds
/// the one commit [`COMMIT`], as the clan push target's tests play it: it
/// answers the checkout's common directory, its `.git`; verifies `COMMIT`
/// and no other revision; and makes a revision's worktree by writing the
/// `.git` file git writes there. What git makes of a worktree is proved
/// in the binary tier.
fn git(checkout: &Path, kept: Rc<RefCell<Kept>>) -> StandIn {
    let checkout = checkout.to_path_buf();
    StandIn::new("git", move |call| {
        kept.borrow_mut().ran.push("git".into());
        let args = call.args_text();
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        let ["-C", dir, rest @ ..] = words.as_slice() else {
            panic!("git was run in no checkout: {words:?}");
        };
        assert_eq!(Path::new(dir), checkout, "git was run in another checkout");
        let common = checkout.join(".git");
        match rest {
            ["rev-parse", "--path-format=absolute", "--git-common-dir"] => {
                Ok(Ran::exited(0, format!("{}\n", common.display()), ""))
            }
            ["rev-parse", "--verify", "--quiet", revision] => {
                if *revision == format!("{COMMIT}^{{commit}}") {
                    Ok(Ran::exited(0, format!("{COMMIT}\n"), ""))
                } else {
                    Ok(Ran::exited(1, "", ""))
                }
            }
            ["worktree", "add", "--quiet", "--detach", "--force", at, commit]
                if *commit == COMMIT =>
            {
                fs::create_dir_all(at)?;
                let gitdir = common.join("worktrees").join(COMMIT);
                fs::write(
                    Path::new(at).join(".git"),
                    format!("gitdir: {}\n", gitdir.display()),
                )?;
                Ok(Ran::exited(0, "", ""))
            }
            other => panic!("the stand-in git answers no {other:?}"),
        }
    })
}

/// nix played by a stand-in: it keeps every run's arguments, and answers
/// `--expr builtins.currentSystem` with the system, `--apply
/// builtins.attrNames` with the names, and `build` with the paths made,
/// one to a line, or fails with the words of `fails`' `nix build`.
fn nix(kept: Rc<RefCell<Kept>>) -> StandIn {
    StandIn::new("nix", move |call| {
        let mut kept = kept.borrow_mut();
        kept.ran.push("nix".into());
        let args = call.args_text();
        kept.nix.push(args.clone());
        let has = |word: &str| args.iter().any(|arg| arg == word);
        if has("build") {
            if let Some(words) = kept.fails.get("nix build") {
                return Ok(Ran::exited(1, "", words.clone()));
            }
            let mut printed = kept.made.join("\n");
            printed.push('\n');
            Ok(Ran::exited(0, printed, ""))
        } else if has("--apply") {
            Ok(Ran::exited(0, kept.names.clone(), ""))
        } else if has("--expr") {
            Ok(Ran::exited(0, kept.system.clone(), ""))
        } else {
            panic!("the stand-in nix answers no {args:?}")
        }
    })
}

/// Each variable of `call`'s environment, `NAME=value`.
fn environment(call: &Call) -> Vec<String> {
    call.env
        .iter()
        .map(|(name, value)| format!("{}={}", name.to_string_lossy(), value.to_string_lossy()))
        .collect()
}

impl Programs {
    fn new() -> Programs {
        let kept: Rc<RefCell<Kept>> = Rc::default();
        let stand_in = |program: &'static str, keeps: fn(&Call, &mut Kept)| {
            let kept = kept.clone();
            StandIn::new(program, move |call: &Call| {
                let mut kept = kept.borrow_mut();
                kept.ran.push(program.into());
                kept.args.insert(program.into(), call.args_text());
                keeps(call, &mut kept);
                if let Some(words) = kept.fails.get(program) {
                    return Ok(Ran::exited(1, "", words.clone()));
                }
                let printed = match program {
                    "nix-store" => kept.invalid.clone(),
                    _ => String::new(),
                };
                Ok(Ran::exited(0, printed, ""))
            })
        };
        let attic = stand_in("attic", |call, kept| {
            kept.lines.insert("attic.env", environment(call));
        });
        let cachix = stand_in("cachix", |call, kept| {
            kept.lines.insert("cachix.env", environment(call));
            let args = call.args_text();
            let config = args
                .windows(2)
                .find(|pair| pair[0] == "--config")
                .map(|pair| PathBuf::from(&pair[1]))
                .unwrap_or_default();
            let held = if config.exists() { "held" } else { "none" };
            kept.lines.insert("cachix.config", vec![held.into()]);
            let folder = config.parent().map(fs::read_dir);
            let mut names: Vec<String> = match folder {
                Some(Ok(entries)) => entries
                    .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                    .collect(),
                Some(Err(e)) => vec![e.to_string()],
                None => vec!["--config names no file".into()],
            };
            names.sort();
            kept.lines.insert("cachix.folder", names);
        });
        let nix_store = stand_in("nix-store", |_, _| {});
        let checkout = TempDir::new().unwrap();
        fs::create_dir_all(checkout.path().join(".git")).unwrap();
        let git = git(checkout.path(), kept.clone());
        let nix = nix(kept.clone());
        Programs {
            kept,
            checkout,
            _stand_ins: [attic, cachix, git, nix, nix_store],
        }
    }

    fn target(&self, store: &FakeStore) -> NixCache {
        self.target_with(store, &Credentials::default())
    }

    /// The target over `store`, its checkout the test's own temporary
    /// folder, the host's credentials `credentials`, running the programs
    /// as [`NixCache::new`] names them.
    fn target_with(&self, store: &FakeStore, credentials: &Credentials) -> NixCache {
        NixCache::new(Box::new(store.clone()), self.checkout.path(), credentials)
    }

    /// The programs that ran, in the order they ran.
    fn ran(&self) -> Vec<String> {
        self.kept.borrow().ran.clone()
    }

    /// The lines a stand-in kept under `name` at its last run.
    fn lines(&self, name: &str) -> Vec<String> {
        let kept = self.kept.borrow();
        kept.lines
            .get(name)
            .cloned()
            .unwrap_or_else(|| panic!("no {name} was kept"))
    }

    /// The paths this host's store does not hold.
    fn lacks(&self, paths: &[String]) {
        let mut text = paths.join("\n");
        text.push('\n');
        self.kept.borrow_mut().invalid = text;
    }

    /// `program` fails from now, with `words` on its stderr.
    fn fails(&self, program: &str, words: &str) {
        let mut kept = self.kept.borrow_mut();
        kept.fails.insert(program.into(), words.into());
    }

    /// The arguments `program` was given at its last run, or `None` where
    /// it never ran.
    fn args(&self, program: &str) -> Option<Vec<String>> {
        self.kept.borrow().args.get(program).cloned()
    }

    /// nix answers the system `system`, the packages `names` under the
    /// attribute, and the paths `made` printed by its build.
    fn nix_answers(&self, system: &str, names: &[&str], made: &[String]) {
        let mut kept = self.kept.borrow_mut();
        kept.system = system.into();
        kept.names = serde_json::to_string(names).unwrap();
        kept.made = made.to_vec();
    }

    /// Every run of nix's arguments, in the order they ran.
    fn nix_runs(&self) -> Vec<Vec<String>> {
        self.kept.borrow().nix.clone()
    }

    /// The checkout, as the target is handed it.
    fn checkout(&self) -> &Path {
        self.checkout.path()
    }

    /// Where the revision's worktree is made: under the checkout's common
    /// git directory, `<common>/timber/cache/<commit>`.
    fn worktree(&self) -> PathBuf {
        self.checkout().join(".git/timber/cache").join(COMMIT)
    }

    /// The names of the variables attic ran with.
    fn attic_env(&self) -> BTreeSet<String> {
        self.lines("attic.env")
            .iter()
            .filter_map(|line| line.split_once('=').map(|(name, _)| name.to_string()))
            .collect()
    }
}

/// A version of `COMPONENT` published into `store`, each of `files` an
/// artifact of the ecosystem it names, as the file projection packs one:
/// a manifest naming one layer of the file's bytes; and the version
/// verified, as the core makes it.
fn publish(store: &FakeStore, files: &[(&str, &str, &str)]) -> Verified {
    publish_at(store, files, None)
}

/// A version as [`publish`] makes it, its index naming `revision` where
/// one is given.
fn publish_at(store: &FakeStore, files: &[(&str, &str, &str)], revision: Option<&str>) -> Verified {
    let mut artifacts = Vec::new();
    for (ecosystem, name, text) in files {
        let layer = store.put_bytes(text.as_bytes()).unwrap().digest;
        let meta = ArtifactMeta::new(
            Ecosystem::new(*ecosystem),
            EcosystemName::new(*name),
            Version::new(VERSION),
        )
        .unwrap();
        let manifest = Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![layer],
        };
        let digest = store.put_artifact(&manifest).unwrap().digest;
        artifacts.push(Artifact { digest, meta });
    }
    let index = IndexMeta::new(
        ComponentName::new(COMPONENT),
        Version::new(VERSION),
        artifacts,
    )
    .unwrap()
    .with(revision.map(Revision::new), None);
    let digest = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
    Verified::new(
        digest,
        Version::new(VERSION),
        format!("{COMPONENT}-v{VERSION}"),
    )
}

fn closure_of(roots: &[String]) -> String {
    let mut text = roots.join("\n");
    text.push('\n');
    text
}

fn refused_said(answer: SeamResult<()>) -> String {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source, NixCache::source());
            assert_eq!(r.why, Why::Said);
            r.said.expect("the target's words")
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

fn unreadable(answer: SeamResult<impl std::fmt::Debug>) -> (String, String) {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, NixCache::source());
            (u.what, u.said.expect("the words"))
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

// Requirement: Apply pushes each root with its closure through attic

#[test]
fn attic_is_given_the_cache_and_the_roots_and_nothing_else() {
    let (store, programs) = (FakeStore::new(), Programs::new());
    let version = publish(
        &store,
        &[
            ("file", COMPONENT, &closure_of(&[root()])),
            ("file", "tools", &closure_of(&[other_root(), root()])),
        ],
    );
    let installation = cache(json!({
        "attic": "fleet:swancloud",
        "closures": [COMPONENT, "tools"],
    }));
    let (before, applied) = under_env(&[], || {
        let before: BTreeSet<String> = std::env::vars_os()
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .collect();
        (
            before,
            programs.target(&store).apply(&installation, &version),
        )
    });
    assert_eq!(applied, Ok(()));
    assert_eq!(
        programs.args("nix-store").unwrap(),
        [
            "--check-validity",
            "--print-invalid",
            &root(),
            &other_root()
        ]
    );
    assert_eq!(
        programs.args("attic").unwrap(),
        ["push", "fleet:swancloud", &root(), &other_root()]
    );
    let set: Vec<String> = programs
        .attic_env()
        .into_iter()
        .filter(|name| !before.contains(name))
        .collect();
    assert!(set.is_empty(), "timber set {set:?} for attic");
}

// Requirement: Apply pushes only from the host that holds the closure

#[test]
fn a_root_this_host_does_not_hold_is_refused_naming_it_and_the_host_and_attic_never_runs() {
    let (store, programs) = (FakeStore::new(), Programs::new());
    let version = publish(
        &store,
        &[("file", COMPONENT, &closure_of(&[other_root(), root()]))],
    );
    programs.lacks(&[root()]);
    let said = refused_said(programs.target(&store).apply(&swancloud(), &version));
    assert!(
        said.starts_with(&format!("{} is not valid in the Nix store of ", root())),
        "{said}"
    );
    assert!(said.contains(&host()), "{said}");
    assert!(said.contains("building and fetching nothing"), "{said}");
    assert_eq!(programs.args("attic"), None, "attic ran");
}

// The applies with a build (the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies).

/// Boomdrive's cache for one system: a Cachix cache, its credential, the
/// closure output, and `build = "packages"`.
fn boomdrive_build() -> Installation {
    cache(json!({
        "cachix": "boomdrive",
        "credential": cachix::CREDENTIAL,
        "closures": [COMPONENT],
        "build": "packages",
    }))
}

/// The flake installable of the worktree at `attribute`.
fn installable(programs: &Programs, attribute: &str) -> String {
    format!("{}#{attribute}", programs.worktree().display())
}

/// The first words of every run of nix.
fn nix_features() -> Vec<String> {
    vec![
        "--extra-experimental-features".into(),
        "nix-command flakes".into(),
    ]
}

/// The absent answer's words, naming what is not there.
fn absent_what(answer: SeamResult<()>) -> String {
    match answer {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source, NixCache::source());
            a.what
        }
        other => panic!("answered {other:?}, not absent"),
    }
}

// Requirement: Apply with a build makes the flake at the version's
// revision

#[test]
fn build_refuses_an_index_naming_no_revision() {
    let (store, programs, dir) = (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
    let version = publish(&store, &[("file", COMPONENT, &closure_of(&[root()]))]);
    let target = programs.target_with(&store, &cachix::host(&dir));
    let said = refused_said(target.apply(&boomdrive_build(), &version));
    assert_eq!(
        said,
        format!(
            "the index {} of version {VERSION} names no revision, so the flake whose packages \
             the nix_cache target makes cannot be checked out where it was published",
            version.index()
        )
    );
    assert_eq!(programs.ran(), Vec::<String>::new(), "a program ran");
}

#[test]
fn build_answers_absent_for_a_revision_the_checkout_lacks() {
    let (store, programs, dir) = (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
    let missing = "0123456789abcdef0123456789abcdef01234567";
    let version = publish_at(
        &store,
        &[("file", COMPONENT, &closure_of(&[root()]))],
        Some(missing),
    );
    let target = programs.target_with(&store, &cachix::host(&dir));
    let what = absent_what(target.apply(&boomdrive_build(), &version));
    assert_eq!(
        what,
        format!(
            "revision {missing} in the checkout at {}",
            programs.checkout().display()
        )
    );
    assert_eq!(programs.ran(), ["git", "git"]);
}

#[test]
fn build_makes_the_flake_of_the_revisions_worktree_and_not_the_checkouts_own() {
    let (store, programs, dir) = (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
    let version = publish_at(
        &store,
        &[("file", COMPONENT, &closure_of(&[root()]))],
        Some(COMMIT),
    );
    programs.nix_answers(SYSTEM, &["flume"], &[root()]);
    let target = programs.target_with(&store, &cachix::host(&dir));
    assert_eq!(target.apply(&boomdrive_build(), &version), Ok(()));
    assert!(
        programs.worktree().join(".git").is_file(),
        "no worktree was made at {}",
        programs.worktree().display()
    );
    let own = format!("{}#", programs.checkout().display());
    let flakes: Vec<String> = programs
        .nix_runs()
        .into_iter()
        .flatten()
        .filter(|arg| arg.contains('#'))
        .collect();
    assert_eq!(flakes.len(), 2, "{flakes:?}");
    for flake in &flakes {
        assert!(
            flake.starts_with(&installable(&programs, "packages.")),
            "{flake} is not the worktree's flake"
        );
        assert!(!flake.starts_with(&own), "{flake} is the checkout's own");
    }
}

// Requirement: Apply with a build makes every package of the attribute
// for the machine's system

#[test]
fn build_runs_one_nix_build_of_every_package_for_the_machines_system() {
    let (store, programs, dir) = (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
    let version = publish_at(
        &store,
        &[("file", COMPONENT, &closure_of(&[root(), other_root()]))],
        Some(COMMIT),
    );
    programs.nix_answers(SYSTEM, &["flume", "launcher"], &[root(), other_root()]);
    let target = programs.target_with(&store, &cachix::host(&dir));
    assert_eq!(target.apply(&boomdrive_build(), &version), Ok(()));
    let attribute = installable(&programs, "packages.aarch64-darwin");
    let run = |rest: &[&str]| -> Vec<String> {
        let mut args = nix_features();
        args.extend(rest.iter().map(|arg| arg.to_string()));
        args
    };
    assert_eq!(
        programs.nix_runs(),
        [
            run(&[
                "eval",
                "--raw",
                "--impure",
                "--expr",
                "builtins.currentSystem"
            ]),
            run(&[
                "eval",
                "--json",
                "--accept-flake-config",
                "--no-update-lock-file",
                &attribute,
                "--apply",
                "builtins.attrNames",
            ]),
            run(&[
                "build",
                "--no-link",
                "--print-out-paths",
                "--accept-flake-config",
                "--no-update-lock-file",
                &format!("{attribute}.\"flume\""),
                &format!("{attribute}.\"launcher\""),
            ]),
        ]
    );
}

#[test]
fn build_refuses_an_attribute_with_no_package_for_the_system() {
    let (store, programs, dir) = (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
    let version = publish_at(
        &store,
        &[("file", COMPONENT, &closure_of(&[root()]))],
        Some(COMMIT),
    );
    programs.nix_answers(SYSTEM, &[], &[]);
    let target = programs.target_with(&store, &cachix::host(&dir));
    let said = refused_said(target.apply(&boomdrive_build(), &version));
    assert_eq!(
        said,
        format!(
            "the flake at revision {COMMIT} gives no package under packages.aarch64-darwin, so \
             the nix_cache target makes nothing and pushes nothing"
        )
    );
    assert_eq!(programs.ran(), ["git", "git", "git", "nix", "nix"]);
}

#[test]
fn build_answers_nixs_words_on_a_failed_make() {
    let (store, programs, dir) = (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
    let version = publish_at(
        &store,
        &[("file", COMPONENT, &closure_of(&[root()]))],
        Some(COMMIT),
    );
    programs.nix_answers(SYSTEM, &["launcher"], &[]);
    let words = "error: builder for '/nix/store/3x1zq-launcher.drv' failed with exit code 1";
    programs.fails("nix build", words);
    let target = programs.target_with(&store, &cachix::host(&dir));
    let (what, said) = unreadable(target.apply(&boomdrive_build(), &version));
    assert!(
        what.starts_with("nix --extra-experimental-features nix-command flakes build "),
        "{what}"
    );
    assert_eq!(said, words);
    assert_eq!(programs.args("cachix"), None, "cachix ran");
}

// Requirement: Apply with a build pushes only the version's list, made

#[test]
fn build_pushes_the_made_list_to_cachix_after_the_token_with_no_nix_store_check() {
    let (store, programs, dir) = (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
    let version = publish_at(
        &store,
        &[
            ("file", COMPONENT, &closure_of(&[root()])),
            ("file", "tools", &closure_of(&[other_root(), root()])),
        ],
        Some(COMMIT),
    );
    let installation = cache(json!({
        "cachix": "boomdrive",
        "credential": cachix::CREDENTIAL,
        "closures": [COMPONENT, "tools"],
        "build": "packages",
    }));
    programs.nix_answers(SYSTEM, &["flume", "launcher"], &[other_root(), root()]);
    let target = programs.target_with(&store, &cachix::host(&dir));
    assert_eq!(target.apply(&installation, &version), Ok(()));
    assert_eq!(
        programs.ran(),
        ["git", "git", "git", "nix", "nix", "nix", "cachix"]
    );
    let args = programs.args("cachix").unwrap();
    assert_eq!(args[2..], ["push", "boomdrive", &root(), &other_root()]);
    assert!(
        programs
            .lines("cachix.env")
            .contains(&format!("CACHIX_AUTH_TOKEN={}", cachix::TOKEN)),
        "cachix was not handed the token"
    );
    assert_eq!(programs.args("nix-store"), None, "nix-store ran");
}

#[test]
fn build_refuses_a_root_nix_did_not_make_and_reads_no_token() {
    let (store, programs, dir) = (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
    let version = publish_at(
        &store,
        &[("file", COMPONENT, &closure_of(&[root(), other_root()]))],
        Some(COMMIT),
    );
    programs.nix_answers(SYSTEM, &["hello"], &[other_root()]);
    // A token's file that is not there: had apply read it, it would answer
    // unreadable naming it.
    let gone = dir.path().join("no-such-file");
    let target = programs.target_with(&store, &cachix::credentials(&[(cachix::CREDENTIAL, &gone)]));
    let said = refused_said(target.apply(&boomdrive_build(), &version));
    assert_eq!(
        said,
        format!(
            "{}: the version's list names it, and Nix did not make it at revision {COMMIT} \
             for {SYSTEM}, so nothing is pushed",
            root()
        )
    );
    assert_eq!(programs.args("cachix"), None, "cachix ran");
}

#[test]
fn build_refuses_a_made_path_the_list_does_not_name() {
    let (store, programs, dir) = (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
    let version = publish_at(
        &store,
        &[("file", COMPONENT, &closure_of(&[root()]))],
        Some(COMMIT),
    );
    programs.nix_answers(SYSTEM, &["flume", "hello"], &[root(), other_root()]);
    let target = programs.target_with(&store, &cachix::host(&dir));
    let said = refused_said(target.apply(&boomdrive_build(), &version));
    assert_eq!(
        said,
        format!(
            "{}: Nix made it at revision {COMMIT} for {SYSTEM}, and the version's list does \
             not name it, so nothing is pushed",
            other_root()
        )
    );
    assert_eq!(programs.args("cachix"), None, "cachix ran");
}

mod cachix {
    //! Requirements: Apply pushes each root with its closure through
    //! cachix; the Cachix token is the host's, read at the moment of use;
    //! the token reaches one run of cachix alone
    //! (the-nix-cache-target-pushes-to-cachix-and-to-attic).

    use std::path::Path;

    use super::*;

    pub(super) const TOKEN: &str = "eyJhbGciOiJIUzI1NiJ9.cachix-boomdrive";
    pub(super) const CREDENTIAL: &str = "cachix-boomdrive";
    const BINDINGS: &str = "/home/fleet/.config/timber/config.toml";

    /// The words Cachix refuses a push to a cache it holds none of in.
    const REFUSED: &str =
        "Binary cache boomdrive doesn't exist or you're not authorized to access it.";

    pub(super) fn boomdrive() -> Installation {
        cache(json!({
            "cachix": "boomdrive",
            "credential": CREDENTIAL,
            "closures": [COMPONENT],
        }))
    }

    /// The host's credentials, naming each of `named` at its path.
    pub(super) fn credentials(named: &[(&str, &Path)]) -> Credentials {
        Credentials {
            file: PathBuf::from(BINDINGS),
            paths: named
                .iter()
                .map(|(name, path)| (name.to_string(), path.to_path_buf()))
                .collect(),
        }
    }

    /// A host whose credential `cachix-boomdrive` is a file in `dir`
    /// holding the token and a newline.
    pub(super) fn host(dir: &TempDir) -> Credentials {
        let file = dir.path().join(CREDENTIAL);
        fs::write(&file, format!("{TOKEN}\n")).unwrap();
        credentials(&[(CREDENTIAL, &file)])
    }

    /// The folder of the file cachix's `--config` named.
    fn folder(programs: &Programs) -> PathBuf {
        let args = programs.args("cachix").expect("cachix ran");
        assert_eq!(args[0], "--config", "{args:?}");
        let config = Path::new(&args[1]);
        assert_eq!(config.file_name().unwrap(), "cachix.dhall", "{args:?}");
        config.parent().unwrap().to_path_buf()
    }

    /// The `CACHIX_*` variables cachix ran with, each `NAME=value`.
    fn cachix_variables(programs: &Programs) -> Vec<String> {
        let mut theirs: Vec<String> = programs
            .lines("cachix.env")
            .into_iter()
            .filter(|line| line.starts_with("CACHIX_"))
            .collect();
        theirs.sort();
        theirs
    }

    #[test]
    fn cachix_is_given_the_config_push_the_name_and_every_root_once_after_nix_stores_check() {
        let (store, programs, dir) = (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
        let version = publish(
            &store,
            &[
                ("file", COMPONENT, &closure_of(&[root()])),
                ("file", "tools", &closure_of(&[other_root(), root()])),
            ],
        );
        let installation = cache(json!({
            "cachix": "boomdrive",
            "credential": CREDENTIAL,
            "closures": [COMPONENT, "tools"],
        }));
        let target = programs.target_with(&store, &host(&dir));
        assert_eq!(target.apply(&installation, &version), Ok(()));
        assert_eq!(programs.ran(), ["nix-store", "cachix"]);
        let folder = folder(&programs).display().to_string();
        assert_eq!(
            programs.args("cachix").unwrap(),
            [
                "--config",
                &format!("{folder}/cachix.dhall"),
                "push",
                "boomdrive",
                &root(),
                &other_root(),
            ]
        );
        assert_eq!(programs.args("attic"), None, "attic ran");
    }

    #[test]
    fn the_hosts_cachix_variables_are_removed_and_the_token_handed_to_the_run_alone() {
        let (store, programs, dir) = (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
        let version = publish(&store, &[("file", COMPONENT, &closure_of(&[root()]))]);
        let target = programs.target_with(&store, &host(&dir));
        let host_token = "the-hosts-own-token";
        let host_key = "the-hosts-own-signing-key";
        let (applied, after) = under_env(
            &[
                ("CACHIX_AUTH_TOKEN", host_token),
                ("CACHIX_SIGNING_KEY", host_key),
            ],
            || {
                let applied = target.apply(&boomdrive(), &version);
                let after = (
                    std::env::var("CACHIX_AUTH_TOKEN").unwrap(),
                    std::env::var("CACHIX_SIGNING_KEY").unwrap(),
                );
                (applied, after)
            },
        );
        assert_eq!(applied, Ok(()));
        assert_eq!(
            cachix_variables(&programs),
            [format!("CACHIX_AUTH_TOKEN={TOKEN}")]
        );
        assert_eq!(
            after,
            (host_token.to_string(), host_key.to_string()),
            "timber's own environment was changed"
        );
    }

    #[test]
    fn the_config_names_no_file_in_an_empty_folder_under_the_temporary_directory_gone_after() {
        for fails in [false, true] {
            let (store, programs, dir) =
                (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
            let version = publish(&store, &[("file", COMPONENT, &closure_of(&[root()]))]);
            if fails {
                programs.fails("cachix", REFUSED);
            }
            let applied = programs
                .target_with(&store, &host(&dir))
                .apply(&boomdrive(), &version);
            assert_eq!(applied.is_ok(), !fails, "{applied:?}");
            assert_eq!(
                programs.lines("cachix.config"),
                ["none"],
                "a config was made"
            );
            assert_eq!(
                programs.lines("cachix.folder"),
                Vec::<String>::new(),
                "the run's folder held something"
            );
            let folder = folder(&programs);
            assert!(
                folder.starts_with(std::env::temp_dir()),
                "{} is not under the temporary directory",
                folder.display()
            );
            assert!(!folder.exists(), "{} was left behind", folder.display());
        }
    }

    // Requirement: The Cachix token is the host's, read at the moment of
    // use

    #[test]
    fn a_token_file_that_cannot_be_read_is_unreadable_after_nix_store_and_cachix_never_runs() {
        let dir = TempDir::new().unwrap();
        let gone = dir.path().join("no-such-file");
        let (store, programs) = (FakeStore::new(), Programs::new());
        let version = publish(&store, &[("file", COMPONENT, &closure_of(&[root()]))]);
        let target = programs.target_with(&store, &credentials(&[(CREDENTIAL, &gone)]));
        let (what, said) = unreadable(target.apply(&boomdrive(), &version));
        assert_eq!(
            what,
            format!("credential cachix-boomdrive at {}", gone.display())
        );
        assert_eq!(said, "No such file or directory (os error 2)");
        assert_eq!(programs.ran(), ["nix-store"]);
    }
}

mod group {
    //! Requirement: The Nix cache target on Cachix runs the target group
    //! (every-profile-passes-the-one-conformance-suite).

    use std::cell::Cell;

    use timber_conformance::seams::target::{self, TargetRig};
    use timber_conformance::Rig;

    use super::cachix::host;
    use super::*;

    /// The target group's rig over the Nix cache target naming a Cachix
    /// cache, with the stand-in cachix and nix-store: the target holds no
    /// marker, every installation names the closure the version published,
    /// and its foreign settings add a `token`
    /// (timber-keeps-no-credential).
    struct CachixRig {
        store: FakeStore,
        /// Holds the stand-in cachix and nix-store for the rig's life.
        _programs: Programs,
        target: NixCache,
        _credentials: TempDir,
        installations: Cell<u32>,
    }

    impl CachixRig {
        fn new() -> CachixRig {
            let (store, programs, dir) =
                (FakeStore::new(), Programs::new(), TempDir::new().unwrap());
            let target = programs.target_with(&store, &host(&dir));
            CachixRig {
                store,
                _programs: programs,
                target,
                _credentials: dir,
                installations: Cell::new(0),
            }
        }

        fn next(&self) -> Installation {
            self.installations.set(self.installations.get() + 1);
            let mut installation = super::cachix::boomdrive();
            installation.name =
                InstallationName::new(format!("cachix-{}", self.installations.get()));
            installation
        }
    }

    impl Rig for CachixRig {
        fn profile(&self) -> String {
            PROFILE.into()
        }
    }

    impl TargetRig for CachixRig {
        fn target(&self) -> &dyn Target {
            &self.target
        }

        /// The closure's file published into the fake store, whatever
        /// `digest` the suite names: a store holds an index only at its
        /// own digest.
        fn verified(&self, _digest: &Digest) -> Verified {
            publish(&self.store, &[("file", COMPONENT, &closure_of(&[root()]))])
        }

        /// The cache is pushed to, handed the head at desired, so `head`
        /// is left unread.
        fn installation(&self, _head: Option<&Digest>) -> Installation {
            self.next()
        }

        /// No installation of a cache can be read, for the cache keeps no
        /// marker of what was pushed to it.
        fn unreadable_installation(&self) -> (Installation, String) {
            (
                self.next(),
                "the Nix binary cache boomdrive on Cachix holds store paths by their hash and \
                 keeps no marker of what was pushed to it"
                    .into(),
            )
        }

        fn holds_marker(&self) -> bool {
            false
        }

        fn foreign_settings(&self) -> (Installation, String) {
            let mut installation = self.next();
            installation.settings["token"] = json!("a credential");
            (installation, "token".into())
        }
    }

    #[test]
    fn the_target_group_passes_over_the_stand_in_cachix_holding_no_marker() {
        let report = timber_conformance::run(target::GROUP, &target::scenarios(), &|| {
            Box::new(CachixRig::new()) as Box<dyn TargetRig>
        });
        report.assert();
        let inapplicable: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
        assert_eq!(inapplicable, ["converged and reported"], "{report}");
    }
}
