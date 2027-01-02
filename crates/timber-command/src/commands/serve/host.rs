//! What the host keeps for its one serving process
//! (every-record-is-readable-with-no-timber-process-running,
//! one-serving-process-answers-a-host): the state directory,
//! `$XDG_STATE_HOME/timber` or `~/.local/state/timber`; in it the file
//! of the repositories a checkout named, owner and name with the path of
//! the checkout that last named each, a TOML file any reader opens; and
//! the serving process found at its address, or started where none
//! answers.
//!
//! The file is read on each request and written only by a checkout
//! naming its repository, under a lock of its own, by a temporary file
//! renamed over it, so a reader never sees half of it. It is not rebuilt
//! from the store and git: the next checkout to name its repository
//! writes its entry again, and until then the process answers that
//! repository absent, never a wrong answer.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Read as _, Write as _};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use timber_core::{origin, place, serves, History, Layouts, RepositoryName};
use timber_seams::domain::KeyLine;
use timber_seams::{Seam, SeamError, SeamResult, Signer, SignerId, Source};
use weir_resident::store::DriveId;

use super::Bind;
use crate::bindings::{self, For};
use crate::profiles::domain::{telling, LocalLedger};
use crate::profiles::drive_store::drive::job::TIMBER_CLOUD;
use crate::profiles::drive_store::drive::open::local;
use crate::profiles::drive_store::drive::protocol::Holder;
use crate::profiles::drive_store::drive::reach::{Asking, Reaching};
use crate::profiles::signer;
use crate::version;
use crate::Binding;

/// The file of the repositories a checkout named, in the state directory.
pub const REPOSITORIES: &str = "repositories";

/// The lock a checkout holds while it names its repository.
const NAMING: &str = "repositories.lock";

/// The lock the serving process holds for as long as it runs.
pub const SERVING: &str = "serve.lock";

/// How long an asker waits for any answer at the address.
const ASKED: Duration = Duration::from_secs(1);

/// How often an asker that started the process asks again, and for how
/// long.
const AGAIN: Duration = Duration::from_millis(100);
const STARTING: Duration = Duration::from_secs(5);

/// The host as the serving process and its askers read it: the state
/// directory, the bindings file's path, the home its `~/` paths are
/// expanded against, and the data directory the given layout is under
/// (the-host-binds-its-seams-in-one-file). `timber serve` and `timber
/// status --page` read them from the environment once; a test gives
/// temporary directories, so it reads no file of the host running it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host {
    pub state: PathBuf,
    pub config: PathBuf,
    pub home: Option<PathBuf>,
    pub data: Option<PathBuf>,
    /// `TIMBER_CLOUD`'s value, where it is set.
    pub cloud: Option<String>,
}

impl Host {
    /// The host this process's `XDG_STATE_HOME`, `XDG_CONFIG_HOME`,
    /// `XDG_DATA_HOME` and `HOME` place; absent naming them where none places a directory.
    pub fn of_environment() -> SeamResult<Host> {
        let home = std::env::var_os("HOME")
            .filter(|home| !home.is_empty())
            .map(PathBuf::from);
        let unplaced = |what: &str| {
            SeamError::absent(
                &Source::new(Seam::Host, "serve"),
                format!("{what}: neither its variable nor HOME is set"),
            )
        };
        let state = state(
            std::env::var_os("XDG_STATE_HOME").as_deref(),
            home.as_deref(),
        )
        .ok_or_else(|| unplaced("state directory, XDG_STATE_HOME"))?;
        let config = bindings::path(
            std::env::var_os("XDG_CONFIG_HOME").as_deref(),
            home.as_deref(),
        )
        .ok_or_else(|| unplaced("bindings file, XDG_CONFIG_HOME"))?;
        let data = std::env::var_os("XDG_DATA_HOME")
            .filter(|data| !data.is_empty())
            .map(PathBuf::from);
        Ok(Host {
            state,
            config,
            home,
            data,
            cloud: std::env::var(TIMBER_CLOUD).ok(),
        })
    }

    /// The host whose state folder is `state`, with no bindings file, for a
    /// test.
    #[cfg(test)]
    pub(crate) fn of_state(state: &Path) -> Host {
        Host {
            state: state.to_path_buf(),
            config: state.join("config/timber/config.toml"),
            home: None,
            data: None,
            cloud: None,
        }
    }

    /// Status's binding in the checkout at `checkout`, from this host's
    /// bindings file or, where it has none, from the givens
    /// (a-host-with-no-bindings-file-is-bound-to-the-givens).
    pub fn bind(&self, checkout: &Path) -> SeamResult<Binding> {
        self.bind_for(checkout, For::Status)
    }

    /// The binding `command` is made in the checkout at `checkout`, from
    /// this host's bindings file or, where it has none, from the givens
    /// (a-host-with-no-bindings-file-is-bound-to-the-givens): a served
    /// layout's is sync's, whose projections and trust render a version
    /// the layout lacks as a sync would.
    ///
    /// Its drive store is the store of the drive the entry naming the checkout
    /// names, so a repository's page is read from the store its command
    /// read ([`drive_for`]).
    pub fn bind_for(&self, checkout: &Path, command: For) -> SeamResult<Binding> {
        self.bind_of(checkout, command, &drive_for(self, checkout))
    }

    /// [`Host::bind_for`] with the store of `drive` as its drive store,
    /// whatever drive the entry naming the checkout names: a repository in
    /// two drives has one entry, of the drive its last command read.
    pub fn bind_of(&self, checkout: &Path, command: For, drive: &DriveId) -> SeamResult<Binding> {
        bindings::bind_in(
            &self.config,
            self.home.as_deref(),
            self.data.as_deref().map(Path::as_os_str),
            checkout,
            command,
            drive,
            &bindings::DriveStorePlace {
                state: self.state.clone(),
                accounts: self.accounts(),
                job: None,
                start: crate::profiles::drive_store::drive::client::detached(self.state.clone()),
                cloud: self.cloud.clone(),
                run_registry: None,
            },
        )
    }

    /// The ledger of this host's own trust domain, not yet opened.
    pub fn ledger(&self) -> LocalLedger {
        LocalLedger::under(self.data_folder().as_deref(), &self.state)
    }

    /// The host's signer, by which each store's head is signed, and the
    /// identity it signs as: the one `[signing]` names, or the given host key,
    /// which this does not make.
    pub fn signer(&self) -> SeamResult<(SignerId, Box<dyn Signer>)> {
        let (signing, sigstore) = self.signing()?;
        let instance = signer::instance(&self.config, sigstore.as_ref())?;
        Ok((signing.signer(), signer::head_signer(&signing, &instance)))
    }

    /// The name this host signs as and its key's public half, the given key
    /// made where none is there, as `timber init` registers it; none where
    /// it signs with a key service's key or none ([`signer::own_key`]).
    pub fn own_key(&self) -> SeamResult<Option<(SignerId, KeyLine)>> {
        signer::own_key(&self.signing()?.0)
    }

    /// Why this host signs no store's head ([`signer::signs_no_head`]); none
    /// where its key signs one.
    pub fn signs_no_head(&self) -> SeamResult<Option<String>> {
        Ok(signer::signs_no_head(&self.signing()?.0))
    }

    /// What this host signs with, and the Sigstore instance its file names.
    fn signing(&self) -> SeamResult<(signer::Signing, Option<signer::Sigstore>)> {
        let bound = bindings::read(&self.config, self.home.as_deref())?;
        let signing = match bound.signing {
            Some(signing) => signing,
            None => {
                let data = self.data_folder().ok_or_else(|| {
                    SeamError::absent(
                        &source(&self.config),
                        "binding of the signer: neither XDG_DATA_HOME nor HOME is set to place the host's key",
                    )
                })?;
                signer::given(&data)?
            }
        };
        Ok((signing, bound.sigstore))
    }

    /// The user's data directory, if a variable places it.
    fn data_folder(&self) -> Option<PathBuf> {
        bindings::data(
            self.data.as_deref().map(Path::as_os_str),
            self.home.as_deref(),
        )
    }

    fn repositories(&self) -> PathBuf {
        self.state.join(REPOSITORIES)
    }

    /// The accounts folder of flume's configuration beside the bindings
    /// file's: `flume/accounts/` in the folder that holds `timber/`, each
    /// account's `host.toml` naming the drives whose stores sync
    /// (a-hosts-attachment-lies-in-flumes-configuration-folder).
    pub fn accounts(&self) -> Option<PathBuf> {
        bindings::accounts_beside(&self.config)
    }
}

/// The state directory: `timber` under `xdg_state_home` where it is set
/// and not empty, else `~/.local/state/timber` under `home`.
pub fn state(xdg_state_home: Option<&OsStr>, home: Option<&Path>) -> Option<PathBuf> {
    let state = match xdg_state_home {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => home?.join(".local/state"),
    };
    Some(state.join("timber"))
}

/// One repository's entry: the checkout that last named it, and the
/// drive whose store that command read, from which its page is read; an
/// entry that names none reads the drive `local`
/// (timber-takes-the-named-drive-else-its-repositorys-else-the-default).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    checkout: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    drive: Option<String>,
}

impl Entry {
    /// The drive the entry names, `local` where it names none or one of no
    /// drive's form.
    fn drive(&self) -> DriveId {
        self.drive
            .as_deref()
            .and_then(|drive| DriveId::new(drive).ok())
            .unwrap_or_else(local)
    }
}

/// The file as it is held, keyed by `owner/name`.
type Named = BTreeMap<String, Entry>;

fn source(path: &Path) -> Source {
    Source::host(path)
}

/// The file at `path`; empty where there is none, unreadable with the
/// system's or the parser's words otherwise.
fn read(path: &Path) -> SeamResult<Named> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Named::new()),
        Err(e) => {
            return Err(SeamError::unreadable(
                &source(path),
                path.display().to_string(),
                Some(e.to_string()),
            ))
        }
    };
    toml::from_str(&text).map_err(|e| {
        SeamError::unreadable(
            &source(path),
            path.display().to_string(),
            Some(e.to_string()),
        )
    })
}

fn written(path: &Path, e: io::Error) -> SeamError {
    SeamError::unreadable(
        &source(path),
        format!("{} as written", path.display()),
        Some(e.to_string()),
    )
}

/// `repository` named to the host's serving process by the checkout at
/// `checkout`, whose command read `drive`'s store, the one entry for it
/// naming that checkout and that drive; under the naming lock, held for
/// the read and the write.
pub fn name(
    host: &Host,
    repository: &RepositoryName,
    checkout: &Path,
    drive: &DriveId,
) -> SeamResult<()> {
    private(&host.state)?;
    let lock_path = host.state.join(NAMING);
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock_path)
        .map_err(|e| written(&lock_path, e))?;
    lock.lock().map_err(|e| written(&lock_path, e))?;
    let path = host.repositories();
    let mut named = read(&path)?;
    named.insert(
        repository.to_string(),
        Entry {
            checkout: checkout.to_path_buf(),
            drive: Some(drive.as_str().to_string()),
        },
    );
    let text = toml::to_string(&named).expect("the file of repositories is plain data");
    let beside = host
        .state
        .join(format!("{REPOSITORIES}.{}", std::process::id()));
    fs::write(&beside, text).map_err(|e| written(&beside, e))?;
    fs::rename(&beside, &path).map_err(|e| written(&path, e))?;
    drop(lock);
    Ok(())
}

/// The repository the checkout at `checkout` is of, by the owner and name
/// its landing's remote ends in: the remote `[landing]` names in `host`'s
/// bindings file, else the given landing's
/// (one-serving-process-answers-a-host). Absent where the landing has no
/// remote or the remote no address, and unreadable naming the remote and
/// its address where it ends in no owner and name. It reads the bindings
/// file and the checkout's history, and writes nothing.
pub fn repository_of(host: &Host, checkout: &Path) -> SeamResult<RepositoryName> {
    let remote = bindings::landing_remote(&host.config, host.home.as_deref(), checkout)?;
    bindings::repository_named(checkout, remote.as_deref())
}

/// What a repository none named answers.
fn unnamed(path: &Path, repository: &RepositoryName) -> SeamError {
    SeamError::absent(
        &source(path),
        format!(
            "repository {repository}: no command run in a checkout of it on this host has named it"
        ),
    )
}

/// The checkout `entry` names for `repository`, unreadable naming its
/// path where it is no repository.
fn checkout(repository: &RepositoryName, entry: &Entry) -> SeamResult<PathBuf> {
    match History::open(&entry.checkout) {
        Ok(_) => Ok(entry.checkout.clone()),
        Err(not) => {
            let said = match &not {
                SeamError::Unreadable(u) => u.said.clone(),
                _ => None,
            };
            Err(SeamError::unreadable(
                &source(&entry.checkout),
                format!(
                    "the checkout of {repository} at {}",
                    entry.checkout.display()
                ),
                said,
            ))
        }
    }
}

/// The checkout that last named `repository`: absent where none did,
/// unreadable naming the file with the parser's words where it cannot be
/// read, and naming the path where the checkout is gone
/// (absent-refused-and-unreadable-are-three-answers). It takes no lock
/// and writes nothing.
pub fn checkout_of(host: &Host, repository: &RepositoryName) -> SeamResult<PathBuf> {
    let path = host.repositories();
    let named = read(&path)?;
    let entry = named
        .get(&repository.to_string())
        .ok_or_else(|| unnamed(&path, repository))?;
    checkout(repository, entry)
}

/// A checkout that names `repository`, its owner and name compared
/// lowercased, as a drive's store spells a repository: absent and
/// unreadable as [`checkout_of`] answers. Where entries differ in case
/// alone, the first whose checkout is there.
pub fn checkout_of_any_case(host: &Host, repository: &RepositoryName) -> SeamResult<PathBuf> {
    let path = host.repositories();
    let spelled = repository.lowercased().to_string();
    let mut answer = Err(unnamed(&path, repository));
    for (key, entry) in read(&path)? {
        if key.to_lowercase() == spelled {
            answer = checkout(repository, &entry);
            if answer.is_ok() {
                break;
            }
        }
    }
    answer
}

/// The drive the entry naming the checkout at `checkout` names, whose
/// store its page is read from: `local` where no entry names the
/// checkout, or where the file cannot be read.
pub fn drive_for(host: &Host, checkout: &Path) -> DriveId {
    read(&host.repositories())
        .ok()
        .and_then(|named| {
            named
                .into_values()
                .find(|entry| entry.checkout == checkout)
                .map(|entry| entry.drive())
        })
        .unwrap_or_else(local)
}

/// Whether any checkout the host's file names holds a rendered layout
/// whose projection serves it: each checkout bound for sync by `bind`,
/// and each projection it binds that serves asked whether its layout's
/// place is present with its record
/// (one-serving-process-answers-a-host). A checkout gone or that cannot
/// be bound, or a file that cannot be read, holds none, so removing a
/// worktree or its layout lets the process end. It reads files and opens
/// no connection
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). No one asked,
/// so what the host's ledger tells a person waits for an answer.
pub fn serves_a_layout(host: &Host, bind: Bind<'_>) -> bool {
    telling::with_no_words(|| holds_a_served_layout(host, bind))
}

fn holds_a_served_layout(host: &Host, bind: Bind<'_>) -> bool {
    let Ok(named) = named(host) else {
        return false;
    };
    named.into_iter().any(|(_, checkout)| {
        let Ok(checkout) = checkout else {
            return false;
        };
        let (Ok(history), Ok(binding)) = (History::open(&checkout), bind(&checkout, For::Sync))
        else {
            return false;
        };
        let tree = history.workdir().unwrap_or_else(|| checkout.clone());
        let layouts = Layouts::at(&history);
        binding
            .seams
            .projections
            .iter()
            .any(|(ecosystem, projection)| {
                let at = place(&tree, ecosystem);
                at.is_dir()
                    && layouts.path(ecosystem).is_file()
                    && serves(
                        projection.as_ref(),
                        &at.display().to_string(),
                        &format!("{}{ecosystem}", origin()),
                    )
            })
    })
}

/// Every repository the file names, ordered by owner and name, each with
/// its checkout or why it cannot be read; none where there is no file,
/// and unreadable with the parser's words where it cannot be read.
pub fn named(host: &Host) -> SeamResult<Vec<(RepositoryName, SeamResult<PathBuf>)>> {
    let path = host.repositories();
    let mut all: Vec<(RepositoryName, SeamResult<PathBuf>)> = Vec::new();
    for (key, entry) in read(&path)? {
        let repository = key
            .split_once('/')
            .map(|(owner, name)| RepositoryName {
                owner: owner.to_string(),
                name: name.to_string(),
            })
            .filter(|r| !r.owner.is_empty() && !r.name.is_empty() && !r.name.contains('/'))
            .ok_or_else(|| {
                SeamError::unreadable(
                    &source(&path),
                    path.display().to_string(),
                    Some(format!("{key:?} names no owner and name")),
                )
            })?;
        let at = checkout(&repository, &entry);
        all.push((repository, at));
    }
    all.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(all)
}

/// The serving process as it names itself at its address
/// (one-serving-process-answers-a-host).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Serving {
    pub serving: String,
    /// The serving process's version, tree and build, which one that is
    /// older than them leaves out.
    #[serde(flatten)]
    pub named: Option<version::Named>,
    /// The tree again, under the key that an older asker needs to read the
    /// document. A serving process that is older than the tree gives its
    /// commit here.
    pub revision: String,
    pub pid: u32,
}

impl Serving {
    /// What this process answers with.
    pub fn ours() -> Serving {
        let named = version::ours();
        Serving {
            serving: SERVING_NAME.to_string(),
            revision: named.tree.clone(),
            named: Some(named),
            pid: std::process::id(),
        }
    }
}

/// The document a serving process answers `/serving.json` with.
pub const SERVING_NAME: &str = "timber";

fn asker(address: SocketAddr) -> Source {
    Source::new(Seam::Host, format!("serve at http://{address}"))
}

/// What one ask of `/serving.json` at `address` found.
enum Found {
    /// A process of timber's, of whichever home.
    Serving(Serving),
    /// What is no timber, and what it answered.
    Other(String),
    Nothing,
}

/// A connection an asker opens to an address: what it writes there and
/// reads back.
pub(crate) trait Connection: io::Read + io::Write {
    /// Whether the connection reaches the asker's own end, as one to a
    /// port nothing listens on can be handed.
    fn reaches_itself(&self) -> bool;

    /// Each read waits up to `wait` for an answer.
    fn wait_for_reads(&self, wait: Duration) -> io::Result<()>;
}

impl Connection for TcpStream {
    fn reaches_itself(&self) -> bool {
        self.local_addr().ok() == self.peer_addr().ok()
    }

    fn wait_for_reads(&self, wait: Duration) -> io::Result<()> {
        self.set_read_timeout(Some(wait))
    }
}

/// How an asker connects to an address, waiting up to a second for the
/// connection.
pub(crate) type Connect<'a> = &'a dyn Fn(SocketAddr) -> io::Result<Box<dyn Connection>>;

/// A connection over TCP, the one an asker on a host opens.
fn tcp(address: SocketAddr) -> io::Result<Box<dyn Connection>> {
    Ok(Box::new(TcpStream::connect_timeout(&address, ASKED)?))
}

/// The clock an asker that started the process paces its asking by.
pub(crate) trait Clock {
    /// The time since a moment of the clock's own.
    fn read(&self) -> Duration;

    /// The asker waits `pause` before it asks again.
    fn pause(&mut self, pause: Duration);
}

/// The host's clock: a pause sleeps.
struct HostClock(Instant);

impl Clock for HostClock {
    fn read(&self) -> Duration {
        self.0.elapsed()
    }

    fn pause(&mut self, pause: Duration) {
        std::thread::sleep(pause);
    }
}

/// One `GET /serving.json` at `address`, connected by `connect` and
/// waiting a second for any answer: nothing where the connection is
/// refused, reset or left unanswered, or reaches the asker itself; and
/// another where what answered is not timber's document.
fn ask(address: SocketAddr, connect: Connect<'_>) -> SeamResult<Found> {
    let mut stream = match connect(address) {
        Ok(stream) => stream,
        // Refused, or reset while a process is still starting to listen;
        // or left unanswered for the second, which is how macOS answers a
        // connection to a socket bound and not yet listening, as a
        // starting process's is between its bind and its listen, where
        // Linux refuses it. None answers there yet
        // (one-serving-process-answers-a-host).
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::TimedOut
            ) =>
        {
            return Ok(Found::Nothing)
        }
        Err(e) => {
            return Err(SeamError::unreadable(
                &asker(address),
                format!("the serving process at http://{address}"),
                Some(e.to_string()),
            ))
        }
    };
    // A port nothing listens on can be handed to the asker's own end of
    // the connection, which then reaches itself: nothing answers there.
    if stream.reaches_itself() {
        return Ok(Found::Nothing);
    }
    let mut answered = Vec::new();
    let asked = stream
        .wait_for_reads(ASKED)
        .and_then(|()| {
            stream.write_all(
                format!(
                    "GET /serving.json HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
                )
                .as_bytes(),
            )
        })
        .and_then(|()| stream.read_to_end(&mut answered));
    let answered = String::from_utf8_lossy(&answered).into_owned();
    if let Err(e) = asked {
        return Ok(Found::Other(format!("{e}: {answered}")));
    }
    let (head, body) = answered.split_once("\r\n\r\n").unwrap_or((&answered, ""));
    let ok = head
        .lines()
        .next()
        .is_some_and(|line| line.split(' ').nth(1) == Some("200"));
    match serde_json::from_str::<Serving>(body) {
        Ok(serving) if ok && serving.serving == SERVING_NAME => Ok(Found::Serving(serving)),
        _ => Ok(Found::Other(answered)),
    }
}

/// Who holds `address`, which the system gives to no other now: none where
/// nothing listens there, since a connection that ended a moment ago keeps
/// an address from a bind as a listener does. Nothing but a refused
/// connection says so, for what listens and is slow answers nothing either.
pub(super) fn holder(address: SocketAddr) -> Option<Holder> {
    let refused = |e: io::Error| e.kind() == io::ErrorKind::ConnectionRefused;
    if TcpStream::connect_timeout(&address, ASKED).is_err_and(refused) {
        return None;
    }
    match ask(address, &tcp) {
        Ok(Found::Serving(_)) => Some(Holder::Timber),
        _ => Some(Holder::Program),
    }
}

/// What a person is told where `holder` has `address`: who cannot have it,
/// and what to do.
pub fn taken_words(address: SocketAddr, holder: Holder) -> String {
    let other = match holder {
        Holder::Timber => "The timber of another user or home on this computer",
        Holder::Program => "Another program on this computer",
    };
    format!(
        "{other} already answers at http://{address}, so yours cannot. What needs no address goes \
         on as before. Until the other one ends, install no package through that address: it is \
         not your timber that answers. Once it has ended, yours takes the address by itself, and \
         where yours does not run, `timber status --page` starts it."
    )
}

/// [`taken_words`] where the process of the state folder `state` runs and
/// says that another holds the core's address; none otherwise. It starts
/// nothing, and a process that cannot be read is another answer's to say.
pub fn address_warning(state: &Path) -> Option<String> {
    let asking = Asking::open(state, ASKED).ok()??;
    let holder = asking.hello().address_taken?;
    Some(taken_words(super::address(), holder))
}

fn taken(address: SocketAddr, holder: Holder) -> SeamError {
    SeamError::unreadable(
        &asker(address),
        format!("this home's pages and packages at http://{address}"),
        Some(taken_words(address, holder)),
    )
}

/// The serving process at `address`, found by its `/serving.json`; where
/// nothing answers, `start` is run once and the address asked again
/// every 100 ms for up to five seconds
/// (one-serving-process-answers-a-host). Anything else answering is
/// unreadable naming the address and what it answered, and starts
/// nothing; a process started that has not answered in five seconds is
/// unreadable saying so.
pub fn find_or_start(
    address: SocketAddr,
    start: impl FnOnce() -> SeamResult<()>,
) -> SeamResult<Serving> {
    found_or_started(address, start, &tcp, &mut HostClock(Instant::now()))
}

/// [`find_or_start`] over the connections `connect` opens, paced by
/// `clock`: a unit test answers in its own process on a paused clock
/// (logic-is-tested-as-units-and-few-tests-run-the-binary).
pub(crate) fn found_or_started(
    address: SocketAddr,
    start: impl FnOnce() -> SeamResult<()>,
    connect: Connect<'_>,
    clock: &mut dyn Clock,
) -> SeamResult<Serving> {
    let look = || match ask(address, connect)? {
        Found::Serving(serving) => Ok(Some(serving)),
        Found::Nothing => Ok(None),
        Found::Other(said) => Err(SeamError::unreadable(
            &asker(address),
            format!("the serving process at http://{address}, which answered as something else"),
            Some(said),
        )),
    };
    if let Some(serving) = look()? {
        return Ok(serving);
    }
    start()?;
    let started = clock.read();
    loop {
        if let Some(serving) = look()? {
            return Ok(serving);
        }
        if clock.read().saturating_sub(started) >= STARTING {
            return Err(SeamError::unreadable(
                &asker(address),
                format!(
                    "the serving process at http://{address}, which was started and did not answer in {} seconds",
                    STARTING.as_secs()
                ),
                None,
            ));
        }
        clock.pause(AGAIN);
    }
}

/// The serving process at `address`, for a command that records or reads for
/// `repository`: one that `reaching` would have end is ended first and the
/// next one found, and one is started where none answers and `reaching` may
/// start one (an-older-client-never-ends-a-newer-resident). The process is
/// the one on this home's own socket. What answers at the address of another
/// home, or is no timber, is never taken for it: that is unreadable saying who
/// has the address, and starts nothing.
pub fn reached(
    address: SocketAddr,
    repository: &RepositoryName,
    reaching: &Reaching,
) -> SeamResult<Serving> {
    let own = match reaching.address(repository)? {
        Some(own) => own,
        None => match ask(address, &tcp)? {
            // Where the lock is held, this home's own process starts now.
            Found::Serving(_) if reaching.runs_none() => {
                return Err(taken(address, Holder::Timber));
            }
            Found::Other(_) => return Err(taken(address, Holder::Program)),
            Found::Serving(_) | Found::Nothing => reaching.start()?,
        },
    };
    match own.address_taken {
        Some(holder) => Err(taken(address, holder)),
        None => find_or_start(address, || Ok(())),
    }
}

/// The state directory `state`, made where it is not there, and its user's
/// alone, whatever the process's umask: what lies in it, the stores' socket
/// among it, is reached by no other user.
pub fn private(state: &Path) -> SeamResult<()> {
    let made = || {
        fs::create_dir_all(state)?;
        match fs::metadata(state)?.permissions().mode() & 0o077 {
            0 => Ok(()),
            _ => fs::set_permissions(state, Permissions::from_mode(0o700)),
        }
    };
    made().map_err(|e| written(state, e))
}

/// The serving lock in the state directory `state`, opened and made where
/// it is not there, and not yet taken.
pub fn serving_lock(state: &Path) -> SeamResult<File> {
    private(state)?;
    let path = state.join(SERVING);
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|e| written(&path, e))
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use tempfile::TempDir;

    use super::*;

    fn host(dir: &TempDir) -> Host {
        Host {
            state: dir.path().join("state/timber"),
            config: dir.path().join("config/timber/config.toml"),
            home: Some(dir.path().join("home")),
            data: None,
            cloud: None,
        }
    }

    fn named_as(text: &str) -> RepositoryName {
        let (owner, name) = text.split_once('/').unwrap();
        RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }
    }

    /// A git repository at `path`, made in the test's own process.
    fn repository(path: &Path) -> PathBuf {
        git2::Repository::init(path).unwrap();
        path.to_path_buf()
    }

    #[test]
    fn the_state_directory_is_under_xdg_state_home_or_the_home() {
        let home = Path::new("/home/a");
        assert_eq!(
            state(Some(OsStr::new("/xdg")), Some(home)),
            Some(PathBuf::from("/xdg/timber"))
        );
        assert_eq!(
            state(Some(OsStr::new("")), Some(home)),
            Some(PathBuf::from("/home/a/.local/state/timber"))
        );
        assert_eq!(state(None, None), None);
    }

    #[test]
    fn two_names_of_one_repository_leave_one_entry_naming_the_second() {
        let dir = TempDir::new().unwrap();
        let host = host(&dir);
        let first = repository(&dir.path().join("first"));
        let second = repository(&dir.path().join("second"));
        let timber = named_as("agentplot/timber");
        name(&host, &timber, &first, &local()).unwrap();
        assert_eq!(checkout_of(&host, &timber), Ok(first));
        name(&host, &timber, &second, &local()).unwrap();
        assert_eq!(checkout_of(&host, &timber), Ok(second.clone()));
        let text = fs::read_to_string(host.state.join(REPOSITORIES)).unwrap();
        let held: toml::Table = toml::from_str(&text).unwrap();
        assert_eq!(held.len(), 1, "{text}");
        assert_eq!(
            held["agentplot/timber"]["checkout"].as_str(),
            Some(second.to_str().unwrap())
        );
    }

    /// A repository in two drives has one checkout and one entry, and is
    /// bound for the drive that is asked about; a page's is the entry's.
    #[test]
    fn a_checkout_is_bound_for_the_drive_asked_whatever_its_entry_names() {
        let dir = TempDir::new().unwrap();
        let host = host(&dir);
        let checkout = repository(&dir.path().join("app"));
        let [d1, d2] = ["d1", "d2"].map(|drive| DriveId::new(drive).unwrap());
        name(&host, &named_as("Acme/App"), &checkout, &d2).unwrap();
        fs::create_dir_all(host.config.parent().unwrap()).unwrap();
        fs::write(&host.config, "[landing]\nbranch = {}\n").unwrap();
        assert_eq!(
            checkout_of_any_case(&host, &named_as("acme/app")),
            Ok(checkout.clone())
        );
        let bound = |binding: SeamResult<Binding>| match binding {
            Ok(binding) => binding.drive,
            Err(not) => panic!("the checkout is not bound: {not:?}"),
        };
        assert_eq!(bound(host.bind_of(&checkout, For::Status, &d1)), d1);
        assert_eq!(bound(host.bind_for(&checkout, For::Status)), d2);
    }

    /// An address the asker's connections are answered for in the test's
    /// own process, never connected to.
    fn address() -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], 7499))
    }

    /// One connection answered in the process: it reads back `answer`
    /// and keeps what the asker wrote.
    struct Answering {
        answer: io::Cursor<Vec<u8>>,
        asked: Rc<RefCell<Vec<u8>>>,
        itself: bool,
    }

    impl io::Read for Answering {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.answer.read(buf)
        }
    }

    impl io::Write for Answering {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.asked.borrow_mut().extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Connection for Answering {
        fn reaches_itself(&self) -> bool {
            self.itself
        }

        fn wait_for_reads(&self, _: Duration) -> io::Result<()> {
            Ok(())
        }
    }

    /// The connections an asker opens, each answered in the process by
    /// what `answer` gives for its turn, counting from 0: a connection
    /// that reads back the text, or why none was made; the first
    /// `itself` reach the asker's own end. Keeps every request written.
    struct Line {
        answer: Box<dyn Fn(usize) -> io::Result<String>>,
        turns: Cell<usize>,
        asked: Rc<RefCell<Vec<u8>>>,
        itself: usize,
    }

    impl Line {
        fn new(answer: impl Fn(usize) -> io::Result<String> + 'static) -> Line {
            Line {
                answer: Box::new(answer),
                turns: Cell::new(0),
                asked: Rc::default(),
                itself: 0,
            }
        }

        fn connect(&self, at: SocketAddr) -> io::Result<Box<dyn Connection>> {
            assert_eq!(at, address(), "connected elsewhere");
            let turn = self.turns.get();
            self.turns.set(turn + 1);
            let answer = (self.answer)(turn)?;
            Ok(Box::new(Answering {
                answer: io::Cursor::new(answer.into_bytes()),
                asked: Rc::clone(&self.asked),
                itself: turn < self.itself,
            }))
        }

        fn asked(&self) -> String {
            String::from_utf8(self.asked.borrow().clone()).unwrap()
        }
    }

    /// A clock that moves only by the pauses it is asked for.
    #[derive(Default)]
    struct Paused {
        at: Duration,
        pauses: Vec<Duration>,
    }

    impl Clock for Paused {
        fn read(&self) -> Duration {
            self.at
        }

        fn pause(&mut self, pause: Duration) {
            self.at += pause;
            self.pauses.push(pause);
        }
    }

    /// What the host's serving process of process id `pid` answers its
    /// `/serving.json` with.
    fn serving(pid: u32) -> String {
        let body = format!(r#"{{"serving":"timber","revision":"4f2a9c1","pid":{pid}}}"#);
        format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }

    fn refused() -> io::Error {
        io::Error::from(io::ErrorKind::ConnectionRefused)
    }

    /// `find_or_start` over `line`, paced by `clock`.
    fn found(
        line: &Line,
        clock: &mut Paused,
        start: impl FnOnce() -> SeamResult<()>,
    ) -> SeamResult<Serving> {
        found_or_started(address(), start, &|at| line.connect(at), clock)
    }

    #[test]
    fn a_process_answering_as_timber_is_found_and_nothing_started() {
        let line = Line::new(|_| Ok(serving(42)));
        let mut clock = Paused::default();
        let found = found(&line, &mut clock, || panic!("started a process")).unwrap();
        assert_eq!(
            found,
            Serving {
                serving: "timber".into(),
                named: None,
                revision: "4f2a9c1".into(),
                pid: 42
            }
        );
        assert_eq!(
            line.asked(),
            format!(
                "GET /serving.json HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
                address()
            )
        );
        assert!(clock.pauses.is_empty(), "{:?}", clock.pauses);
    }

    #[test]
    fn a_process_tells_its_version_its_tree_and_its_build() {
        let ours = Serving::ours();
        let told = serde_json::to_value(&ours).unwrap();
        let named = version::ours();
        assert_eq!(
            told,
            serde_json::json!({
                "serving": "timber",
                "tree": named.tree,
                "built_by": named.built_by,
                "revision": named.tree,
                "pid": std::process::id(),
            })
        );
        assert_eq!(serde_json::from_value::<Serving>(told).unwrap(), ours);
    }

    #[test]
    fn anything_else_answering_is_unreadable_naming_the_address_and_starts_nothing() {
        let line =
            Line::new(|_| Ok("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n<p>hello</p>".into()));
        match found(&line, &mut Paused::default(), || {
            panic!("started a process")
        }) {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.contains(&address().to_string()), "{u:?}");
                assert!(
                    u.said.as_deref().is_some_and(|s| s.contains("hello")),
                    "{u:?}"
                );
            }
            answered => panic!("answered {answered:?}"),
        }
    }

    #[test]
    fn nothing_running_runs_start_once_and_answers_when_it_does() {
        let started = Rc::new(Cell::new(0));
        let ran = Rc::clone(&started);
        let line = Line::new(move |_| {
            if ran.get() == 0 {
                Err(refused())
            } else {
                Ok(serving(7))
            }
        });
        let counted = Rc::clone(&started);
        let found = found(&line, &mut Paused::default(), move || {
            counted.set(counted.get() + 1);
            Ok(())
        })
        .unwrap();
        assert_eq!(found.pid, 7);
        assert_eq!(started.get(), 1);
    }

    #[test]
    fn a_connection_refused_reset_left_unanswered_or_reaching_itself_is_none_answering() {
        // Left unanswered is how macOS answers a socket bound and not yet
        // listening, as a starting process's is; Linux refuses it.
        for kind in [
            io::ErrorKind::ConnectionRefused,
            io::ErrorKind::ConnectionReset,
            io::ErrorKind::TimedOut,
        ] {
            let line = Line::new(move |turn| match turn {
                0 => Err(io::Error::from(kind)),
                _ => Ok(serving(7)),
            });
            let started = Cell::new(0);
            let found = found(&line, &mut Paused::default(), || {
                started.set(started.get() + 1);
                Ok(())
            });
            assert_eq!(found.map(|s| s.pid), Ok(7), "{kind:?}");
            assert_eq!(started.get(), 1, "{kind:?}");
        }
        let mut itself = Line::new(|_| Ok(serving(7)));
        itself.itself = 1;
        let started = Cell::new(0);
        let found = found(&itself, &mut Paused::default(), || {
            started.set(started.get() + 1);
            Ok(())
        });
        assert_eq!(found.map(|s| s.pid), Ok(7));
        assert_eq!(started.get(), 1);
        assert!(
            itself.asked().starts_with("GET /serving.json "),
            "the answering connection was not asked"
        );
    }

    #[test]
    fn a_connection_that_cannot_be_made_otherwise_is_unreadable_with_the_systems_words() {
        let line = Line::new(|_| Err(io::Error::from(io::ErrorKind::PermissionDenied)));
        match found(&line, &mut Paused::default(), || {
            panic!("started a process")
        }) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, asker(address()));
                assert_eq!(
                    u.what,
                    format!("the serving process at http://{}", address())
                );
                assert_eq!(
                    u.said,
                    Some(io::Error::from(io::ErrorKind::PermissionDenied).to_string())
                );
            }
            answered => panic!("answered {answered:?}"),
        }
    }

    #[test]
    fn a_process_started_that_has_not_answered_in_five_seconds_is_unreadable_saying_so() {
        let line = Line::new(|_| Err(refused()));
        let mut clock = Paused::default();
        match found(&line, &mut clock, || Ok(())) {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.contains("did not answer in 5 seconds"), "{u:?}");
            }
            answered => panic!("answered {answered:?}"),
        }
        assert_eq!(clock.pauses, vec![AGAIN; 50], "asked again every 100 ms");
        assert_eq!(
            line.turns.get(),
            52,
            "asked once, then 51 times after the start"
        );
    }

    #[test]
    fn a_repositorys_entry_names_the_drive_its_page_is_read_from() {
        let dir = TempDir::new().unwrap();
        let host = host(&dir);
        let checkout = repository(&dir.path().join("app"));
        let d1 = DriveId::new("d1").unwrap();
        assert_eq!(drive_for(&host, &checkout), local());
        name(&host, &named_as("acme/app"), &checkout, &d1).unwrap();
        assert_eq!(drive_for(&host, &checkout), d1);
        let file = fs::read_to_string(host.state.join(REPOSITORIES)).unwrap();
        assert!(file.contains("drive = \"d1\""), "{file}");
        assert_eq!(drive_for(&host, &dir.path().join("elsewhere")), local());

        // An entry that names no drive reads local.
        fs::write(
            host.state.join(REPOSITORIES),
            format!(
                "[\"acme/app\"]\ncheckout = {:?}\n",
                checkout.display().to_string()
            ),
        )
        .unwrap();
        assert_eq!(drive_for(&host, &checkout), local());
        assert_eq!(checkout_of(&host, &named_as("acme/app")).unwrap(), checkout);
    }

    #[test]
    fn the_accounts_lie_in_flumes_folder_beside_timbers() {
        let dir = TempDir::new().unwrap();
        assert_eq!(
            host(&dir).accounts(),
            Some(dir.path().join("config/flume/accounts"))
        );
    }
}
