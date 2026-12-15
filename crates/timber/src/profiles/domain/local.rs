//! The trust domain's ledger's profile: the store `ledger_local` opened
//! alone by this process, with no backend, for the length of the command
//! that holds it, from its first read to its last append. Another
//! process holding it is waited for up to 30 seconds, and then the
//! ledger answers unreadable naming `ledger_local`. The serving process
//! does not lead it.
//!
//! The ledger an act's binding hands its core is held for each read and
//! each append alone, and let go after each, so a command holds it for a
//! store's head only from the head's read to its append, and never while
//! it runs on after its write; the append is taken only after the head
//! the caller read, so another writer between the two is refused and the
//! core reads again (each-store-writes-its-signed-head-into-the-ledger).
//! A read where the state folder holds no `stores/ledger_local/` answers
//! no entry and makes none: only an append makes the store. A store's
//! head is refused where an account's `host.toml` is in flume's
//! configuration folder, since the host's earliest attach froze its
//! ledger (a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen).

use std::cell::RefCell;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Map, Value};
use timber_seams::domain::{head_of, Entry, Head, KeyEvent, Ledger};
use timber_seams::{Digest, Seam, SeamError, SeamResult, Source, Why};
use tokio::runtime::Runtime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_resident::store::{CommitError, OpenError, OpenStore};

use super::map;
use super::open::{self, STORE_ID};
use crate::profiles::ledger::drive::open::Accounts;

/// How long a command waits for the store that another process holds.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long a command waits between two looks at a held store.
const LOOK_EVERY: Duration = Duration::from_millis(25);

/// The store held open: its runtime, its tasks and their stop, and the
/// store, until its end.
struct Opened {
    runtime: Runtime,
    tasks: TaskTracker,
    stop: CancellationToken,
    store: Option<OpenStore>,
}

impl Opened {
    fn store(&self) -> &OpenStore {
        self.store
            .as_ref()
            .expect("the store is open until its end")
    }

    fn block_on<F: Future>(&self, future: F) -> F::Output {
        self.runtime.block_on(future)
    }
}

impl Drop for Opened {
    /// Shuts the store and waits for its tasks, so its locks are free once
    /// the command lets it go.
    fn drop(&mut self) {
        if let Some(store) = self.store.take() {
            let _ = self.runtime.block_on(store.shut());
            drop(store);
        }
        self.stop.cancel();
        self.tasks.close();
        self.runtime.block_on(self.tasks.wait());
    }
}

/// How long a ledger holds its store: from its first operation until it
/// is dropped, as a command that reads and appends key events holds it;
/// or for each read and each append alone, as an act's core holds it for
/// a store's head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holding {
    Command,
    EachCall,
}

/// The ledger of the host's local trust domain, the store `ledger_local`
/// of timber's state folder, opened at its first operation and held
/// until it is dropped, or for each operation alone; and flume's accounts
/// folder, whose `host.toml` refuses a store's head.
pub struct LocalLedger {
    state: PathBuf,
    wait: Duration,
    holding: Holding,
    accounts: Option<PathBuf>,
    opened: RefCell<Option<Opened>>,
}

impl LocalLedger {
    /// The ledger in timber's state folder `state`, not yet opened.
    pub fn at(state: &Path) -> LocalLedger {
        LocalLedger {
            state: state.to_path_buf(),
            wait: WAIT,
            holding: Holding::Command,
            accounts: None,
            opened: RefCell::new(None),
        }
    }

    /// The ledger in timber's state folder `state` as an act's binding
    /// hands it to its core: held for each read and each append alone,
    /// and a store's head refused where an account's `host.toml` is in
    /// `accounts`, flume's accounts folder.
    pub fn each_call(state: &Path, accounts: Option<&Path>) -> LocalLedger {
        LocalLedger {
            holding: Holding::EachCall,
            ..LocalLedger::at(state).attached_in(accounts)
        }
    }

    /// The same ledger, refusing a store's head where an account's
    /// `host.toml` is in `accounts`, flume's accounts folder, read as the
    /// drive store's profile reads it.
    pub fn attached_in(mut self, accounts: Option<&Path>) -> LocalLedger {
        self.accounts = accounts.map(Path::to_path_buf);
        self
    }

    /// The ledger of this host, in timber's state folder, which this
    /// process's `XDG_STATE_HOME`, or `HOME`, places; absent naming the
    /// state folder where neither is set.
    pub fn of_host() -> SeamResult<LocalLedger> {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        crate::commands::serve::host::state(
            std::env::var_os("XDG_STATE_HOME").as_deref(),
            home.as_deref(),
        )
        .map(|state| LocalLedger::at(&state))
        .ok_or_else(|| {
            SeamError::absent(
                &Self::source(),
                "timber's state folder: neither XDG_STATE_HOME nor HOME is set to place it",
            )
        })
    }

    /// The same ledger, waiting `wait` for a store another process holds,
    /// in place of [`WAIT`].
    pub fn waiting(mut self, wait: Duration) -> LocalLedger {
        self.wait = wait;
        self
    }

    /// The source every answer of the ledger names.
    pub fn source() -> Source {
        Source::new(Seam::Domain, STORE_ID)
    }

    /// The folder of the store.
    pub fn folder(&self) -> PathBuf {
        open::folder(&self.state)
    }

    fn unreadable(what: &str, said: impl Into<String>) -> SeamError {
        SeamError::unreadable(&Self::source(), what, Some(said.into()))
    }

    fn refused(why: Why, said: Option<String>) -> SeamError {
        SeamError::refused(&Self::source(), why, said)
    }

    /// The store opened alone, waiting up to the ledger's wait while
    /// another holds it; unreadable naming the store past the wait.
    fn open(&self) -> SeamResult<Opened> {
        let what = format!("the store {STORE_ID}");
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| {
                Self::unreadable(&what, format!("no runtime could be made: {error}"))
            })?;
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let until = Instant::now() + self.wait;
        loop {
            let opened = runtime.block_on(open::open(&self.state, &tasks, stop.child_token()));
            match opened {
                Ok(store) => {
                    return Ok(Opened {
                        runtime,
                        tasks,
                        stop,
                        store: Some(store),
                    })
                }
                Err(OpenError::Held(_)) if Instant::now() < until => std::thread::sleep(LOOK_EVERY),
                Err(OpenError::Held(folder)) => {
                    return Err(Self::unreadable(
                        &what,
                        format!(
                            "another process holds the store at {}, and timber waited {} for it",
                            folder.display(),
                            seconds(self.wait)
                        ),
                    ))
                }
                Err(error) => return Err(Self::unreadable(&what, error.to_string())),
            }
        }
    }

    /// `act` over the store, opened at the first operation and held after,
    /// or shut once `act` answers where the ledger is held for each call.
    fn with_store<T>(&self, act: impl FnOnce(&Opened) -> SeamResult<T>) -> SeamResult<T> {
        let mut opened = self.opened.borrow_mut();
        if opened.is_none() {
            *opened = Some(self.open()?);
        }
        let answer = act(opened.as_ref().expect("the store was opened"));
        if self.holding == Holding::EachCall {
            *opened = None;
        }
        answer
    }

    /// The `host.toml` of an account in the accounts folder, the first in
    /// the order of their folders' ids that reads as an attachment; none
    /// where no account's does, or no accounts folder is given.
    fn attachment(&self) -> Option<PathBuf> {
        Accounts::at(self.accounts.as_deref()?).first_attachment()
    }

    /// Every entry the store holds, in order from the first, each event
    /// mapped with the domain's digest, the leaf of the first.
    fn read(opened: &Opened) -> SeamResult<Vec<Entry>> {
        let what = "the ledger's entries";
        let leader = opened
            .store()
            .leader()
            .ok_or_else(|| Self::unreadable(what, format!("the store {STORE_ID} is shut")))?;
        let rows = leader
            .query("select seq, name, args, leaf from entries order by seq")
            .map_err(|error| Self::unreadable(what, error.to_string()))?;
        let mut entries: Vec<Entry> = Vec::with_capacity(rows.len());
        for row in rows {
            let (number, name, args, leaf) =
                row_of(&row).map_err(|said| Self::unreadable(what, said))?;
            let domain = entries.first().map_or(&leaf, |first| &first.leaf).clone();
            let event = map::key_event(&name, &args, &domain)
                .map_err(|said| Self::unreadable(what, format!("entry {number}: {said}")))?;
            entries.push(Entry {
                number,
                leaf,
                event,
            });
        }
        Ok(entries)
    }
}

/// `wait` in whole seconds, as a person reads it.
fn seconds(wait: Duration) -> String {
    match wait.as_secs() {
        1 => "1 second".into(),
        n => format!("{n} seconds"),
    }
}

/// An entry's row: its number, its event's name and arguments, and its
/// leaf; the words why it reads as none.
fn row_of(row: &Map<String, Value>) -> Result<(u64, String, Value, Digest), String> {
    let number = row
        .get("seq")
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("a row of entries holds no number: {row:?}"))?;
    let text = |column: &str| {
        row.get(column)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| format!("entry {number} holds no {column}"))
    };
    let name = text("name")?;
    let args = match row.get("args") {
        Some(Value::String(json)) => serde_json::from_str(json)
            .map_err(|error| format!("entry {number}'s arguments are no JSON: {error}"))?,
        Some(other) => other.clone(),
        None => return Err(format!("entry {number} holds no arguments")),
    };
    let leaf = Digest::parse(&text("leaf")?)
        .map_err(|bad| format!("entry {number}'s leaf is no digest: {bad}"))?;
    Ok((number, name, args, leaf))
}

impl Ledger for LocalLedger {
    /// Every entry the store holds; none where the state folder holds no
    /// `stores/ledger_local/` and the store is not open, with no folder
    /// made.
    fn entries(&self) -> SeamResult<Vec<Entry>> {
        if self.opened.borrow().is_none() && !self.folder().exists() {
            return Ok(Vec::new());
        }
        self.with_store(Self::read)
    }

    /// `event` committed as the published event the profile maps it to,
    /// only where `after` is the head the store holds; refused naming the
    /// head otherwise, and refused naming the event and why where the
    /// store's check of the event as the cloud speaks it refuses it, the
    /// store holding none of it. A store's head is refused naming the
    /// account's `host.toml` where one is in flume's accounts folder, with
    /// the store not opened.
    fn append(&self, after: Option<&Head>, event: &KeyEvent) -> SeamResult<Entry> {
        if let (KeyEvent::Head(_), Some(host_toml)) = (event, self.attachment()) {
            return Err(Self::refused(
                Why::Said,
                Some(format!(
                    "{} is on this host: the host's ledger takes no entry after its attach, and a store's head waits for the account's ledger",
                    host_toml.display()
                )),
            ));
        }
        self.with_store(|opened| {
            let entries = Self::read(opened)?;
            let head = head_of(&entries);
            if after != head.as_ref() {
                return Err(Self::refused(Why::NotLedgersHead { head }, None));
            }
            let domain = entries.first().map(|first| &first.leaf);
            let published = map::published(event, domain)
                .map_err(|said| Self::refused(Why::Said, Some(said)))?;
            let name = published.name();
            let input = published.input().map_err(|refused| {
                Self::refused(Why::Said, Some(format!("{name} is refused: {refused}")))
            })?;
            opened
                .block_on(opened.store().commit(vec![input]))
                .map_err(|error| match error {
                    CommitError::Unfit { .. } => Self::refused(Why::Said, Some(error.to_string())),
                    other => Self::unreadable("the ledger", other.to_string()),
                })?;
            let next = head.map_or(1, |head| head.number + 1);
            Self::read(opened)?
                .into_iter()
                .find(|entry| entry.number == next)
                .ok_or_else(|| {
                    Self::unreadable(
                        "the ledger",
                        format!("the store took {name} and holds no entry {next}"),
                    )
                })
        })
    }
}
