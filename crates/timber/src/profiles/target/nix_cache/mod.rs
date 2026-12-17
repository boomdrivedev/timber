//! The Nix cache target, bound as `nix_cache`: a version's closures pushed
//! to a Nix binary cache, the fleet's with attic or one on Cachix with
//! cachix, so a closure made on one host is realised on another from the
//! cache alone. Where its table names no `build`, it pushes from the host
//! that holds the closures; where it names one, it first makes the
//! version's list at the version's revision for the applying machine's
//! system (the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies).
//!
//! An installation names it in its `target` table, which names the cache
//! once, the outputs whose artifacts name closures, and, where its apply
//! makes the list, `build`, and nothing else: an attic cache as attic's
//! own command names it, `<server>:<cache>`, or a Cachix cache by its name
//! on Cachix with `credential`, the name of the host's credential holding
//! its token; `build` is the one attribute of the flake whose packages are
//! keyed by system, never the system, which is the machine's own:
//!
//! ```toml
//! [installations.swancloud-srv.cache]
//! channel = "beta"
//! target.nix_cache = { attic = "fleet:swancloud", closures = ["swancloud-srv"] }
//!
//! [installations.flake.cache-aarch64-darwin-beta]
//! channel = "beta"
//! target.nix_cache = { cachix = "boomdrive", credential = "cachix-boomdrive", closures = ["set-aarch64-darwin"], build = "packages" }
//! ```
//!
//! Any other key, both caches or neither, a `credential` beside `attic`,
//! a `cachix` with none, an empty `closures`, or a cache, credential or
//! build of another form is unreadable naming the installation and the
//! key, at every operation, so no token is written where timber reads
//! (timber-keeps-no-credential).
//!
//! A closure is one artifact naming its roots: a machine's build task
//! leaves a file of its closure's root store paths, one per line, which
//! its component declares as an output and the file projection packs.
//! Its form is read by [`nix_closure`], which the Nix profiles share. The
//! store holds that file and no store path of the closure; the paths are
//! the cache's.
//!
//! Apply reads the verified version's index and each closure's file
//! through the store by digest (a-reconciler-verifies-before-every-apply,
//! every-act-resolves-a-name-to-a-digest-first), the list being the roots
//! of every closure, each once. Then:
//!
//! - **With no `build`**, it checks every root valid in this host's Nix
//!   store with `nix-store --check-validity`, refusing the first it does
//!   not hold, naming it and the host: the host that applies is the host
//!   that built, and nothing is built, substituted or fetched
//!   (publish-offers-only-what-the-verdicts-name-and-moves-nothing).
//! - **With a `build`**, it makes the list's paths
//!   (each-file-is-built-once-and-taken-everywhere-by-its-digest, which a
//!   path of a version's list that its recipe makes at the version's
//!   revision does not break). It reads the index's revision, refusing an
//!   index that names none, and makes the revision's detached worktree
//!   under the checkout's common git directory,
//!   `<common>/timber/cache/<commit>`, through the family's
//!   [`worktree`](super::worktree), absent where the checkout lacks the
//!   commit. It reads the machine's system, `nix eval --raw --impure
//!   --expr builtins.currentSystem`; the names of the packages of
//!   `<build>.<system>`, `nix eval --json --accept-flake-config
//!   --no-update-lock-file <worktree>#<build>.<system> --apply
//!   builtins.attrNames`, refusing an attribute with none; and makes them
//!   all in one `nix build --no-link --print-out-paths
//!   --accept-flake-config --no-update-lock-file`, one installable
//!   `<worktree>#<build>.<system>."<name>"` for each. The flake's own
//!   `nixConfig` names the family's cache, so Nix fetches a path the cache
//!   holds and builds only what it lacks; the revision's lock file is used
//!   as it is. Each nix runs with `nix-command` and `flakes` enabled, as
//!   the clan push target runs it, and with the variables that point git
//!   at another repository removed. Unless the paths Nix printed are the
//!   list, as sets, apply is refused naming the first that differs, a root
//!   Nix did not make before a path the list does not name, with the
//!   revision and the system. No `nix-store` check runs: Nix made every
//!   path in this host's store.
//!
//! Only then is the cache pushed each root with its closure, skipping what
//! it holds already. Each tool's words on a failure, nix's, attic's or
//! cachix's, are the answer, unreadable, verbatim
//! (absent-refused-and-unreadable-are-three-answers).
//!
//! - **attic**: `attic push <server>:<cache> <roots…>`. attic reads its
//!   servers and the installation's token from its own configuration on
//!   that host, `$XDG_CONFIG_HOME/attic/config.toml`, at the push: timber
//!   passes it no token, sets none of its variables and reads nothing of
//!   its configuration (timber-keeps-no-credential).
//! - **Cachix**: `cachix --config <folder>/cachix.dhall push <name>
//!   <roots…>`. The token is the host's: the bindings file's
//!   `[credentials]` names the path of the file holding it, by the name
//!   the table's `credential` gives. `cachix` reads no token file, so
//!   apply looks the credential's path up once the table is read, before
//!   the store is asked anything, reads the file through the family's
//!   [`token`](super::token) once every root is held, or made and checked
//!   against the list, and hands the token
//!   to that one run of `cachix` alone, in `CACHIX_AUTH_TOKEN`, writing it
//!   nowhere (timber-keeps-no-credential,
//!   the-nix-cache-target-pushes-to-cachix-and-to-attic). The run has
//!   every `CACHIX_*` variable of timber's own environment removed, and
//!   its `--config` names a file never made, in an empty folder the
//!   operation makes under the system's temporary directory and removes
//!   when apply answers, so no token, signing key or configuration of the
//!   host's own cachix, `~/.config/cachix/cachix.dhall` among them, is
//!   read.
//!
//! A Nix binary cache holds store paths by their hash and keeps no name a
//! marker could be held under, so current and report are unread, saying
//! so and naming the cache, never the digest last pushed and never
//! converged, and read no credential
//! (status-reads-what-an-environment-runs-from-its-reports). desired
//! answers the head the core hands it, and apply runs whenever it is
//! asked.

mod table;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

use timber_seams::{
    Digest, Head, IndexMeta, Installation, Revision, Running, Seam, SeamError, SeamResult, Source,
    Store, Target, Verified, Why,
};

use super::nix_closure::{self, StorePath};
use super::token::{self, Credential, Token};
use super::worktree;
use crate::bindings::Credentials;
use crate::profiles::run::{Tool, GIT_REPOSITORY_ENV};
use table::{Cache, Named, Table};

/// The profile name an installation's `target` table names this target by.
pub const PROFILE: &str = "nix_cache";

/// The variables removed from cachix's run: every one of the host's own
/// cachix settings, its token and its signing key among them.
const CACHIX_ENV: &[&str] = &["CACHIX_*"];

/// The variable cachix's run is handed the token in.
const CACHIX_AUTH_TOKEN: &str = "CACHIX_AUTH_TOKEN";

/// The folder under `<common>/timber/` the revision's worktree is made in.
const WORKTREES: &str = "cache";

/// The arguments every run of nix begins with: the commands and the
/// flakes it runs enabled, as the clan push target runs it.
const NIX_FEATURES: [&str; 2] = ["--extra-experimental-features", "nix-command flakes"];

/// The arguments every run of nix on the revision's flake takes: the
/// flake's own `nixConfig`, which names its cache, accepted, and the
/// revision's lock file used as it is.
const FLAKE_AS_LOCKED: [&str; 2] = ["--accept-flake-config", "--no-update-lock-file"];

/// The Nix cache target, reading through a store binding of its own,
/// opened and never made, making a version's revision from the checkout,
/// and running attic, cachix, git, nix and nix-store.
pub struct NixCache {
    store: Box<dyn Store>,
    checkout: PathBuf,
    credentials: Credentials,
    attic: Tool,
    cachix: Tool,
    git: Tool,
    nix: Tool,
    nix_store: Tool,
    source: Source,
}

impl NixCache {
    /// The target reading through `store`, making a version's revision
    /// from the checkout at `checkout`, with the token of each Cachix
    /// cache the file of `credentials`, the host's, names, running
    /// `attic`, `cachix`, `git`, `nix` and `nix-store` as found on `PATH`.
    pub fn new(store: Box<dyn Store>, checkout: &Path, credentials: &Credentials) -> NixCache {
        NixCache::with_programs(
            store,
            checkout,
            credentials,
            "attic",
            "cachix",
            "nix",
            "nix-store",
        )
    }

    /// The target as [`NixCache::new`] makes it, running attic as
    /// `attic`, cachix as `cachix`, nix as `nix` and nix-store as
    /// `nix_store`, and git as found on `PATH`, as the clan push target
    /// runs it.
    pub fn with_programs(
        store: Box<dyn Store>,
        checkout: &Path,
        credentials: &Credentials,
        attic: impl Into<PathBuf>,
        cachix: impl Into<PathBuf>,
        nix: impl Into<PathBuf>,
        nix_store: impl Into<PathBuf>,
    ) -> NixCache {
        NixCache {
            store,
            checkout: checkout.to_path_buf(),
            credentials: credentials.clone(),
            attic: Tool::new(attic, NixCache::source()),
            cachix: Tool::new(cachix, NixCache::source()),
            git: Tool::new("git", NixCache::source()),
            nix: Tool::new(nix, NixCache::source()),
            nix_store: Tool::new(nix_store, NixCache::source()),
            source: NixCache::source(),
        }
    }

    /// The target seam and this profile, as every answer names them.
    pub fn source() -> Source {
        Source::new(Seam::Target, PROFILE)
    }

    /// What the installation runs, unread, since the cache keeps no
    /// marker of what was pushed to it.
    fn no_marker(&self, installation: &Installation, table: &Table) -> SeamError {
        SeamError::unreadable(
            &self.source,
            format!("what {} runs", Named(installation)),
            Some(format!(
                "the Nix binary cache {} holds store paths by their hash and keeps no marker of \
                 what was pushed to it",
                table.cache
            )),
        )
    }

    /// Refused, by this target, for `said`.
    fn refused(&self, said: String) -> SeamError {
        SeamError::refused(&self.source, Why::Said, Some(said))
    }

    /// Every root of `roots` valid in this host's Nix store, or refused
    /// naming the first it does not hold and the host; nothing is built,
    /// substituted or fetched
    /// (publish-offers-only-what-the-verdicts-name-and-moves-nothing).
    fn held(&self, roots: &[StorePath]) -> SeamResult<()> {
        let mut args = vec!["--check-validity", "--print-invalid"];
        args.extend(roots.iter().map(StorePath::as_str));
        let ran = self.nix_store.output(None, &args, &[], &[], &[0])?;
        let printed = String::from_utf8_lossy(&ran.stdout);
        let invalid: BTreeSet<&str> = printed.lines().collect();
        match roots.iter().find(|root| invalid.contains(root.as_str())) {
            None => Ok(()),
            Some(root) => Err(self.refused(format!(
                "{root} is not valid in the Nix store of {}, and the {PROFILE} target pushes \
                 only what the host that applies holds, building and fetching nothing",
                host()
            ))),
        }
    }

    /// The paths of `roots`, the version's list, made with Nix at the
    /// revision `index` names, for this machine's system, from the
    /// packages of the flake attribute `build`; refused where the index
    /// names no revision, where the attribute gives no package for the
    /// system, or where the paths Nix made are not the list, as sets;
    /// absent where the checkout lacks the revision; and nix's words on a
    /// failure the answer, unreadable.
    fn made(
        &self,
        build: &str,
        version: &Verified,
        index: &IndexMeta,
        roots: &[StorePath],
    ) -> SeamResult<()> {
        let revision = index.revision().ok_or_else(|| {
            self.refused(format!(
                "the index {} of version {} names no revision, so the flake whose {build} the \
                 {PROFILE} target makes cannot be checked out where it was published",
                version.index(),
                version.version()
            ))
        })?;
        let worktree = worktree::at(&self.git, &self.checkout, revision, WORKTREES, &self.source)?;
        let system = self.system()?;
        let attribute = format!("{build}.{system}");
        let flake = format!("{}#{attribute}", worktree.display());
        let names = self.names(&flake)?;
        if names.is_empty() {
            return Err(self.refused(format!(
                "the flake at revision {revision} gives no package under {attribute}, so the \
                 {PROFILE} target makes nothing and pushes nothing"
            )));
        }
        let made = self.make(&flake, &names)?;
        self.the_list(roots, &made, revision, &system)
    }

    /// nix run with `args` after [`NIX_FEATURES`], with the variables that
    /// point git at another repository removed, answering what it printed
    /// where it exits 0, and its words otherwise, unreadable.
    fn nix(&self, args: &[&str]) -> SeamResult<String> {
        let mut all: Vec<&str> = NIX_FEATURES.to_vec();
        all.extend(args);
        let ran = self.nix.output(None, &all, GIT_REPOSITORY_ENV, &[], &[0])?;
        Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
    }

    /// The system of this machine's Nix, such as `aarch64-darwin`.
    fn system(&self) -> SeamResult<String> {
        let args = [
            "eval",
            "--raw",
            "--impure",
            "--expr",
            "builtins.currentSystem",
        ];
        let system = self.nix(&args)?.trim().to_string();
        if system.is_empty() {
            return Err(self.nix.unreadable(&args, "nix printed no system".into()));
        }
        Ok(system)
    }

    /// The names of the packages at `flake`, `<worktree>#<build>.<system>`.
    fn names(&self, flake: &str) -> SeamResult<Vec<String>> {
        let mut args = vec!["eval", "--json"];
        args.extend(FLAKE_AS_LOCKED);
        args.extend([flake, "--apply", "builtins.attrNames"]);
        let printed = self.nix(&args)?;
        serde_json::from_str(&printed).map_err(|e| {
            self.nix
                .unreadable(&args, format!("nix eval printed no list of names: {e}"))
        })
    }

    /// One `nix build` of every package of `names` at `flake`, each name
    /// in double quotes so a name holding a `.` is one attribute: the
    /// paths Nix printed, each once, in its order.
    fn make(&self, flake: &str, names: &[String]) -> SeamResult<Vec<String>> {
        let installables: Vec<String> = names
            .iter()
            .map(|name| format!("{flake}.\"{name}\""))
            .collect();
        let mut args = vec!["build", "--no-link", "--print-out-paths"];
        args.extend(FLAKE_AS_LOCKED);
        args.extend(installables.iter().map(String::as_str));
        let printed = self.nix(&args)?;
        let mut made: Vec<String> = Vec::new();
        for path in printed
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
        {
            if !made.iter().any(|held| held == path) {
                made.push(path.to_string());
            }
        }
        Ok(made)
    }

    /// The paths Nix `made` checked against `roots`, the version's list,
    /// as sets; otherwise refused naming the first root Nix did not make,
    /// or, where it made every root, the first path it made that the list
    /// does not name, with `revision` and `system`.
    fn the_list(
        &self,
        roots: &[StorePath],
        made: &[String],
        revision: &Revision,
        system: &str,
    ) -> SeamResult<()> {
        if let Some(root) = roots
            .iter()
            .find(|root| !made.iter().any(|path| path == root.as_str()))
        {
            return Err(self.refused(format!(
                "{root}: the version's list names it, and Nix did not make it at revision \
                 {revision} for {system}, so nothing is pushed"
            )));
        }
        if let Some(path) = made
            .iter()
            .find(|path| !roots.iter().any(|root| root.as_str() == path.as_str()))
        {
            return Err(self.refused(format!(
                "{path}: Nix made it at revision {revision} for {system}, and the version's \
                 list does not name it, so nothing is pushed"
            )));
        }
        Ok(())
    }

    /// `attic push <server>:<cache> <roots…>`: attic reads the cache's
    /// server and token from its own configuration and pushes each root
    /// with its closure; timber passes it no token and sets none of its
    /// variables (timber-keeps-no-credential). attic's words on a
    /// failure are the answer, unreadable.
    fn push_attic(&self, attic: &str, roots: &[StorePath]) -> SeamResult<()> {
        let mut args = vec!["push", attic];
        args.extend(roots.iter().map(StorePath::as_str));
        self.attic.output(None, &args, &[], &[], &[0]).map(|_| ())
    }

    /// `cachix --config <folder>/cachix.dhall push <name> <roots…>`, in a
    /// folder of the operation's own under the system's temporary
    /// directory, empty and removed once the run ends, whatever it
    /// answered; the run has every `CACHIX_*` variable of timber's own
    /// environment removed and `token` in `CACHIX_AUTH_TOKEN`, and in no
    /// argument (timber-keeps-no-credential). cachix pushes each root with
    /// its closure, skipping what the cache holds; its words on a failure
    /// are the answer, unreadable.
    fn push_cachix(&self, name: &str, token: &Token, roots: &[StorePath]) -> SeamResult<()> {
        let folder = tempfile::Builder::new()
            .prefix("timber-cachix-")
            .tempdir()
            .map_err(|e| {
                SeamError::unreadable(
                    &self.source,
                    format!(
                        "a folder for a run of cachix under {}",
                        std::env::temp_dir().display()
                    ),
                    Some(e.to_string()),
                )
            })?;
        let config = folder.path().join("cachix.dhall");
        let mut args: Vec<&OsStr> = vec![
            OsStr::new("--config"),
            config.as_os_str(),
            OsStr::new("push"),
            OsStr::new(name),
        ];
        args.extend(roots.iter().map(|root| OsStr::new(root.as_str())));
        let set: [(&str, &OsStr); 1] = [(CACHIX_AUTH_TOKEN, OsStr::new(token.secret()))];
        let pushed = self
            .cachix
            .output(None, &args, CACHIX_ENV, &set, &[0])
            .map(|_| ());
        drop(folder);
        pushed
    }

    /// How apply pushes to `cache`: an attic cache, or a Cachix cache with
    /// the path of the file holding its token, looked up in the host's
    /// credentials by the name the table gives it, the file never opened
    /// (the-host-binds-its-seams-in-one-file).
    fn push_of<'a>(
        &'a self,
        installation: &Installation,
        cache: &'a Cache,
    ) -> SeamResult<Push<'a>> {
        match cache {
            Cache::Attic(attic) => Ok(Push::Attic(attic)),
            Cache::Cachix { name, credential } => {
                let named = Named(installation);
                let path = token::path(
                    &self.credentials,
                    &cachix_credential(credential, &named),
                    &self.source,
                )?;
                Ok(Push::Cachix {
                    name,
                    credential,
                    path,
                })
            }
        }
    }
}

/// How apply pushes, as the table names its cache.
enum Push<'a> {
    /// `attic push`, to the cache `<server>:<cache>`.
    Attic(&'a str),
    /// `cachix push`, to the cache `name`, its token in the file at
    /// `path` the credential `credential` names.
    Cachix {
        name: &'a str,
        credential: &'a str,
        path: &'a Path,
    },
}

/// The Cachix cache's credential `name`, of the installation `of`, as this
/// target names it in its answers.
fn cachix_credential<'a>(name: &'a str, of: &'a Named<'a>) -> Credential<'a> {
    Credential {
        name,
        of,
        hands: "the nix_cache target hands cachix",
    }
}

/// The host this target runs on, by the name the operating system
/// answers, or saying it cannot be read.
fn host() -> String {
    let mut name = [0u8; 256];
    // SAFETY: the pointer and the length are the buffer's own, and
    // gethostname writes no more than the length it is given.
    let made = unsafe { libc::gethostname(name.as_mut_ptr().cast(), name.len()) };
    if made != 0 {
        return format!(
            "this host, whose name cannot be read: {}",
            io::Error::last_os_error()
        );
    }
    let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
    format!("the host {}", String::from_utf8_lossy(&name[..end]))
}

impl Target for NixCache {
    /// The head the core handed, as a target that is pushed to answers
    /// it, once the table is read.
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest> {
        Table::read(installation, &self.source)?;
        head()
    }

    fn current(&self, installation: &Installation) -> SeamResult<Digest> {
        let table = Table::read(installation, &self.source)?;
        Err(self.no_marker(installation, &table))
    }

    /// The roots of every closure the table names, read from the version's
    /// index through the store; checked held in this host's Nix store
    /// where the table names no `build`, or else made at the version's
    /// revision for this machine's system and checked to be the list; and
    /// pushed with attic or cachix. A Cachix cache's credential is looked
    /// up before the store is asked and its token read once the roots are
    /// held or made; nothing runs before every closure is read, and neither
    /// attic nor cachix runs before the roots are held or made.
    fn apply(&self, installation: &Installation, version: &Verified) -> SeamResult<()> {
        let table = Table::read(installation, &self.source)?;
        let push = self.push_of(installation, &table.cache)?;
        let index = nix_closure::index(self.store.as_ref(), version, &self.source)?;
        let store_dir = nix_closure::store_dir();
        let mut roots: Vec<StorePath> = Vec::new();
        for output in &table.closures {
            let artifact = nix_closure::artifact_of(&index, output, &self.source)?;
            let bytes = nix_closure::bytes(self.store.as_ref(), artifact, &self.source)?;
            for root in nix_closure::roots(artifact, &bytes, &store_dir, &self.source)? {
                if !roots.contains(&root) {
                    roots.push(root);
                }
            }
        }
        match &table.build {
            None => self.held(&roots)?,
            Some(build) => self.made(build, version, &index, &roots)?,
        }
        match push {
            Push::Attic(attic) => self.push_attic(attic, &roots),
            Push::Cachix {
                name,
                credential,
                path,
            } => {
                let named = Named(installation);
                let token =
                    token::read(path, &cachix_credential(credential, &named), &self.source)?;
                self.push_cachix(name, &token, &roots)
            }
        }
    }

    fn report(&self, installation: &Installation) -> SeamResult<Running> {
        let table = Table::read(installation, &self.source)?;
        Err(self.no_marker(installation, &table))
    }
}
