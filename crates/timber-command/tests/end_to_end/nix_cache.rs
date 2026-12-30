//! The Nix cache target's proof, through timber's own `nix_cache`
//! definition: an attic server started for the test, monolithic, its
//! database, storage and token secret in the test's directory; a cache
//! made public in it by a token of the server's own, so another host reads
//! it with no token, as a fleet's machines read theirs; and the
//! installation's token, for push and pull on it alone, minted with
//! `atticadm make-token` and written into an attic configuration under an
//! `XDG_CONFIG_HOME` of the test's own, the installation's own place,
//! which only attic's process is handed (timber-keeps-no-credential).
//!
//! The build host's part makes a flake at a revision: a scratch
//! repository of the test's own, under the scratch home, commits a flake
//! of no input whose `packages` for the host's system give one package,
//! `root`, which refers to a leaf, each named with a nonce of the test's
//! own; the version publishes that root's line, read by `nix eval` without
//! building, packed by the file projection into a layout store with its
//! index naming the commit as its revision, and is applied with `Verified`
//! as the core makes it (a-reconciler-verifies-before-every-apply). The
//! apply runs the definition's script with the real `sh` and the host's
//! Nix in the repository, the checkout at the revision, with
//! `build = "packages"`: it makes the root, checks it is the list, and
//! pushes it with attic, the test's recording `attic` found first on the
//! run's `PATH`. Another host's part: a fresh Nix store in the test's
//! directory realises the root from the cache's address alone, trusting
//! only the cache's key, and holds the leaf after
//! (the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies).
//!
//! Needs attic, atticd and atticadm, which the devenv shell pins, and the
//! host's Nix, so it is in the tools layer.

use std::fs;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output as Ran, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use base64::Engine;
use serde_json::json;
use ssh_key::rand_core::{OsRng, RngCore};
use tempfile::TempDir;

use crate::ports;
use crate::scratch::{self, Repo};
use timber_command::profiles::projection::file::FileProjection;
use timber_command::profiles::store::layout::Layout;
use timber_command::profiles::target::adapter::{definition, nix_cache, Adapter};
use timber_command::profiles::target::Reaching;
use timber_core::paths_hold;
use timber_seams::{
    Artifact, BuildId, ChannelId, ChannelName, Component, ComponentName, Given, IndexMeta,
    Installation, InstallationName, Manifest, Output, OutputName, PackAt, Projection, Proof,
    RepositoryName, Revision, Store, Target, Verified, Version,
};

/// The server as the installation's attic configuration names it, and the
/// cache made on it: the table's `attic` is `fleet:fleet`.
const SERVER: &str = "fleet";
const CACHE: &str = "fleet";

/// The machine's component, its one output, a closure file, and the
/// version published.
const COMPONENT: &str = "fleet-srv";
const VERSION: &str = "0.4.0";

/// The flake of no input the proof commits: `packages.<system>` gives
/// one package, `root`, a derivation whose builder is `/bin/sh`, every
/// builder's, the sandbox's among them, and whose output names its leaf,
/// so the root refers to it, each named with `nonce`, so neither is in any
/// store before the test makes it; the leaf rides beside the root as
/// `root.leaf`, so the test reads its path without building, and is no
/// package of its own.
fn flake(system: &str, nonce: &str) -> String {
    format!(
        r#"{{
  outputs = {{ self }}:
    let
      sh = name: script: derivation {{
        inherit name;
        system = "{system}";
        builder = "/bin/sh";
        args = [ "-c" script ];
      }};
      leaf = sh "timber-nix-cache-leaf-{nonce}" "echo timber-nix-cache-leaf-{nonce} > $out";
    in
    {{
      packages.{system}.root =
        sh "timber-nix-cache-root-{nonce}" "echo ${{leaf}} > $out" // {{ inherit leaf; }};
    }};
}}
"#
    )
}

/// How long atticd is given to answer once started.
const STARTING: Duration = Duration::from_secs(30);

/// The pinned binary the devenv shell names by `variable`; a panic naming
/// the variable where it names none.
fn pinned(variable: &str) -> PathBuf {
    match std::env::var_os(variable) {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => panic!(
            "{variable} is unset: the tools layer runs in the devenv shell, which pins attic"
        ),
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

/// A port for atticd, of a range of its own ([`ports::CACHE`]), so no listener
/// of a test takes it before atticd binds it, and no test asks it as a port
/// that nothing listens on.
fn server_port() -> u16 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed) + u64::from(std::process::id()) * 131;
        let port = ports::nth(&ports::CACHE, n);
        if TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return port;
        }
    }
}

/// An attic server started for the test, monolithic, everything it keeps
/// under `dir`; stopped when dropped.
struct Atticd {
    dir: PathBuf,
    port: u16,
    child: Child,
}

impl Atticd {
    /// atticd started over a database, a store and a token secret of its
    /// own under `dir`, once it answers.
    fn start(dir: &Path) -> Atticd {
        fs::create_dir_all(dir.join("storage")).unwrap();
        let mut secret = [0u8; 48];
        OsRng.fill_bytes(&mut secret);
        let secret = base64::engine::general_purpose::STANDARD.encode(secret);
        for _ in 0..5 {
            let port = server_port();
            let config = format!(
                "listen = \"127.0.0.1:{port}\"\n\
                 api-endpoint = \"http://127.0.0.1:{port}/\"\n\
                 \n\
                 [database]\n\
                 url = \"sqlite://{db}?mode=rwc\"\n\
                 \n\
                 [storage]\n\
                 type = \"local\"\n\
                 path = \"{storage}\"\n\
                 \n\
                 [chunking]\n\
                 nar-size-threshold = 0\n\
                 min-size = 16384\n\
                 avg-size = 65536\n\
                 max-size = 262144\n\
                 \n\
                 [jwt.signing]\n\
                 token-hs256-secret-base64 = \"{secret}\"\n",
                db = dir.join("server.db").display(),
                storage = dir.join("storage").display(),
            );
            fs::write(dir.join("server.toml"), config).unwrap();
            match Atticd::spawn(dir, port) {
                Ok(child) => {
                    return Atticd {
                        dir: dir.to_path_buf(),
                        port,
                        child,
                    }
                }
                Err(log) if log.contains("already in use") => continue,
                Err(log) => panic!("atticd did not start: {log}"),
            }
        }
        panic!("atticd found no free port in five tries");
    }

    /// atticd started on `port`, once `GET /` answers anything at all;
    /// its log where it exits first or does not answer within
    /// [`STARTING`].
    fn spawn(dir: &Path, port: u16) -> Result<Child, String> {
        let log_path = dir.join("log");
        let log = fs::File::create(&log_path).unwrap();
        let mut child = Command::new(pinned("TIMBER_TOOLS_ATTICD"))
            .args(["--mode", "monolithic", "--config"])
            .arg(dir.join("server.toml"))
            .stdin(Stdio::null())
            .stdout(log.try_clone().unwrap())
            .stderr(log)
            .spawn()
            .unwrap_or_else(|e| panic!("atticd could not be started: {e}"));
        let log = || fs::read_to_string(&log_path).unwrap_or_default();
        let start = Instant::now();
        let url = format!("http://127.0.0.1:{port}/");
        while start.elapsed() < STARTING {
            if let Ok(Some(status)) = child.try_wait() {
                return Err(format!("it exited {status}: {}", log()));
            }
            if let Ok(_) | Err(ureq::Error::StatusCode(_)) = ureq::get(&url).call() {
                return Ok(child);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = child.kill();
        let _ = child.wait();
        Err(format!("it did not answer within {STARTING:?}: {}", log()))
    }

    fn endpoint(&self) -> String {
        format!("http://127.0.0.1:{}/", self.port)
    }

    /// The cache's address, as a Nix store names a binary cache.
    fn cache_address(&self) -> String {
        format!("http://127.0.0.1:{}/{CACHE}", self.port)
    }

    /// A token for `sub` holding `permissions`, as `atticadm make-token`
    /// mints it under the server's secret.
    fn token(&self, sub: &str, permissions: &[&str]) -> String {
        let mut make = Command::new(pinned("TIMBER_TOOLS_ATTICADM"));
        make.arg("--config")
            .arg(self.dir.join("server.toml"))
            .args(["make-token", "--sub", sub, "--validity", "1 day"]);
        for permission in permissions {
            make.args([*permission, CACHE]);
        }
        succeeds(&mut make).trim().to_string()
    }

    /// Whether the cache holds the store path `path`, by its narinfo.
    fn holds(&self, path: &str) -> bool {
        let hash = path
            .rsplit('/')
            .next()
            .and_then(|base| base.split('-').next())
            .unwrap_or_else(|| panic!("{path} is no store path"));
        let url = format!("{}/{hash}.narinfo", self.cache_address());
        match ureq::get(&url).call() {
            Ok(_) => true,
            Err(ureq::Error::StatusCode(404)) => false,
            Err(e) => panic!("GET {url}: {e}"),
        }
    }
}

impl Drop for Atticd {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// An attic configuration under `home`, as `XDG_CONFIG_HOME` names it,
/// naming the server as [`SERVER`] and holding `token`.
fn attic_config(home: &Path, server: &Atticd, token: &str) {
    fs::create_dir_all(home.join("attic")).unwrap();
    fs::write(
        home.join("attic/config.toml"),
        format!(
            "[servers.{SERVER}]\nendpoint = \"{}\"\ntoken = \"{token}\"\n",
            server.endpoint()
        ),
    )
    .unwrap();
}

/// timber's own `nix_cache` definition, read through the one reader with
/// its origin, `env.PATH` set in its table to `bin` before the host's
/// `PATH`, so its run finds the test's programs first and the process's
/// own variables are not changed.
fn definition_over(bin: &Path) -> definition::Definition {
    definition_with(bin, |_| ())
}

/// [`definition_over`], its `list` a string, so that timber hands the
/// script any words a table gives it and the script's own check of them
/// is what answers.
pub fn definition_of_any_list(bin: &Path) -> definition::Definition {
    definition_with(bin, |table| {
        let list = table
            .get_mut("settings")
            .and_then(|settings| settings.get_mut("list"))
            .and_then(toml::Value::as_table_mut)
            .expect("timber's own definition holds the setting list");
        list.insert("type".into(), toml::Value::String("string".into()));
    })
}

/// [`definition_over`], its table as `changed` leaves it.
fn definition_with(bin: &Path, changed: impl FnOnce(&mut toml::Table)) -> definition::Definition {
    let mut file: toml::Table = toml::from_str(nix_cache::DEFINITION).expect("timber's own TOML");
    let table = file
        .get_mut("adapters")
        .and_then(|adapters| adapters.get_mut(nix_cache::NAME))
        .and_then(toml::Value::as_table_mut)
        .expect("timber's own definition holds [adapters.nix_cache]");
    let path = std::env::var("PATH").unwrap_or_default();
    let mut env = toml::Table::new();
    env.insert(
        "PATH".into(),
        toml::Value::String(format!("{}:{path}", bin.display())),
    );
    table.insert("env".into(), toml::Value::Table(env));
    changed(table);
    definition::read(table, nix_cache::NAME, "timber's own nix_cache")
        .unwrap_or_else(|not| panic!("timber's own definition reads: {not}"))
}

/// The target over timber's own `nix_cache` definition, its run finding
/// `bin`'s programs first, in `checkout` of the repository `acme/flake`,
/// which no run of the definition names, reading each version in `store`,
/// whatever its record names.
pub fn adapter_over(bin: &Path, checkout: &Path, store: Layout) -> Adapter {
    adapter_of(definition_over(bin), checkout, store)
}

/// [`adapter_over`], over `definition`.
pub fn adapter_of(definition: definition::Definition, checkout: &Path, store: Layout) -> Adapter {
    let repository = RepositoryName {
        owner: "acme".into(),
        name: "flake".into(),
    };
    Adapter::new(
        definition,
        checkout,
        Ok(repository),
        Reaching {
            stores: Box::new(timber_fakes::OneStore(store.clone())),
            drive_store: Box::new(timber_fakes::FakeDriveStore::new()),
            store: Box::new(store),
        },
    )
}

/// The fleet the test stands up: the server, its cache and its key, the
/// installation's token, attic as the host runs it, and the flake made at
/// a revision with the version publishing its root.
struct Fleet {
    dir: TempDir,
    server: Atticd,
    /// The cache's public key, as a Nix store trusts it.
    key: String,
    /// The tokens minted: the server's own, which made the cache, and the
    /// installation's, for push and pull on it.
    tokens: [String; 2],
    /// The folder the run finds attic in first: `attic`, a script that
    /// records the command line and the variables timber ran it with,
    /// then hands attic its configuration under the test's own
    /// `XDG_CONFIG_HOME` and runs it.
    bin: PathBuf,
    root: String,
    leaf: String,
    layout: PathBuf,
    verified: Verified,
    /// The checkout the apply runs in, at the version's revision.
    checkout: PathBuf,
}

/// What the build host's part made under the test's folder: the closure's
/// root and its leaf, the layout store and the version publishing the
/// root, and the checkout at the version's revision.
pub struct Made {
    pub root: String,
    pub leaf: String,
    pub layout: PathBuf,
    pub verified: Verified,
    pub checkout: PathBuf,
}

impl Fleet {
    /// The server, its cache, the installation's token and attic as the
    /// host runs it, then the build host's part, the flake made by
    /// [`made_at_a_revision`] under the test's folder and built by nothing
    /// before the apply.
    fn at_a_revision() -> Fleet {
        let dir = TempDir::new().expect("a temporary directory");
        // Nix refuses a store under a path through a link, as macOS's
        // temporary directory is.
        let at = fs::canonicalize(dir.path()).unwrap();
        let server = Atticd::start(&at.join("server"));
        let admin = server.token("timber-test", &["--create-cache", "--pull"]);
        let token = server.token("fleet-srv-cache", &["--push", "--pull"]);
        let made = at.join("server/client");
        attic_config(&made, &server, &admin);
        let client = pinned("TIMBER_TOOLS_ATTIC");
        let cache = format!("{SERVER}:{CACHE}");
        succeeds(
            Command::new(&client)
                .env("XDG_CONFIG_HOME", &made)
                .args(["cache", "create", "--public", &cache]),
        );
        // attic prints the cache's information on its stderr.
        let info = run(Command::new(&client)
            .env("XDG_CONFIG_HOME", &made)
            .args(["cache", "info", &cache]));
        let info = format!(
            "{}{}",
            String::from_utf8_lossy(&info.stdout),
            String::from_utf8_lossy(&info.stderr)
        );
        let key = info
            .lines()
            .find_map(|line| line.trim().strip_prefix("Public Key: "))
            .unwrap_or_else(|| panic!("attic cache info named no public key: {info}"))
            .to_string();

        let own = at.join("attic-home");
        attic_config(&own, &server, &token);
        let ran = at.join("ran");
        fs::create_dir_all(&ran).unwrap();
        let bin = at.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let attic = bin.join("attic");
        fs::write(
            &attic,
            format!(
                "#!/bin/sh\n\
                 for arg in \"$@\"; do printf '%s\\n' \"$arg\"; done > '{ran}/attic.args'\n\
                 env > '{ran}/attic.env'\n\
                 XDG_CONFIG_HOME='{own}'\n\
                 export XDG_CONFIG_HOME\n\
                 exec '{client}' \"$@\"\n",
                ran = ran.display(),
                own = own.display(),
                client = client.display(),
            ),
        )
        .unwrap();
        fs::set_permissions(&attic, fs::Permissions::from_mode(0o755)).unwrap();

        let Made {
            root,
            leaf,
            layout,
            verified,
            checkout,
        } = made_at_a_revision(&at, COMPONENT);
        Fleet {
            dir,
            server,
            key,
            tokens: [admin, token],
            bin,
            root,
            leaf,
            layout,
            verified,
            checkout,
        }
    }

    fn at(&self) -> PathBuf {
        fs::canonicalize(self.dir.path()).unwrap()
    }

    /// The target over timber's own definition, through a store binding
    /// of its own, opened and never made, in the fleet's checkout, its run
    /// finding attic as this host runs it first and the host's nix after.
    fn target(&self) -> Adapter {
        let store = Layout::open(&self.layout).expect("the layout the test published into");
        adapter_over(&self.bin, &self.checkout, store)
    }

    /// The cache installation `name` of the machine's component, following
    /// `beta`, its table naming the cache, the flake's attribute and the
    /// list.
    fn installation(&self, name: &str) -> Installation {
        Installation {
            name: InstallationName::new(name),
            channel: ChannelId::new(
                Some(ComponentName::new(COMPONENT)),
                ChannelName::new("beta"),
            ),
            waits: false,
            settings: json!({
                "attic": format!("{SERVER}:{CACHE}"),
                "build": "packages",
                "list": COMPONENT,
            }),
        }
    }

    /// What attic was last run with, as timber ran it: its arguments one
    /// to a line, and its variables as `env` printed them.
    fn attic_ran(&self) -> (Vec<String>, String) {
        let ran = self.at().join("ran");
        let args = fs::read_to_string(ran.join("attic.args")).expect("attic ran");
        let env = fs::read_to_string(ran.join("attic.env")).expect("attic ran");
        (args.lines().map(str::to_string).collect(), env)
    }
}

/// nix as the build host runs it on the proof's flake: under the
/// scratch home, so none of this host's own configuration is read but its
/// system's, with nix-command and flakes enabled and no variable pointing
/// git at another repository.
fn flake_nix() -> Command {
    let mut nix = Command::new("nix");
    for (name, dir) in scratch::HOME_ENV {
        nix.env(name, scratch::home().join(dir));
    }
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
    ] {
        nix.env_remove(name);
    }
    nix.args(["--extra-experimental-features", "nix-command flakes"]);
    nix
}

/// The build host's part under `at`: a scratch repository at
/// `at/flake`, made with the scratch git, holding [`flake`] for the host's
/// system, as `nix eval` reads it, and a nonce of the test's own; locked
/// by `nix flake lock`, which writes no lock file for a flake of no input,
/// and committed. The root's path and its leaf's are read by `nix eval`
/// of their `outPath`, as a list's check reads them, building nothing;
/// the version of `component` publishes the root alone, as the list of
/// its output of the same name, its index naming the commit as its
/// revision; and the checkout is the repository.
pub fn made_at_a_revision(at: &Path, component: &str) -> Made {
    let repository = Repo {
        path: at.join("flake"),
    };
    fs::create_dir_all(&repository.path).unwrap();
    repository.git(&["init", "-q", "-b", scratch::MAIN]);
    let system = succeeds(flake_nix().args([
        "eval",
        "--raw",
        "--impure",
        "--expr",
        "builtins.currentSystem",
    ]));
    let mut nonce = [0u8; 8];
    OsRng.fill_bytes(&mut nonce);
    let nonce: String = nonce.iter().map(|b| format!("{b:02x}")).collect();
    repository.write("flake.nix", &flake(&system, &nonce));
    repository.git(&["add", "flake.nix"]);
    succeeds(flake_nix().arg("flake").arg("lock").arg(&repository.path));
    let revision = repository.commit("feat: a flake of one package");
    let package = format!("{}#packages.{system}.root", repository.path.display());
    let root = succeeds(flake_nix().args(["eval", "--raw", &format!("{package}.outPath")]));
    let leaf = succeeds(flake_nix().args(["eval", "--raw", &format!("{package}.leaf.outPath")]));
    assert!(
        root.ends_with(&format!("-timber-nix-cache-root-{nonce}")),
        "{root}"
    );
    assert!(
        leaf.ends_with(&format!("-timber-nix-cache-leaf-{nonce}")),
        "{leaf}"
    );
    fs::create_dir_all(at.join("build")).unwrap();
    let layout = at.join("layout");
    let verified = publish(
        &layout,
        component,
        component,
        &at.join("build/closure"),
        &format!("{root}\n"),
        Some(&revision),
    );
    Made {
        root,
        leaf,
        layout,
        verified,
        checkout: repository.path,
    }
}

/// The list `list`, written at `file` as a machine's build task leaves
/// it, packed by the file projection as the output `output` of the
/// component `component` at [`VERSION`] and put in a layout store made at
/// `layout` as a publish puts it: its bytes, its artifact and the
/// version's index naming it, and `revision` where one is given; the
/// version verified, as the core makes it after its verify
/// (a-reconciler-verifies-before-every-apply).
pub fn publish(
    layout: &Path,
    component: &str,
    output: &str,
    file: &Path,
    list: &str,
    revision: Option<&str>,
) -> Verified {
    let store = Layout::create(layout).expect("a layout made");
    publish_in(&store, component, output, file, list, revision)
}

/// The version as [`publish`] makes it, put in `store`, a layout made
/// already, `bytes` written at `file` as the output's one file.
pub fn publish_in(
    store: &Layout,
    component: &str,
    output: &str,
    file: &Path,
    bytes: impl AsRef<[u8]>,
    revision: Option<&str>,
) -> Verified {
    fs::write(file, bytes).unwrap();
    let output = Output {
        name: OutputName::new(output),
        files: vec![file.display().to_string()],
    };
    let component = Component {
        name: ComponentName::new(component),
        outputs: vec![output.name.clone()],
        paths: vec!["machines/srv/".into()],
        prefix: format!("{component}-v"),
    };
    let holds = paths_hold(&component.paths).unwrap();
    let version = Version::new(VERSION);
    let packed = FileProjection::new()
        .pack(
            &output,
            &BuildId::new("b7e1"),
            Some(&PackAt {
                version: &version,
                component: &component,
                outputs: std::slice::from_ref(&output),
                holds: &holds,
            }),
        )
        .unwrap_or_else(|not| panic!("the closure file packed: {not}"));
    let meta = packed.meta.expect("the file projection names its artifact");
    let layer = store.put_bytes(&packed.bytes).unwrap().digest;
    let digest = store
        .put_artifact(&Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![layer],
        })
        .unwrap()
        .digest;
    let index = IndexMeta::new(
        component.name.clone(),
        version.clone(),
        vec![Artifact { digest, meta }],
    )
    .unwrap()
    .with(revision.map(Revision::new), None);
    let index = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
    let tag = format!("{}{version}", component.prefix);
    Verified::new(
        index,
        version,
        tag,
        timber_seams::Source::new(timber_seams::Seam::Store, "fake"),
    )
    .with_proof(Ok(Proof::new(
        Default::default(),
        Default::default(),
        vec![],
        vec![],
    )))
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

/// Another host's part: a fresh store, the cache its only source and the
/// cache's key the only one it trusts, realises the root and holds its
/// leaf, with the bytes this host's store holds.
fn realised_by_another_host(fleet: &Fleet) {
    let at = fleet.at();
    let fresh = at.join("fresh");
    succeeds(
        fresh_nix(&at)
            .args(["copy", "--option", "substituters", ""])
            .args(["--option", "trusted-public-keys", &fleet.key])
            .args(["--from", &fleet.server.cache_address()])
            .arg("--to")
            .arg(format!("local?root={}", fresh.display()))
            .arg(&fleet.root),
    );
    for path in [&fleet.root, &fleet.leaf] {
        let realised = fresh.join(path.trim_start_matches('/'));
        assert_eq!(
            fs::read(&realised).unwrap_or_else(|e| panic!("the fresh store holds no {path}: {e}")),
            fs::read(path).unwrap(),
            "the fresh store realised other bytes at {path}"
        );
    }
}

/// The proof: the version of a flake's revision applied through timber's
/// own definition with `build = "packages"`, in the checkout at the
/// revision; the script makes the root, checks it is the list, and pushes
/// it, attic's command line naming the cache and the root and its
/// variables no token; then a fresh Nix store realises the root and its
/// leaf from the cache alone
/// (the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies,
/// timber-keeps-no-credential).
#[test]
fn a_closure_made_at_the_revision_is_realised_from_the_cache_alone() {
    let fleet = Fleet::at_a_revision();
    let server = &fleet.server;
    assert!(
        !server.holds(&fleet.root) && !server.holds(&fleet.leaf),
        "the cache held the closure before the apply"
    );
    fleet
        .target()
        .apply(
            &fleet.installation("cache"),
            &fleet.verified,
            &Given::none(),
        )
        .unwrap_or_else(|not| panic!("the apply: {not}"));
    assert!(
        server.holds(&fleet.root) && server.holds(&fleet.leaf),
        "the cache holds the root and its leaf after the apply"
    );
    let (args, env) = fleet.attic_ran();
    assert_eq!(
        args,
        [
            "push".to_string(),
            format!("{SERVER}:{CACHE}"),
            fleet.root.clone()
        ],
        "attic was given another command line"
    );
    for token in &fleet.tokens {
        assert!(
            !env.contains(token.as_str()),
            "attic's variables hold a token"
        );
    }
    realised_by_another_host(&fleet);
}
