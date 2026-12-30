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
//! Every read is of the store's log, whole, and is held to the last head that
//! timber read of the ledger, which its state folder keeps ([`LastHead`]), so
//! a ledger that lost its end is refused.
//! A read where the data folder holds no `ledger/host/stores/ledger_local/`
//! and no last head is kept answers no entry and makes none: only an append
//! makes the store. Where a last head is kept, the ledger is gone, and each
//! read and each append is refused, with no folder made, but for a
//! `timber init --key`, which begins a new ledger once the old one's folder
//! is away ([`LocalLedger::beginning`]). A store's
//! head is refused where an account's `host.toml` is in flume's
//! configuration folder, since the host's earliest attach froze its
//! ledger (a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen).

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::Value;
use timber_core::domain::{self, ONCE_BACK};
use timber_seams::domain::{head_of, Entry, Head, KeyEvent, Ledger};
use timber_seams::{Digest, Seam, SeamError, SeamResult, Source, Why};
use timber_verify::export::{self, chain_of, Document};
use tokio::runtime::Runtime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_resident::ledger_head::HeadAt;
use weir_resident::store::{CommitError, Folders, OpenError, OpenStore};

use super::last_head::LastHead;
use super::map;
use super::open::{self, STORE_ID};
use super::telling;
use crate::profiles::drive_store::drive::live::logged;
use crate::profiles::drive_store::drive::open::Accounts;

/// How long a command waits for the store that another process holds.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long a command waits between two looks at a held store.
const LOOK_EVERY: Duration = Duration::from_millis(25);

/// The store held open: its runtime, its tasks and their stop, the store,
/// until its end, and whether the opening made it, where the host had none.
struct Opened {
    runtime: Runtime,
    tasks: TaskTracker,
    stop: CancellationToken,
    store: Option<OpenStore>,
    made: bool,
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
/// in `ledger/host/` of timber's data folder, the only copy there is
/// (a-history-that-only-its-host-holds-lives-in-the-data-folder), opened at
/// its first operation and held until it and each of its clones, which share
/// the store, is dropped, or for each operation alone; and flume's accounts
/// folder, whose `host.toml` refuses a store's head.
#[derive(Clone)]
pub struct LocalLedger {
    at: SeamResult<Folders>,
    wait: Duration,
    holding: Holding,
    begins: bool,
    accounts: Option<PathBuf>,
    opened: Arc<Mutex<Option<Opened>>>,
    appended: Arc<AtomicU64>,
    say: Say,
}

/// Where the ledger tells a person what refuses nothing; whether someone
/// hears it.
type Say = Arc<dyn Fn(&str) -> bool + Send + Sync>;

impl LocalLedger {
    /// The ledger in timber's data folder and state folder `at`, not yet
    /// opened: it lies in the data folder, and one that the state folder
    /// holds in `stores/` is moved there, once, at the first operation.
    pub fn at(at: &Folders) -> LocalLedger {
        LocalLedger::placed(Ok(at.clone()))
    }

    /// The ledger of a host whose timber's state folder is `state` and whose
    /// data directory is `data`, the user's; each operation is absent naming
    /// the variables where no data directory is placed.
    pub fn under(data: Option<&Path>, state: &Path) -> LocalLedger {
        LocalLedger::placed(
            data.map(|data| Folders {
                data: data.join("timber"),
                state: state.to_path_buf(),
            })
            .ok_or_else(|| {
                Self::unplaced("data folder: neither XDG_DATA_HOME nor HOME is set to place it")
            }),
        )
    }

    fn placed(at: SeamResult<Folders>) -> LocalLedger {
        LocalLedger {
            at,
            wait: WAIT,
            holding: Holding::Command,
            begins: false,
            accounts: None,
            opened: Arc::default(),
            appended: Arc::default(),
            say: Arc::new(telling::tell),
        }
    }

    /// The same ledger as an act's binding hands it to its core: held for
    /// each read and each append alone.
    pub fn each_call(mut self) -> LocalLedger {
        self.holding = Holding::EachCall;
        self
    }

    /// The same ledger for the one act that begins a new ledger in the place of
    /// one that is gone, a `timber init` that names the owner's key: a store
    /// that is not there is a new ledger's, whatever last head is kept, once
    /// `ledger/host/` of the data folder is not there either.
    pub fn beginning(mut self) -> LocalLedger {
        self.begins = true;
        self
    }

    /// The same ledger, refusing a store's head where an account's
    /// `host.toml` is in `accounts`, flume's accounts folder, read as the
    /// drive store's profile reads it.
    pub fn attached_in(mut self, accounts: Option<&Path>) -> LocalLedger {
        self.accounts = accounts.map(Path::to_path_buf);
        self
    }

    /// The ledger of this host, in timber's data folder, which this
    /// process's `XDG_DATA_HOME`, or `HOME`, places, its state folder
    /// placed by `XDG_STATE_HOME`, or `HOME`; absent naming the folder where
    /// neither of its variables is set.
    pub fn of_host() -> SeamResult<LocalLedger> {
        let home = std::env::var_os("HOME")
            .filter(|home| !home.is_empty())
            .map(PathBuf::from);
        let state = crate::commands::serve::host::state(
            std::env::var_os("XDG_STATE_HOME").as_deref(),
            home.as_deref(),
        )
        .ok_or_else(|| {
            Self::unplaced("state folder: neither XDG_STATE_HOME nor HOME is set to place it")
        })?;
        let data = crate::bindings::data(
            std::env::var_os("XDG_DATA_HOME").as_deref(),
            home.as_deref(),
        );
        let ledger = LocalLedger::under(data.as_deref(), &state);
        ledger.at.clone().map(|_| ledger)
    }

    /// Absent: timber's `folder`, which no variable places.
    fn unplaced(folder: &str) -> SeamError {
        SeamError::absent(&Self::source(), format!("timber's {folder}"))
    }

    /// The same ledger, waiting `wait` for a store another process holds,
    /// in place of [`WAIT`].
    pub fn waiting(mut self, wait: Duration) -> LocalLedger {
        self.wait = wait;
        self
    }

    /// The same ledger, telling `say` what refuses nothing, in place of
    /// whoever hears it ([`telling`]).
    #[cfg(test)]
    pub(crate) fn saying(mut self, say: impl Fn(&str) + Send + Sync + 'static) -> LocalLedger {
        self.say = Arc::new(move |words| {
            say(words);
            true
        });
        self
    }

    /// The source every answer of the ledger names.
    pub fn source() -> Source {
        Source::new(Seam::Domain, STORE_ID)
    }

    /// The folder of the store; absent where no variable places it.
    pub fn folder(&self) -> SeamResult<PathBuf> {
        self.at
            .as_ref()
            .map(|at| open::folder(&at.data))
            .map_err(Clone::clone)
    }

    /// The file beside the store that keeps which key signs for the person;
    /// absent where no variable places it.
    pub fn signing_key(&self) -> SeamResult<PathBuf> {
        self.at
            .as_ref()
            .map(|at| open::signing_key(&at.data))
            .map_err(Clone::clone)
    }

    /// Whether the host has the store, in its folder or in the one it is
    /// moved from; unreadable where a folder on the way cannot be looked in.
    fn exists(&self) -> SeamResult<bool> {
        let at = self.at.as_ref().map_err(Clone::clone)?;
        for folder in [open::folder(&at.data), open::moved_from(&at.state)] {
            let there = folder.try_exists().map_err(|error| {
                let what = format!("whether the ledger is at {}", folder.display());
                Self::unreadable(&what, error.to_string())
            })?;
            if there {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether the host has the store; unreadable where it has none and timber
    /// kept a last head of it, since that ledger is gone, but where a new one
    /// begins ([`LocalLedger::beginning`]). Every path to a store
    /// that is not there comes by here, before it makes a folder.
    fn there(&self) -> SeamResult<bool> {
        if self.exists()? {
            return Ok(true);
        }
        let begins = self.begins && self.is_away()?;
        let judged = self.last_head(|last| {
            let judged = if begins {
                last.may_begin()
            } else {
                last.gone()
            };
            judged.map_err(|said| Self::not_on(&last, said))
        })?;
        match judged {
            Ok(()) => Ok(false),
            // Another process can make the store and keep its head between the
            // two looks.
            Err(_) if self.exists()? => Ok(true),
            Err(gone) => Err(gone),
        }
    }

    /// Whether nothing of the ledger's folder in the data folder is there;
    /// unreadable where that cannot be looked at.
    fn is_away(&self) -> SeamResult<bool> {
        let at = self.at.as_ref().map_err(Clone::clone)?;
        let folder = open::backed_up(&at.data);
        folder.try_exists().map(|there| !there).map_err(|error| {
            let what = format!("whether {} is there", folder.display());
            Self::unreadable(&what, error.to_string())
        })
    }

    /// Unreadable: the ledger does not go on from `last`, as `said` tells.
    fn not_on(last: &LastHead, said: String) -> SeamError {
        let what = format!("this computer's ledger of keys, {}", last.ledger.display());
        Self::unreadable(&what, said)
    }

    /// Unreadable: the store's folder is there and holds no entry, which is
    /// no host that never had a ledger.
    pub fn emptied(&self) -> SeamError {
        let at = self.folder().unwrap_or_default();
        Self::unreadable(
            &format!("the ledger at {}", at.display()),
            format!("its folder is there and holds no entry, so a ledger may be lost: put the folder back from a backup; {ONCE_BACK}; run timber init --key <file> only where this computer never had a ledger"),
        )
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
        let at = self.at.as_ref().map_err(Clone::clone)?;
        let made = !self.there()?;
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
            let opened = runtime.block_on(open::open(at, &tasks, stop.child_token()));
            match opened {
                Ok(store) => {
                    return Ok(Opened {
                        runtime,
                        tasks,
                        stop,
                        store: Some(store),
                        made,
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

    /// How many entries this ledger and its clones appended, by which a
    /// reader that keeps a read of it knows to read it again.
    pub fn appended(&self) -> u64 {
        self.appended.load(Ordering::SeqCst)
    }

    fn opened(&self) -> MutexGuard<'_, Option<Opened>> {
        self.opened.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Every entry the ledger holds, as [`Ledger::entries`] answers them,
    /// the store let go again where no operation held it before: a check
    /// that reads the ledger keeps no other command from it. None where the
    /// host has no such store, which it does not make.
    pub fn entries_once(&self) -> SeamResult<Option<Vec<Entry>>> {
        self.once(|opened| self.read(opened))
    }

    /// Every event of the store's log from the first, whole, as weir's tree
    /// reads an event and as the store holds it, no signature of them checked
    /// here. The store is let go again where no operation held it before.
    /// Unreadable where the log's events and the store's head differ, so a
    /// part is never given as the whole, where the ledger does not go on from
    /// its last head, and where the store holds no event. None where the host
    /// has no such store, which it does not make.
    pub fn events_once(&self) -> SeamResult<Option<Vec<export::Event>>> {
        self.once(|opened| {
            let events = self.held(opened)?;
            if events.is_empty() {
                return Err(self.emptied());
            }
            Ok(events)
        })
    }

    /// `read` over the store, let go again where no operation held it before;
    /// none where the host has no such store, which it does not make; unreadable
    /// where that store is gone.
    fn once<T>(&self, read: impl FnOnce(&Opened) -> SeamResult<T>) -> SeamResult<Option<T>> {
        if let Some(opened) = self.opened().as_ref() {
            return read(opened).map(Some);
        }
        if !self.there()? {
            return Ok(None);
        }
        read(&self.open()?).map(Some)
    }

    /// `act` over the store, opened at the first operation and held after,
    /// or shut once `act` answers where the ledger is held for each call.
    fn with_store<T>(&self, act: impl FnOnce(&Opened) -> SeamResult<T>) -> SeamResult<T> {
        let mut opened = self.opened();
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
    pub fn attachment(&self) -> Option<PathBuf> {
        Accounts::at(self.accounts.as_deref()?).first_attachment()
    }

    /// Every entry of the store's log, in order from the first, each event
    /// mapped with the domain's digest, the leaf of the first. No table is
    /// read: the log alone is what the ledger's head covers.
    fn read(&self, opened: &Opened) -> SeamResult<Vec<Entry>> {
        Self::entries_of(&self.held(opened)?)
    }

    /// Every event of the store's log, whole, and its head, which its number
    /// of events and their root give; unreadable where they do not.
    fn log(opened: &Opened) -> SeamResult<(Vec<export::Event>, HeadAt)> {
        let what = "the ledger's entries";
        let store = opened.store();
        let head = store
            .head()
            .map_err(|error| Self::unreadable(what, error.to_string()))?;
        // Every event of the log, not the head's number of them, which
        // stops where the log's chain breaks.
        let events = logged(store, u64::MAX)
            .and_then(|events| whole(events, &head))
            .map_err(|said| Self::unreadable(what, said))?;
        Ok((events, head))
    }

    /// Whether each of `events`, the store's log from the first, passes the
    /// checks of the ledger ([`domain::read`]).
    fn taken(events: &[export::Event]) -> bool {
        Self::entries_of(events).is_ok_and(|entries| domain::read(&entries).is_ok())
    }

    /// Every event of the store's log, whole, where it goes on from the last
    /// head that timber read of the ledger, which its head is from then on
    /// where each entry passes its checks, which are the caller's to refuse;
    /// unreadable naming what is missing otherwise. A store that this opening
    /// made, where the host had none, begins a ledger of its own, which has no
    /// last head until its first entry.
    fn held(&self, opened: &Opened) -> SeamResult<Vec<export::Event>> {
        let (events, head) = Self::log(opened)?;
        if events.is_empty() && opened.made {
            return Ok(events);
        }
        self.last_head(|last| {
            last.hold(&events, &head, &|| Self::taken(&events), &*self.say)
                .map_err(|said| Self::not_on(&last, said))
        })??;
        Ok(events)
    }

    /// `act` over the ledger's last head, which timber's state folder keeps.
    fn last_head<T>(&self, act: impl FnOnce(LastHead) -> T) -> SeamResult<T> {
        let at = self.at.as_ref().map_err(Clone::clone)?;
        Ok(act(LastHead {
            kept: &open::last_head(&at.state),
            ledger: &open::backed_up(&at.data),
        }))
    }

    /// The entry `number` after the entries `before`, its event mapped;
    /// unreadable, as an entry that fails a check, where it reads as none.
    fn entry(
        before: &[Entry],
        number: u64,
        name: &str,
        args: &Value,
        leaf: Digest,
    ) -> SeamResult<Entry> {
        let domain = before.first().map_or(&leaf, |first| &first.leaf);
        let event = map::key_event(name, args, domain)
            .map_err(|said| timber_core::domain::unreadable_at(number, &said))?;
        Ok(Entry {
            number,
            leaf,
            event,
        })
    }

    /// `events`, the store's log from the first, as [`Ledger::entries`]
    /// answers them.
    pub fn entries_of(events: &[export::Event]) -> SeamResult<Vec<Entry>> {
        let mut entries: Vec<Entry> = Vec::with_capacity(events.len());
        for event in events {
            let leaf = Digest::parse(&open::leaf(event)).map_err(|bad| {
                timber_core::domain::unreadable_at(event.number, &format!("its leaf: {bad}"))
            })?;
            entries.push(Self::entry(
                &entries,
                event.number,
                &event.name,
                &event.args,
                leaf,
            )?);
        }
        Ok(entries)
    }
}

/// `events`, every one that the log gives, where their number and their
/// tree's root are those of `head`, the store's; the words of the
/// difference otherwise.
fn whole(events: Vec<export::Event>, head: &HeadAt) -> Result<Vec<export::Event>, String> {
    let count = events.len();
    if u64::try_from(count) != Ok(head.size) {
        return Err(format!(
            "the log gives {count} entries and the store's head is at {}",
            head.size
        ));
    }
    let document = Document {
        store: STORE_ID.into(),
        class: String::new(),
        events,
        heads: Vec::new(),
        before: Vec::new(),
        consistency: Vec::new(),
        included: Vec::new(),
    };
    if chain_of(&document).roots.get(&head.size) != Some(&head.root) {
        return Err(format!(
            "the log gives {count} entries, and their root is not that of the store's head"
        ));
    }
    Ok(document.events)
}

/// `wait` in whole seconds, as a person reads it.
fn seconds(wait: Duration) -> String {
    match wait.as_secs() {
        1 => "1 second".into(),
        n => format!("{n} seconds"),
    }
}

impl Ledger for LocalLedger {
    /// Every entry the store holds; none where the data folder holds no
    /// `ledger/host/stores/ledger_local/`, no last head of it is kept and the
    /// store is not open, with no folder made.
    fn entries(&self) -> SeamResult<Vec<Entry>> {
        let held = self.opened().is_some();
        if !held && !self.there()? {
            return Ok(Vec::new());
        }
        self.with_store(|opened| self.read(opened))
    }

    /// `event` committed as the published event the profile maps it to,
    /// only where `after` is the head the store holds; refused naming the
    /// head otherwise, and refused naming the event and why where the
    /// store's check of the event as the cloud speaks it refuses it, the
    /// store holding none of it. The ledger's head with the entry is kept as
    /// its last before the append answers, where each entry passes its checks;
    /// a first entry says before that where it takes the place of a ledger
    /// that is gone.
    /// A store's head is refused naming the account's `host.toml` where one is
    /// in flume's accounts folder, with the store not opened.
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
            let entries = self.read(opened)?;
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
            self.appended.fetch_add(1, Ordering::SeqCst);
            let next = head.map_or(1, |head| head.number + 1);
            // The entries before it begin a ledger, or their head is the one
            // kept under this same hold of the store, so each of them was
            // taken. A store's head after them refuses no ledger, so no
            // signature is read again for one.
            let (events, now) = Self::log(opened)?;
            self.last_head(|last| {
                let whole = entries.is_empty() || last.is_at(next - 1);
                let a_head = !entries.is_empty() && matches!(event, KeyEvent::Head(_));
                if whole && (a_head || Self::taken(&events)) {
                    if entries.is_empty() {
                        last.begun(&*self.say);
                    }
                    last.keep(&events, &now, &*self.say);
                }
            })?;
            Self::entries_of(&events)?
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

#[cfg(test)]
mod tests {
    use super::*;

    /// `count` events of one chain from the first.
    fn events(count: u64) -> Vec<export::Event> {
        (1..=count)
            .map(|number| export::Event {
                number,
                parent: number - 1,
                name: "v1.HeadWritten".into(),
                args: serde_json::json!({ "size": number }),
                client: "client".into(),
                session: "session".into(),
            })
            .collect()
    }

    fn head(events: Vec<export::Event>) -> HeadAt {
        let size = events.len() as u64;
        let document = Document {
            store: STORE_ID.into(),
            class: String::new(),
            events,
            heads: Vec::new(),
            before: Vec::new(),
            consistency: Vec::new(),
            included: Vec::new(),
        };
        let root = chain_of(&document).roots[&size];
        HeadAt { size, root }
    }

    // Requirement: timber gives every entry of the host's own ledger, whole

    #[test]
    fn a_log_whose_entries_are_not_the_heads_is_not_given_as_whole() {
        assert_eq!(whole(events(5), &head(events(5))), Ok(events(5)));
        assert_eq!(whole(Vec::new(), &head(Vec::new())), Ok(Vec::new()));
        for (given, at) in [(3, 5), (5, 3), (0, 2)] {
            assert_eq!(
                whole(events(given), &head(events(at))),
                Err(format!(
                    "the log gives {given} entries and the store's head is at {at}"
                ))
            );
        }
        // A log that lacks its third entry: the head ends before the gap.
        let mut gap = events(5);
        gap.remove(2);
        assert!(whole(gap, &head(events(2))).is_err());
        let mut other = events(5);
        other[1].args = serde_json::json!({ "size": 9 });
        let said = whole(other, &head(events(5))).unwrap_err();
        assert!(said.contains("root"), "{said}");
    }
}
