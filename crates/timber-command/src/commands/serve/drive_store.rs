//! The serving process's lead of timber's stores
//! (timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers):
//! the store of each drive a command asks of it, opened with its backend
//! where an account's `host.toml` names the drive and synced on a runtime
//! of the process's own; each ask over `drive-store.sock`, one JSON line each
//! after the `hello`, answered by the drive store in the store's leader under
//! the store's one lock, so an append's read of the head and its commit
//! are one step; and whether an event of a store it leads waits to sync,
//! which keeps the process from ending
//! (a-refused-push-waits-on-its-copy-and-is-shown).
//!
//! It answers two asks of a drive's attachment: the registry that the cloud
//! names for the drive, through the led store, and the statement that signs
//! the host in to that registry, which waits on no store
//! (timber-binds-the-registry-of-the-checkouts-drive,
//! a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token).
//!
//! It holds, too, what an answer to another tool on the host reads: the
//! drive store over one drive's led store, which reads and never writes,
//! and the wait for an event that the asker heard of, which lets the
//! store's lock go between two looks
//! (timber-answers-for-a-followed-repository-as-for-the-drives-own); and
//! each version's index that such an answer read, since what a digest
//! holds never changes
//! (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).
//!
//! An asker may have the process end ([`Resident::asked`]). As it ends, each
//! ask in progress is answered, a wait for a store that a command holds or
//! for an event is given up, and each connection gets the last line, which
//! says so ([`Leading::end_connections`]).
//!
//! It keeps the host's copy of each attached account's ledger too, opened
//! at the first ask that needs it and synced until the process ends. A
//! connection's first ask of a ledger takes its newest head and reads it
//! once, and each later ask of that connection is answered from that read,
//! so a command counts every act against one head. It writes no event into
//! a copy (each-account-has-one-ledger-of-its-keys-and-its-stores-heads).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{self, BufRead as _, BufReader, Write as _};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use serde::de::{DeserializeOwned, IgnoredAny};
use timber_core::answer_json;
use timber_core::versions::DriveVersions;
use timber_seams::{
    ActRefused, Chain, ChannelId, ComponentName, DeclaredPolicy, Digest, DriveStore, Envelope,
    HeldReports, HeldSignedPolicies, IndexMeta, InstallationName, Placed, Publish, Read, Record,
    RepositoryName, Seam, SeamError, SeamResult, Source, StoreSync, Why as Refusal,
};
use tokio::runtime::Runtime;
use tokio::signal::unix::{signal, SignalKind};
use weir_attach::Origin;
use weir_bounded::Halt;
use weir_ledger::Words;
use weir_resident::health::SyncHealth;
use weir_resident::run::Why;
use weir_resident::store::{DriveId, OpenError, OpenStore};
use weir_resident::tasks::Tasks;

use super::host::Host;
use super::resident::Resident;
use super::versions;
use crate::commands::of_host;
use crate::profiles::domain::telling;
use crate::profiles::drive_store::drive::job::{cloud_of, TIMBER_CLOUD};
use crate::profiles::drive_store::drive::live::{Keeping, LiveDriveStore, Reading};
use crate::profiles::drive_store::drive::open::{self, Accounts, HostCredentials, SyncBy};
use crate::profiles::drive_store::drive::peer::{own_user, Peer};
use crate::profiles::drive_store::drive::protocol::{
    answer, statement_for, Answer, Ask, AskKeys, Asked, AskedKeys, AskedToEnd, Ends, Hello, Line,
    OfHost, OfStore, Question, TakeOver, Waiting,
};
use crate::profiles::keys::account::{self, Copy};
use crate::profiles::keys::{no_copy, of_no_account};
use crate::render;

/// How long the serving process waits for a store a command holds alone
/// before it answers that store unreadable.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long a question waits, from when its line was read, for the store to
/// open and for its copy to hold the event the question names.
pub const EVENT_WAIT: Duration = Duration::from_secs(30);

/// How long after its first read of a version's index an answer to a
/// question starts another. The question may have waited [`EVENT_WAIT`]
/// first, and its asker waits only so long for its line.
pub const INDEX_READS: Duration = Duration::from_secs(20);

/// How long it waits between two looks at a store a command holds, and at a
/// store whose copy a question waits on.
const LOOK_EVERY: Duration = Duration::from_millis(25);

/// A store the serving process leads, behind its one lock.
type Led = Arc<Mutex<OpenStore>>;

/// The indexes that were read, each under its drive, its repository and its
/// digest, so an answer for one drive never rests on what another drive's
/// store let this process read.
type Indexes = Mutex<BTreeMap<(String, String, Digest), IndexMeta>>;

/// The stores led, by drive, and whether they were shut, after which none
/// is led again.
#[derive(Default)]
struct Stores {
    led: BTreeMap<String, Led>,
    shut: bool,
}

/// The connections open on `drive-store.sock`, each under a number of its
/// own.
#[derive(Default)]
struct Connections {
    last: u64,
    open: BTreeMap<u64, UnixStream>,
}

/// The one read of each account's ledger that a connection asked, or why
/// it was not read, by the account's id.
type Reads = BTreeMap<String, SeamResult<account::Read>>;

/// No account's ledger on the host is of the domain asked: what each that
/// was looked in is of, and each `host.toml` that does not read.
#[derive(Default)]
struct NoneHolds {
    held: Vec<String>,
    unread: Vec<String>,
}

/// The stores the serving process leads, by drive, on its runtime, in
/// timber's state folder, attached through the accounts of flume's
/// configuration folder.
pub struct Leading {
    state: PathBuf,
    accounts: Option<Accounts>,
    credentials: Arc<HostCredentials>,
    runtime: Runtime,
    tasks: Tasks,
    stores: Mutex<Stores>,
    ledgers: Mutex<BTreeMap<String, Arc<Copy>>>,
    words: Words,
    resident: Arc<Resident>,
    connections: Mutex<Connections>,
    closed: Condvar,
    event_wait: Duration,
    indexes: Indexes,
    index_reads: Duration,
    /// The one origin that a registry statement is given for, or why
    /// `TIMBER_CLOUD` names none.
    cloud: Result<Origin, String>,
    /// The one user whose asks are answered, the process's own.
    user: u32,
}

fn source() -> Source {
    Source::new(Seam::DriveStore, "serve")
}

/// What an ask answers where the process ends while it waits for a store or
/// for an event: nothing of it was taken, so its connection gets the last
/// line in place of this answer.
fn given_up() -> SeamError {
    SeamError::unreadable(
        &source(),
        "the store",
        Some("the serving process ends".into()),
    )
}

impl Leading {
    /// A lead of the stores in `state` by no serving process, each attached
    /// through `accounts` where one names its drive.
    pub fn new(state: &Path, accounts: Option<Accounts>) -> io::Result<Leading> {
        Leading::by(state, accounts, Arc::new(Resident::none()))
    }

    /// [`Leading::new`] by the serving process `resident`.
    pub fn by(
        state: &Path,
        accounts: Option<Accounts>,
        resident: Arc<Resident>,
    ) -> io::Result<Leading> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()?;
        let tasks = Tasks::new();
        Ok(Leading {
            state: state.to_path_buf(),
            accounts,
            credentials: Arc::new(HostCredentials::new(state, &tasks)),
            runtime,
            tasks,
            stores: Mutex::default(),
            resident,
            connections: Mutex::default(),
            closed: Condvar::new(),
            event_wait: EVENT_WAIT,
            indexes: Mutex::default(),
            index_reads: INDEX_READS,
            ledgers: Mutex::default(),
            words: account::words(),
            cloud: cloud_of(None),
            user: own_user(),
        })
    }

    /// The same lead, its ledgers' heads under `words`, a test's cloud's,
    /// in place of the cloud's own.
    #[cfg(test)]
    pub(crate) fn under(mut self, words: Words) -> Leading {
        self.words = words;
        self
    }

    /// The lead that signs the host in to the cloud at `setting`,
    /// `TIMBER_CLOUD`'s value, in place of timber's cloud.
    pub fn at_cloud(mut self, setting: Option<&str>) -> Leading {
        self.cloud = cloud_of(setting);
        self
    }

    /// The lead of a process of the user `user`, in place of this one's.
    #[cfg(test)]
    fn of_user(mut self, user: u32) -> Leading {
        self.user = user;
        self
    }

    /// The lead with `wait` in place of [`EVENT_WAIT`].
    #[cfg(test)]
    pub(super) fn waiting_for_events(mut self, wait: Duration) -> Leading {
        self.event_wait = wait;
        self
    }

    /// The serving process that leads.
    pub fn resident(&self) -> &Arc<Resident> {
        &self.resident
    }

    /// The process ended by SIGTERM and by SIGINT from now on, each named in
    /// the last line of its log.
    pub fn end_on_signals(&self) -> io::Result<()> {
        let _on = self.runtime.enter();
        for kind in [SignalKind::terminate(), SignalKind::interrupt()] {
            let mut came = signal(kind)?;
            let resident = Arc::clone(&self.resident);
            self.runtime.spawn(async move {
                if came.recv().await.is_some() {
                    resident.ending().set(Why::Signal(kind.as_raw_value()));
                }
            });
        }
        Ok(())
    }

    /// How long a question waits, from when its line was read.
    pub fn event_wait(&self) -> Duration {
        self.event_wait
    }

    /// `reads` in place of [`INDEX_READS`] from now on.
    #[cfg(test)]
    pub(super) fn read_indexes_for(&mut self, reads: Duration) {
        self.index_reads = reads;
    }

    /// How long after its first read of an index an answer starts another.
    pub fn index_reads(&self) -> Duration {
        self.index_reads
    }

    /// What `index` holds, a version's of `repository` in `drive`: as it
    /// was read before for the two, else as `read` answers it now, kept
    /// while the process runs where it was read. No lock is held while
    /// `read` runs, and one that fails leaves nothing.
    pub fn index(
        &self,
        drive: &DriveId,
        repository: &RepositoryName,
        index: &Digest,
        read: impl FnOnce() -> SeamResult<IndexMeta>,
    ) -> SeamResult<IndexMeta> {
        let kept = || self.indexes.lock().unwrap_or_else(PoisonError::into_inner);
        let key = (
            drive.as_str().to_string(),
            repository.lowercased().to_string(),
            index.clone(),
        );
        if let Some(meta) = kept().get(&key) {
            return Ok(meta.clone());
        }
        let meta = read()?;
        kept().insert(key, meta.clone());
        Ok(meta)
    }

    /// Whether this computer keeps timber's store for `drive`: its folder is
    /// there, or an account's `host.toml` names the drive. It opens no store
    /// and makes no folder.
    pub fn keeps(&self, drive: &DriveId) -> bool {
        open::folder(&self.state, drive).is_dir()
            || self
                .accounts
                .as_ref()
                .is_some_and(|accounts| accounts.naming(drive).is_some())
    }

    fn stores(&self) -> MutexGuard<'_, Stores> {
        self.stores.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The store of `drive`, led: the one this process leads already,
    /// else opened, with its backend where a `host.toml` names the drive,
    /// waiting until `until` while a command holds it alone. The wait is
    /// given up as the process ends, and holds back no ask of another
    /// drive.
    fn led(&self, drive: &DriveId, until: Instant) -> SeamResult<Led> {
        loop {
            let opened = {
                let mut stores = self.stores();
                if let Some(led) = stores.led.get(drive.as_str()) {
                    return Ok(led.clone());
                }
                if stores.shut {
                    return Err(given_up());
                }
                let attached = self
                    .accounts
                    .as_ref()
                    .and_then(|accounts| accounts.attached(drive, &self.credentials))
                    .map(SyncBy::Host);
                let opened = self.runtime.block_on(open::open(
                    &self.state,
                    drive,
                    attached,
                    self.tasks.tracker(),
                    self.tasks.token().child_token(),
                ));
                opened.map(|store| {
                    let led = Arc::new(Mutex::new(store));
                    stores.led.insert(drive.as_str().to_string(), led.clone());
                    led
                })
            };
            match opened {
                Ok(led) => return Ok(led),
                Err(OpenError::Held(_)) if self.resident.ending().is_set() => {
                    return Err(given_up())
                }
                Err(OpenError::Held(_)) if Instant::now() < until => std::thread::sleep(LOOK_EVERY),
                Err(error) => {
                    return Err(SeamError::unreadable(
                        &source(),
                        format!("the store {}", open::store_id(drive)),
                        Some(error.to_string()),
                    ))
                }
            }
        }
    }

    /// The store of the drive named `drive` led, with no ask of it, so the
    /// events that wait in it go.
    pub fn lead(&self, drive: &str) -> SeamResult<()> {
        let drive = open::drive(Some(drive), None)?;
        self.led(&drive, Instant::now() + WAIT).map(drop)
    }

    /// `asked` answered by the drive store of its repository in its drive's
    /// store, under the store's one lock; but an ask for a registry
    /// statement is answered before any store is led, so it waits on none.
    pub fn ask(&self, asked: Asked) -> SeamResult<serde_json::Value> {
        let drive = open::drive(Some(&asked.drive), None)?;
        if let Ask::RegistryStatement { origin } = &asked.ask {
            return self.registry_statement(&drive, origin);
        }
        let keeping = Keeping::new(&asked.repository, &asked.roots);
        let mut reading = Reading::new(&self.state, &drive, false);
        // An act's place names the host as its account does.
        if matches!(asked.ask, Ask::Place { .. }) {
            if let Some(host) = self.accounts.as_ref().and_then(|a| a.host_of(&drive)) {
                reading = reading.on(host);
            }
        }
        let until = Instant::now() + WAIT;
        self.within_read(&drive, &keeping, &reading, until, |drive_store| {
            self.runtime.block_on(answer(drive_store, asked.ask))
        })
    }

    /// The statement that signs the host in to the cloud's registry at
    /// `origin`, signed now by weir with the key of the host that the
    /// `host.toml` naming `drive` attaches. Unreadable, with no key read,
    /// for any origin but this process's own cloud's, naming that; for a
    /// drive that none names, naming it; and where a `host.toml` does not
    /// read, naming the file. The answer is a credential,
    /// for its asker alone: it is kept nowhere and in no log
    /// (a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token,
    /// a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
    fn registry_statement(&self, drive: &DriveId, origin: &str) -> SeamResult<serde_json::Value> {
        let unread =
            |said: String| SeamError::unreadable(&source(), statement_for(origin), Some(said));
        let cloud = self.cloud.as_ref().map_err(|words| unread(words.clone()))?;
        if Origin::of_address(origin).ok().as_ref() != Some(cloud) {
            return Err(unread(format!(
                "this serving process signs the host in to {} alone, the address it took as \
                 it started; to sign in to another cloud, end this process, and start \
                 `timber serve` yourself with {TIMBER_CLOUD} set to that cloud's address, which \
                 no process that a command starts takes",
                cloud.as_str()
            )));
        }
        let named = match &self.accounts {
            Some(accounts) => accounts.named(drive)?.map(|path| (accounts, path)),
            None => None,
        };
        let Some((accounts, host_toml)) = named else {
            return Err(unread(format!(
                "no account of this computer names the drive {}",
                drive.as_str()
            )));
        };
        let statements = accounts.statements(&self.credentials);
        let halt = Halt::default();
        let statement = self
            .runtime
            .block_on(statements.statement(&host_toml, cloud, &halt))
            .map_err(|error| unread(error.to_string()))?;
        Ok(statement.as_str().into())
    }

    /// `act` run with the drive store of `keeping`'s records in `drive`'s
    /// store, under the store's one lock.
    fn within<T>(
        &self,
        drive: &DriveId,
        keeping: &Keeping,
        until: Instant,
        act: impl FnOnce(&LiveDriveStore<'_>) -> SeamResult<T>,
    ) -> SeamResult<T> {
        let reading = Reading::new(&self.state, drive, false);
        self.within_read(drive, keeping, &reading, until, act)
    }

    /// [`Leading::within`], the store read as `reading` says.
    fn within_read<T>(
        &self,
        drive: &DriveId,
        keeping: &Keeping,
        reading: &Reading,
        until: Instant,
        act: impl FnOnce(&LiveDriveStore<'_>) -> SeamResult<T>,
    ) -> SeamResult<T> {
        let led = self.led(drive, until)?;
        let store = led.lock().unwrap_or_else(PoisonError::into_inner);
        act(&LiveDriveStore::new(&store, keeping, reading))
    }

    /// Every repository that `drive`'s store names, in order.
    pub fn repositories(&self, drive: &DriveId, until: Instant) -> SeamResult<Vec<RepositoryName>> {
        self.within(drive, &Keeping::none(), until, |store| store.repositories())
    }

    /// Waits until `drive`'s store holds the event numbered `event` and can
    /// be read, looking again every [`LOOK_EVERY`], until `until`:
    /// unreadable then, naming the event and the store, with the last event
    /// that the copy holds and the sync's trouble.
    pub fn wait(&self, drive: &DriveId, event: u64, until: Instant) -> SeamResult<()> {
        self.wait_between(drive, event, until, || std::thread::sleep(LOOK_EVERY))
    }

    /// [`Leading::wait`] that runs `between` after each look that did not
    /// end it, the store's lock let go.
    fn wait_between(
        &self,
        drive: &DriveId,
        event: u64,
        until: Instant,
        mut between: impl FnMut(),
    ) -> SeamResult<()> {
        let led = self.led(drive, until)?;
        let reading = Reading::new(&self.state, drive, false);
        loop {
            let late = Instant::now() >= until;
            let (head, health, read) = {
                let store = led.lock().unwrap_or_else(PoisonError::into_inner);
                let none = Keeping::none();
                let read = LiveDriveStore::new(&store, &none, &reading).read_now();
                (head(&store), store.health(), read)
            };
            if head >= event && read.is_ok() {
                return Ok(());
            }
            if self.resident.ending().is_set() {
                return Err(given_up());
            }
            if late {
                let store = open::store_id(drive);
                return Err(SeamError::unreadable(
                    &source(),
                    format!("event {event} of the store {store}"),
                    Some(missing(event, head, &health, &store)),
                ));
            }
            between();
        }
    }

    /// The host's copy of `account`'s ledger, attached through `host_toml`:
    /// the one this process keeps already, else opened, waiting up to
    /// [`WAIT`] while another process holds it.
    fn ledger(
        &self,
        accounts: &Accounts,
        account: &str,
        host_toml: &Path,
    ) -> SeamResult<Arc<Copy>> {
        let mut ledgers = self.ledgers.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(copy) = ledgers.get(account) {
            return Ok(copy.clone());
        }
        let until = Instant::now() + WAIT;
        let copy = loop {
            // The process that ends opens no copy that nothing would shut.
            if self.stores().shut {
                return Err(given_up());
            }
            let opened = self.runtime.block_on(Copy::open(
                &self.state,
                account,
                accounts.through(host_toml.to_path_buf(), &self.credentials),
                self.words.clone(),
                self.tasks.tracker(),
                self.tasks.token().child_token(),
            ));
            match opened {
                Ok(copy) => break Arc::new(copy),
                Err(OpenError::Held(_)) if self.resident.ending().is_set() => {
                    return Err(given_up())
                }
                Err(OpenError::Held(_)) if Instant::now() < until => std::thread::sleep(LOOK_EVERY),
                Err(error) => return Err(account::unopened(account, &error)),
            }
        };
        ledgers.insert(account.to_string(), copy.clone());
        Ok(copy)
    }

    /// The account among `reads` whose ledger's domain is `domain`, each
    /// account that attaches the host read at its first ask, the one that
    /// names `drive` first. Where none is, the first ledger that could not
    /// be read answers why, since it may be the domain's; where every one
    /// was read, `domain` is unreadable as one that the host holds no copy
    /// of, naming those it holds.
    fn holding(&self, reads: &mut Reads, drive: &DriveId, domain: &Digest) -> SeamResult<String> {
        match self.looked(reads, drive, domain)? {
            Ok(account) => Ok(account),
            Err(NoneHolds { held, unread }) => Err(of_no_account(domain, &held, &unread)),
        }
    }

    /// Why no account's copy on this host is of `domain`, none where one is:
    /// unreadable where a copy or a `host.toml` did not read, since it may be
    /// the domain's.
    fn unheld(
        &self,
        reads: &mut Reads,
        drive: &DriveId,
        domain: &Digest,
    ) -> SeamResult<Option<String>> {
        match self.looked(reads, drive, domain)? {
            Ok(_) => Ok(None),
            Err(NoneHolds { held, unread }) if unread.is_empty() => Ok(Some(no_copy(&held))),
            Err(NoneHolds { held, unread }) => Err(of_no_account(domain, &held, &unread)),
        }
    }

    /// The account whose ledger is of `domain`, or what each that was looked
    /// in is of ([`Leading::holding`]).
    fn looked(
        &self,
        reads: &mut Reads,
        drive: &DriveId,
        domain: &Digest,
    ) -> SeamResult<Result<String, NoneHolds>> {
        let Some(accounts) = &self.accounts else {
            return Ok(Err(NoneHolds::default()));
        };
        let attaching = accounts.attaching(drive);
        let mut held = Vec::new();
        let mut unread = None;
        for (account, host_toml) in &attaching.accounts {
            let read = reads.entry(account.clone()).or_insert_with(|| {
                let copy = self.ledger(accounts, account, host_toml)?;
                self.runtime.block_on(copy.read())
            });
            match read {
                Ok(read) if read.domain() == Some(domain.as_str()) => {
                    return Ok(Ok(account.clone()))
                }
                Ok(read) => held.push(match read.domain() {
                    Some(other) => {
                        format!("{} is of the domain {other}", account::store_id(account))
                    }
                    None => format!("{} holds no entry yet", account::store_id(account)),
                }),
                Err(why) => {
                    unread.get_or_insert_with(|| why.clone());
                }
            }
        }
        if let Some(why) = unread {
            return Err(why);
        }
        Ok(Err(NoneHolds {
            held,
            unread: attaching.unread,
        }))
    }

    /// `asked` answered from the one read of the domain's ledger among a
    /// connection's `reads`.
    fn keys(&self, reads: &mut Reads, asked: &AskedKeys) -> SeamResult<serde_json::Value> {
        let drive = open::drive(Some(&asked.drive), None)?;
        if let AskKeys::Unheld { domain } = &asked.keys {
            let unheld = self.unheld(reads, &drive, domain)?;
            return Ok(serde_json::to_value(unheld).expect("words are plain data"));
        }
        let account = self.holding(reads, &drive, asked.keys.domain())?;
        let read = match &reads[&account] {
            Ok(read) => read,
            Err(why) => return Err(why.clone()),
        };
        let value = match &asked.keys {
            AskKeys::Unheld { .. } => unreachable!("answered above"),
            AskKeys::Holder { key, .. } => serde_json::to_value(read.holder(key)?),
            AskKeys::Heads { place, .. } => serde_json::to_value(read.heads(place)?),
            AskKeys::Standing {
                key,
                principal,
                head,
                ..
            } => serde_json::to_value(read.standing(key, principal, *head)?),
        };
        Ok(value.expect("a seam's answer is plain data"))
    }

    /// Whether an event of a store this process leads waits to go to its
    /// object.
    pub fn waiting(&self) -> bool {
        !self.waiting_drives().is_empty()
    }

    /// The drives in whose stores an event waits to go to its object, in
    /// order. A store that an ask holds now is among them, since the ask may
    /// write to it, and none is waited for.
    pub fn waiting_drives(&self) -> Vec<String> {
        let waits = |led: &Led| {
            let store = match led.try_lock() {
                Ok(store) => store,
                Err(TryLockError::Poisoned(store)) => store.into_inner(),
                Err(TryLockError::WouldBlock) => return true,
            };
            matches!(store.health(), SyncHealth::Cloud(cloud) if cloud.waiting > 0)
        };
        let stores = self.stores();
        let waiting = stores.led.iter().filter(|(_, led)| waits(led));
        waiting.map(|(drive, _)| drive.clone()).collect()
    }

    /// The drives whose stores this process leads, in order.
    pub fn drives(&self) -> Vec<String> {
        self.stores().led.keys().cloned().collect()
    }

    fn connections(&self) -> MutexGuard<'_, Connections> {
        self.connections
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// `stream` as a connection that [`Leading::end_connections`] ends.
    pub fn connection(self: &Arc<Self>, stream: UnixStream) -> io::Result<Connection> {
        let kept = stream.try_clone()?;
        let mut connections = self.connections();
        connections.last += 1;
        let number = connections.last;
        connections.open.insert(number, kept);
        Ok(Connection {
            leading: Arc::clone(self),
            number,
            stream,
        })
    }

    /// The connections ended, once the process takes no other and its
    /// [`Ending`](super::resident::Ending) is set. Each that waits for a
    /// line is woken, and gets the last line. Each ask and request in
    /// progress is waited for until `until`, and a connection whose ask runs
    /// on then is closed with no line, since that ask may yet be recorded.
    pub fn end_connections(&self, until: Instant) {
        for stream in self.connections().open.values() {
            let _ = stream.shutdown(Shutdown::Read);
        }
        self.resident.ending().answered(until);
        let mut connections = self.connections();
        while !connections.open.is_empty() {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            connections = self
                .closed
                .wait_timeout(connections, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        for stream in connections.open.values() {
            // Its other half was shut above, and macOS refuses to shut both
            // where one is shut, which would leave the asker waiting.
            let _ = stream.shutdown(Shutdown::Write);
        }
    }

    /// Each store shut and its tasks waited for, so its lock is free; none
    /// is led again. A store that an ask past the end's limit still holds
    /// stays as it is until the process is gone.
    pub fn shut(&self) {
        let stores = {
            let mut stores = self.stores();
            stores.shut = true;
            std::mem::take(&mut stores.led)
        };
        for (_, led) in stores {
            if let Ok(led) = Arc::try_unwrap(led) {
                let store = led.into_inner().unwrap_or_else(PoisonError::into_inner);
                let _ = self.runtime.block_on(store.shut());
            }
        }
        let ledgers =
            std::mem::take(&mut *self.ledgers.lock().unwrap_or_else(PoisonError::into_inner));
        for copy in ledgers.values() {
            self.runtime.block_on(copy.shut());
        }
        self.tasks.token().cancel();
        self.tasks.tracker().close();
        self.runtime.block_on(self.tasks.tracker().wait());
    }

    /// One connection on `drive-store.sock`, served until the asker closes
    /// it or the process ends ([`Connection::serve`]).
    pub fn serve(self: &Arc<Self>, stream: UnixStream, host: &Host) -> io::Result<()> {
        self.connection(stream)?.serve(host)
    }

    /// `asked`, a command's ask or a question, answered as the line to
    /// write: none where the process ends and the ask was not taken.
    fn answer_to(self: &Arc<Self>, asked: ToAnswer<'_>, host: &Host) -> io::Result<Option<String>> {
        let Some(_begun) = self.resident.ending().begin() else {
            return Ok(None);
        };
        let given_up = given_up();
        Ok(Some(match asked {
            ToAnswer::Question(asked) => {
                if let Some(read) = OfHost::read(asked) {
                    return line(&of_host::answered(read, &host.ledger())).map(Some);
                }
                let (answer, words) =
                    telling::with_words(|| self.answered(asked, host, Instant::now()));
                if answer.as_ref().err() == Some(&given_up) {
                    return Ok(None);
                }
                let mut value = answer_json(&answer);
                render::with_warnings(&mut value, &words);
                line(&value)?
            }
            ToAnswer::Head(asked) => line(&of_host::took(OfStore::read(asked), host))?,
            ToAnswer::Ask(asked) => {
                let answer = self.ask(asked);
                if answer.as_ref().err() == Some(&given_up) {
                    return Ok(None);
                }
                line(&Answer { answer })?
            }
            ToAnswer::Keys(reads, asked) => {
                let answer = self.keys(reads, &asked);
                if answer.as_ref().err() == Some(&given_up) {
                    return Ok(None);
                }
                line(&Answer { answer })?
            }
        }))
    }

    /// The question on the line `asked`, read at `at`, answered.
    fn answered(
        self: &Arc<Self>,
        asked: &str,
        host: &Host,
        at: Instant,
    ) -> SeamResult<DriveVersions> {
        let question: Question = serde_json::from_str(asked).map_err(|error| {
            SeamError::unreadable(&source(), "the question", Some(error.to_string()))
        })?;
        let bind =
            |checkout: &Path, command, drive: &DriveId| host.bind_of(checkout, command, drive);
        versions::answer(self, host, &bind, &question, at)
    }
}

/// What a line asks that counts as an ask in progress.
enum ToAnswer<'a> {
    Question(&'a str),
    /// The head of another tool's store, to be written into the host's ledger.
    Head(&'a str),
    Ask(Asked),
    /// An ask of a ledger, with what its connection read of each.
    Keys(&'a mut Reads, AskedKeys),
}

/// One connection on `drive-store.sock`, open until it is dropped.
pub struct Connection {
    leading: Arc<Leading>,
    number: u64,
    stream: UnixStream,
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.leading.connections().open.remove(&self.number);
        self.leading.closed.notify_all();
    }
}

impl Connection {
    /// The connection served: the `hello` first, then each line asked
    /// answered with one line, until the asker closes it or the process
    /// ends, which the last line says. A line that is an object with the
    /// member `question` is another tool's [`Question`], or its question of
    /// the host itself ([`OfHost`]), answered in the
    /// form of every `--json` answer, each checkout bound as `host` binds
    /// it; one with the member `store_head` gives the head of another tool's
    /// store ([`OfStore`]); one with the member `take_over` asks the process to end; any
    /// other line is a command's ask. A line that does not read is answered
    /// unreadable with the parser's words, and one without its end is taken
    /// as none. An ask of a store or of a ledger, a head and a question start the
    /// process's idle time again, and nothing else on the connection does. An
    /// asker of another user than the process's own gets no line.
    pub fn serve(self, host: &Host) -> io::Result<()> {
        let leading = &self.leading;
        let resident = &leading.resident;
        let Peer { user, pid: asker } = Peer::on(leading.runtime.handle(), &self.stream);
        if !answers(user, leading.user) {
            return Ok(());
        }
        let mut writer = self.stream.try_clone()?;
        let hello = Hello {
            address_taken: resident.address_taken(),
            ..Hello::of(resident.version(), resident.managed())
        };
        put(&mut writer, &line(&hello)?)?;
        let mut reader = BufReader::new(self.stream.try_clone()?);
        let ending = resident.ending();
        let mut reads = Reads::new();
        while !ending.is_set() {
            let mut asked = String::new();
            match reader.read_line(&mut asked) {
                Ok(_) if asked.ends_with('\n') => {}
                Ok(_) => break,
                Err(_) if ending.is_set() => break,
                Err(error) => return Err(error),
            }
            if has_member(&asked, "take_over") {
                self.asked_to_end(&asked, asker, &mut writer)?;
                continue;
            }
            let to_answer = if has_member(&asked, "question") {
                ToAnswer::Question(&asked)
            } else if has_member(&asked, OfStore::MEMBER) {
                ToAnswer::Head(&asked)
            } else {
                match Line::read(&asked) {
                    Ok(Line::Store(asked)) => ToAnswer::Ask(asked),
                    Ok(Line::Keys(asked)) => ToAnswer::Keys(&mut reads, asked),
                    Err(error) => {
                        put(&mut writer, &line(&unread(&error))?)?;
                        continue;
                    }
                }
            };
            match leading.answer_to(to_answer, host)? {
                Some(answer) => put(&mut writer, &answer)?,
                None => break,
            }
        }
        if ending.is_set() {
            put(&mut writer, &line(&Ends { ends: true })?)?;
        }
        Ok(())
    }

    /// The line `asked`, of the process `asker`, which asks the process to
    /// end, answered, and then the process's end set where it passes.
    fn asked_to_end(&self, asked: &str, asker: u32, writer: &mut UnixStream) -> io::Result<()> {
        let ask: TakeOver = match serde_json::from_str::<AskedToEnd>(asked) {
            Ok(asked) => asked.take_over,
            Err(error) => return put(writer, &line(&unread(&error))?),
        };
        let why = self.leading.resident.asked(&ask, asker);
        let answer = why.as_ref().map_err(Clone::clone).map(|_| {
            let waiting = self.leading.waiting_drives();
            serde_json::to_value(Waiting { waiting }).expect("the drives are plain data")
        });
        let answered = put(writer, &line(&Answer { answer })?);
        if let Ok(why) = why {
            self.leading.resident.ending().set(why);
        }
        answered
    }
}

/// Whether an asker of the user `asker`, none where the system gives none,
/// is answered by a process of the user `own`.
fn answers(asker: Option<u32>, own: u32) -> bool {
    asker == Some(own)
}

/// The answer to a line that does not read.
fn unread(error: &serde_json::Error) -> Answer {
    Answer {
        answer: Err(SeamError::unreadable(
            &source(),
            "the ask",
            Some(error.to_string()),
        )),
    }
}

/// Whether `asked` is a JSON object with the member `name`.
fn has_member(asked: &str, name: &str) -> bool {
    serde_json::from_str::<BTreeMap<String, IgnoredAny>>(asked)
        .is_ok_and(|members| members.contains_key(name))
}

/// The number of the last event of `store` that has its number for good: the
/// last of its object's events that the copy holds, or, with no backend, the
/// last event that the store's log holds.
pub(crate) fn head(store: &OpenStore) -> u64 {
    let local = store
        .log()
        .map_or(0, |log| log.sync_state().borrow().local_head.global);
    head_of(&store.health(), local)
}

/// [`head`] of a store whose sync's health is `health` and whose log's
/// last event is `local`. An event of this host that waits to go has a
/// number too, and takes another where the object takes other events first,
/// so it never stands for the object's event of that number.
fn head_of(health: &SyncHealth, local: i64) -> u64 {
    let head = match health {
        SyncHealth::NoBackend => local,
        SyncHealth::Cloud(cloud) => cloud.heads.copy,
    };
    u64::try_from(head).unwrap_or(0)
}

/// What a wait for `event` says where it ended with the copy of the store
/// `id` at `head`: that this computer does not hold the event yet, or holds
/// it and cannot read it, the last event that the copy holds, the sync's
/// trouble where it has one, and to ask again. It names no repository.
fn missing(event: u64, head: u64, health: &SyncHealth, id: &str) -> String {
    let lacks = if head >= event {
        "this computer cannot read it yet"
    } else {
        "this computer does not hold it yet"
    };
    let copy = match head {
        0 => "its copy holds none of the store's events".to_string(),
        head => format!("its copy holds events up to {head}"),
    };
    let trouble = match health {
        SyncHealth::NoBackend => None,
        SyncHealth::Cloud(cloud) => match &cloud.last_error {
            Some(failure) => Some(failure.words.trim_end_matches('.').to_string()),
            None if cloud.connected => None,
            None => Some(format!("the store {id} is not connected to its object")),
        },
    };
    let trouble = trouble.map_or(String::new(), |words| format!(" {words}."));
    format!("{lacks}: {copy}.{trouble} Ask again later.")
}

/// The drive store of one repository's records in the store of one drive
/// that the serving process leads. Each read is an ask of [`Leading`], under
/// the store's lock for that read alone. It writes nothing: a question
/// changes nothing that it reads. Its clones read across the same roots.
#[derive(Clone)]
pub struct LedDriveStore {
    leading: Arc<Leading>,
    drive: DriveId,
    repository: RepositoryName,
    roots: Rc<RefCell<Vec<RepositoryName>>>,
}

impl LedDriveStore {
    /// The drive store of `repository`'s records in `drive`'s store, which
    /// `leading` leads.
    pub fn new(
        leading: &Arc<Leading>,
        drive: &DriveId,
        repository: &RepositoryName,
    ) -> LedDriveStore {
        LedDriveStore {
            leading: Arc::clone(leading),
            drive: drive.clone(),
            repository: repository.clone(),
            roots: Rc::default(),
        }
    }

    /// Every channel of the repository that has moved, across its roots.
    pub fn channels(&self) -> SeamResult<Vec<ChannelId>> {
        let keeping = Keeping::new(&self.repository, &self.roots.borrow());
        self.leading
            .within(&self.drive, &keeping, Instant::now() + WAIT, |store| {
                store.channels()
            })
    }

    fn ask<T: DeserializeOwned>(&self, ask: Ask) -> SeamResult<T> {
        let answer = self.leading.ask(Asked {
            drive: self.drive.as_str().to_string(),
            repository: self.repository.clone(),
            roots: self.roots.borrow().clone(),
            ask,
        })?;
        Ok(serde_json::from_value(answer).expect("the drive store's answer reads back"))
    }

    fn refused<T>(&self) -> SeamResult<T> {
        Err(SeamError::refused(
            &source(),
            Refusal::Said,
            Some("an answer to a question writes nothing to the store it reads".into()),
        ))
    }
}

impl DriveStore for LedDriveStore {
    fn append(&self, _: &ChannelId, _: &Envelope, _: Option<&Digest>) -> SeamResult<Digest> {
        self.refused()
    }

    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        self.ask(Ask::Chain {
            channel: channel.clone(),
        })
    }

    fn record(&self, _: &Record) -> SeamResult<()> {
        self.refused()
    }

    fn record_apply(&self, _: &timber_seams::ApplyRecord) -> SeamResult<timber_seams::Stood> {
        self.refused()
    }

    fn apply_events(
        &self,
        of: Option<&timber_seams::AppliedTo>,
    ) -> SeamResult<timber_seams::ApplyEvents> {
        self.ask(Ask::ApplyEvents { of: of.cloned() })
    }

    fn published(&self, component: Option<&ComponentName>) -> SeamResult<Vec<Publish>> {
        self.ask(Ask::Published {
            component: component.cloned(),
        })
    }

    fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports> {
        self.ask(Ask::Reports {
            installation: installation.clone(),
            component: component.clone(),
        })
    }

    fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
        self.ask(Ask::Refusals)
    }

    fn taken(&self, repository: &RepositoryName) -> SeamResult<timber_seams::Taken> {
        self.ask(Ask::Taken {
            of: repository.clone(),
        })
    }

    fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>> {
        self.ask(Ask::Policies)
    }

    fn signed_policies(&self) -> SeamResult<HeldSignedPolicies> {
        self.ask(Ask::SignedPolicies)
    }

    fn sync(&self) -> SeamResult<StoreSync> {
        self.ask(Ask::Sync)
    }

    fn place(&self, envelope: &Digest) -> SeamResult<Placed> {
        self.ask(Ask::Place {
            envelope: envelope.clone(),
        })
    }

    fn read(&self) -> SeamResult<Read> {
        self.ask(Ask::Read)
    }

    fn tree(&self) -> SeamResult<timber_seams::domain::Tree> {
        self.ask(Ask::Tree)
    }

    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<timber_seams::domain::Root>>> {
        self.ask(Ask::Roots {
            sizes: sizes.to_vec(),
        })
    }

    fn across(&self, roots: &[RepositoryName]) {
        *self.roots.borrow_mut() = roots.to_vec();
    }
}

/// `line` and its end written whole.
fn put(writer: &mut UnixStream, line: &str) -> io::Result<()> {
    writer.write_all(format!("{line}\n").as_bytes())
}

/// `value` as one JSON line the socket carries.
fn line(value: &impl serde::Serialize) -> io::Result<String> {
    serde_json::to_string(value).map_err(io::Error::other)
}

impl Drop for Leading {
    /// Shuts each store it leads and each copy it keeps, where
    /// [`Leading::shut`] did not.
    fn drop(&mut self) {
        self.shut();
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::future::Future;
    use std::io::Read as _;
    use std::pin::Pin;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use serde_json::{json, Value};
    use tempfile::TempDir;
    use timber_seams::keys::{Holder, Place, Standing};
    use timber_seams::{Branch, ChannelName, Revision, Version};
    use weir_attach::{HostKey, KeyError, KeyName, KeyStore};
    use weir_resident::health::{CloudSync, Heads, SyncFailure};
    use weir_resident::kit::cloud::{HOST, TOKEN};

    use super::super::{serve_on, ServeArgs, Served, Started};
    use super::*;
    use crate::profiles::drive_store::drive::alone::Alone;
    use crate::profiles::drive_store::drive::conformance::nth;
    use crate::profiles::drive_store::drive::open::{local, HOST_TOML};
    use crate::profiles::drive_store::drive::reach::{Asking, Handed, Put};
    use crate::profiles::keys::stand_in::{
        dana, key_of, member, write_to, Host as KeysHost, Log, ACCOUNT, ANOTHER, CHUCK, DANA, DRIVE,
    };

    fn app() -> RepositoryName {
        RepositoryName {
            owner: "Acme".into(),
            name: "App".into(),
        }
    }

    fn publish(version: &str) -> Publish {
        Publish {
            component: ComponentName::new("lib"),
            version: Version::new(version),
            tag: format!("lib-v{version}"),
            revision: Revision::new("4f2a9c1"),
            branch: Branch::new("main"),
            index: Digest::of(version.as_bytes()),
            store: Source::new(Seam::Store, "registry ghcr.io/acme/app"),
            notes: None,
            link: None,
            outputs: vec![],
        }
    }

    fn asked(drive: &str, ask: Ask) -> Asked {
        Asked {
            drive: drive.into(),
            repository: app(),
            roots: vec![],
            ask,
        }
    }

    /// How long a test waits for a line, so that a fault fails and holds
    /// nothing.
    const READ: Duration = Duration::from_secs(20);

    /// A connection served by `leading` on a thread of its own, as
    /// `drive-store.sock` serves each: the asker's end, its `hello` read.
    fn connected(leading: &Arc<Leading>) -> (BufReader<UnixStream>, UnixStream) {
        let (asker, served) = UnixStream::pair().unwrap();
        asker.set_read_timeout(Some(READ)).unwrap();
        let leading_version = (
            leading.resident.version().to_string(),
            leading.resident.managed(),
        );
        let leading = Arc::clone(leading);
        let host = Host::of_state(&leading.state);
        std::thread::spawn(move || leading.serve(served, &host));
        let mut reader = BufReader::new(asker.try_clone().unwrap());
        let mut hello = String::new();
        reader.read_line(&mut hello).unwrap();
        assert_eq!(
            serde_json::from_str::<Hello>(&hello).unwrap(),
            Hello::of(leading_version.0.as_str(), leading_version.1),
            "{hello}"
        );
        (reader, asker)
    }

    fn ask(connection: &mut (BufReader<UnixStream>, UnixStream), asked: &Asked) -> Answer {
        writeln!(connection.1, "{}", serde_json::to_string(asked).unwrap()).unwrap();
        let mut answer = String::new();
        connection.0.read_line(&mut answer).unwrap();
        serde_json::from_str(&answer).unwrap()
    }

    #[test]
    fn a_command_asks_the_serving_process_after_its_hello() {
        let state = TempDir::new().unwrap();
        let leading = Arc::new(Leading::new(state.path(), None).unwrap());
        let mut connection = connected(&leading);
        let record = asked(
            "local",
            Ask::Record {
                record: Record::Publish(publish("0.2.0")),
            },
        );
        assert_eq!(ask(&mut connection, &record).answer, Ok(Value::Null));
        let published = ask(
            &mut connection,
            &asked("local", Ask::Published { component: None }),
        );
        assert_eq!(
            published.answer,
            Ok(serde_json::to_value(vec![publish("0.2.0")]).unwrap())
        );
        assert_eq!(
            ask(&mut connection, &asked("local", Ask::Sync)).answer,
            Ok(json!({ "sync": "no_backend" }))
        );
        match ask(&mut connection, &asked("a b", Ask::Sync)).answer {
            Err(SeamError::Refused(r)) => assert!(r.said.unwrap().contains("a b")),
            other => panic!("a drive of no drive's form answered {other:?}"),
        }
        writeln!(connection.1, "not an ask").unwrap();
        let mut answer = String::new();
        connection.0.read_line(&mut answer).unwrap();
        let answer: Answer = serde_json::from_str(&answer).unwrap();
        assert!(
            matches!(answer.answer, Err(SeamError::Unreadable(_))),
            "{answer:?}"
        );
        assert_eq!(leading.drives(), ["local"]);
    }

    #[test]
    fn two_commands_record_at_once_through_the_serving_process_which_alone_leads_the_store() {
        let state = TempDir::new().unwrap();
        let leading = Arc::new(Leading::new(state.path(), None).unwrap());
        let threads: Vec<_> = ["0.1.0", "0.2.0"]
            .into_iter()
            .map(|version| {
                let leading = Arc::clone(&leading);
                let record = asked(
                    "local",
                    Ask::Record {
                        record: Record::Publish(publish(version)),
                    },
                );
                std::thread::spawn(move || ask(&mut connected(&leading), &record))
            })
            .collect();
        for thread in threads {
            assert_eq!(thread.join().unwrap().answer, Ok(Value::Null));
        }
        let mut first = connected(&leading);
        let published = ask(
            &mut first,
            &asked("local", Ask::Published { component: None }),
        );
        let held: Vec<Publish> = serde_json::from_value(published.answer.unwrap()).unwrap();
        let mut versions: Vec<String> = held.iter().map(|p| p.version.to_string()).collect();
        versions.sort();
        assert_eq!(versions, ["0.1.0", "0.2.0"]);
        let alone = Alone::open(
            state.path(),
            &local(),
            None,
            crate::profiles::drive_store::drive::live::Keeping::new(&app(), &[]),
            crate::profiles::drive_store::drive::live::Reading::new(state.path(), &local(), false),
        );
        assert!(
            matches!(alone, Err(OpenError::Held(_))),
            "a command opened the store the serving process leads"
        );
    }

    /// A credential store that keeps no key, so each ask of a sync token
    /// fails before anything is sent.
    struct NoKeys;

    impl KeyStore for NoKeys {
        fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
            Err(KeyError::NoStore("no key".into()))
        }

        fn read<'a>(
            &'a self,
            _: &'a KeyName,
            _: &'a Halt,
        ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
            Box::pin(std::future::ready(Err(KeyError::NoStore("no key".into()))))
        }
    }

    /// The lead of the stores in `state`, whose account attaches the drive
    /// `d1` to an origin that no sync reaches.
    pub(in crate::commands::serve) fn attached(state: &Path) -> Leading {
        let accounts = attaching(state, "hst-21fe31dfa154a261626bf854046fd227");
        Leading::new(
            state,
            Some(Accounts::with_keys(&accounts, Arc::new(NoKeys))),
        )
        .unwrap()
    }

    /// The accounts folder of `state`, whose account attaches the host
    /// `host` and names the drive `d1`, at an origin that no sync reaches.
    fn attaching(state: &Path, host: &str) -> PathBuf {
        let accounts = state.join("accounts");
        let folder = accounts.join("acc-a");
        std::fs::create_dir_all(&folder).unwrap();
        weir_attach::write_attachment(
            &folder.join(HOST_TOML),
            &weir_attach::Attachment {
                host_id: host.into(),
                account_id: "acc-a".into(),
                cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
                drives: vec![weir_attach::Drive {
                    id: "d1".into(),
                    name: None,
                    stores: vec!["timber".into()],
                }],
                tools: Default::default(),
            },
        )
        .unwrap();
        accounts
    }

    // Requirement: The process names a drive's registry

    #[test]
    fn led_registry_of_a_drive_with_no_sync_is_unreadable() {
        let state = TempDir::new().unwrap();
        let leading = Arc::new(attached(state.path()));
        match ask(&mut connected(&leading), &asked("d2", Ask::Registry)).answer {
            Err(SeamError::Unreadable(not)) => {
                assert_eq!(not.what, "the drive's registry");
                let said = not.said.unwrap();
                assert!(said.contains("timber_d2"), "{said}");
                assert!(said.contains("no backend"), "{said}");
            }
            other => panic!("a drive that no host.toml names answered {other:?}"),
        }
    }

    // Requirement: The process gives a registry statement to its asker alone

    /// A credential store in memory that holds one key and counts its reads.
    struct OneKey {
        key: HostKey,
        reads: AtomicUsize,
    }

    impl KeyStore for OneKey {
        fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
            Err(KeyError::NoStore("no key is kept".into()))
        }

        fn read<'a>(
            &'a self,
            _: &'a KeyName,
            _: &'a Halt,
        ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
            self.reads.fetch_add(1, Ordering::SeqCst);
            Box::pin(std::future::ready(Ok(Some(self.key.clone()))))
        }
    }

    /// Each file in `folder` and in the folders within it.
    fn files_under(folder: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            match path.is_dir() {
                true => files.extend(files_under(&path)),
                false if path.is_file() => files.push(path),
                false => {}
            }
        }
        files
    }

    /// The lead of the stores in `state`, whose account attaches the drive
    /// `d1` with the key that it answers.
    fn holding_a_key(state: &Path) -> (Leading, Arc<OneKey>) {
        let key = HostKey::make().unwrap();
        let accounts = attaching(state, &key.id());
        let keys = Arc::new(OneKey {
            key,
            reads: AtomicUsize::new(0),
        });
        let accounts = Accounts::with_keys(&accounts, keys.clone());
        (Leading::new(state, Some(accounts)).unwrap(), keys)
    }

    /// That `text` is the statement that the host's key in `keys` signs for
    /// `origin` at the moment that `text` names.
    fn assert_signed_for(origin: &str, text: &str, accounts: &Path, keys: &OneKey) {
        let time: i64 = text.split('.').nth(2).unwrap().parse().unwrap();
        let formed = Runtime::new()
            .unwrap()
            .block_on(weir_attach::registry_statement(
                &weir_attach::CallLabels::new("boomdrive", "BoomdriveHost").unwrap(),
                &accounts.join("acc-a").join(HOST_TOML),
                keys,
                &Origin::of_address(origin).unwrap(),
                time::OffsetDateTime::from_unix_timestamp(time).unwrap(),
                &Halt::default(),
            ))
            .unwrap();
        assert!(
            text == formed.as_str(),
            "the host's key did not sign it for {origin}"
        );
    }

    #[test]
    fn a_process_started_with_another_timber_cloud_signs_for_that_origin_alone() {
        const ANOTHER: &str = "https://timber.example";
        let state = TempDir::new().unwrap();
        let key = HostKey::make().unwrap();
        let accounts = attaching(state.path(), &key.id());
        let keys = Arc::new(OneKey {
            key,
            reads: AtomicUsize::new(0),
        });
        let args = ServeArgs { managed: false };
        let started = Started {
            version: "0.50.0".into(),
            signals: false,
            accounts: Some(Accounts::with_keys(&accounts, keys.clone())),
            ..Started::by(&args, |setting| {
                (setting == "TIMBER_CLOUD").then(|| ANOTHER.into())
            })
        };
        let host = Host::of_state(state.path());
        let process = std::thread::spawn(move || {
            serve_on("127.0.0.1:0".parse().unwrap(), &host, READ * 3, &started)
        });
        let until = Instant::now() + READ;
        let mut asking = loop {
            match Asking::open(state.path(), READ).unwrap() {
                Some(asking) => break asking,
                None => assert!(Instant::now() < until, "no process answers"),
            }
            std::thread::sleep(LOOK_EVERY);
        };
        let mut statement = |origin: &str| {
            let origin = origin.to_string();
            let line = asked("d1", Ask::RegistryStatement { origin });
            match asking.put(&serde_json::to_string(&line).unwrap(), Some(READ)) {
                Put::Answered(answer) => answer.answer,
                other => panic!("the process answered {other:?}"),
            }
        };
        let given = statement(ANOTHER).unwrap();
        assert_signed_for(ANOTHER, given.as_str().unwrap(), &accounts, &keys);
        match statement("https://app.timber.dev") {
            Err(SeamError::Unreadable(not)) => {
                let said = not.said.unwrap();
                assert!(said.contains(&format!("{ANOTHER} alone")), "{said}");
            }
            Err(other) => panic!("timber's cloud answered {other:?}"),
            Ok(_) => panic!("timber's cloud was given a statement"),
        }
        assert_eq!(
            asking.take_over("0.51.0", false, READ),
            Handed::Ends(vec![])
        );
        drop(asking);
        assert!(matches!(process.join().unwrap(), Ok(Served::Ended(_))));
    }

    #[test]
    fn a_registry_statement_for_another_origin_is_unreadable_and_reads_no_key() {
        let state = TempDir::new().unwrap();
        let (leading, keys) = holding_a_key(state.path());
        let leading = Arc::new(leading);
        for origin in [
            "https://tokens.example",
            "http://app.timber.dev",
            "https://app.timber.dev:8443",
            "https://app.timber.dev.tokens.example",
            "no origin",
        ] {
            let ask_for = Ask::RegistryStatement {
                origin: origin.into(),
            };
            match ask(&mut connected(&leading), &asked("d1", ask_for)).answer {
                Err(SeamError::Unreadable(not)) => {
                    assert_eq!(not.what, statement_for(origin));
                    let said = not.said.unwrap();
                    for named in [
                        "https://app.timber.dev alone",
                        "`timber serve` yourself",
                        "TIMBER_CLOUD",
                    ] {
                        assert!(said.contains(named), "{said}");
                    }
                }
                Err(other) => panic!("{origin} answered {other:?}"),
                Ok(_) => panic!("{origin} was given a statement"),
            }
        }
        assert_eq!(keys.reads.load(Ordering::SeqCst), 0, "the key was read");
    }

    #[test]
    fn a_registry_statement_under_an_unreadable_host_toml_names_the_file() {
        let state = TempDir::new().unwrap();
        let leading = Arc::new(attached(state.path()));
        let path = state.path().join("accounts/acc-a").join(HOST_TOML);
        std::fs::write(&path, "drives = 5").unwrap();
        let ask_for = Ask::RegistryStatement {
            origin: "https://app.timber.dev".into(),
        };
        match ask(&mut connected(&leading), &asked("d1", ask_for)).answer {
            Err(SeamError::Unreadable(not)) => {
                let said = format!("{} {}", not.what, not.said.unwrap_or_default());
                assert!(said.contains(&path.display().to_string()), "{said}");
            }
            other => panic!("an unreadable host.toml answered {other:?}"),
        }
    }

    // Requirement: The process answers its own user alone

    #[test]
    fn an_asker_of_another_user_or_of_none_known_is_not_answered() {
        let own = own_user();
        assert!(answers(Some(own), own));
        for other in [Some(own + 1), None] {
            assert!(!answers(other, own), "{other:?}");
        }
        if own != 0 {
            assert!(!answers(Some(0), own));
        }
    }

    #[test]
    fn a_connection_of_another_user_is_closed_with_no_line_and_its_ask_is_not_taken() {
        let state = TempDir::new().unwrap();
        let another = own_user() + 1;
        let leading = Arc::new(Leading::new(state.path(), None).unwrap().of_user(another));
        let (mut asker, served) = UnixStream::pair().unwrap();
        asker.set_read_timeout(Some(READ)).unwrap();
        let record = asked(
            "local",
            Ask::Record {
                record: Record::Publish(publish("0.2.0")),
            },
        );
        // The ask lies in the socket before the connection is served.
        writeln!(asker, "{}", serde_json::to_string(&record).unwrap()).unwrap();
        asker.shutdown(Shutdown::Write).unwrap();
        let host = Host::of_state(state.path());
        let serving = Arc::clone(&leading);
        let served = std::thread::spawn(move || serving.serve(served, &host));
        let mut said = Vec::new();
        // The system may tell of the ask that nothing read.
        match asker.read_to_end(&mut said) {
            Err(e) if e.kind() != io::ErrorKind::ConnectionReset => panic!("not closed: {e}"),
            _ => assert_eq!(String::from_utf8_lossy(&said), ""),
        }
        served.join().unwrap().unwrap();
        assert_eq!(leading.drives(), Vec::<String>::new(), "the ask was taken");
    }

    #[test]
    fn led_gives_a_registry_statement_for_the_origin_asked_while_the_store_is_held() {
        const CLOUD: &str = "https://app.timber.dev";
        let state = TempDir::new().unwrap();
        let key = HostKey::make().unwrap();
        let accounts = attaching(state.path(), &key.id());
        let keys = Arc::new(OneKey {
            key,
            reads: AtomicUsize::new(0),
        });
        let leading = Arc::new(
            Leading::new(
                state.path(),
                Some(Accounts::with_keys(&accounts, keys.clone())),
            )
            .unwrap(),
        );
        let d1 = DriveId::new("d1").unwrap();
        let led = leading.led(&d1, Instant::now() + READ).unwrap();
        let held = led.lock().unwrap();

        let statement = |drive: &str| {
            let origin = CLOUD.to_string();
            asked(drive, Ask::RegistryStatement { origin })
        };
        let mut connection = connected(&leading);
        // The store's own sync reads the key too, so each ask is counted by
        // the reads that it adds to.
        for _ in 0..2 {
            let before = keys.reads.load(Ordering::SeqCst);
            let answer = ask(&mut connection, &statement("d1")).answer.unwrap();
            assert!(keys.reads.load(Ordering::SeqCst) > before);
            let text = answer.as_str().unwrap();
            assert_signed_for(CLOUD, text, &accounts, &keys);
            for path in files_under(state.path()) {
                let kept = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
                assert!(!kept.contains(text), "{} holds it", path.display());
            }
        }
        drop(held);

        match ask(&mut connection, &statement("d2")).answer {
            Err(SeamError::Unreadable(not)) => {
                assert_eq!(not.what, statement_for(CLOUD));
                assert!(not.said.unwrap().contains("the drive d2"));
            }
            other => panic!("a drive that no host.toml names answered {other:?}"),
        }
        assert_eq!(leading.drives(), ["d1"], "the ask led a store");
    }

    #[test]
    fn an_event_that_waits_to_sync_keeps_the_serving_process_from_ending() {
        let state = TempDir::new().unwrap();
        let leading = attached(state.path());
        let record = |drive: &str| {
            leading.ask(asked(
                drive,
                Ask::Record {
                    record: Record::Publish(publish("0.2.0")),
                },
            ))
        };
        assert_eq!(record("local"), Ok(Value::Null));
        assert!(!leading.waiting(), "a store with no backend waits to sync");
        assert_eq!(record("d1"), Ok(Value::Null));
        assert!(
            leading.waiting(),
            "the event of the synced store did not wait"
        );
        assert_eq!(leading.drives(), ["d1", "local"]);
    }

    fn drive(name: &str) -> DriveId {
        DriveId::new(name).unwrap()
    }

    fn named(name: &str) -> RepositoryName {
        RepositoryName {
            owner: "acme".into(),
            name: name.into(),
        }
    }

    /// `version` of `lib` recorded in `drive` by a command, for `app`.
    fn recorded(leading: &Leading, drive: &str, version: &str) {
        let record = Record::Publish(publish(version));
        assert_eq!(
            leading.ask(asked(drive, Ask::Record { record })),
            Ok(Value::Null)
        );
    }

    fn next() -> ChannelId {
        ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("next"))
    }

    /// An index that says `breaking`.
    fn index_saying(breaking: bool) -> IndexMeta {
        IndexMeta::new(ComponentName::new("lib"), Version::new("0.2.0"), vec![])
            .unwrap()
            .says_breaking(Some(breaking))
    }

    #[test]
    fn breaking_index_is_read_once_for_its_own_drive_and_repository_alone() {
        let state = TempDir::new().unwrap();
        let leading = Leading::new(state.path(), None).unwrap();
        let at = Digest::of(b"0.2.0");
        let read = |of: &str, repository: &RepositoryName, says: bool| {
            let mut asked = false;
            let answer = leading.index(&drive(of), repository, &at, || {
                asked = true;
                Ok(index_saying(says))
            });
            (answer.unwrap().breaking(), asked)
        };
        assert_eq!(read("d1", &named("app"), true), (Some(true), true));
        assert_eq!(read("d1", &app(), false), (Some(true), false));
        assert_eq!(read("d2", &named("app"), false), (Some(false), true));
        assert_eq!(read("d1", &named("site"), false), (Some(false), true));
        assert_eq!(read("d1", &named("app"), false), (Some(true), false));
        let other = Digest::of(b"0.3.0");
        let answer = leading.index(&drive("d1"), &named("app"), &other, || {
            Ok(index_saying(false))
        });
        assert_eq!(answer.unwrap().breaking(), Some(false));
    }

    #[test]
    fn breaking_index_whose_read_failed_is_read_again() {
        let state = TempDir::new().unwrap();
        let leading = Leading::new(state.path(), None).unwrap();
        let at = Digest::of(b"0.2.0");
        let down = SeamError::unreadable(&source(), "the index", Some("no route".into()));
        let failed = leading.index(&drive("d1"), &named("app"), &at, || Err(down.clone()));
        assert_eq!(failed, Err(down));
        let again = leading.index(&drive("d1"), &named("app"), &at, || Ok(index_saying(true)));
        assert_eq!(again.unwrap().breaking(), Some(true));
    }

    /// Another question is answered while an index is read.
    #[test]
    fn breaking_index_read_holds_back_no_other() {
        let state = TempDir::new().unwrap();
        let leading = Leading::new(state.path(), None).unwrap();
        let (one, other) = (Digest::of(b"0.2.0"), Digest::of(b"0.3.0"));
        let answer = leading.index(&drive("d1"), &named("app"), &one, || {
            leading
                .index(&drive("d1"), &named("app"), &other, || {
                    Ok(index_saying(false))
                })
                .map(|_| index_saying(true))
        });
        assert_eq!(answer.unwrap().breaking(), Some(true));
    }

    #[test]
    fn led_reads_what_a_command_recorded() {
        let state = TempDir::new().unwrap();
        let leading = Arc::new(Leading::new(state.path(), None).unwrap());
        recorded(&leading, "d1", "0.2.0");
        recorded(&leading, "d2", "0.3.0");
        let led = LedDriveStore::new(&leading, &drive("d1"), &named("app"));
        assert_eq!(led.published(None), Ok(vec![publish("0.2.0")]));
        assert_eq!(led.read(), Ok(Read::Source));
        assert_eq!(led.sync(), Ok(StoreSync::NoBackend));
        assert!(matches!(led.refusals(), Err(SeamError::Absent(_))));
        let other = LedDriveStore::new(&leading, &drive("d1"), &named("site"));
        assert!(matches!(other.published(None), Err(SeamError::Absent(_))));
    }

    #[test]
    fn led_reads_across_the_roots_it_is_handed_and_its_clones_with_it() {
        let state = TempDir::new().unwrap();
        let leading = Arc::new(Leading::new(state.path(), None).unwrap());
        let (first, second) = (nth(&next(), 1), nth(&next(), 2));
        let appended =
            |repository: &str, roots: &[&str], n: &Envelope, after: Option<&Envelope>| {
                leading
                    .ask(Asked {
                        drive: "d1".into(),
                        repository: named(repository),
                        roots: roots.iter().map(|root| named(root)).collect(),
                        ask: Ask::Append {
                            channel: next(),
                            promotion: n.clone(),
                            predecessor: after.map(Envelope::digest),
                        },
                    })
                    .unwrap();
            };
        appended("old", &[], &first, None);
        appended("app", &["old", "app"], &second, Some(&first));
        let led = LedDriveStore::new(&leading, &drive("d1"), &named("app"));
        assert_eq!(
            led.chain(&next()).unwrap().claims,
            std::slice::from_ref(&second)
        );
        led.clone().across(&[named("old"), named("app")]);
        assert_eq!(led.chain(&next()).unwrap().claims, [first, second]);
        assert_eq!(led.channels(), Ok(vec![next()]));
    }

    #[test]
    fn led_reads_and_refuses_each_write_leaving_the_store_as_it_was() {
        let state = TempDir::new().unwrap();
        let leading = Arc::new(Leading::new(state.path(), None).unwrap());
        recorded(&leading, "d1", "0.2.0");
        let before = at(&leading, "d1");
        let led = LedDriveStore::new(&leading, &drive("d1"), &named("app"));
        let writes = [
            led.record(&Record::Publish(publish("0.3.0"))),
            led.append(&next(), &nth(&next(), 1), None).map(drop),
        ];
        for refused in writes {
            assert!(matches!(refused, Err(SeamError::Refused(_))), "{refused:?}");
        }
        assert_eq!(led.published(None), Ok(vec![publish("0.2.0")]));
        assert_eq!(at(&leading, "d1"), before);
    }

    /// The head of `name`'s store.
    fn at(leading: &Leading, name: &str) -> u64 {
        let led = leading.led(&drive(name), Instant::now() + WAIT).unwrap();
        let store = led.lock().unwrap();
        head(&store)
    }

    /// The health of a synced store whose copy holds the object's events up
    /// to `copy`, with `waiting` events of this host.
    fn synced(connected: bool, copy: i64, waiting: usize, last_error: Option<&str>) -> SyncHealth {
        let heads = Heads {
            object: Some(copy),
            copy,
        };
        SyncHealth::Cloud(CloudSync {
            connected,
            waiting,
            caught_up: heads.caught_up(),
            heads,
            last_error: last_error.map(|words| SyncFailure {
                words: words.into(),
                at: time::OffsetDateTime::UNIX_EPOCH,
            }),
            token_refusal: None,
            push_refusal: None,
            last_answer: None,
            facts_refusal: None,
            head_refusal: None,
            proof: None,
        })
    }

    #[test]
    fn head_of_a_synced_store_counts_the_objects_events_alone() {
        assert_eq!(head_of(&synced(true, 41, 1, None), 42), 41);
        assert_eq!(head_of(&synced(false, 41, 0, None), 41), 41);
        assert_eq!(head_of(&synced(true, 0, 3, None), 3), 0);
    }

    #[test]
    fn head_of_a_store_with_no_backend_moves_by_one_at_each_commit() {
        let state = TempDir::new().unwrap();
        let leading = Leading::new(state.path(), None).unwrap();
        assert_eq!(at(&leading, "local"), 0);
        for (n, version) in ["0.1.0", "0.2.0", "0.3.0"].into_iter().enumerate() {
            recorded(&leading, "local", version);
            assert_eq!(at(&leading, "local"), n as u64 + 1);
        }
    }

    #[test]
    fn wait_for_an_event_the_store_holds_ends_at_the_first_look() {
        let state = TempDir::new().unwrap();
        let leading = Leading::new(state.path(), None).unwrap();
        recorded(&leading, "d1", "0.1.0");
        recorded(&leading, "d1", "0.2.0");
        for event in [0, 1, 2] {
            let looked_again = || panic!("a held event was waited for");
            let until = Instant::now() + WAIT;
            let ended = leading.wait_between(&drive("d1"), event, until, looked_again);
            assert_eq!(ended, Ok(()));
        }
    }

    /// The wait looks, and lets the store's lock go; a command's ask is
    /// answered meanwhile, and its commit ends the wait at the next look.
    #[test]
    fn wait_is_ended_by_a_commit_that_a_command_makes_meanwhile() {
        let state = TempDir::new().unwrap();
        let leading = Arc::new(Leading::new(state.path(), None).unwrap());
        recorded(&leading, "d1", "0.1.0");
        let (looked, at_look) = std::sync::mpsc::channel();
        let (go, again) = std::sync::mpsc::channel();
        let waiting = {
            let leading = Arc::clone(&leading);
            std::thread::spawn(move || {
                leading.wait_between(&drive("d1"), 2, Instant::now() + WAIT, || {
                    looked.send(()).unwrap();
                    again.recv().unwrap();
                })
            })
        };
        at_look.recv().unwrap();
        assert_eq!(
            leading.ask(asked("d1", Ask::Published { component: None })),
            Ok(serde_json::to_value(vec![publish("0.1.0")]).unwrap())
        );
        assert!(!waiting.is_finished(), "the wait ended before its event");
        recorded(&leading, "d1", "0.2.0");
        go.send(()).unwrap();
        assert_eq!(waiting.join().unwrap(), Ok(()));
    }

    /// What a wait that ended with no event says of it.
    fn unheld(leading: &Leading, name: &str, event: u64) -> (String, String) {
        match leading.wait(&drive(name), event, Instant::now()) {
            Err(SeamError::Unreadable(u)) => (u.what, u.said.unwrap_or_default()),
            other => panic!("an event that never came answered {other:?}"),
        }
    }

    #[test]
    fn wait_for_an_event_that_never_comes_says_what_the_copy_holds() {
        let state = TempDir::new().unwrap();
        let leading = Leading::new(state.path(), None).unwrap();
        let (what, said) = unheld(&leading, "d1", 42);
        assert_eq!(what, "event 42 of the store timber_d1");
        assert_eq!(
            said,
            "this computer does not hold it yet: its copy holds none of the store's events. \
             Ask again later."
        );
        recorded(&leading, "d1", "0.1.0");
        recorded(&leading, "d1", "0.2.0");
        let (what, said) = unheld(&leading, "d1", 42);
        assert_eq!(what, "event 42 of the store timber_d1");
        assert_eq!(
            said,
            "this computer does not hold it yet: its copy holds events up to 2. Ask again later."
        );
    }

    #[test]
    fn wait_that_ends_gives_the_syncs_trouble_before_it_says_to_ask_again() {
        let said = |health: &SyncHealth| missing(42, head_of(health, 42), health, "timber_d1");
        let holds = "this computer does not hold it yet: its copy holds events up to 41.";
        assert_eq!(
            said(&synced(true, 41, 1, None)),
            format!("{holds} Ask again later.")
        );
        assert_eq!(
            said(&synced(false, 41, 0, None)),
            format!("{holds} the store timber_d1 is not connected to its object. Ask again later.")
        );
        assert_eq!(
            said(&synced(false, 41, 0, Some("connection refused"))),
            format!("{holds} connection refused. Ask again later.")
        );
        assert_eq!(
            said(&synced(false, 42, 0, Some("connection refused"))),
            "this computer cannot read it yet: its copy holds events up to 42. \
             connection refused. Ask again later."
        );
    }

    /// An event of this host that no object has taken never stands for the
    /// object's event of its number.
    #[test]
    fn wait_in_a_store_that_is_cut_off_never_takes_a_waiting_event_for_its_objects() {
        let state = TempDir::new().unwrap();
        let leading = attached(state.path());
        recorded(&leading, "d1", "0.1.0");
        let (what, said) = unheld(&leading, "d1", 1);
        assert_eq!(what, "event 1 of the store timber_d1");
        assert!(
            said.starts_with(
                "this computer does not hold it yet: its copy holds none of the store's events. "
            ),
            "{said}"
        );
        let trouble = said
            .trim_end_matches(" Ask again later.")
            .split_once("events. ")
            .map(|(_, trouble)| trouble);
        assert!(trouble.is_some_and(|words| !words.is_empty()), "{said}");
    }

    /// `line` written, and the one line that answers it.
    fn put(connection: &mut (BufReader<UnixStream>, UnixStream), line: &str) -> Value {
        writeln!(connection.1, "{line}").unwrap();
        let mut answer = String::new();
        connection.0.read_line(&mut answer).unwrap();
        serde_json::from_str(&answer).unwrap()
    }

    #[test]
    fn question_and_a_commands_ask_are_answered_in_turn_on_one_connection() {
        let state = TempDir::new().unwrap();
        let leading = Arc::new(Leading::new(state.path(), None).unwrap());
        let mut connection = connected(&leading);
        let record = Ask::Record {
            record: Record::Publish(publish("0.2.0")),
        };
        assert_eq!(
            ask(&mut connection, &asked("d1", record)).answer,
            Ok(Value::Null)
        );
        let line = r#"{"question":"versions","drive":"d1","event":1}"#;
        let answer = put(&mut connection, line);
        assert_eq!(answer["answer"], "ok", "{answer}");
        assert_eq!(answer["value"]["drive"], "d1", "{answer}");
        let entry = &answer["value"]["repositories"][0];
        assert_eq!(
            entry["repository"],
            json!({ "owner": "acme", "name": "app" })
        );
        assert_eq!(entry["versions"][0]["version"], "0.2.0", "{answer}");
        assert_eq!(
            entry["versions"][0]["notes"]["error"]["kind"], "absent",
            "{answer}"
        );
        let published = ask(
            &mut connection,
            &asked("d1", Ask::Published { component: None }),
        );
        assert_eq!(
            published.answer,
            Ok(serde_json::to_value(vec![publish("0.2.0")]).unwrap())
        );
    }

    #[test]
    fn error_form_of_a_question_with_no_drive_leaves_the_connection_open() {
        let state = TempDir::new().unwrap();
        let leading = Arc::new(Leading::new(state.path(), None).unwrap());
        recorded(&leading, "local", "0.2.0");
        let mut connection = connected(&leading);
        let answer = put(&mut connection, r#"{"question":"versions"}"#);
        assert_eq!(answer["error"]["kind"], "unreadable", "{answer}");
        let said = answer["error"]["said"].as_str().unwrap();
        assert!(said.contains("drive"), "{said}");
        let message = answer["error"]["message"].as_str().unwrap();
        assert!(message.ends_with(said), "{answer}");
        assert_eq!(answer["error"]["next"], json!([]), "{answer}");
        assert!(answer.get("answer").is_none(), "{answer}");
        let line = r#"{"question":"versions","drive":"local"}"#;
        assert_eq!(put(&mut connection, line)["answer"], "ok");
    }

    /// The two questions of the host over its own ledger, answered in turn on
    /// one connection with what the command gives where no process runs, and
    /// the ledger let go again; before, with no ledger, absent.
    #[test]
    fn a_question_of_the_host_is_answered_as_its_command_answers_it() {
        use crate::profiles::domain::signing::{keep, Said};
        use crate::profiles::drive_store::drive::protocol::AboutHost;
        use timber_fakes::{SoftKey, SoftType};
        use timber_seams::domain::{KeyEvent, Ledger as _, Sshsig};

        let state = TempDir::new().unwrap();
        let leading = Arc::new(Leading::new(state.path(), None).unwrap());
        let host = Host {
            data: Some(state.path().join("data")),
            ..Host::of_state(state.path())
        };
        let (ours, theirs) = UnixStream::pair().unwrap();
        let (served, of) = (Arc::clone(&leading), host.clone());
        std::thread::spawn(move || served.serve(theirs, &of));
        let mut connection = (BufReader::new(ours.try_clone().unwrap()), ours);
        let mut hello = String::new();
        connection.0.read_line(&mut hello).unwrap();
        let questions = [
            (r#"{"question":"ledger"}"#, AboutHost::Ledger),
            (r#"{"question":"signing_key"}"#, AboutHost::SigningKey),
        ];
        for (line, _) in questions {
            let answer = put(&mut connection, line);
            assert_eq!(answer["error"]["kind"], "absent", "{answer}");
        }

        let key = SoftKey::new(SoftType::Plain, 1);
        let at = "2026-12-13T09:00:00Z";
        let made = timber_core::domain::domain_made(&key.line(), at);
        let signature = key.sign(timber_core::domain::NAMESPACE, &made).unwrap();
        let ledger = host.ledger();
        let first = KeyEvent::First {
            key: key.line(),
            signature: Sshsig::new(signature),
            at: at.into(),
        };
        ledger.append(None, &first).unwrap();
        let file = state.path().join("id_ed25519");
        std::fs::write(&file, "no key, which timber never reads").unwrap();
        std::fs::write(weir_sign::public_key_path(&file), key.line().as_str()).unwrap();
        keep(&ledger, &file, Said::default()).unwrap();
        drop(ledger);
        for (line, about) in questions {
            let answer = put(&mut connection, line);
            assert_eq!(answer["answer"], "ok", "{answer}");
            assert_eq!(answer, of_host::answered(Ok(about), &host.ledger()));
        }
        let answer = put(&mut connection, r#"{"question":"ledger","drive":"d1"}"#);
        assert_eq!(answer["error"]["kind"], "unreadable", "{answer}");
    }

    /// A tool's head given on the socket is written, and the same head given
    /// to the function of the command, as where no process runs, is answered
    /// by the entry that holds it.
    #[test]
    fn a_tools_head_is_taken_on_the_socket_as_the_command_takes_it() {
        use crate::commands::of_host::tests::{host_with_a_machine, tools_head};

        let at = TempDir::new().unwrap();
        let host = host_with_a_machine(at.path());
        let leading = Arc::new(Leading::new(&host.state, None).unwrap());
        let (ours, theirs) = UnixStream::pair().unwrap();
        let (served, of) = (Arc::clone(&leading), host.clone());
        std::thread::spawn(move || served.serve(theirs, &of));
        let mut connection = (BufReader::new(ours.try_clone().unwrap()), ours);
        let mut hello = String::new();
        connection.0.read_line(&mut hello).unwrap();
        let given = tools_head("rollway", 2, None);
        let line = json!({ "store_head": given }).to_string();
        let answer = put(&mut connection, &line);
        assert_eq!(answer["answer"], "ok", "{answer}");
        assert_eq!(answer["value"]["written"], true, "{answer}");
        let command = of_host::took(serde_json::from_value(given), &host);
        assert_eq!(put(&mut connection, &line), command);
        assert_eq!(command["value"]["written"], false, "{command}");
        assert_eq!(command["value"]["entry"], answer["value"]["entry"]);
        let answer = put(&mut connection, r#"{"store_head":{},"drive":"d1"}"#);
        assert_eq!(answer["error"]["kind"], "unreadable", "{answer}");
        assert_eq!(answer["version"], 1, "{answer}");
    }

    /// Whoever asks first where no last head of the ledger was kept, for its
    /// entries, for the key that signs or with a head, is told so with the
    /// answer, and no later asker is.
    #[test]
    fn an_asker_on_the_socket_is_told_once_that_no_last_head_was_kept() {
        use crate::commands::of_host::tests::{host_with_a_machine, tools_head};
        use crate::profiles::domain::open::last_head;

        let at = TempDir::new().unwrap();
        let host = host_with_a_machine(at.path());
        let leading = Arc::new(Leading::new(&host.state, None).unwrap());
        let (ours, theirs) = UnixStream::pair().unwrap();
        let (served, of) = (Arc::clone(&leading), host.clone());
        std::thread::spawn(move || served.serve(theirs, &of));
        let mut connection = (BufReader::new(ours.try_clone().unwrap()), ours);
        let mut hello = String::new();
        connection.0.read_line(&mut hello).unwrap();
        let given = json!({ "store_head": tools_head("rollway", 2, None) }).to_string();
        for line in [
            r#"{"question":"ledger"}"#,
            r#"{"question":"signing_key"}"#,
            &given,
        ] {
            std::fs::remove_file(last_head(&host.state)).unwrap();
            let answer = put(&mut connection, line);
            let warnings = answer["warnings"].as_array().expect("warnings");
            assert_eq!(warnings.len(), 1, "{answer}");
            let said = warnings[0].as_str().unwrap();
            assert!(said.contains("the 2 entries that the ledger"), "{said}");
            assert!(said.contains(timber_core::domain::ONCE_BACK), "{said}");
            let again = put(&mut connection, line);
            assert_eq!(again.get("warnings"), None, "{again}");
        }
    }

    #[test]
    fn question_of_no_drives_form_is_refused_and_opens_no_store() {
        let state = TempDir::new().unwrap();
        let leading = Arc::new(Leading::new(state.path(), None).unwrap());
        let mut connection = connected(&leading);
        for (drive, named) in [("a b", "a b"), ("", "")] {
            let line = json!({ "question": "versions", "drive": drive }).to_string();
            let answer = put(&mut connection, &line);
            assert_eq!(answer["error"]["kind"], "refused", "{answer}");
            let said = answer["error"]["said"].as_str().unwrap();
            assert!(said.contains(named), "{said}");
        }
        assert_eq!(leading.drives(), Vec::<String>::new());
        assert!(!state.path().join("stores").exists());
    }

    /// An event that never comes is unreadable once the wait ends, and the
    /// same question is answered once the store holds it.
    #[test]
    fn question_of_an_event_that_comes_later_is_answered_when_asked_again() {
        let state = TempDir::new().unwrap();
        let leading = Leading::new(state.path(), None).unwrap();
        let leading = Arc::new(leading.waiting_for_events(Duration::ZERO));
        recorded(&leading, "d1", "0.1.0");
        let mut connection = connected(&leading);
        let line = r#"{"question":"versions","drive":"d1","event":2}"#;
        let answer = put(&mut connection, line);
        assert_eq!(answer["error"]["kind"], "unreadable", "{answer}");
        assert_eq!(answer["error"]["what"], "event 2 of the store timber_d1");
        recorded(&leading, "d1", "0.2.0");
        assert_eq!(put(&mut connection, line)["answer"], "ok");
    }

    /// The lead of the serving process of 0.50.0 in `state`, which a service
    /// manager started where it is `managed`.
    fn process(state: &TempDir, managed: bool) -> Arc<Leading> {
        process_of(state, "0.50.0", managed)
    }

    fn process_of(state: &TempDir, version: &str, managed: bool) -> Arc<Leading> {
        let resident = Resident::start(state.path(), version, managed).unwrap();
        Arc::new(Leading::by(state.path(), None, Arc::new(resident)).unwrap())
    }

    /// The ask to end of a timber of `version`, answered on `connection`.
    fn take_over(
        connection: &mut (BufReader<UnixStream>, UnixStream),
        version: &str,
        managed: bool,
    ) -> SeamResult<Value> {
        let line = json!({ "take_over": { "version": version, "managed": managed } });
        serde_json::from_value::<Answer>(put(connection, &line.to_string()))
            .unwrap()
            .answer
    }

    /// Each line left on `connection` until the process closes it.
    fn rest(connection: &mut (BufReader<UnixStream>, UnixStream)) -> Vec<String> {
        connection
            .0
            .by_ref()
            .lines()
            .collect::<io::Result<_>>()
            .unwrap()
    }

    const ENDS: &str = r#"{"ends":true}"#;

    fn soon() -> Instant {
        Instant::now() + READ
    }

    #[test]
    fn a_newer_command_has_the_process_end_whoever_started_it() {
        for managed in [false, true] {
            let state = TempDir::new().unwrap();
            let leading = process(&state, managed);
            let mut connection = connected(&leading);
            let answer = take_over(&mut connection, "0.51.0", false);
            assert_eq!(answer, Ok(json!({ "waiting": [] })));
            leading.end_connections(soon());
            assert_eq!(rest(&mut connection), [ENDS]);
            assert!(
                matches!(leading.resident.ending().why(), Some(Why::TakeOver(v)) if v.to_string() == "0.51.0")
            );
        }
    }

    #[test]
    fn a_command_that_is_not_newer_has_no_process_end() {
        for managed in [false, true] {
            let state = TempDir::new().unwrap();
            let leading = process(&state, managed);
            let mut connection = connected(&leading);
            for version in ["0.50.0", "0.49.0", ""] {
                match take_over(&mut connection, version, false) {
                    Err(SeamError::Refused(refused)) => {
                        let said = refused.said.unwrap();
                        assert!(said.contains(version), "{said}");
                        assert!(version.is_empty() || said.contains("0.50.0"), "{said}");
                    }
                    other => panic!("{version:?} was answered {other:?}"),
                }
            }
            assert!(!leading.resident.ending().is_set());
        }
    }

    #[test]
    fn a_service_managers_start_has_a_commands_process_end_where_it_is_not_older() {
        for version in ["0.50.0", "0.51.0"] {
            let state = TempDir::new().unwrap();
            let leading = process(&state, false);
            let mut connection = connected(&leading);
            assert!(take_over(&mut connection, version, true).is_ok());
            match leading.resident.ending().why() {
                Some(Why::Asked { version: by, pid }) => {
                    assert_eq!(by.to_string(), version);
                    assert_eq!(pid, std::process::id(), "the socket gives the asker");
                }
                other => panic!("the process ends for {other:?}"),
            }
        }
        let state = TempDir::new().unwrap();
        let leading = process(&state, false);
        for version in ["0.49.0", ""] {
            let answer = take_over(&mut connected(&leading), version, true);
            assert!(matches!(answer, Err(SeamError::Refused(_))), "{answer:?}");
        }
        assert!(!leading.resident.ending().is_set());
    }

    #[test]
    fn a_service_managers_process_ends_for_no_other_start_of_one() {
        let state = TempDir::new().unwrap();
        let leading = process(&state, true);
        for version in ["0.49.0", "0.50.0", "0.51.0"] {
            match take_over(&mut connected(&leading), version, true) {
                Err(SeamError::Refused(refused)) => {
                    let said = refused.said.unwrap();
                    assert!(said.contains("service manager"), "{said}");
                }
                other => panic!("{version} was answered {other:?}"),
            }
        }
        assert!(!leading.resident.ending().is_set());
    }

    #[test]
    fn the_drives_whose_events_wait_are_named_to_the_asker() {
        let state = TempDir::new().unwrap();
        let accounts = attached(state.path()).accounts.take();
        let resident = Resident::start(state.path(), "0.50.0", false).unwrap();
        let leading = Leading::by(state.path(), accounts, Arc::new(resident)).unwrap();
        let leading = Arc::new(leading);
        recorded(&leading, "local", "0.1.0");
        recorded(&leading, "d1", "0.2.0");
        let answer = take_over(&mut connected(&leading), "0.51.0", false);
        assert_eq!(answer, Ok(json!({ "waiting": ["d1"] })));
    }

    #[test]
    fn only_an_ask_of_a_store_and_a_question_start_the_idle_time_again() {
        const IDLE: Duration = Duration::from_millis(300);
        let state = TempDir::new().unwrap();
        let leading = process(&state, false);
        let ending = leading.resident.ending();
        std::thread::sleep(IDLE);
        assert!(ending.idle(IDLE));
        let mut connection = connected(&leading);
        assert!(take_over(&mut connection, "0.49.0", true).is_err());
        put(&mut connection, "not an ask");
        assert!(ending.idle(IDLE), "a refused ask to end kept the process");

        ask(&mut connection, &asked("local", Ask::Sync));
        assert!(!ending.idle(IDLE), "an ask of a store did not count");
        std::thread::sleep(IDLE);
        assert!(ending.idle(IDLE));
        put(
            &mut connection,
            r#"{"question":"versions","drive":"local"}"#,
        );
        assert!(!ending.idle(IDLE), "a question did not count");
    }

    #[test]
    fn a_connection_that_waits_for_no_answer_reads_that_the_process_ends() {
        let state = TempDir::new().unwrap();
        let leading = process(&state, false);
        let mut idle = connected(&leading);
        let mut half = connected(&leading);
        write!(half.1, r#"{{"drive":"local""#).unwrap();
        leading.resident.ending().set(Why::Signal(15));
        leading.end_connections(soon());
        assert_eq!(rest(&mut idle), [ENDS]);
        assert_eq!(rest(&mut half), [ENDS]);
        assert_eq!(leading.drives(), Vec::<String>::new());
    }

    /// `connection`'s record of `version` in `local`, begun and held by the
    /// store's lock, which the test holds.
    fn begun(
        leading: &Arc<Leading>,
        connection: &mut (BufReader<UnixStream>, UnixStream),
        version: &str,
    ) {
        let record = asked(
            "local",
            Ask::Record {
                record: Record::Publish(publish(version)),
            },
        );
        writeln!(connection.1, "{}", serde_json::to_string(&record).unwrap()).unwrap();
        let until = Instant::now() + READ;
        while leading.resident.ending().idle(Duration::ZERO) {
            assert!(Instant::now() < until, "the ask was not begun");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn an_ask_in_progress_is_answered_and_then_reads_that_the_process_ends() {
        let state = TempDir::new().unwrap();
        let leading = process(&state, false);
        let led = leading.led(&local(), soon()).unwrap();
        let mut connection = connected(&leading);
        let held = led.lock().unwrap();
        begun(&leading, &mut connection, "0.2.0");
        // The asker of the end is answered while the ask is in progress.
        let answer = take_over(&mut connected(&leading), "0.51.0", false);
        assert_eq!(answer, Ok(json!({ "waiting": ["local"] })));
        let ends = {
            let leading = Arc::clone(&leading);
            std::thread::spawn(move || leading.end_connections(soon()))
        };
        std::thread::sleep(Duration::from_millis(50));
        assert!(!ends.is_finished(), "the ask in progress was left");
        drop(held);
        drop(led);
        ends.join().unwrap();
        assert_eq!(rest(&mut connection), [r#"{"answer":{"Ok":null}}"#, ENDS]);
        leading.shut();
        let next = Leading::new(state.path(), None).unwrap();
        let published = next.ask(asked("local", Ask::Published { component: None }));
        assert_eq!(
            published,
            Ok(serde_json::to_value(vec![publish("0.2.0")]).unwrap())
        );
    }

    #[test]
    fn an_ask_that_runs_past_the_limit_gets_no_last_line() {
        let state = TempDir::new().unwrap();
        let leading = process(&state, false);
        let led = leading.led(&local(), soon()).unwrap();
        let mut connection = connected(&leading);
        let held = led.lock().unwrap();
        begun(&leading, &mut connection, "0.2.0");
        leading.resident.ending().set(Why::Signal(15));
        leading.end_connections(Instant::now() + Duration::from_millis(50));
        assert_eq!(rest(&mut connection), Vec::<String>::new());
        drop(held);
    }

    #[test]
    fn an_ask_that_waits_for_a_held_store_or_an_event_is_given_up_with_the_last_line() {
        let state = TempDir::new().unwrap();
        let holder = Leading::new(state.path(), None).unwrap();
        recorded(&holder, "local", "0.1.0");
        let leading = process(&state, false);
        recorded(&leading, "d1", "0.1.0");
        let mut held = connected(&leading);
        begun(&leading, &mut held, "0.2.0");
        let mut event = connected(&leading);
        let line = r#"{"question":"versions","drive":"d1","event":9}"#;
        writeln!(event.1, "{line}").unwrap();
        // Another drive's ask is answered while the store is waited for.
        let mut other = connected(&leading);
        let answer = ask(&mut other, &asked("d1", Ask::Sync)).answer;
        assert_eq!(answer, Ok(json!({ "sync": "no_backend" })));

        let began = Instant::now();
        leading.resident.ending().set(Why::Signal(15));
        leading.end_connections(soon());
        assert!(began.elapsed() < Duration::from_secs(10));
        assert_eq!(rest(&mut held), [ENDS]);
        assert_eq!(rest(&mut event), [ENDS]);
        let published = holder.ask(asked("local", Ask::Published { component: None }));
        assert_eq!(
            published,
            Ok(serde_json::to_value(vec![publish("0.1.0")]).unwrap())
        );
    }

    // Requirement: The serving process keeps a copy of each attached
    // account's ledger

    /// What `connection` answers to `keys`, asked for a command of `drive`.
    fn ask_keys(
        connection: &mut (BufReader<UnixStream>, UnixStream),
        drive: &str,
        keys: AskKeys,
    ) -> SeamResult<Value> {
        let asked = AskedKeys {
            drive: drive.into(),
            keys,
        };
        writeln!(connection.1, "{}", serde_json::to_string(&asked).unwrap()).unwrap();
        let mut answer = String::new();
        connection.0.read_line(&mut answer).unwrap();
        serde_json::from_str::<Answer>(&answer).unwrap().answer
    }

    /// Who holds `chuck`'s key in the domain of `log`.
    fn holder(log: &Log) -> AskKeys {
        AskKeys::Holder {
            domain: Digest::parse(&log.domain()).unwrap(),
            key: member().line(),
        }
    }

    /// A ledger whose first entry registers `chuck`'s key.
    fn chucks() -> Log {
        let mut log = Log::new();
        log.first_key(CHUCK, &member());
        log
    }

    /// `chuck` holds the key of `log`'s first entry, revoked at `revoked`.
    fn held(log: &Log, revoked: Option<u64>) -> SeamResult<Value> {
        Ok(serde_json::to_value(Holder::Held {
            principal: Digest::parse(&log.digest(1)).unwrap(),
            kind: timber_seams::keys::PrincipalKind::Member,
            registered: 1,
            revoked,
        })
        .unwrap())
    }

    fn unreadable(answer: SeamResult<Value>) -> (String, String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => (u.source.profile, u.what, u.said.unwrap_or_default()),
            other => panic!("answered {other:?}"),
        }
    }

    /// Scenario: A first ask opens the copy.
    #[test]
    fn a_first_ask_of_a_ledger_opens_its_copy_and_writes_nothing_into_it() {
        let (host, log) = (KeysHost::new(), chucks());
        let cloud = host.attach(ACCOUNT, &[], &log);
        let leading = host.leading();
        let mut connection = connected(&leading);
        ask(&mut connection, &asked("local", Ask::Sync))
            .answer
            .unwrap();
        assert!(!host.holds_copy(ACCOUNT), "a store's ask opened a ledger");
        assert_eq!(
            ask_keys(&mut connection, "local", holder(&log)),
            held(&log, None)
        );
        assert!(host.holds_copy(ACCOUNT));
        assert_eq!(cloud.pushes_of(TOKEN), Vec::<Vec<i64>>::new());
        assert_eq!(cloud.log().len(), 1);
    }

    /// Scenario: A host attached to no account.
    #[test]
    fn a_host_attached_to_no_account_names_the_domain_it_holds_no_copy_of() {
        let (host, log) = (KeysHost::new(), chucks());
        let leading = host.leading();
        let (source, what, said) =
            unreadable(ask_keys(&mut connected(&leading), "local", holder(&log)));
        assert_eq!(source, "ledgers");
        assert!(what.contains(&log.domain()), "{what}");
        assert!(said.contains("holds no copy"), "{said}");
        assert!(!host.state.path().join("ledger").exists());
    }

    // Requirement: The copy's head is taken at a command's first ask

    /// Scenarios: One read for a command, and A revocation reaches the
    /// next command. The change here is a host's key registered, since a
    /// revocation is signed with a touch, which no key of a test marks
    /// (no-gate-task-signs-with-a-persons-key).
    #[test]
    fn a_connection_answers_from_one_read_and_the_next_names_the_change() {
        let (host, mut log) = (KeysHost::new(), chucks());
        let cloud = host.attach(ACCOUNT, &[], &log);
        let leading = host.leading();
        let mut first = connected(&leading);
        let holder = AskKeys::Holder {
            domain: Digest::parse(&log.domain()).unwrap(),
            key: key_of(ANOTHER).line(),
        };
        let never = || Ok(serde_json::to_value(Holder::Never).unwrap());
        assert_eq!(ask_keys(&mut first, "local", holder.clone()), never());
        let registered = log.host_key(ANOTHER);
        write_to(&cloud, &log.from(registered));
        let principal = Digest::parse(&log.digest(registered)).unwrap();
        let standing = AskKeys::Standing {
            domain: Digest::parse(&log.domain()).unwrap(),
            key: key_of(ANOTHER).line(),
            principal: principal.clone(),
            head: None,
        };
        assert_eq!(
            ask_keys(&mut first, "local", standing.clone()),
            Ok(serde_json::to_value(Standing::NeverHeld).unwrap())
        );
        assert_eq!(ask_keys(&mut first, "local", holder.clone()), never());
        let mut next = connected(&leading);
        assert_eq!(
            ask_keys(&mut next, "local", standing),
            Ok(serde_json::to_value(Standing::Waits).unwrap())
        );
        assert_eq!(
            ask_keys(&mut next, "local", holder),
            Ok(serde_json::to_value(Holder::Held {
                principal,
                kind: timber_seams::keys::PrincipalKind::Host,
                registered,
                revoked: None,
            })
            .unwrap())
        );
    }

    /// Scenario: The cloud cannot be reached; and a copy that has taken no
    /// head answers why, naming its store, never that no one holds the key.
    #[test]
    fn a_cloud_that_cannot_be_reached_leaves_the_last_head_or_says_why_there_is_none() {
        let (host, log) = (KeysHost::new(), chucks());
        let cloud = host.attach(ACCOUNT, &[], &log);
        let leading = host.leading();
        cloud.answer_key(Some(404));
        let (source, _, said) =
            unreadable(ask_keys(&mut connected(&leading), "local", holder(&log)));
        assert_eq!(source, format!("ledger_{ACCOUNT}"));
        assert!(said.contains("404"), "{said}");
        cloud.answer_key(None);
        assert_eq!(
            ask_keys(&mut connected(&leading), "local", holder(&log)),
            held(&log, None)
        );
        cloud.answer_key(Some(404));
        assert_eq!(
            ask_keys(&mut connected(&leading), "local", holder(&log)),
            held(&log, None)
        );
    }

    /// The account that names the command's drive is asked first, and
    /// another account's domain is found after it.
    #[test]
    fn the_account_of_the_commands_drive_is_asked_first() {
        let (host, theirs) = (KeysHost::new(), chucks());
        let mut ours = Log::new();
        ours.first_key(DANA, &dana());
        let _theirs = host.attach("acct-1", &[], &theirs);
        let _ours = host.attach("acct-2", &[DRIVE], &ours);
        let leading = host.leading();
        let danas = AskKeys::Holder {
            domain: Digest::parse(&ours.domain()).unwrap(),
            key: dana().line(),
        };
        let mut connection = connected(&leading);
        assert_eq!(ask_keys(&mut connection, DRIVE, danas), held(&ours, None));
        assert!(!host.holds_copy("acct-1"), "the other account was asked");
        assert_eq!(
            ask_keys(&mut connection, DRIVE, holder(&theirs)),
            held(&theirs, None)
        );
        let stranger = AskKeys::Holder {
            domain: Digest::of(b"another account's first entry"),
            key: dana().line(),
        };
        let (source, _, said) = unreadable(ask_keys(&mut connection, DRIVE, stranger));
        assert_eq!(source, "ledgers");
        assert!(
            said.contains(&ours.domain()) && said.contains(&theirs.domain()),
            "{said}"
        );
    }

    /// An act's place names the host as the account of its drive does.
    #[test]
    fn a_place_names_the_host_as_its_drives_account_does() {
        let host = KeysHost::new();
        let _cloud = host.attach(ACCOUNT, &[DRIVE], &Log::new());
        let leading = host.leading();
        let mut connection = connected(&leading);
        let link = Envelope::signed(
            timber_seams::IN_TOTO,
            b"a link".to_vec(),
            timber_seams::Signature {
                signer: timber_seams::SignerId::new("main"),
                keyid: String::new(),
                sig: vec![1],
                material: None,
            },
        );
        for (drive, named) in [("local", "local"), (DRIVE, HOST)] {
            let record = Ask::Record {
                record: Record::Publish(Publish {
                    link: Some(link.clone()),
                    ..publish("0.2.0")
                }),
            };
            ask(&mut connection, &asked(drive, record)).answer.unwrap();
            let place = asked(
                drive,
                Ask::Place {
                    envelope: link.digest(),
                },
            );
            let until = Instant::now() + Duration::from_secs(20);
            let placed = loop {
                let answer = ask(&mut connection, &place).answer.unwrap();
                match serde_json::from_value(answer).unwrap() {
                    Placed::At(place) => break place,
                    Placed::NoneYet { .. } if Instant::now() < until => {
                        std::thread::sleep(LOOK_EVERY);
                    }
                    none @ Placed::NoneYet { .. } => panic!("no place in time: {none:?}"),
                }
            };
            assert_eq!(
                placed,
                Place {
                    store: "timber".into(),
                    drive: drive.into(),
                    host: named.into(),
                    number: 1,
                }
            );
        }
    }
}
