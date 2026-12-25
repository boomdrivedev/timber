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
//! It holds, too, what an answer to another tool on the host reads: the
//! drive store over one drive's led store, which reads and never writes,
//! and the wait for an event that the asker heard of, which lets the
//! store's lock go between two looks
//! (timber-answers-for-a-followed-repository-as-for-the-drives-own); and
//! each version's index that such an answer read, since what a digest
//! holds never changes
//! (a-version-that-timber-calls-breaking-is-offered-as-a-major-one).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{self, BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::de::{DeserializeOwned, IgnoredAny};
use timber_core::answer_json;
use timber_core::versions::DriveVersions;
use timber_seams::{
    ActRefused, Chain, ChannelId, ComponentName, DeclaredPolicy, Digest, DriveStore, Envelope,
    HeldReports, HeldSignedPolicies, IndexMeta, InstallationName, Publish, Read, Record,
    RepositoryName, Seam, SeamError, SeamResult, Source, StoreSync, Why,
};
use tokio::runtime::Runtime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_resident::health::SyncHealth;
use weir_resident::store::{DriveId, OpenError, OpenStore};

use super::host::Host;
use super::versions;
use crate::profiles::drive_store::drive::live::{Keeping, LiveDriveStore, Reading};
use crate::profiles::drive_store::drive::open::{self, Accounts, SyncBy};
use crate::profiles::drive_store::drive::protocol::{answer, Answer, Ask, Asked, Hello, Question};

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

/// The stores the serving process leads, by drive, on its runtime, in
/// timber's state folder, attached through the accounts of flume's
/// configuration folder.
pub struct Leading {
    state: PathBuf,
    accounts: Option<Accounts>,
    runtime: Runtime,
    tasks: TaskTracker,
    stop: CancellationToken,
    stores: Mutex<BTreeMap<String, Led>>,
    event_wait: Duration,
    indexes: Indexes,
    index_reads: Duration,
}

fn source() -> Source {
    Source::new(Seam::DriveStore, "serve")
}

impl Leading {
    /// The serving process's lead of the stores in `state`, each attached
    /// through `accounts` where one names its drive.
    pub fn new(state: &Path, accounts: Option<Accounts>) -> io::Result<Leading> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()?;
        Ok(Leading {
            state: state.to_path_buf(),
            accounts,
            runtime,
            tasks: TaskTracker::new(),
            stop: CancellationToken::new(),
            stores: Mutex::default(),
            event_wait: EVENT_WAIT,
            indexes: Mutex::default(),
            index_reads: INDEX_READS,
        })
    }

    /// The lead with `wait` in place of [`EVENT_WAIT`].
    #[cfg(test)]
    pub(super) fn waiting_for_events(mut self, wait: Duration) -> Leading {
        self.event_wait = wait;
        self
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

    /// The store of `drive`, led: the one this process leads already,
    /// else opened, with its backend where a `host.toml` names the drive,
    /// waiting until `until` while a command holds it alone.
    fn led(&self, drive: &DriveId, until: Instant) -> SeamResult<Led> {
        let mut stores = self.stores.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(led) = stores.get(drive.as_str()) {
            return Ok(led.clone());
        }
        let attached = || {
            self.accounts
                .as_ref()
                .and_then(|accounts| accounts.attached(drive))
                .map(SyncBy::Host)
        };
        let store = loop {
            let opened = self.runtime.block_on(open::open(
                &self.state,
                drive,
                attached(),
                &self.tasks,
                self.stop.child_token(),
            ));
            match opened {
                Ok(store) => break store,
                Err(OpenError::Held(_)) if Instant::now() < until => std::thread::sleep(LOOK_EVERY),
                Err(error) => {
                    return Err(SeamError::unreadable(
                        &source(),
                        format!("the store {}", open::store_id(drive)),
                        Some(error.to_string()),
                    ))
                }
            }
        };
        let led = Arc::new(Mutex::new(store));
        stores.insert(drive.as_str().to_string(), led.clone());
        Ok(led)
    }

    /// `asked` answered by the drive store of its repository in its drive's
    /// store, under the store's one lock.
    pub fn ask(&self, asked: Asked) -> SeamResult<serde_json::Value> {
        let drive = open::drive(Some(&asked.drive), None)?;
        let keeping = Keeping::new(&asked.repository, &asked.roots);
        self.within(&drive, &keeping, Instant::now() + WAIT, |drive_store| {
            self.runtime.block_on(answer(drive_store, asked.ask))
        })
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
        let led = self.led(drive, until)?;
        let store = led.lock().unwrap_or_else(PoisonError::into_inner);
        let reading = Reading::new(&self.state, drive, false);
        act(&LiveDriveStore::new(&store, keeping, &reading))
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

    /// Whether an event of a store this process leads waits to go to its
    /// object.
    pub fn waiting(&self) -> bool {
        let stores = self.stores.lock().unwrap_or_else(PoisonError::into_inner);
        stores.values().any(|led| {
            let store = led.lock().unwrap_or_else(PoisonError::into_inner);
            matches!(store.health(), SyncHealth::Cloud(cloud) if cloud.waiting > 0)
        })
    }

    /// The drives whose stores this process leads, in order.
    pub fn drives(&self) -> Vec<String> {
        let stores = self.stores.lock().unwrap_or_else(PoisonError::into_inner);
        stores.keys().cloned().collect()
    }

    /// One connection on `drive-store.sock`: the `hello` first, then each line
    /// asked answered with one line, until the asker closes it. A line that
    /// is an object with the member `question` is another tool's
    /// [`Question`], answered in the form of every `--json` answer, each
    /// checkout bound as `host` binds it; any other line is a command's ask.
    /// A line that does not read is answered unreadable with the parser's
    /// words.
    pub fn serve(self: &Arc<Self>, stream: UnixStream, host: &Host) -> io::Result<()> {
        let mut writer = stream.try_clone()?;
        writeln!(writer, "{}", line(&Hello::ours())?)?;
        for asked in BufReader::new(stream).lines() {
            let asked = asked?;
            if is_question(&asked) {
                let answer = self.answered(&asked, host, Instant::now());
                writeln!(writer, "{}", line(&answer_json(&answer))?)?;
                continue;
            }
            let answer = match serde_json::from_str::<Asked>(&asked) {
                Ok(asked) => self.ask(asked),
                Err(error) => Err(SeamError::unreadable(
                    &source(),
                    "the ask",
                    Some(error.to_string()),
                )),
            };
            writeln!(writer, "{}", line(&Answer { answer })?)?;
        }
        Ok(())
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

/// Whether `asked` is a JSON object with the member `question`.
fn is_question(asked: &str) -> bool {
    serde_json::from_str::<BTreeMap<String, IgnoredAny>>(asked)
        .is_ok_and(|members| members.contains_key("question"))
}

/// The number of the last event of `store` that has its number for good: the
/// last of its object's events that the copy holds, or, with no backend, the
/// last event that the store's leader holds.
pub(crate) fn head(store: &OpenStore) -> u64 {
    let local = store
        .leader()
        .map_or(0, |leader| leader.sync_state().borrow().local_head.global);
    head_of(&store.health(), local)
}

/// [`head`] of a store whose sync's health is `health` and whose leader's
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
            Why::Said,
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

    fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>> {
        self.ask(Ask::Policies)
    }

    fn signed_policies(&self) -> SeamResult<HeldSignedPolicies> {
        self.ask(Ask::SignedPolicies)
    }

    fn sync(&self) -> SeamResult<StoreSync> {
        self.ask(Ask::Sync)
    }

    fn read(&self) -> SeamResult<Read> {
        self.ask(Ask::Read)
    }

    fn across(&self, roots: &[RepositoryName]) {
        *self.roots.borrow_mut() = roots.to_vec();
    }
}

/// `value` as one JSON line the socket carries.
fn line(value: &impl serde::Serialize) -> io::Result<String> {
    serde_json::to_string(value).map_err(io::Error::other)
}

impl Drop for Leading {
    /// Shuts each store it leads and waits for their tasks, so their
    /// locks are free once the process ends.
    fn drop(&mut self) {
        let stores = std::mem::take(
            self.stores
                .get_mut()
                .unwrap_or_else(PoisonError::into_inner),
        );
        for (_, led) in stores {
            if let Ok(led) = Arc::try_unwrap(led) {
                let store = led.into_inner().unwrap_or_else(PoisonError::into_inner);
                let _ = self.runtime.block_on(store.shut());
            }
        }
        self.stop.cancel();
        self.tasks.close();
        self.runtime.block_on(self.tasks.wait());
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::sync::Arc;

    use serde_json::{json, Value};
    use tempfile::TempDir;
    use timber_seams::{Branch, ChannelName, Revision, Version};
    use weir_attach::{HostKey, KeyError, KeyName, KeyStore};
    use weir_resident::health::{CloudSync, Heads, SyncFailure};

    use super::*;
    use crate::profiles::drive_store::drive::alone::Alone;
    use crate::profiles::drive_store::drive::conformance::nth;
    use crate::profiles::drive_store::drive::open::{local, HOST_TOML};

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
            store: Source::new(Seam::Store, "layout, /srv/timber"),
            notes: None,
            link: None,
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

    /// A connection served by `leading` on a thread of its own, as
    /// `drive-store.sock` serves each: the asker's end, its `hello` read.
    fn connected(leading: &Arc<Leading>) -> (BufReader<UnixStream>, UnixStream) {
        let (asker, served) = UnixStream::pair().unwrap();
        let leading = Arc::clone(leading);
        let host = Host::of_state(&leading.state);
        std::thread::spawn(move || leading.serve(served, &host));
        let mut reader = BufReader::new(asker.try_clone().unwrap());
        let mut hello = String::new();
        reader.read_line(&mut hello).unwrap();
        assert_eq!(
            serde_json::from_str::<Hello>(&hello).unwrap(),
            Hello::ours(),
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

        fn read(&self, _: &KeyName) -> Result<Option<HostKey>, KeyError> {
            Err(KeyError::NoStore("no key".into()))
        }
    }

    /// The lead of the stores in `state`, whose account attaches the drive
    /// `d1` to an origin that no sync reaches.
    pub(in crate::commands::serve) fn attached(state: &Path) -> Leading {
        let accounts = state.join("accounts");
        let folder = accounts.join("acc-a");
        std::fs::create_dir_all(&folder).unwrap();
        weir_attach::write_attachment(
            &folder.join(HOST_TOML),
            &weir_attach::Attachment {
                host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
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
        Leading::new(
            state,
            Some(Accounts::with_keys(&accounts, Arc::new(NoKeys))),
        )
        .unwrap()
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
}
