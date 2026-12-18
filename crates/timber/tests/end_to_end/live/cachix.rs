//! The Nix cache target's proof against Cachix by hand, through timber's
//! own `nix_cache` definition: the throwaway public cache the host names
//! in `env.TIMBER_TOOLS_CACHIX` of its `devenv.local.nix`, as
//! `<cache>#<token file>`, where `<cache>` is a cache's name on Cachix no
//! one uses, and `<token file>` a file holding only a token that may push
//! to it, which a person makes. The `cachix` the run finds first on its
//! `PATH` is the one the tree pins, `TIMBER_TOOLS_CACHIX_CLI`, linked into
//! the test's own `bin` folder, never the `cachix` on a person's path.
//!
//! The cache's public signing key is read from Cachix's API with no
//! token. A scratch flake is committed at a revision, as the attic proof
//! (`nix_cache.rs`) makes one, its package a root that refers to a leaf,
//! each named with a nonce of the run's own so the cache holds neither;
//! the version publishes the root's line as its list, its index naming
//! the commit, and is verified as the core makes it. The test's own
//! process is given wrong `CACHIX_AUTH_TOKEN` and `CACHIX_SIGNING_KEY`
//! values, the host's credentials name `cachix-proof` at the token file,
//! and the version is applied through the definition with
//! `build = "packages"`, the checkout at the revision, so the script makes
//! the root with the host's Nix, checks it is the list, and pushes it. A
//! fresh Nix store in the test's directory, the cache's address its only
//! source and its key the only one trusted, realises the root and holds
//! the leaf after. A second apply converges
//! (a-reconciler-verifies-before-every-apply, timber-keeps-no-credential,
//! the-nix-cache-target-pushes-to-cachix-and-to-attic).
//!
//! Its token is a file a person makes, and it reaches a hosted service,
//! so it runs by hand under `check-cachix` and in no gate task
//! (no-gate-check-needs-a-persons-sign-in), and it refuses to run, naming
//! the setting, on a host that names no cache, rather than pass without
//! running. The paths it pushed stay in the cache until Cachix's own
//! retention collects them.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output as Ran, Stdio};

use serde_json::{json, Value};
use tempfile::TempDir;
use timber::bindings::Credentials;
use timber::profiles::store::layout::Layout;
use timber::profiles::target::adapter::Adapter;
use timber_seams::{ChannelId, ChannelName, ComponentName, Installation, InstallationName, Target};

use crate::nix_cache::{adapter_over, made_at_a_revision, Made};

/// The setting a host names its throwaway cache by.
const SETTING: &str = "TIMBER_TOOLS_CACHIX";

/// The setting naming the `cachix` the tree pins.
const CLI: &str = "TIMBER_TOOLS_CACHIX_CLI";

/// The credential's name, as the installations' tables give it.
const CREDENTIAL: &str = "cachix-proof";

/// The flake's component, and its one output, the version's list.
const COMPONENT: &str = "timber-cachix-proof";

/// The cache the host names, and the token's file; a panic naming the
/// setting where it names none, or names one of another form.
struct Setting {
    cache: String,
    token: PathBuf,
}

fn setting() -> Setting {
    let named = std::env::var(SETTING).unwrap_or_default();
    let read = named.trim().split_once('#').and_then(|(cache, token)| {
        let is_name = !cache.is_empty()
            && !cache.starts_with('-')
            && cache
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        (is_name && !token.is_empty()).then(|| Setting {
            cache: cache.into(),
            token: PathBuf::from(token),
        })
    });
    read.unwrap_or_else(|| {
        panic!(
            "the Cachix proof names no cache: set env.{SETTING} in devenv.local.nix to \
             `<cache>#<token file>`, a throwaway public cache's name on Cachix no one uses, and \
             a file holding only a token that may push to it"
        )
    })
}

/// The `cachix` the tree pins; a panic naming its setting where the
/// shell names none.
fn cli() -> PathBuf {
    match std::env::var_os(CLI) {
        Some(cli) if !cli.is_empty() => PathBuf::from(cli),
        _ => panic!("{CLI} names no cachix: run the proof in the repository's devenv shell"),
    }
}

/// `program` run with `args`, its output whatever its exit; a panic
/// naming it where it cannot be started.
fn run(program: &mut Command) -> Ran {
    program
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|e| panic!("{program:?} could not be started: {e}"))
}

/// `program`'s stdout where it exits 0, else a panic with its words.
fn succeeds(program: &mut Command) -> String {
    let ran = run(program);
    assert!(
        ran.status.success(),
        "{program:?} exited {}: {}{}",
        ran.status,
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    String::from_utf8(ran.stdout).expect("the output is UTF-8")
}

/// The public signing keys Cachix's API answers for the public cache
/// `cache`, read with no token; a panic saying the proof's cache is
/// public where it answers none.
fn public_keys(cache: &str) -> Vec<String> {
    let url = format!("https://cachix.org/api/v1/cache/{cache}");
    let mut answered = ureq::get(&url).call().unwrap_or_else(|e| {
        panic!(
            "{url} answered {e}: the proof's cache is a public cache on Cachix, whose keys \
             Cachix answers with no token"
        )
    });
    let body = answered
        .body_mut()
        .read_to_string()
        .unwrap_or_else(|e| panic!("{url} could not be read: {e}"));
    let answer: Value =
        serde_json::from_str(&body).unwrap_or_else(|e| panic!("{url} answered no JSON: {e}"));
    let keys: Vec<String> = answer["publicSigningKeys"]
        .as_array()
        .map(|keys| {
            keys.iter()
                .filter_map(|key| key.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    assert!(
        !keys.is_empty(),
        "{url} answered no public signing key: the proof's cache is a public cache on Cachix, \
         signed by Cachix: {body}"
    );
    keys
}

/// `nix` run as another host runs it: none of this host's configuration
/// read, its cache of what binary caches hold its own under `at`, so the
/// only key it trusts and the only source it reads are its arguments'.
fn fresh_nix(at: &Path) -> Command {
    let conf = at.join("fresh-conf");
    fs::create_dir_all(&conf).unwrap();
    fs::write(conf.join("nix.conf"), "").unwrap();
    let mut nix = Command::new("nix");
    nix.env_remove("NIX_CONFIG")
        .env("NIX_CONF_DIR", &conf)
        .env("NIX_USER_CONF_FILES", conf.join("nix.conf"))
        .env("XDG_CACHE_HOME", at.join("fresh-cache"))
        .args(["--extra-experimental-features", "nix-command"]);
    nix
}

/// What the proof stands up: the cache and its keys, the host's
/// credentials naming the token, the folder the run finds the pinned
/// cachix in first, and the flake made at a revision with the version
/// publishing its root.
struct Proof {
    dir: TempDir,
    cache: String,
    keys: Vec<String>,
    credentials: Credentials,
    bin: PathBuf,
    made: Made,
}

impl Proof {
    fn new(setting: Setting) -> Proof {
        let keys = public_keys(&setting.cache);
        let dir = TempDir::new().expect("a temporary directory");
        // Nix refuses a store under a path through a link, as macOS's
        // temporary directory is.
        let at = fs::canonicalize(dir.path()).unwrap();
        let credentials = Credentials {
            file: at.join("config.toml"),
            paths: [(CREDENTIAL.to_string(), setting.token)].into(),
        };
        let bin = at.join("bin");
        fs::create_dir_all(&bin).unwrap();
        symlink(cli(), bin.join("cachix")).unwrap();
        let made = made_at_a_revision(&at, COMPONENT);
        Proof {
            dir,
            cache: setting.cache,
            keys,
            credentials,
            bin,
            made,
        }
    }

    fn at(&self) -> PathBuf {
        fs::canonicalize(self.dir.path()).unwrap()
    }

    /// The target over timber's own definition, through a store binding
    /// of its own, opened and never made, in the flake's checkout, its run
    /// finding the cachix the tree pins first and the host's nix after.
    fn target(&self) -> Adapter {
        let store = Layout::open(&self.made.layout).expect("the layout the test published into");
        adapter_over(
            &self.bin,
            &self.made.checkout,
            Box::new(store),
            &self.credentials,
        )
    }

    /// The cache installation `name` of the flake's component, following
    /// `beta`, its table naming the cache, the flake's attribute, the list
    /// and the credential.
    fn installation(&self, name: &str) -> Installation {
        Installation {
            name: InstallationName::new(name),
            channel: ChannelId::new(
                Some(ComponentName::new(COMPONENT)),
                ChannelName::new("beta"),
            ),
            waits: false,
            settings: json!({
                "cachix": self.cache,
                "build": "packages",
                "list": COMPONENT,
                "credentials": { "CACHIX_AUTH_TOKEN": CREDENTIAL },
            }),
        }
    }

    /// The cache's address, as a Nix store names a binary cache.
    fn address(&self) -> String {
        format!("https://{}.cachix.org", self.cache)
    }
}

/// The proof: the version of a flake's revision applied through timber's
/// own definition, with the host's own cachix settings wrong in the test's
/// process; then a fresh Nix store realises the root and its leaf from the
/// cache alone, and a second apply converges
/// (a-reconciler-verifies-before-every-apply,
/// timber-keeps-no-credential).
#[test]
fn a_closure_made_at_the_revision_is_realised_from_cachix_alone() {
    let setting = setting();
    cli();
    let proof = Proof::new(setting);
    let target = proof.target();
    let installation = proof.installation("cachix");
    // A token Cachix refuses and a key that is none: a run that read
    // either would fail.
    std::env::set_var("CACHIX_AUTH_TOKEN", "not-the-caches-token");
    std::env::set_var("CACHIX_SIGNING_KEY", "not-a-signing-key");
    target
        .apply(&installation, &proof.made.verified)
        .unwrap_or_else(|not| panic!("the apply: {not}"));

    let at = proof.at();
    let fresh = at.join("fresh");
    succeeds(
        fresh_nix(&at)
            .args(["copy", "--option", "substituters", ""])
            .args(["--option", "trusted-public-keys", &proof.keys.join(" ")])
            .args(["--from", &proof.address()])
            .arg("--to")
            .arg(format!("local?root={}", fresh.display()))
            .arg(&proof.made.root),
    );
    for path in [&proof.made.root, &proof.made.leaf] {
        let realised = fresh.join(path.trim_start_matches('/'));
        assert_eq!(
            fs::read(&realised).unwrap_or_else(|e| panic!("the fresh store holds no {path}: {e}")),
            fs::read(path).unwrap(),
            "the fresh store realised other bytes at {path}"
        );
    }

    target
        .apply(&installation, &proof.made.verified)
        .unwrap_or_else(|not| panic!("the second apply: {not}"));
}
