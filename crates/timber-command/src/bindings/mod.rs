//! The host's bindings (the-host-binds-its-seams-in-one-file): one TOML
//! file the operator keeps beside the landing's own, at
//! `$XDG_CONFIG_HOME/timber/config.toml`, or under `~/.config` where that
//! variable is unset or empty, readable with any file reader
//! (every-record-is-readable-with-no-timber-process-running). It binds
//! what the operator binds for a host, and nothing the repository's
//! authors bind:
//!
//! ```toml
//! [store]
//! layout = "~/.local/share/timber/layout"
//! # registry = "registry.example.com/timber"   # a registry's <host>/<root> in its place
//!
//! [landing]
//! branch = { remote = "origin" }   # the remote optional
//!
//! [signing]
//! signer = "laptop"
//! key = "~/.config/timber/signing"
//!
//! # In main's CI job, a GitHub Actions job's workflow identity:
//! # [signing]
//! # signer = "main"
//! # workflow = "github-actions"
//!
//! # [sigstore]                                    # another Sigstore instance
//! # root = "~/.config/timber/sigstore/trusted_root.json"
//! # signing = "~/.config/timber/sigstore/signing_config.json"
//!
//! [trust.ci]
//! ssh = "ssh-ed25519 AAAA… ci@box"
//!
//! [adapters.fly]
//! credentials = "value"
//! apply = [["flyctl", "deploy", "--app", "{{app}}"]]
//! settings = { app = {} }
//! ```
//!
//! `[store]` and `[landing]` each name their profile by their one key, so
//! a later profile is a new key and not a new shape;
//! `[signing]` names the host's signer and its key file, in the
//! landing's own `[signing]` shape, a key in a key service by the
//! key's own name, or the host's signer and `workflow = "github-actions"`,
//! a GitHub Actions job's workflow identity, which signs with no key. It
//! never names a person's key: a person signs with their own key, and the
//! policy file lists each person under a root.
//! `[sigstore]` names the Sigstore instance the workflow identity signs
//! through and verifies under, by the paths of its trusted root and its
//! signing configuration; with none, it is Sigstore's public-good
//! instance as the pinned Sigstore crates carry it. The file binds no gate: no act accepts a version, a
//! publish moves nothing, and a host that signs as one of a channel's
//! promoters runs `timber follow` as a step of its own after a publish
//! (a-channel-move-is-signed-by-whoever-makes-it,
//! the-core-starts-nothing-after-an-offer-or-a-landing). `[trust.<signer>]` names a
//! signer the host trusts, one table each, by its one key, whose text is
//! what the signer's profile verifies it by, as the policy file's
//! `[signers]` names one but with no `kinds` or `checks`: a public key,
//! never a credential (timber-keeps-no-credential). For reading, the host
//! trusts its own signer, the one `[signing]` names, by what its profile
//! verifies it by, a host key's public half beside the key, and the
//! signers `[trust]` names, so a host consumes what it published itself;
//! a consumer reads through them every claim its policy file names no
//! signer for, and every claim where it has no policy file, what each may
//! claim being the reader's to say. The file names no credential: an apply
//! gets each through SecretSpec from the installation's own place
//! (timber-gets-each-credential-through-secretspec,
//! timber-keeps-no-credential). This
//! module reads each table generically and names no tool or service
//! (the-core-names-no-outside-system): the key of each seam's table is
//! matched to its profile by the `bind` function of that seam's profile
//! family, and `[signing]` is read whole by the signer profiles' family,
//! under `profiles/`.
//!
//! `[adapters.<name>]` defines each adapter of the host's, a definition in
//! the form timber's own take, read by the one reader of definitions with
//! the file's path as where it is written; the targets' family binds each
//! by its name, over timber's own of that name
//! (timber-meets-each-system-through-an-adapter). The file defines
//! adapters and names no target: which adapter an installation reaches is
//! the repository's to name, in its policy file, so `[targets]` is
//! unreadable here. An `[adapters]` that is no table of tables, or a
//! definition the reader refuses, makes every command bound by the file
//! unreadable naming the file, the definition's table and the key.
//!
//! A host with no file is bound as one whose file is empty, and a table
//! the file leaves out is bound to the binding its seam's profile family
//! gives in its place (the-host-binds-its-seams-in-one-file): the store a
//! layout at `timber/layout` under the user's data directory; the landing
//! the repository's `HEAD` commit is set up for, over the checkout's
//! `origin` or its one remote; for a publish, a follow or an apply, the
//! host key that lies in weir's store of keys, its public half at
//! `timber/host/signing.key.pub` under the same data directory, made on its
//! first sign and signing as the host's name. A promote binds
//! no signer to sign on any host: it asks a person's move and records the
//! one a member signed on their own device, every signer profile
//! verify-only (only-the-gate-accepts-or-promotes). A
//! laptop with nothing written publishes and moves no channel. A file that is
//! there is never guessed past: a broken one is unreadable naming the
//! file and the table or key, with the parser's words where it has them
//! (absent-refused-and-unreadable-are-three-answers), and binds nothing
//! given in its place.
//!
//! The drive store is timber's store for the command's drive on every host,
//! which the file does not bind
//! (timbers-records-are-events-of-its-store-for-each-drive): the drive's
//! store in timber's state folder, `$XDG_STATE_HOME/timber` or
//! `~/.local/state/timber`, synced where an account's `host.toml` in
//! flume's accounts folder beside the bindings file names the drive, and
//! asked of the serving process or opened alone at its first operation,
//! never in binding it. A publish, a follow, a promote and a qualify let it
//! go at the end of each act on it and take it again at the next, so none
//! holds it while it builds, signs, calls the registry or asks the landing
//! to run a check
//! (a-call-that-can-wait-never-holds-a-queue); every other command holds it
//! for its own length, but that an apply lets it go while its target
//! applies. It keeps the records of the repository the
//! landing's remote names, and a root left's drive store is the same store's,
//! keeping that root's records apart.
//!
//! In a GitHub Actions job, the drive store of a drive other than
//! `local` syncs by the job's identity at `TIMBER_CLOUD`, else timber's
//! cloud, and no `host.toml` is read; a `TIMBER_CLOUD` that weir does not
//! take refuses every command naming it before anything is read. A job's
//! writing command, publish, rebuild, promote, follow, apply or policy,
//! reaches its store in binding, holding it alone and waiting for it to
//! be read from its source, so a store it cannot reach fails the binding,
//! naming the store with the sync's words, before the command asks the
//! landing, pushes an artifact or makes a tag; every other command
//! reaches it at its first operation
//! (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).
//!
//! Which store a command binds is its drive's to say
//! (timber-binds-the-registry-of-the-checkouts-drive). A drive of no
//! account, `local`, and outside a job a drive that no account's
//! `host.toml` names, binds the file's `[store]`, or the given layout.
//! Every other drive is an account's, and publish, rebuild, push,
//! `push --left`, `push <folder>` and prune bind the registry that the
//! cloud names for it, as `[store] registry` binds one and named so, the
//! file's `[store]` not read: in a job the one its trade's answer names, its
//! store reached in binding, and on an attached host the one the cloud names
//! with the store's sync token, asked of the serving process. Where the
//! account names none, a store is bound whose every act is refused naming
//! the drive and the account's setting; and where the cloud named none, the
//! binding is unreadable naming the cloud, nothing bound. At the cloud's own
//! registry a job signs in with its identity token, and an attached host
//! with its registry statement, a new one at each challenge, given by the
//! serving process, which alone reads the host's key
//! (a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token).
//! A push on an attached host to any other registry is refused in binding,
//! naming it. `push <folder>` alone reads [`SLUICE_REGISTRY`], where a pool's
//! run gives it the registry, together with [`DOCKER_CONFIG`], whose folder
//! holds the run's one login: it binds that registry with no trade, whatever
//! the drive, and is refused where the folder holds no login for it, is no
//! absolute path or lies in the checkout, or where its `config.json` is no
//! plain file. In a job, an address that is set and empty is refused, and
//! never leaves the push to the job's own sign-in. A computer that is
//! attached to an account reads neither: outside a job the push signs in as
//! the computer does, and in a job it is refused, whether or not a run gives
//! it a registry
//! (a-run-ends-with-the-push-of-its-cache-entries).
//! For an account's drive, promote, follow, apply, verify and
//! status bind no store, an empty one named `unbound` that takes no
//! write, and read each version in the store its record names, signed in on
//! an attached host as its push is at the registry that the cloud marks
//! hosted for the drive; a drive of
//! no account reads there too, and in its bound store a version with no
//! record (a-published-version-stays-where-it-was-published). sync and
//! the serving process bind the file's `[store]`, or the given layout,
//! whatever the drive, since the artifact and upstream spaces they read
//! are named by no record of the drive; and the policy command binds no
//! store.
//!
//! A registry store is bound for the repository the checkout is of, by
//! the owner and name the address of its landing's remote ends in, the
//! landing as the file names it or as given, `push --left`'s among them,
//! as the serving process names the repository
//! (one-serving-process-answers-a-host,
//! the-host-binds-its-seams-in-one-file): its own repository under the
//! root holds its versions, channels and cache entries. Where that answer
//! is absent or unreadable, as for a checkout with no remote, the store
//! is bound all the same and answers it for every write and every name of
//! the repository's own spaces, so a sync still reads an artifact's name.
//!
//! The binding binds the store, the landing, the drive store and the signers,
//! written or given, carries the signers it trusts, its own among them
//! for a sync, the one command that reads through them, and from the
//! repository the command runs in the
//! build, the policy and every projection built, which the repository's
//! policy file picks among (the-host-binds-its-seams-in-one-file); the
//! moon cache reads cache entries through a second binding of the store,
//! and Cargo's projection crates and npm's tarballs through a third and a
//! fourth, each opened and never made. Every target profile built is bound for an apply, each
//! reading through a store binding of its own, opened and never made, the
//! repository's installations picking among them; no other command binds a
//! target. An apply binds the host's signer to sign its report, as a
//! follow binds it to sign its moves, and every other signer profile verify-only
//! (timber-signs-only-what-its-own-party-observed). Only a publish and
//! the two pushes make the layout, the given one with its parents, at the
//! first operation asked of the store and never in binding it, so a
//! publish refused before it asks the store anything leaves nothing
//! behind; a push signs nothing, and a push before a landing binds no
//! landing where the file names none, since it asks the landing nothing,
//! so a check job needs no table of it
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
//! a-host-pushes-only-the-cache-entries-of-its-own-tasks,
//! publish-refuses-a-revision-that-has-not-landed); every other command
//! opens it, and a promote makes nothing.
//!
//! Status asks the landing, the policy and the drive store, and reaches no
//! signer
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
//! status-reads-what-an-environment-runs-from-its-reports): it is bound
//! by the same path with no signer, every signer profile verify-only and
//! the key service profile reaching no service, whatever `[signing]`
//! names, and the store `[store]` names, or the given layout, opened and
//! never made. A store that cannot be opened, as a host that never
//! published has no given layout, is bound as one whose every operation
//! answers with the opening's words, unreadable; so status on a host with
//! nothing written reads the given landing and the drive's store and
//! makes nothing. The policy command is bound as status is but with no
//! store whether or not the file names one, every operation of it absent
//! naming the binding, the drive store of the drive's store for its signed
//! policies, and every signer profile verify-only, reaching no service
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it). Apply binds the host's signer to sign its report, every other
//! profile verify-only, with the store opened and never made, since it
//! checks the move at the channel's head and the claims attached to its
//! index, and the targets beside
//! (timber-signs-only-what-its-own-party-observed,
//! a-reconciler-verifies-before-every-apply).

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

use serde::de::DeserializeOwned;
use timber_core::{History, RepositoryName};
use timber_seams::{
    Adapters, AppliedBy, AsksAnswered, Branch, BuildId, Chain, ChannelId, Check, CredentialName,
    Deploy, Digest, DriveStore, Ecosystem, EcosystemName, Envelope, Given, Held, Installation,
    IsLanded, LandedResults, Landing, LastRead, Manifest, Name, NamedSigner, Newest, NoAsk, Pushed,
    Put, RecentLanding, Revision, RootLeft, Roots, Runs, Seam, SeamError, SeamResult, Seams,
    SignedResult, SignerId, Source, Store, Stores, Target, TargetProfile, Telling, ToolTold, Tools,
    Untold, Upstream, Verdicts, Version, Why,
};

use crate::credentials::job;
use crate::credentials::secretspec::SecretSpec;
use crate::credentials::sign_in::SignIns;
use crate::profiles::drive_store::drive::client::{self, Client, Starter};
use crate::profiles::drive_store::drive::job::{self as cloud, JobRegistry, JobSync};
use crate::profiles::drive_store::drive::open::{Accounts, TIMBER_DRIVE};
use crate::profiles::drive_store::drive::taken::{self, Taken};
use crate::profiles::keys::HostKeys;
use crate::profiles::landing::sluice::own_key;
use crate::profiles::setup::host::{OwnStore, ThisHost};
use crate::profiles::setup::kept::Kept;
use crate::profiles::signer::person_key::PersonKey;
use crate::profiles::signer::{Signing, Sigstore};
use crate::profiles::store::registry::{Asks, Attached, Hosted, Registry};
use crate::profiles::store::SignIn;
use crate::profiles::target::adapter::definition::{self, Definition};
use crate::profiles::target::Reaching;
use crate::profiles::tools::{Bound, Tellers};
use crate::{profiles, Binding};

#[cfg(test)]
mod tests;

/// Where the bindings file is, under the configuration directory.
pub const FILE: &str = "timber/config.toml";

/// The setting in which a pool's run gives its push of a folder the address
/// of the registry, `<host>/<root>`, beside the Docker configuration that
/// holds its credential.
pub const SLUICE_REGISTRY: &str = "SLUICE_REGISTRY";

/// The setting that names the folder of a Docker configuration, in which a
/// pool's run gives its push of a folder the one login it takes.
pub const DOCKER_CONFIG: &str = "DOCKER_CONFIG";

/// The bindings file's path: under `xdg_config_home` where it is set and
/// not empty, else under `home`'s `.config`; `None` where neither is set.
pub fn path(xdg_config_home: Option<&OsStr>, home: Option<&Path>) -> Option<PathBuf> {
    let config = match xdg_config_home {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => home?.join(".config"),
    };
    Some(config.join(FILE))
}

/// The user's data directory, where the given layout and the given host
/// key are made (the-host-binds-its-seams-in-one-file): under
/// `xdg_data_home` where it is set and not empty, else `home`'s
/// `.local/share`; `None` where neither is set.
pub fn data(xdg_data_home: Option<&OsStr>, home: Option<&Path>) -> Option<PathBuf> {
    match xdg_data_home {
        Some(dir) if !dir.is_empty() => Some(PathBuf::from(dir)),
        _ => Some(home?.join(".local/share")),
    }
}

/// What the bindings file names: the store's table and the landing's,
/// where it holds them, the host's signer, the
/// other signers it trusts, each with no claim of its own to make, the
/// host's definitions of adapters, and the upstream of each ecosystem the pull-through cache
/// serves, none for an ecosystem the file names no `[cache.<ecosystem>]`
/// for (timber-reads-public-packages-through-a-pull-through-cache).
#[derive(Clone, Debug, PartialEq)]
pub struct Bindings {
    pub file: PathBuf,
    pub store: Option<Table>,
    pub landing: Option<Table>,
    pub signing: Option<Signing>,
    pub sigstore: Option<Sigstore>,
    pub trust: Vec<NamedSigner>,
    pub adapters: Vec<Definition>,
    pub upstreams: BTreeMap<Ecosystem, Upstream>,
}

/// The tables the file binds and defines, as its refusals name them.
const TABLES: &str = "[store], [landing], [signing], [sigstore], [trust] and \
                      [cache.<ecosystem>], and defines [adapters]";

/// The ecosystems the pull-through cache serves, each with the form its
/// upstream takes: npm's an npm registry's address, Cargo's a sparse
/// index's (timber-reads-public-packages-through-a-pull-through-cache).
const CACHED: [&str; 2] = [
    crate::profiles::projection::npm::ECOSYSTEM,
    crate::profiles::projection::cargo::ECOSYSTEM,
];

/// The upstream `[cache.<ecosystem>]` names for `ecosystem`, `table` as
/// written: `upstream` alone, in its ecosystem's form; the words that make
/// the file unreadable otherwise, naming no value it holds, since a key
/// beside `upstream` may be a credential (timber-keeps-no-credential).
fn upstream_of(ecosystem: &str, table: &toml::Value) -> Result<Upstream, String> {
    let at = format!("[cache.{ecosystem}]");
    if !CACHED.contains(&ecosystem) {
        return Err(format!(
            "{at} names an ecosystem the pull-through cache does not serve: it serves npm and \
             cargo; remove {at}"
        ));
    }
    let Some(table) = table.as_table() else {
        return Err(format!(
            "{at} is no table, and [cache] is a table of tables, one for each ecosystem the \
             pull-through cache serves, npm and cargo, each holding upstream"
        ));
    };
    if let Some(other) = table.keys().find(|key| *key != "upstream") {
        return Err(format!(
            "{at} holds upstream alone, the address of its ecosystem's public registry or a \
             mirror of it, and no credential; remove {other}"
        ));
    }
    let upstream = match table.get("upstream") {
        Some(toml::Value::String(upstream)) => upstream,
        Some(_) => return Err(format!("{at} upstream is no string")),
        None => return Err(format!("{at} names no upstream")),
    };
    let formed = if ecosystem == crate::profiles::projection::cargo::ECOSYSTEM {
        (upstream.starts_with("sparse+https://") || upstream.starts_with("sparse+http://"))
            && upstream.ends_with('/')
    } else {
        upstream.starts_with("https://") || upstream.starts_with("http://")
    };
    if !formed {
        let form = if ecosystem == crate::profiles::projection::cargo::ECOSYSTEM {
            "a sparse index's address, a sparse+https:// or sparse+http:// address ending in /, \
             as sparse+https://index.crates.io/"
        } else {
            "an npm registry's address, beginning https:// or http://, as \
             https://registry.npmjs.org"
        };
        return Err(format!("{at} upstream {upstream} is not {form}"));
    }
    Ok(Upstream::new(upstream.as_str()))
}

/// A seam's table: the one key naming its profile, and that key's value,
/// as the file names it or, where the file names no such table, as its
/// seam's profile family gives it
/// (the-host-binds-its-seams-in-one-file).
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    file: PathBuf,
    home: Option<PathBuf>,
    name: &'static str,
    key: String,
    value: toml::Value,
    given: bool,
}

/// The host and the bindings file, as every answer of the file names it.
pub fn source(file: &Path) -> Source {
    Source::host(file)
}

/// `at` of the file, `[landing]` or `[signing] key`, could not be read,
/// for `said`, as timber-verify's reader of a trusted root answers it, so
/// the bindings file, the policy file and a trusted root answer alike.
pub(crate) fn unreadable(file: &Path, at: Option<&str>, said: impl Into<String>) -> SeamError {
    timber_verify::trust::unreadable(&file.display().to_string(), at, said)
}

/// `text` as a path: absolute, or beginning `~/` and expanded against
/// `home`, as timber-verify reads it; unreadable naming `at` otherwise.
pub(crate) fn path_of(
    file: &Path,
    home: Option<&Path>,
    at: &str,
    text: &str,
) -> SeamResult<PathBuf> {
    timber_verify::trust::path_of(&file.display().to_string(), home, at, text)
}

impl Table {
    /// The table `[name]` the file at `file` leaves out, made by its
    /// seam's profile family as the binding it gives in its place
    /// (the-host-binds-its-seams-in-one-file): `key` naming its profile
    /// and `value` that key's value, a path in it absolute. Its answers
    /// name the file and the table as given.
    pub fn given(file: &Path, name: &'static str, key: &str, value: toml::Value) -> Table {
        Table {
            file: file.to_path_buf(),
            home: None,
            name,
            key: key.to_string(),
            value,
            given: true,
        }
    }

    /// The key naming the seam's profile.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The value of the key, which its profile reads.
    pub fn value(&self) -> &toml::Value {
        &self.value
    }

    /// Where the table is: `[store] layout`, or `[store] layout (given)`
    /// where the file leaves it out.
    fn at(&self) -> String {
        let given = if self.given { " (given)" } else { "" };
        format!("[{}] {}{given}", self.name, self.key)
    }

    /// The value as a path, absolute or `~/` expanded against the home
    /// directory; unreadable naming the file, the table and the key
    /// otherwise.
    pub fn path(&self) -> SeamResult<PathBuf> {
        let text = self.value.as_str().ok_or_else(|| {
            unreadable(
                &self.file,
                Some(&self.at()),
                format!("{} is not a path in a string", self.at()),
            )
        })?;
        path_of(&self.file, self.home.as_deref(), &self.at(), text)
    }

    /// The value read as `T`, its profile's options; unreadable naming
    /// the file, the table and the key, with the parser's words, where
    /// it is not.
    pub fn options<T: DeserializeOwned>(&self) -> SeamResult<T> {
        self.value
            .clone()
            .try_into()
            .map_err(|e: toml::de::Error| unreadable(&self.file, Some(&self.at()), e.to_string()))
    }

    /// The value could not be read as its profile reads it, for `said`:
    /// unreadable naming the file, the table and the key.
    pub fn unreadable(&self, said: impl Into<String>) -> SeamError {
        unreadable(&self.file, Some(&self.at()), said)
    }

    /// `what` is not there for this table's profile: absent naming the
    /// file and the table.
    pub fn absent(&self, what: impl std::fmt::Display) -> SeamError {
        SeamError::absent(
            &source(&self.file),
            format!("{what}, as {} binds", self.at()),
        )
    }

    /// What a seam's profile family answers for a key that names none of
    /// its profiles, `known` the keys it reads.
    pub fn unknown(&self, known: &[&str]) -> SeamError {
        unreadable(
            &self.file,
            Some(&format!("[{}]", self.name)),
            format!(
                "[{}] names {}, which no {} profile is bound by; it reads {}",
                self.name,
                self.key,
                self.name,
                known.join(" or ")
            ),
        )
    }
}

/// The bindings file at `file`, its `~/` paths expanded against `home`:
/// every table `None` where there is no file, as for an empty one
/// (the-host-binds-its-seams-in-one-file), and unreadable where it
/// cannot be read, is not well formed, or names a table this file does
/// not bind or a seam's table naming no profile or several.
pub fn read(file: &Path, home: Option<&Path>) -> SeamResult<Bindings> {
    let text = match fs::read(file) {
        Ok(bytes) => String::from_utf8(bytes).map_err(|e| unreadable(file, None, e.to_string()))?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(unreadable(file, None, e.to_string())),
    };
    let tables: toml::Table =
        toml::from_str(&text).map_err(|e| unreadable(file, None, e.to_string()))?;
    let mut bindings = Bindings {
        file: file.to_path_buf(),
        store: None,
        landing: None,
        signing: None,
        sigstore: None,
        trust: Vec::new(),
        adapters: Vec::new(),
        upstreams: BTreeMap::new(),
    };
    for (name, value) in tables {
        let at = format!("[{name}]");
        let Some(table) = value.as_table() else {
            return Err(unreadable(
                file,
                Some(&name),
                format!("{name} is not a table; the file binds {TABLES}"),
            ));
        };
        match name.as_str() {
            "store" => bindings.store = Some(seam(file, home, "store", table)?),
            "landing" => bindings.landing = Some(seam(file, home, "landing", table)?),
            "signing" => bindings.signing = Some(profiles::signer::read(file, home, table)?),
            "sigstore" => {
                bindings.sigstore = Some(timber_verify::trust::read_sigstore(
                    &file.display().to_string(),
                    home,
                    table,
                )?)
            }
            "trust" => {
                for (id, value) in table {
                    bindings.trust.push(trusted(file, id, value)?);
                }
            }
            "adapters" => {
                for (name, value) in table {
                    let at = format!("[adapters.{name}]");
                    let definition = value.as_table().ok_or_else(|| {
                        unreadable(
                            file,
                            Some(&at),
                            format!(
                                "{at} is no table, and [adapters] is a table of tables, each the \
                                 definition of the adapter it is named for"
                            ),
                        )
                    })?;
                    let origin = file.display().to_string();
                    let read = definition::read(definition, name, &origin)
                        .map_err(|said| unreadable(file, Some(&at), said))?;
                    bindings.adapters.push(read);
                }
            }
            "cache" => {
                for (ecosystem, value) in table {
                    let upstream = upstream_of(ecosystem, value).map_err(|said| {
                        unreadable(file, Some(&format!("[cache.{ecosystem}]")), said)
                    })?;
                    bindings
                        .upstreams
                        .insert(Ecosystem::new(ecosystem.as_str()), upstream);
                }
            }
            "build" | "projections" | "targets" | "installations" => {
                return Err(unreadable(
                    file,
                    Some(&at),
                    format!(
                        "{at} is the repository's to bind, in its policy file, \
                         and not the host's"
                    ),
                ))
            }
            _ => {
                return Err(unreadable(
                    file,
                    Some(&at),
                    format!("{at} is no table of the bindings file, which binds {TABLES}"),
                ))
            }
        }
    }
    Ok(bindings)
}

/// A table naming its profile by one key: a seam's, `[store]` or
/// `[landing]`.
fn seam(
    file: &Path,
    home: Option<&Path>,
    name: &'static str,
    table: &toml::Table,
) -> SeamResult<Table> {
    let at = format!("[{name}]");
    let mut keys: Vec<&String> = table.keys().collect();
    keys.sort_unstable();
    match keys.as_slice() {
        [key] => Ok(Table {
            file: file.to_path_buf(),
            home: home.map(Path::to_path_buf),
            name,
            key: key.to_string(),
            value: table[key.as_str()].clone(),
            given: false,
        }),
        [] => Err(unreadable(
            file,
            Some(&at),
            format!("{at} names no profile"),
        )),
        several => {
            let names: Vec<&str> = several.iter().map(|k| k.as_str()).collect();
            Err(unreadable(
                file,
                Some(&at),
                format!(
                    "{at} names {}, and a seam is bound to one profile",
                    names.join(" and ")
                ),
            ))
        }
    }
}

/// `[trust.<id>]`: the signer `id` the host trusts, by its one key,
/// whose text is what the signer's profile verifies it by, with no claim
/// of its own to make, since a reader allows it the one claim it reads
/// through it; unreadable naming the table where it names no key, two, or
/// a key that is not a string (the-host-binds-its-seams-in-one-file).
fn trusted(file: &Path, id: &str, value: &toml::Value) -> SeamResult<NamedSigner> {
    let at = format!("[trust.{id}]");
    let cannot = |said: String| unreadable(file, Some(&at), said);
    let table = value.as_table().ok_or_else(|| {
        cannot(format!(
            "{at} is not a table naming the key {id} is verified by"
        ))
    })?;
    let mut keys: Vec<&String> = table.keys().collect();
    keys.sort_unstable();
    let key = match keys.as_slice() {
        [key] => key.as_str(),
        [] => return Err(cannot(format!("{at} names no key that verifies it"))),
        several => {
            let names: Vec<&str> = several.iter().map(|k| k.as_str()).collect();
            return Err(cannot(format!(
                "{at} names {}, and a signer is verified by one key",
                names.join(", ")
            )));
        }
    };
    let verified_by = table[key]
        .as_str()
        .ok_or_else(|| cannot(format!("{at} {key} is not a string")))?;
    Ok(NamedSigner {
        id: SignerId::new(id),
        verified_by: verified_by.to_string(),
        kinds: Vec::new(),
        checks: Vec::new(),
        root: None,
        installations: None,
        machines: None,
    })
}

/// The command a binding is made for: publish, push or a push before a
/// landing, which make the layout the first time; verify, sync or
/// rebuild, which never make or write one; promote, which asks a person's
/// move and records the one a member signed, signing nothing and never
/// making the layout; status, which asks the landing, the policy and the
/// drive store, binds the store opened and never made, and reaches no signer;
/// policy, which asks the landing, the policy and the drive store, with no
/// store; apply, bound with the store opened and the targets beside, and
/// signing its report as follow signs its moves
/// (timber-signs-only-what-its-own-party-observed); or prune, which asks
/// the landing, the policy and the store's cache alone: the store bound
/// for the build profile's cache repository and the signed results'
/// `cache/runs` as a push's is, a layout opened and never made, and no drive store, projection, target or signer
/// reached
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
/// a-host-pushes-only-the-cache-entries-of-its-own-tasks); or init, which
/// asks the policy in the checkout and each target the credentials its
/// installation names, and the landing nothing: the landing and the policy bound as policy binds
/// them, every target profile and the adapters' maker as apply binds
/// them, each over no store, and no store, drive store or signer to sign
/// (every-merge-and-each-deploy-runs-one-timber-workflow,
/// timber-keeps-no-credential); or qualify, which binds what status binds
/// and asks the landing to run checks too, but for its landing in a CI
/// job, which refuses each such ask
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum For {
    Publish,
    Verify,
    Sync,
    Push,
    /// `push --left`, before a landing, which binds with no `[landing]`
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
    Left,
    /// `push <folder>`, at the end of a run, bound as `push --left` is, but
    /// that it writes the registry a pool's run gives it in
    /// [`SLUICE_REGISTRY`], with the login in the folder that
    /// [`DOCKER_CONFIG`] names
    /// (a-run-ends-with-the-push-of-its-cache-entries).
    Folder,
    Rebuild,
    Promote,
    /// `follow`, the policy's move, binding the host's signer to sign
    /// each move (a-channel-move-is-signed-by-whoever-makes-it).
    Follow,
    Status,
    /// `qualify`, bound as status is, its landing asked for checks on a
    /// host and refusing the ask in a CI job
    /// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    Qualify,
    Policy,
    Apply,
    /// `prune`, which removes cache entries and binds nothing else that
    /// writes
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    Prune,
    /// `init`, which sets up each installation from the policy at the
    /// branch's landed head, and `init actions`, which writes the workflow
    /// from the policy in the checkout, never at a landed revision, for the
    /// pushes of the branch that `--branch` names; each reads the names of
    /// the targets' credentials, and opens no store and no credential.
    Init,
}

/// A store not opened: the policy command's, which asks none, every
/// operation absent naming the binding; and status's where the store
/// cannot be opened, every operation answering the opening's own answer,
/// unreadable with its words, so the channels are read and each
/// installation is answered from the host's copy
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
struct Unopened {
    not: SeamError,
}

impl Unopened {
    /// Every operation absent naming `what`, the binding not opened.
    fn absent(what: String) -> Box<dyn Store> {
        Box::new(Unopened {
            not: SeamError::absent(&Source::new(Seam::Store, "unbound"), what),
        })
    }

    /// Every operation answering `not`, what opening the store answered.
    fn answering(not: SeamError) -> Box<dyn Store> {
        Box::new(Unopened { not })
    }
}

/// The opener of init and of check, which read no version: every store it
/// opens one never opened, each operation absent naming the binding
/// (timber-keeps-no-credential).
#[derive(Clone)]
struct NoStores;

impl NoStores {
    /// A store never opened, as init binds every store.
    fn unopened() -> Box<dyn Store> {
        Unopened::absent(
            "binding of the store, which timber init binds none, nor timber check".into(),
        )
    }

    /// What init's targets read through: no store opened, and the drive
    /// store init asks nothing.
    fn reaching() -> SeamResult<Reaching> {
        Ok(Reaching {
            stores: Box::new(NoStores),
            drive_store: Box::new(NoDriveStore(For::Init)),
            store: NoStores::unopened(),
        })
    }
}

/// The targets `timber check` reads each installation's settings by, for
/// the checkout at `checkout`: timber's own, and the maker of those the
/// repository defines, over stores never opened, with no credential named,
/// no definition of a host's and no bindings file read. The checkout's
/// repository is not looked for, since no setting is read by it.
pub(crate) fn targets_over_nothing(
    checkout: &Path,
) -> SeamResult<(
    BTreeMap<TargetProfile, Box<dyn Target>>,
    profiles::target::adapter::Made,
)> {
    let repository = || {
        Err(SeamError::absent(
            &Source::history(checkout.display()),
            "repository's name, which timber check does not read",
        ))
    };
    let bound = profiles::target::bound(&NoStores::reaching, checkout, repository(), &[])?;
    let made =
        profiles::target::adapter::Made::new(Box::new(NoStores::reaching), checkout, repository());
    Ok((bound, made))
}

/// The tools of `timber check`, which tells none of a deploy, beside
/// [`targets_over_nothing`].
pub(crate) fn tools_over_nothing() -> impl Tools {
    NoTools("check")
}

impl Stores for NoStores {
    fn open(&self, _: &Source) -> SeamResult<Box<dyn Store>> {
        Ok(NoStores::unopened())
    }

    fn cache_of(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
        self.open(store)
    }

    fn open_for(&self, _: &Source, _: &RepositoryName) -> SeamResult<Box<dyn Store>> {
        Ok(NoStores::unopened())
    }
}

impl Store for Unopened {
    fn put_bytes(&self, _: &[u8]) -> SeamResult<Put> {
        Err(self.not.clone())
    }

    fn put_artifact(&self, _: &Manifest) -> SeamResult<Put> {
        Err(self.not.clone())
    }

    fn put_copy(&self, _: &Manifest, _: &Digest) -> SeamResult<Put> {
        Err(self.not.clone())
    }

    fn attach(&self, _: &Digest, _: &Envelope) -> SeamResult<Put> {
        Err(self.not.clone())
    }

    fn claims_of(&self, _: &Digest) -> SeamResult<Vec<Envelope>> {
        Err(self.not.clone())
    }

    fn name(&self, _: &Name, _: &Digest, _: Option<&Digest>) -> SeamResult<()> {
        Err(self.not.clone())
    }

    fn resolve(&self, _: &Name) -> SeamResult<Digest> {
        Err(self.not.clone())
    }

    fn read(&self, _: &Digest) -> SeamResult<Held> {
        Err(self.not.clone())
    }

    fn bytes_of(&self, _: &Digest) -> SeamResult<Vec<u8>> {
        Err(self.not.clone())
    }

    fn versions(&self, _: &Ecosystem, _: &EcosystemName) -> SeamResult<Vec<Version>> {
        Err(self.not.clone())
    }

    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
        Err(self.not.clone())
    }

    fn remove_cache_entry(&self, _: &BuildId, _: &Pushed) -> SeamResult<()> {
        Err(self.not.clone())
    }
}

/// The landing of a push before a landing on a host whose file names no
/// `[landing]`, as a check job's names none: every operation absent
/// naming its binding, and the push asks it nothing
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
struct NoLanding;

/// The landing of `timber qualify` in a CI job: the landing bound, which
/// each read goes through to, and every ask for a check refused, with
/// nothing of it asked, since a check is asked for from a host
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
struct InJob(Box<dyn Landing>);

impl Landing for InJob {
    fn landed(&self, branch: &Branch, revision: &Revision) -> SeamResult<IsLanded> {
        self.0.landed(branch, revision)
    }

    fn verdicts_of(&self, revision: &Revision) -> SeamResult<Verdicts> {
        self.0.verdicts_of(revision)
    }

    fn newest(&self) -> SeamResult<Newest> {
        self.0.newest()
    }

    fn last_read(&self, branch: &Branch) -> SeamResult<LastRead> {
        self.0.last_read(branch)
    }

    fn default_branch(&self) -> SeamResult<Branch> {
        self.0.default_branch()
    }

    fn naming_since(&self, branch: &Branch, since: u64) -> SeamResult<Vec<RecentLanding>> {
        self.0.naming_since(branch, since)
    }

    fn results_of(
        &self,
        revision: &Revision,
        of: Option<&BTreeSet<Check>>,
    ) -> SeamResult<LandedResults> {
        self.0.results_of(revision, of)
    }

    fn read_result(&self, bytes: &[u8]) -> SeamResult<SignedResult> {
        self.0.read_result(bytes)
    }

    fn again(&self, branch: &Branch, revision: &Revision, check: &Check) -> SeamResult<String> {
        self.0.again(branch, revision, check)
    }

    fn checks_at(&self, revision: &Revision) -> SeamResult<Verdicts> {
        self.0.checks_at(revision)
    }

    fn runs(
        &self,
        branch: &Branch,
        judging: &Revision,
        revision: &Revision,
        check: &Check,
    ) -> SeamResult<Runs> {
        self.0.runs(branch, judging, revision, check)
    }

    fn passed_over(&self) -> Vec<SeamError> {
        self.0.passed_over()
    }

    fn ask_checks(
        &self,
        _: &Branch,
        revision: &Revision,
        checks: &[Check],
    ) -> SeamResult<AsksAnswered> {
        let why = Why::NotAsked {
            revision: revision.clone(),
            checks: checks.to_vec(),
            because: NoAsk::CiJob,
        };
        let bound = Source::new(Seam::Landing, timber_seams::BOUND);
        Err(SeamError::refused(&bound, why, None))
    }
}

impl NoLanding {
    fn absent() -> SeamError {
        SeamError::absent(
            &Source::new(Seam::Landing, "unbound"),
            "binding of the landing",
        )
    }
}

impl Landing for NoLanding {
    fn landed(&self, _: &Branch, _: &Revision) -> SeamResult<IsLanded> {
        Err(NoLanding::absent())
    }

    fn verdicts_of(&self, _: &Revision) -> SeamResult<Verdicts> {
        Err(NoLanding::absent())
    }
    fn newest(&self) -> SeamResult<Newest> {
        Err(NoLanding::absent())
    }

    fn last_read(&self, _: &Branch) -> SeamResult<LastRead> {
        Err(NoLanding::absent())
    }

    fn default_branch(&self) -> SeamResult<Branch> {
        Err(NoLanding::absent())
    }

    fn naming_since(&self, _: &Branch, _: u64) -> SeamResult<Vec<RecentLanding>> {
        Err(NoLanding::absent())
    }

    fn results_of(&self, _: &Revision, _: Option<&BTreeSet<Check>>) -> SeamResult<LandedResults> {
        Err(NoLanding::absent())
    }

    fn read_result(&self, _: &[u8]) -> SeamResult<SignedResult> {
        Err(NoLanding::absent())
    }

    fn again(&self, _: &Branch, _: &Revision, _: &Check) -> SeamResult<String> {
        Err(NoLanding::absent())
    }

    fn checks_at(&self, _: &Revision) -> SeamResult<Verdicts> {
        Err(NoLanding::absent())
    }

    fn runs(&self, _: &Branch, _: &Revision, _: &Revision, _: &Check) -> SeamResult<Runs> {
        Err(NoLanding::absent())
    }

    fn ask_checks(&self, _: &Branch, _: &Revision, _: &[Check]) -> SeamResult<AsksAnswered> {
        Err(NoLanding::absent())
    }
}

/// The maker of targets from definitions of every command but apply, which
/// binds no adapter: every definition answered unreadable, saying so; apply
/// binds [`profiles::target::adapter::Made`]
/// (timber-meets-each-system-through-an-adapter).
struct NoAdapters(For);

impl Adapters for NoAdapters {
    fn defined(&self, name: &TargetProfile, _: &serde_json::Value) -> SeamResult<Box<dyn Target>> {
        Err(SeamError::unreadable(
            &Source::new(Seam::Target, "unbound"),
            format!("[adapters.{name}]"),
            Some(format!("timber {} binds no adapter", self.0.word())),
        ))
    }
}

/// The reader of credentials of every command but apply, which reads
/// none: each read answered unreadable, saying so
/// (timber-gets-each-credential-through-secretspec).
struct NoCredentials(For);

impl NoCredentials {
    fn unread(&self, installation: &Installation) -> SeamError {
        SeamError::unreadable(
            &Source::new(Seam::Host, "unbound"),
            format!("the credentials of installation {}", installation.name),
            Some(format!("timber {} reads no credential", self.0.word())),
        )
    }
}

impl timber_seams::Credentials for NoCredentials {
    fn read(
        &self,
        installation: &Installation,
        _: &timber_seams::Place,
        _: &[CredentialName],
    ) -> SeamResult<Given> {
        Err(self.unread(installation))
    }

    fn job_token(&self, installation: &Installation, _: &[CredentialName]) -> SeamResult<Given> {
        Err(self.unread(installation))
    }
}

/// The tools of every command but apply, by its word, which tells none of a
/// deploy, and answers what the run of one gives as an apply's do.
struct NoTools(&'static str);

impl Tools for NoTools {
    fn run_gives_credential(
        &self,
        tool: &ToolTold,
        runs: Option<&AppliedBy>,
    ) -> SeamResult<Option<CredentialName>> {
        profiles::tools::run_gives_credential(tool, runs)
    }

    fn open(
        &self,
        _: &ToolTold,
        _: &Deploy,
        _: &dyn Fn() -> Result<Given, String>,
    ) -> Result<Box<dyn Telling + '_>, String> {
        Err(format!("timber {} tells no tool", self.0))
    }

    fn untold(&self, _: &Untold) {}

    fn before_unread(&self, _: &Untold) {}
}

impl For {
    /// Whether the command writes the store of the drive's own versions or
    /// cache entries, which an account's drive binds from its sign-in:
    /// publish, rebuild, each push and prune
    /// (timber-binds-the-registry-of-the-checkouts-drive).
    fn writes_registry(self) -> bool {
        self.pushes() || matches!(self, For::Publish | For::Rebuild | For::Prune)
    }

    /// Whether the command is a push, which writes cache entries alone:
    /// push, `push --left` and `push <folder>`
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
    fn pushes(self) -> bool {
        matches!(self, For::Push | For::Left | For::Folder)
    }

    /// Whether the command is a push that asks the landing nothing, before
    /// a landing or at a run's end.
    fn asks_no_landing(self) -> bool {
        matches!(self, For::Left | For::Folder)
    }

    /// Whether the command reads a drive's versions and binds no store of
    /// an account's drive, reading each version where its record names:
    /// promote, follow, apply, verify, status and qualify
    /// (a-published-version-stays-where-it-was-published).
    fn reads_records(self) -> bool {
        matches!(
            self,
            For::Promote | For::Follow | For::Apply | For::Verify | For::Status | For::Qualify
        )
    }

    /// Whether the command records what a repository's history is made of:
    /// a version, a move or a deploy.
    fn adds_to_a_history(self) -> bool {
        matches!(self, For::Publish | For::Promote | For::Follow | For::Apply)
    }

    /// The command's word, as the command line names it.
    fn word(self) -> &'static str {
        match self {
            For::Publish => "publish",
            For::Verify => "verify",
            For::Sync => "sync",
            For::Push => "push",
            For::Left => "push --left",
            For::Folder => "push <folder>",
            For::Rebuild => "rebuild",
            For::Promote => "promote",
            For::Follow => "follow",
            For::Status => "status",
            For::Qualify => "qualify",
            For::Policy => "policy",
            For::Apply => "apply",
            For::Prune => "prune",
            For::Init => "init",
        }
    }
}

/// The drive store of prune or init, which ask none: every operation
/// absent naming the binding
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
struct NoDriveStore(For);

impl NoDriveStore {
    fn absent(&self) -> SeamError {
        SeamError::absent(
            &Source::new(Seam::DriveStore, "unbound"),
            format!(
                "binding of the drive store, which timber {} binds none",
                self.0.word()
            ),
        )
    }
}

impl DriveStore for NoDriveStore {
    fn append(&self, _: &ChannelId, _: &Envelope, _: Option<&Digest>) -> SeamResult<Digest> {
        Err(self.absent())
    }

    fn chain(&self, _: &ChannelId) -> SeamResult<Chain> {
        Err(self.absent())
    }
    fn record(&self, _: &timber_seams::Record) -> SeamResult<()> {
        Err(self.absent())
    }
    fn record_apply(&self, _: &timber_seams::ApplyRecord) -> SeamResult<timber_seams::Stood> {
        Err(self.absent())
    }
    fn apply_events(
        &self,
        _: Option<&timber_seams::AppliedTo>,
    ) -> SeamResult<timber_seams::ApplyEvents> {
        Err(self.absent())
    }
    fn published(
        &self,
        _: Option<&timber_seams::ComponentName>,
    ) -> SeamResult<Vec<timber_seams::Publish>> {
        Err(self.absent())
    }
    fn reports(
        &self,
        _: &timber_seams::InstallationName,
        _: &timber_seams::ComponentName,
    ) -> SeamResult<timber_seams::HeldReports> {
        Err(self.absent())
    }
    fn refusals(&self) -> SeamResult<Vec<timber_seams::ActRefused>> {
        Err(self.absent())
    }
    /// Unreadable, and never absent: with no drive store nothing says what
    /// was taken, which is not that nothing was.
    fn taken(&self, of: &RepositoryName) -> SeamResult<timber_seams::Taken> {
        Err(SeamError::unreadable(
            &Source::new(Seam::DriveStore, "unbound"),
            format!("the addresses that the claims of {of} name"),
            Some(format!("timber {} binds no drive store", self.0.word())),
        ))
    }
    fn policies(&self) -> SeamResult<Vec<timber_seams::DeclaredPolicy>> {
        Err(self.absent())
    }
    fn signed_policies(&self) -> SeamResult<timber_seams::HeldSignedPolicies> {
        Err(self.absent())
    }
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        Err(self.absent())
    }
    fn place(&self, _: &Digest) -> SeamResult<timber_seams::Placed> {
        Err(self.absent())
    }
    fn read(&self) -> SeamResult<timber_seams::Read> {
        Err(self.absent())
    }
    fn tree(&self) -> SeamResult<timber_seams::domain::Tree> {
        Err(self.absent())
    }

    fn roots(&self, _: &[u64]) -> SeamResult<Vec<Option<timber_seams::domain::Root>>> {
        Err(self.absent())
    }
}

/// The binding the bindings file at `file` names for `command`, in the
/// repository at `repository`, its `~/` paths expanded against `home`, and the
/// given layout placed under `xdg_data_home` or `home`
/// (the-host-binds-its-seams-in-one-file). Each table the file names binds what
/// it names, and each it leaves out, or every table where there is no file,
/// binds what its seam's profile family gives: the layout under the data
/// directory, the landing the repository is set up for over the checkout's
/// remote, and for a publish, a follow or
/// an apply the given host key under the same data directory, signing as the
/// name its public half gives, made at its first sign; a promote binds no
/// signer to sign, every signer profile verify-only and neither `[signing]`
/// nor the given host key bound for it (only-the-gate-accepts-or-promotes);
/// a push before a landing binds none where the file names no `[landing]`,
/// every operation of it absent, since it asks the landing nothing
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks); status binds
/// every signer profile verify-only, the key service profile reaching no service, whatever
/// `[signing]` names, and the store opened, one that cannot be opened answering
/// every operation with the opening's words
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target); prune binds
/// its signers as status does, the store as a push's is, bound for the build
/// profile's cache repository and `cache/runs`, opened and never made, one that cannot be opened
/// answering every operation with the opening's words, and no drive store,
/// projection or target, the drive store absent naming the binding
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed); init
/// binds its signers as status does, no store and no drive store, each
/// absent naming the binding, and every target profile and the adapters'
/// maker over a store never opened, reading no credential
/// (timber-keeps-no-credential); every
/// other command binds every signer profile verify-only. A sync trusts the host's own
/// signer, the one `[signing]` names, before the signers `[trust]` names, what
/// verifies it read before the store is bound. An apply binds every target
/// profile built beside the store, each through a store binding of its own, and
/// the one reader of credentials, over SecretSpec. Every table is read,
/// and nothing is made: a publish or a push makes the
/// layout at its store's first operation, so path with `~/` expanded, so the
/// record names a directory a reader finds whoever's home it was written under.
/// Every store is bound for the repository [`repository_named`] answers for the
/// landing's remote, written or given, the given one's for a push before a
/// landing whose file names no `[landing]`, the answer kept and not required
/// (one-serving-process-answers-a-host). Every command's binding answers the
/// roots of its store: the repository a registry is bound for, none for a
/// layout, and a root left's store and the drive store of its records in the
/// same drive's store, carrying to the bound repository. The drive store is
/// timber's store for the drive `local` in the state folder this process's
/// `XDG_STATE_HOME` or `home` places ([`DriveStorePlace::of`]), bound on every
/// host and opened at its first operation
/// (timbers-records-are-events-of-its-store-for-each-drive). The signers are bound in the signer family's order: the one the
/// host signs with first, and every other bound profile after it, verify-only.
pub fn bind(
    file: &Path,
    home: Option<&Path>,
    xdg_data_home: Option<&OsStr>,
    repository: &Path,
    command: For,
) -> SeamResult<Binding> {
    bind_in(
        file,
        home,
        xdg_data_home,
        repository,
        command,
        &crate::profiles::drive_store::drive::open::local(),
        &DriveStorePlace::of(file, home)?,
    )
}

/// Where a binding's drive store keeps timber's store for its drive
/// (timbers-records-are-events-of-its-store-for-each-drive): timber's
/// state folder, flume's accounts folder, whose `host.toml` names the
/// drives that sync, the GitHub Actions job the command runs in, whose
/// sync its store syncs with in place of `host.toml`
/// (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity), and
/// what starts the serving process for a write to a synced drive
/// (the-first-asker-starts-the-hosts-serving-process). Beside them, two of
/// the process's settings that say which registry a binding writes and at
/// which cloud it signs in: `TIMBER_CLOUD`'s value, for an attached host, and
/// [`SLUICE_REGISTRY`]'s with [`DOCKER_CONFIG`]'s, for a push of a folder.
#[derive(Clone)]
pub struct DriveStorePlace {
    pub state: PathBuf,
    pub accounts: Option<PathBuf>,
    pub job: Option<JobSync>,
    pub start: Starter,
    pub cloud: Option<String>,
    pub run_registry: Option<RunRegistry>,
}

/// What a pool's run gives its push of a folder
/// (a-run-ends-with-the-push-of-its-cache-entries): the registry's address,
/// [`SLUICE_REGISTRY`]'s value as the process holds it, empty or no text
/// among them, and the folder of the Docker configuration that holds the
/// run's one login, `DOCKER_CONFIG`'s, where it is set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRegistry {
    pub address: OsString,
    pub docker_config: Option<OsString>,
}

impl RunRegistry {
    /// What a run gives by the process's settings, each as `setting` gives
    /// it; none where [`SLUICE_REGISTRY`] is not set.
    fn given(setting: impl Fn(&str) -> Option<OsString>) -> Option<RunRegistry> {
        Some(RunRegistry {
            address: setting(SLUICE_REGISTRY)?,
            docker_config: setting(DOCKER_CONFIG),
        })
    }
}

impl DriveStorePlace {
    /// The place for a host whose bindings file is `file`: timber's state
    /// folder under this process's `XDG_STATE_HOME`, or under `home`
    /// where that is unset or empty; the GitHub Actions job of this
    /// process's settings ([`JobSync::process`]); the accounts folder
    /// beside `file`'s ([`accounts_beside`]), and none in a job, whose
    /// store reads no `host.toml`; and this binary's `timber serve`,
    /// detached, started in the state folder. Absent naming both variables
    /// where neither places the state folder.
    pub fn of(file: &Path, home: Option<&Path>) -> SeamResult<DriveStorePlace> {
        let state = crate::commands::serve::host::state(
            std::env::var_os("XDG_STATE_HOME").as_deref(),
            home,
        )
        .ok_or_else(|| {
            SeamError::absent(
                &Source::new(Seam::DriveStore, "drive"),
                "binding of the drive store: neither XDG_STATE_HOME nor HOME is set to place \
                 timber's state folder",
            )
        })?;
        let job = JobSync::process();
        Ok(DriveStorePlace {
            start: client::detached(state.clone()),
            accounts: accounts_beside(file).filter(|_| job.is_none()),
            job,
            state,
            cloud: std::env::var(cloud::TIMBER_CLOUD).ok(),
            run_registry: RunRegistry::given(|setting| std::env::var_os(setting)),
        })
    }
}

/// The accounts folder of flume's configuration beside the bindings file
/// `file`: `flume/accounts/` in the folder that holds `timber/`, each
/// account's `host.toml` naming the drives whose stores sync
/// (a-hosts-attachment-lies-in-flumes-configuration-folder).
pub fn accounts_beside(file: &Path) -> Option<PathBuf> {
    let config = file.parent()?.parent()?;
    Some(config.join("flume").join("accounts"))
}

/// [`bind`] for the drive `drive`, whose store the drive store is, kept where
/// `place` says (timber-takes-the-named-drive-else-its-repositorys-else-the-default).
/// In a job, a drive other than `local` is refused where weir does not
/// take `TIMBER_CLOUD`, before anything is read, and a writing command's
/// binding reaches its store, failing where it cannot
/// (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).
pub fn bind_in(
    file: &Path,
    home: Option<&Path>,
    xdg_data_home: Option<&OsStr>,
    repository: &Path,
    command: For,
    drive: &weir_resident::store::DriveId,
    place: &DriveStorePlace,
) -> SeamResult<Binding> {
    if let Some(job) = place
        .job
        .as_ref()
        .filter(|_| !crate::profiles::drive_store::drive::open::is_local(drive))
    {
        job.cloud()?;
    }
    let bindings = read(file, home)?;
    // Promote binds no signer to sign a claim: it asks a person's move and
    // records the one a member signed on their own device, so neither
    // `[signing]` nor the given host key signs for it, and no host's key
    // stands for the person (only-the-gate-accepts-or-promotes,
    // a-member-signs-with-a-short-lived-key-on-their-device); the host's
    // signer signs its store's head alone, through the binding's heads.
    let given_signing;
    let signing = match (&bindings.signing, command) {
        (_, For::Status | For::Qualify | For::Policy | For::Prune | For::Promote | For::Init) => {
            None
        }
        (Some(signing), _) => Some(signing),
        (None, For::Publish | For::Follow | For::Apply) => {
            let data = data(xdg_data_home, home).ok_or_else(|| {
                SeamError::absent(
                    &source(file),
                    format!(
                        "binding of the signer: neither XDG_DATA_HOME nor HOME is set to place \
                         {}",
                        profiles::signer::HOST_KEY
                    ),
                )
            })?;
            given_signing = profiles::signer::given(&data)?;
            Some(&given_signing)
        }
        (None, _) => None,
    };
    // The host's signer of each store's head: the one a publish, a follow
    // or an apply signs its claims by; for a promote, a rebuild and a policy's
    // signature, which sign no claim, `[signing]`'s or the given host key, held by the
    // binding's heads alone and never made for a head; none where the
    // given key's name cannot be read, so the act stands and writes no
    // head (each-store-writes-its-signed-head-into-the-ledger).
    let head_given;
    let head_signing = match command {
        For::Publish | For::Follow | For::Apply => signing,
        For::Promote | For::Rebuild | For::Policy => match &bindings.signing {
            Some(signing) => Some(signing),
            None => {
                head_given =
                    data(xdg_data_home, home).and_then(|data| profiles::signer::given(&data).ok());
                head_given.as_ref()
            }
        },
        _ => None,
    };
    // The Sigstore instance the workflow identity signs through and
    // verifies under: the one `[sigstore]` names, or the public-good
    // instance as the pinned crates carry it (118, 142, C.9).
    let instance = profiles::signer::instance(file, bindings.sigstore.as_ref())?;
    let mut trust = Vec::new();
    if command == For::Sync {
        trust.extend(profiles::signer::own(signing)?);
    }
    trust.extend(bindings.trust.iter().cloned());
    // Which store the command binds, by its drive
    // (timber-binds-the-registry-of-the-checkouts-drive): an account's
    // drive writes the registry that the cloud names, in a job with its
    // trade, once its store is reached, and on an attached host with the
    // sync token of the store that the serving process holds; a reader of
    // an account's drive binds none, reading each version where its record
    // names; a pool's push of a folder writes the registry its run gives; and
    // sync, the policy command and every command for a drive of no account
    // bind the file's `[store]`, or the given layout.
    let in_job = place.job.is_some() && !crate::profiles::drive_store::drive::open::is_local(drive);
    // A `host.toml` that does not read may name the drive, so a command that
    // writes a registry binds none, and a reader's bound store answers why.
    let attached_by = match (&place.job, &place.accounts) {
        (None, Some(folder)) => Accounts::at(folder).named(drive),
        _ => Ok(None),
    };
    let (attached, unread) = match attached_by {
        Ok(named) => (named.is_some(), None),
        Err(not) if command.writes_registry() => return Err(not),
        Err(not) => (false, command.reads_records().then_some(not)),
    };
    let of_account = in_job || attached;
    // A pool's run gives its push of a folder the registry, beside the
    // credential in the run's Docker configuration, so the push makes no
    // trade; in a job, an address that is empty is refused, since going on
    // would sign the push in as the job. A computer that is attached to an
    // account reads no such setting, whatever the drive: outside a job the
    // push signs in as the computer does, and in a job it is refused, with
    // the setting or without it, since a run's push never takes the job's
    // identity there.
    let computer = place.accounts.clone().or_else(|| accounts_beside(file));
    let on_attached = command == For::Folder
        && computer.is_some_and(|accounts| Accounts::at(&accounts).attach_this_computer());
    let given_by_run = match (command, &place.run_registry, place.job.is_some()) {
        (For::Folder, _, true) if on_attached => return Err(run_on_attached()),
        (For::Folder, Some(run), true) if run.address.is_empty() => return Err(run_of_no_address()),
        (For::Folder, Some(run), _) if !on_attached && !run.address.is_empty() => {
            Some(run_registry(file, repository, run)?)
        }
        _ => None,
    };
    let signed_in = of_account && given_by_run.is_none() && command.writes_registry();
    let (given_by_run, run_login) = given_by_run.unzip();
    let from_file = if signed_in {
        None
    } else if let Some(registry) = given_by_run {
        Some(Ok(registry))
    } else if let Some(not) = unread {
        Some(Err(not))
    } else if of_account && command.reads_records() {
        Some(Err(SeamError::absent(
            &Source::new(Seam::Store, "unbound"),
            format!(
                "binding of the store, which the account's drive {} binds none: it reads each \
                 version in the store its record names",
                drive.as_str()
            ),
        )))
    } else {
        Some(Ok(match &bindings.store {
            Some(store) => store.clone(),
            None => profiles::store::given(file, xdg_data_home, home)?,
        }))
    };
    let (landing, remote): (Box<dyn Landing>, _) = match &bindings.landing {
        Some(landing) => (
            profiles::landing::bind(landing, repository)?,
            profiles::landing::remote(landing)?,
        ),
        None if command.asks_no_landing() => (Box::new(NoLanding), None),
        None => profiles::landing::given(file, repository)?,
    };
    // A CI job starts no check, whatever drive it names
    // (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    let landing: Box<dyn Landing> = match command {
        For::Qualify if place.job.is_some() => Box::new(InJob(landing)),
        _ => landing,
    };
    // The repository the checkout is of, by its landing's remote, the
    // given landing's for a push before a landing whose file names none,
    // as the serving process names it: every store is bound for it, the
    // answer kept and not required (one-serving-process-answers-a-host).
    let named_repository = match (&bindings.landing, command) {
        (None, command) if command.asks_no_landing() => {
            profiles::landing::given_remote(file, repository)
                .and_then(|given| repository_named(repository, given.as_deref()))
        }
        _ => repository_named(repository, remote.as_deref()),
    };
    // Its address, which each claim names, by the same remote
    // (each-claim-that-timber-signs-names-its-repository-and-its-component).
    let address = Addressed {
        checkout: repository.to_path_buf(),
        remote: match (&bindings.landing, command) {
            (None, For::Left) => profiles::landing::given_remote(file, repository),
            _ => Ok(remote.clone()),
        },
        read: OnceLock::new(),
    };
    // A publish or a push makes the layout at its store's first
    // operation, through whichever binding of it is asked first.
    let make = command == For::Publish || command.pushes();
    // The drive store: timber's store for the drive, keeping the records of
    // the repository the landing's remote names, opened at its first
    // operation (timbers-records-are-events-of-its-store-for-each-drive).
    let client = Client::of(
        &place.state,
        drive,
        named_repository.clone(),
        &[],
        place.accounts.as_deref(),
        place.job.clone(),
        place.start.clone(),
    )
    .holding_for_each_act(matches!(
        command,
        For::Publish | For::Follow | For::Promote | For::Qualify
    ));
    // The host's trust domain's ledger, `ledger_local` of the data folder,
    // and the keys of it and of each account's ledger that the serving
    // process holds, each opened at its first read and never here, so a
    // command that reads no key opens no ledger and starts no process
    // (each-account-has-one-ledger-of-its-keys-and-its-stores-heads). The
    // reads go with the store, so an act after a wait on a person reads
    // them again.
    // The ledger is held for each read and each append alone, so a command
    // that runs on after a head's write leaves it to others, and it refuses
    // a head once an account's `host.toml` is in the accounts folder
    // (each-store-writes-its-signed-head-into-the-ledger,
    // a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen).
    let ledger =
        profiles::domain::LocalLedger::under(data(xdg_data_home, home).as_deref(), &place.state)
            .attached_in(place.accounts.as_deref())
            .each_call();
    let keys = HostKeys::new(
        &place.state,
        drive,
        ledger.clone(),
        place.accounts.as_deref(),
        place.job.is_some(),
        named_repository.clone(),
        place.start.clone(),
    );
    let client = client.letting_go(keys.let_go());
    // A job's writing command holds its store and reads it from its
    // source before it acts on anything, so a store it cannot reach ends
    // the command before it pushes, tags or moves anything; its runner
    // ends with the job.
    let writes = matches!(
        command,
        For::Publish | For::Rebuild | For::Promote | For::Follow | For::Apply | For::Policy
    );
    if place.job.is_some() && (writes || signed_in) {
        client.reach()?;
    }
    // How every registry the binding opens signs in: as the job, or as the
    // attached host, at the host of the cloud's own registry, whatever
    // registry the account names now, and through the host's Docker
    // configuration at every other. A reader on an attached host asks the
    // cloud which registry it marks hosted only where a registry asks for
    // the cloud's sign-in
    // (docker-credential-timber-signs-in-to-the-clouds-registry,
    // a-published-version-stays-where-it-was-published).
    let (bound_store, sign_in) = match from_file {
        Some(bound) => {
            // A job's reader whose store was reached signs in by its trade,
            // and one that made no trade yet at the own registry of the
            // job's cloud, where the job can ask an identity token; any
            // other binding reads the Docker configuration.
            let traded = client.registry().filter(|_| in_job);
            let sign_in = match (run_login, traded) {
                (Some(login), _) => login,
                (None, Some(registry)) => sign_in_at(&registry, place, &client)?,
                (None, None) if attached => SignIn::attached_host(Attached::new(
                    drive.as_str(),
                    cloud::cloud_of(place.cloud.as_deref()),
                    client.clone(),
                )),
                (None, None) => match &place.job {
                    Some(job) if in_job && command.reads_records() && job.gives_token().is_ok() => {
                        SignIn::at_own(Hosted::of_job(job)?)
                    }
                    _ => SignIn::default(),
                },
            };
            (bound, sign_in)
        }
        None => signed_in_registry(file, drive, place, &client, command)?,
    };
    let named = match (&bound_store, command) {
        (_, For::Policy | For::Init) | (Err(_), _) => Source::new(Seam::Store, "unbound"),
        (Ok(table), _) => profiles::store::named(table)?,
    };
    // The opener of the store each version's record names, for the
    // checkout's repository, opening the binding's own as `bound`
    // (a-published-version-stays-where-it-was-published).
    let recorded = profiles::store::recorded::Recorded::new(named_repository.clone())
        .binding(bound_store.clone())
        .signing_in(sign_in.clone());
    // The store bound: the table's, or, where the drive's account names no
    // registry, one whose every act answers so.
    let open = |make: bool, build: Option<&str>, push: bool| -> SeamResult<Box<dyn Store>> {
        match &bound_store {
            Ok(table) => profiles::store::bind_for(
                table,
                make,
                build,
                push,
                named_repository.clone(),
                &sign_in,
            ),
            Err(not) => Ok(Unopened::answering(not.clone())),
        }
    };
    let drive_store = || -> SeamResult<Box<dyn DriveStore>> { Ok(Box::new(client.clone())) };
    let (bound, drive_store, projections, targets) =
        if matches!(command, For::Status | For::Qualify) {
            // Status and qualify ask the drive store for the chains, the record and the
            // installations' reports; a store that cannot be opened answers why
            // at each operation, and neither asks it anything
            // (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
            let bound = open(false, None, false).unwrap_or_else(Unopened::answering);
            (bound, drive_store()?, BTreeMap::new(), BTreeMap::new())
        } else if command == For::Prune {
            // Prune lists and removes cache entries and signed results alone:
            // its store reaches the build profile's cache repository and
            // `cache/runs` as a push's does, and a layout is opened, never made
            // (prune-removes-each-cache-entry-once-its-keeping-time-has-passed,
            // a-host-pushes-only-the-cache-entries-of-its-own-tasks).
            let build = Some(profiles::build::name());
            let bound = open(false, build, true).unwrap_or_else(Unopened::answering);
            let drive_store: Box<dyn DriveStore> = Box::new(NoDriveStore(For::Prune));
            (bound, drive_store, BTreeMap::new(), BTreeMap::new())
        } else if command == For::Policy {
            let bound =
                Unopened::absent("binding of the store, which timber policy binds none".into());
            (bound, drive_store()?, BTreeMap::new(), BTreeMap::new())
        } else if command == For::Init {
            // Init asks each target the credentials its installation names,
            // which it reads from its own settings alone: every target is
            // bound as apply binds it, over a store never opened, and no
            // credential is read (timber-keeps-no-credential).
            let targets = profiles::target::bound(
                &NoStores::reaching,
                repository,
                named_repository.clone(),
                &bindings.adapters,
            )?;
            let drive_store: Box<dyn DriveStore> = Box::new(NoDriveStore(For::Init));
            (NoStores::unopened(), drive_store, BTreeMap::new(), targets)
        } else if command == For::Apply {
            // Apply judges the claims attached to the head's index, and each
            // target reads each version in the store its record names, through
            // an opener, a drive store and a bound store of its own; none is
            // made (a-reconciler-verifies-before-every-apply,
            // a-published-version-stays-where-it-was-published).
            let bound = open(false, None, false)?;
            let reaching = || -> SeamResult<Reaching> {
                Ok(Reaching {
                    stores: Box::new(recorded.clone()),
                    drive_store: Box::new(client.clone()),
                    store: open(false, None, false)?,
                })
            };
            let targets = profiles::target::bound(
                &reaching,
                repository,
                named_repository.clone(),
                &bindings.adapters,
            )?;
            (bound, drive_store()?, BTreeMap::new(), targets)
        } else {
            // A push's store, after a landing or of what a checkout left,
            // writes cache entries alone, into the bound build profile's cache
            // repository on a registry
            // (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
            if let (For::Rebuild, Ok(table)) = (command, &bound_store) {
                profiles::store::is_there(table)?;
            }
            let build = Some(profiles::build::name());
            let push = command.pushes();
            let bind = || open(make, build, push);
            let bound = bind()?;
            let cache = bind()?;
            let crates = bind()?;
            let packages = bind()?;
            (
                bound,
                drive_store()?,
                profiles::projection::bound(cache, crates, packages, repository),
                BTreeMap::new(),
            )
        };
    // Apply makes a target from the repository's definition of an
    // installation's adapter, through a store of its own, never made
    // (timber-meets-each-system-through-an-adapter); every other command
    // binds no adapter.
    let adapters: Box<dyn Adapters> = if command == For::Apply {
        let (recorded, client) = (recorded.clone(), client.clone());
        let (table, named) = (bound_store.clone(), named_repository.clone());
        let sign_in = sign_in.clone();
        Box::new(profiles::target::adapter::Made::new(
            Box::new(move || {
                Ok(Reaching {
                    stores: Box::new(recorded.clone()),
                    drive_store: Box::new(client.clone()),
                    store: match &table {
                        Ok(table) => profiles::store::bind_for(
                            table,
                            false,
                            None,
                            false,
                            named.clone(),
                            &sign_in,
                        )?,
                        Err(not) => Unopened::answering(not.clone()),
                    },
                })
            }),
            repository,
            named_repository.clone(),
        ))
    } else if command == For::Init {
        // Init asks a target made from a definition its credentials alone,
        // over a store never opened.
        Box::new(profiles::target::adapter::Made::new(
            Box::new(NoStores::reaching),
            repository,
            named_repository.clone(),
        ))
    } else {
        Box::new(NoAdapters(command))
    };
    // What weir's store on this host keeps for the repository's
    // installations, opened once an apply asks for a kept address or a
    // sign-in.
    let this_host = {
        let (state, named) = (place.state.clone(), named_repository.clone());
        move || {
            Ok(ThisHost::of(
                Box::new(OwnStore),
                state.clone(),
                named.clone()?,
            ))
        }
    };
    // A person's key is told on every host, by the keys of its ledgers,
    // after every other profile and signing nothing
    // (a-person-signs-each-act-with-the-key-itself).
    let mut signers = match command {
        For::Status | For::Qualify | For::Policy | For::Prune | For::Init => {
            profiles::signer::unreaching(&instance)
        }
        _ => profiles::signer::bind(signing, &instance),
    };
    signers.push(Box::new(PersonKey::new(Box::new(keys.clone()))));
    let git = timber_core::GitCommand::run_by(profiles::run::git);
    Ok(Binding {
        drive: drive.clone(),
        state: Some(place.state.clone()),
        seams: Seams {
            store: bound,
            build: profiles::build::bind(repository),
            landing,
            policy: profiles::policy::bind(repository),
            drive_store,
            domain: Box::new(ledger),
            keys: Box::new(keys),
            signers,
            // Each write's head signed by the host's signer, stamped by the
            // system's clock (each-store-writes-its-signed-head-into-the-ledger).
            heads: timber_seams::domain::Heads::new(
                head_signing.map(|signing| {
                    (
                        signing.signer(),
                        profiles::signer::head_signer(signing, &instance),
                    )
                }),
                seconds_now,
            ),
            projections,
            targets,
            adapters,
            credentials: match command {
                For::Apply => Box::new(SecretSpec::bound(match place.job.is_some() {
                    true => SignIns::Job(Box::new(job::sign_in)),
                    false => SignIns::Host(Box::new(this_host.clone())),
                })),
                _ => Box::new(NoCredentials(command)),
            },
            roots: Box::new(HostRoots {
                store: bound_store.clone(),
                sign_in,
                repository: named_repository.clone(),
                address,
                sluice: own_key::host_file(file),
                home: home.map(Path::to_path_buf),
                drive_store: client,
                named: named.clone(),
            }),
            tools: match command {
                For::Apply => Box::new(Tellers::new(Bound::here(
                    drive.as_str().to_string(),
                    repository,
                    named_repository.clone(),
                    recorded.clone(),
                ))),
                _ => Box::new(NoTools(command.word())),
            },
            stores: Box::new(recorded),
            kept: Box::new(Kept::of(|name| std::env::var_os(name), this_host)),
            ci: profiles::workflow::github::WORDS,
        },
        store: named,
        signer: signing.map(Signing::signer),
        trust,
        upstreams: match command {
            For::Sync => bindings.upstreams.clone(),
            _ => BTreeMap::new(),
        },
        landing_remote: remote,
        landing_profile: bindings.landing.as_ref().map(|table| table.key().into()),
        shared: std::sync::Arc::new(git),
        merges: std::sync::Arc::new(git),
    })
}

/// The roots of the host's store: the repository a registry is bound for,
/// the checkout's as [`repository_named`] answered it, its absent or
/// unreadable answer among them, and none for a layout, which places no
/// name by repository; and a root left bound with the store `[store]`
/// names under the same registry and root, carrying to the root that the
/// repository left it for and reading its cache entries and signed results,
/// and the drive store of the root left's records in the same
/// drive's store, apart from the bound root's, with the store's source
/// (a-root-left-refuses-every-write-of-history). Where no store is bound,
/// as for a drive whose account names no registry, every act answers as
/// the store does. The root left's registry signs in as the bound one
/// does.
struct HostRoots {
    store: Result<Table, SeamError>,
    sign_in: SignIn,
    repository: SeamResult<RepositoryName>,
    address: Addressed,
    /// The host file of this computer's own sluice, read where a result asks
    /// for the key that it names.
    sluice: Option<PathBuf>,
    home: Option<PathBuf>,
    drive_store: Client,
    named: Source,
}

/// The address of the repository that the checkout at `checkout` is of, by its
/// landing's remote, read once and only where a command asks for it, since an
/// SSH address starts ssh.
struct Addressed {
    checkout: PathBuf,
    remote: SeamResult<Option<String>>,
    read: OnceLock<SeamResult<Option<timber_seams::Address>>>,
}

impl Addressed {
    fn read(&self) -> SeamResult<Option<timber_seams::Address>> {
        let read = || address_named(&self.checkout, self.remote.clone()?.as_deref());
        self.read.get_or_init(read).clone()
    }
}

impl Roots for HostRoots {
    fn bound(&self) -> SeamResult<Option<RepositoryName>> {
        match &self.store {
            Ok(table) if table.key() == "registry" => self.repository.clone().map(Some),
            Ok(_) => Ok(None),
            Err(not) => Err(not.clone()),
        }
    }

    fn left(&self, from: &RepositoryName, to: &RepositoryName) -> SeamResult<RootLeft> {
        let table = self.store.as_ref().map_err(Clone::clone)?;
        let build = profiles::build::name();
        let store = profiles::store::left(table, from, to, build, &self.sign_in)?;
        Ok(RootLeft {
            store,
            drive_store: Box::new(self.drive_store.for_root(from)),
            source: self.named.clone(),
        })
    }

    fn address(&self) -> SeamResult<Option<timber_seams::Address>> {
        self.address.read()
    }

    fn results_key(&self) -> SeamResult<Option<timber_seams::domain::KeyLine>> {
        match &self.sluice {
            Some(file) => own_key::own_key(file, self.home.as_deref()),
            None => Ok(None),
        }
    }
}

/// The store an account's drive binds, and the sign-in every registry of
/// the binding takes ([`sign_in_at`]): the registry that the cloud names, in
/// a job by the trade's answer, once its store is reached and its trade made
/// ([`Client::registry`]), and on an attached host with the sync token of
/// the drive's store, asked of the serving process once for each binding
/// ([`Client::attached_registry`]). It is given in the cloud's form, its
/// `name`, the drive's `path` in it and `hosted`, and bound at its root
/// `<name>/<path>` as `[store] registry` binds one, the file's `[store]` not
/// read. Where the account names none, no store is bound, every act refused
/// [`Why::NoRegistry`] naming the drive; and where the cloud named no
/// registry in that form, the binding is unreadable naming the cloud, and
/// the value where it named one, with nothing bound
/// (timber-binds-the-registry-of-the-checkouts-drive). On an attached host,
/// a push to a registry that is not hosted is refused naming it, with no
/// Docker configuration read
/// (an-outside-registry-is-reached-with-the-callers-own-credential).
fn signed_in_registry(
    file: &Path,
    drive: &weir_resident::store::DriveId,
    place: &DriveStorePlace,
    client: &Client,
    command: For,
) -> SeamResult<(Result<Table, SeamError>, SignIn)> {
    let named = match &place.job {
        Some(_) => client.registry().unwrap_or(JobRegistry::Unnamed(None)),
        None => client.attached_registry(None)?,
    };
    let sign_in = sign_in_at(&named, place, client)?;
    let of_drive = || {
        Source::new(
            Seam::Store,
            format!("registry of the drive {}", drive.as_str()),
        )
    };
    let store = match named {
        JobRegistry::Named(signed) if place.job.is_none() && command.pushes() && !signed.hosted => {
            return Err(SeamError::refused(
                &of_drive(),
                Why::Said,
                Some(format!(
                    "the account's registry {} is not the cloud's own, and a host's push signs in \
                     to the cloud's own registry alone, so nothing was pushed; a job pushes there \
                     with a credential of its own",
                    signed.root()
                )),
            ))
        }
        JobRegistry::Named(signed) => Ok(Table::given(
            file,
            "store",
            "registry",
            toml::Value::String(signed.root()),
        )),
        JobRegistry::None => Err(SeamError::refused(
            &of_drive(),
            Why::NoRegistry {
                drive: drive.as_str().to_string(),
            },
            None,
        )),
        JobRegistry::Unnamed(value) => return Err(unnamed(drive, place, value)?),
    };
    Ok((store, sign_in))
}

/// What a binding answers where the cloud named no registry for `drive` in
/// its form, `value` what it named, if anything.
fn unnamed(
    drive: &weir_resident::store::DriveId,
    place: &DriveStorePlace,
    value: Option<String>,
) -> SeamResult<SeamError> {
    let (named_by, answer, form) = match &place.job {
        Some(job) => {
            let origin = job.cloud()?.as_str().to_string();
            let answer = format!("{origin}'s answer to the job's trade");
            let form = format!("{} answers one", cloud::TRADE);
            (origin, answer, form)
        }
        None => (
            "the cloud".to_string(),
            "the cloud's answer to the ask for its store's sync token".to_string(),
            "that answer gives one".to_string(),
        ),
    };
    Ok(SeamError::unreadable(
        &cloud::cloud_source(),
        format!(
            "the registry of the drive {}, as {answer} names it",
            drive.as_str()
        ),
        Some(match value {
            Some(value) => format!(
                "{named_by} named {value}, which is not a registry's name, path and hosted, as {form}"
            ),
            None => format!("{named_by} named no registry"),
        }),
    ))
}

/// The sign-in every registry an account's drive's binding opens takes,
/// where the cloud named `registry` for the drive
/// (docker-credential-timber-signs-in-to-the-clouds-registry,
/// a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token):
/// a job's own, with its identity token for the job's cloud's origin, or the
/// attached host's, with its registry statement for timber's cloud's, never
/// for the origin its `host.toml` names. It is for one host: the registry's,
/// the part of its `name` before its first `/`, where it is marked hosted,
/// and that of the cloud's own registry otherwise, which holds each version
/// published there before the account named another
/// (a-published-version-stays-where-it-was-published). Any other registry
/// signs in through the host's Docker configuration.
fn sign_in_at(
    registry: &JobRegistry,
    place: &DriveStorePlace,
    client: &Client,
) -> SeamResult<SignIn> {
    let cloud = || match &place.job {
        Some(job) => job.cloud().cloned(),
        None => {
            cloud::cloud_of(place.cloud.as_deref()).map_err(|words| cloud::cloud_refused(&words))
        }
    };
    let asks = match &place.job {
        Some(job) => Asks::Job(job.clone()),
        None => Asks::Host(client.clone()),
    };
    Ok(match registry {
        JobRegistry::Named(signed) if signed.hosted => {
            SignIn::hosted(Hosted::new(signed.host(), cloud()?, asks))
        }
        // An outside registry needs no cloud, so an address that is none
        // stops nothing.
        _ => SignIn::at_own(cloud().ok().and_then(|cloud| Hosted::own(cloud, asks))),
    })
}

/// A refusal of a run's push with `said`, before a token is asked or
/// anything is sent.
fn run_refused(said: String) -> SeamError {
    SeamError::refused(&Source::new(Seam::Host, "run"), Why::Said, Some(said))
}

/// The refusal of a push of a folder in a job on a computer that is attached
/// to an account.
fn run_on_attached() -> SeamError {
    run_refused(format!(
        "this computer is attached to an account, so in a job a run's registry, \
         {SLUICE_REGISTRY}, is not read here, and a push of a folder never signs in as the job, \
         so nothing was sent"
    ))
}

/// The refusal of a run's push in a job whose run gives an empty address.
fn run_of_no_address() -> SeamError {
    run_refused(format!(
        "{SLUICE_REGISTRY} is set and empty, so the run names no registry, and its push never \
         goes on to sign in as the job, so nothing was sent"
    ))
}

/// The registry that a pool's run gives its push of a folder, at the value
/// of [`SLUICE_REGISTRY`], as `[store] registry` binds one, and the sign-in
/// with the run's one login; unreadable naming the variable and its value
/// where it is no registry's host and root. Refused naming
/// [`DOCKER_CONFIG`] and the registry's host, with nothing sent, where that
/// setting names no folder whose configuration itself holds a login for the
/// host: a run's push takes no other login of the computer it runs on.
/// Refused naming the setting and its folder too, before the folder is read,
/// where that is no absolute path or lies in the checkout of `repository`,
/// which the run's checks write.
fn run_registry(file: &Path, repository: &Path, run: &RunRegistry) -> SeamResult<(Table, SignIn)> {
    let unread = |said: String| {
        SeamError::unreadable(
            &Source::new(Seam::Host, "run"),
            format!(
                "{SLUICE_REGISTRY}, the registry that the run gives its push, {}",
                run.address.display()
            ),
            Some(said),
        )
    };
    let address = run
        .address
        .to_str()
        .ok_or_else(|| unread("it is not UTF-8 text".into()))?;
    let registry = Registry::new(address).map_err(|not| {
        unread(match not {
            SeamError::Refused(refused) => refused.said.unwrap_or_else(|| refused.why.to_string()),
            not => not.to_string(),
        })
    })?;
    let folder = PathBuf::from(run.docker_config.clone().unwrap_or_default());
    if !folder.as_os_str().is_empty() {
        let refused = |why: &str| {
            run_refused(format!(
                "{DOCKER_CONFIG} names {}, {why}, so nothing was read there and nothing was sent",
                folder.display()
            ))
        };
        if !folder.is_absolute() {
            return Err(refused("which is no absolute path"));
        }
        if lies_in_checkout(&folder, repository) {
            return Err(refused(
                "which lies in the checkout, where a run's checks write",
            ));
        }
    }
    registry.held_by_a_run(&folder)?;
    let table = Table::given(file, "store", "registry", address.into());
    Ok((table, SignIn::of_a_run(folder)))
}

/// Whether the absolute path `folder` lies in the working tree that holds
/// `repository`: by its names, `.` and `..` taken out, or once each symlink
/// of it is followed, so neither a symlink into the tree nor one that the
/// tree holds lies outside it.
fn lies_in_checkout(folder: &Path, repository: &Path) -> bool {
    let real = |path: &Path| path.canonicalize().ok();
    let tree = History::working_tree_of(repository)
        .ok()
        .or_else(|| real(repository))
        .unwrap_or_else(|| repository.to_path_buf());
    let mut named = PathBuf::new();
    for part in folder.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                named.pop();
            }
            part => named.push(part),
        }
    }
    real(folder).is_some_and(|folder| folder.starts_with(&tree))
        || named
            .ancestors()
            .any(|at| at == tree || real(at).is_some_and(|at| at.starts_with(&tree)))
}

/// The remote of the landing the host binds in the repository at
/// `repository`: the one `[landing]` names where the file at `file`
/// names it, and the given landing's remote where it names none or there
/// is no file (the-host-binds-its-seams-in-one-file,
/// one-serving-process-answers-a-host). It reads the file and binds
/// nothing.
pub fn landing_remote(
    file: &Path,
    home: Option<&Path>,
    repository: &Path,
) -> SeamResult<Option<String>> {
    match &read(file, home)?.landing {
        Some(landing) => profiles::landing::remote(landing),
        None => profiles::landing::given_remote(file, repository),
    }
}

/// The repository the checkout at `checkout` is of, by the owner and name
/// the address of its landing's remote, `remote`, ends in
/// (one-serving-process-answers-a-host). Absent where the landing has no
/// remote or the remote no address, and unreadable naming the remote and
/// its address where it ends in no owner and name. It reads the
/// checkout's history and writes nothing.
pub fn repository_named(checkout: &Path, remote: Option<&str>) -> SeamResult<RepositoryName> {
    let remote = remote.ok_or_else(|| {
        SeamError::absent(
            &Source::history(checkout.display()),
            "remote of the landing, which neither [landing] nor the repository names",
        )
    })?;
    let history = History::open(checkout)?;
    let url = history.remote_url(remote)?.ok_or_else(|| {
        SeamError::absent(
            &Source::history(remote),
            format!("address of the remote {remote}"),
        )
    })?;
    RepositoryName::from_remote(&url).ok_or_else(|| {
        SeamError::unreadable(
            &Source::history(remote),
            format!("an owner and a name in the address of the remote {remote}, {url}"),
            None,
        )
    })
}

/// The address of the repository that the checkout at `checkout` is of, as
/// its landing's remote, `remote`, is written in git's configuration, with an
/// SSH address's host the one that ssh says: none where the landing has no
/// remote, or one that gives no address, and unreadable where the
/// configuration does not read or sends git to another repository, and where
/// ssh says no host or one with no name
/// (each-claim-that-timber-signs-names-its-repository-and-its-component).
pub fn address_named(
    checkout: &Path,
    remote: Option<&str>,
) -> SeamResult<Option<timber_seams::Address>> {
    let Some(remote) = remote else {
        return Ok(None);
    };
    profiles::repository_address::of_checkout(checkout, remote)
}

/// The drive store alone, where a command's binding could not be made: the
/// store of `drive` in the state folder this process's `XDG_STATE_HOME`
/// or `HOME` places, keeping the records of the repository the checkout
/// at `repository`'s given landing remote names, the bindings file not
/// read, so a broken file leaves every record readable
/// (every-record-is-readable-with-no-timber-process-running).
pub fn drive_store_alone(
    repository: &Path,
    drive: &weir_resident::store::DriveId,
) -> SeamResult<Client> {
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from);
    let file = path(
        std::env::var_os("XDG_CONFIG_HOME").as_deref(),
        home.as_deref(),
    )
    .ok_or_else(|| {
        SeamError::absent(
            &Source::new(Seam::Host, "bindings"),
            format!("bindings file: neither XDG_CONFIG_HOME nor HOME is set to place {FILE}"),
        )
    })?;
    let place = DriveStorePlace::of(&file, home.as_deref())?;
    let remote = profiles::landing::given_remote(&file, repository)?;
    Ok(Client::of(
        &place.state,
        drive,
        repository_named(repository, remote.as_deref()),
        &[],
        place.accounts.as_deref(),
        place.job,
        place.start,
    ))
}

/// The binding for `command` in the repository at `repository`, from the
/// bindings file this process's `XDG_CONFIG_HOME` or `HOME` places, the
/// given layout under its `XDG_DATA_HOME` or `HOME`, and the drive store the
/// store of the drive the command takes, `drive` the one it names by `by`
/// ([`command_drive`]), in the state folder its `XDG_STATE_HOME` or `HOME`
/// places; absent naming both variables where neither is set. Outside a CI
/// job it says on standard error which drive that is and what gave it, and a
/// command that records is refused where it would begin the repository's
/// history again beside the one in `local`
/// ([`taken::begins_no_second_history`]).
pub fn load(repository: &Path, command: For, drive: Option<&str>, by: &str) -> SeamResult<Binding> {
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from);
    let xdg = std::env::var_os("XDG_CONFIG_HOME");
    let file = path(xdg.as_deref(), home.as_deref()).ok_or_else(|| {
        SeamError::absent(
            &Source::new(Seam::Host, "bindings"),
            format!("bindings file: neither XDG_CONFIG_HOME nor HOME is set to place {FILE}"),
        )
    })?;
    let data = std::env::var_os("XDG_DATA_HOME");
    let place = DriveStorePlace::of(&file, home.as_deref())?;
    let taken = command_drive(repository, drive)?;
    if place.job.is_none() {
        eprintln!("{}", taken.line_naming(by));
        if command.adds_to_a_history() && taken.may_split(&place.state) {
            if let Some(repository) = remote_repository(&file, home.as_deref(), repository)? {
                taken::begins_no_second_history(
                    &taken,
                    &repository,
                    &place.state,
                    place.accounts.as_deref(),
                    &place.start,
                )?;
            }
        }
    }
    bind_in(
        &file,
        home.as_deref(),
        data.as_deref(),
        repository,
        command,
        &taken.id,
        &place,
    )
}

/// The drive that a command in the checkout at `checkout` takes, `named` its
/// `--drive`, by this process's settings: in a CI job, `named`, else
/// `TIMBER_DRIVE`, else `local`, with no `host.toml` read; and on a computer
/// by weir's rule over the `host.toml` files beside the bindings file
/// (timber-takes-the-named-drive-else-its-repositorys-else-the-default,
/// every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml).
pub fn command_drive(checkout: &Path, named: Option<&str>) -> SeamResult<Taken> {
    let variable = std::env::var(TIMBER_DRIVE).ok();
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from);
    let file = path(
        std::env::var_os("XDG_CONFIG_HOME").as_deref(),
        home.as_deref(),
    );
    let folder = file
        .as_deref()
        .and_then(accounts_beside)
        .and_then(|accounts| accounts.parent().map(Path::to_path_buf));
    match (file, folder) {
        (Some(file), Some(folder)) if JobSync::process().is_none() => {
            taken::on_computer(named, variable.as_deref(), &folder, || {
                remote_repository(&file, home.as_deref(), checkout)
            })
        }
        _ => taken::in_job(named, variable.as_deref()),
    }
}

/// The repository of the remote of the checkout at `checkout`, the one its
/// landing reads: none where it has no remote, or one whose address ends in
/// no owner and name. A bindings file that does not read leaves the given
/// landing's remote, so each record stays readable
/// (every-record-is-readable-with-no-timber-process-running).
fn remote_repository(
    file: &Path,
    home: Option<&Path>,
    checkout: &Path,
) -> SeamResult<Option<RepositoryName>> {
    let remote = landing_remote(file, home, checkout)
        .or_else(|_| profiles::landing::given_remote(file, checkout))?;
    Ok(repository_named(checkout, remote.as_deref()).ok())
}

/// The moment now by the system's clock, in seconds since the Unix epoch,
/// which stamps each store's head.
fn seconds_now() -> u64 {
    crate::clock::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}
