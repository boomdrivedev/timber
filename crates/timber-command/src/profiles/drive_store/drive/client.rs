//! A command's drive store: timber's store for its drive asked of the host's
//! serving process over `drive-store.sock`, or, where none answers, opened alone
//! with no backend for the command's own length, waiting up to 30 seconds
//! while another command holds it, and the record of a publish up to two
//! minutes, since its version is out already; a write to a drive that an account's
//! `host.toml` names starts the serving process as the first asker does,
//! and a read starts none
//! (timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers,
//! the-first-asker-starts-the-hosts-serving-process,
//! the-service-manager-starts-each-resident). It follows boom's own
//! (boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers).
//!
//! What it does with a process of another version is [`super::reach`]'s
//! (an-older-client-never-ends-a-newer-resident). Where the process that
//! it asks ends, the command takes a way to the store again, and sends
//! again only an ask that the process surely did not take, so no record is
//! written twice.
//!
//! In a GitHub Actions job, a command never asks or starts the serving
//! process, which the runner would kill with the job before its events
//! go: it holds its drive's store alone, with the job's sync, for its own
//! length. It waits for the store to be read from its source before its
//! first act, and for the store's object to take each write's events
//! before the write answers, since the runner ends with the job
//! (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).

use std::cell::RefCell;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use timber_seams::domain::{Root, Tree};
use timber_seams::{
    ActRefused, Chain, ChannelId, ComponentName, DeclaredPolicy, Digest, DriveStore, Envelope,
    HeldReports, InstallationName, Publish, Read, Record, RepositoryName, Seam, SeamError,
    SeamResult, Source, StoreSync,
};
use weir_resident::health::SyncHealth;
use weir_resident::store::{DriveId, OpenError};

use super::alone::Alone;
use super::job::{self, JobSync, Wait};
use super::live::{Keeping, Reading};
use super::open::{self, Accounts, SyncBy};
use super::protocol::{statement_for, Ask, Asked};
use super::reach::{Asking, Put, Reaching, Say};

/// How long a command waits for a store another command holds alone.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long the record of a publish waits for a store another command
/// holds alone, longer than any other act: its version is out by then.
pub const PUBLISHED_WAIT: Duration = Duration::from_secs(120);

/// What a command does between two looks at a held store.
type Pause = Arc<dyn Fn() + Send + Sync>;

/// How long a command waits between two looks at a held store.
pub(super) const LOOK_EVERY: Duration = Duration::from_millis(25);

/// What starts the host's serving process and returns once it is
/// started: the binary's `timber serve`, detached, for a command.
pub type Starter = Arc<dyn Fn() -> SeamResult<()> + Send + Sync>;

/// `timber serve` started from this binary, detached from the asker's
/// terminal and its signals, its working directory timber's state folder
/// `state`, never a checkout, and not waited for
/// (the-first-asker-starts-the-hosts-serving-process). It serves every later
/// command of the host, so it takes no cloud from the one that starts it:
/// `TIMBER_CLOUD` is not handed on, and only a `timber serve` that a person
/// starts with it serves another cloud.
pub fn detached(state: PathBuf) -> Starter {
    Arc::new(move || {
        let unstarted = |said: String| {
            SeamError::unreadable(
                &Source::new(Seam::Host, "serve"),
                "timber serve, started from this binary",
                Some(said),
            )
        };
        let binary = std::env::current_exe().map_err(|e| unstarted(e.to_string()))?;
        // The process runs on alone; the asker ends without waiting.
        serving(&binary, &state)
            .spawn()
            .map(drop)
            .map_err(|e| unstarted(e.to_string()))
    })
}

/// What [`detached`] runs: `binary`'s `serve` in the state folder `state`.
fn serving(binary: &Path, state: &Path) -> Command {
    let mut command = Command::new(binary);
    command
        .arg("serve")
        .env_remove(job::TIMBER_CLOUD)
        .current_dir(state)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    command
}

/// A command's drive store of one repository's records in one drive's store.
/// Its siblings, [`Client::for_root`]'s and its clones, share its way to
/// the store, so one command opens the store once, and in a job reaches
/// it once.
pub struct Client {
    state: PathBuf,
    drive: DriveId,
    repository: SeamResult<RepositoryName>,
    roots: RefCell<Vec<RepositoryName>>,
    synced: bool,
    job: Option<JobSync>,
    reaching: Reaching,
    said: Arc<AtomicBool>,
    wait: Duration,
    /// How long the record of a publish waits for a held store.
    published: Duration,
    /// Between two looks at a held store: a sleep of [`LOOK_EVERY`], or a
    /// test's own hand.
    pause: Pause,
    /// How long each ask waits for its answer, none for no limit.
    answered: Option<Duration>,
    syncing: Duration,
    way: Arc<Mutex<Option<Way>>>,
    reached: Arc<AtomicBool>,
    /// Whether each act lets the way go at its end.
    each_act: bool,
    also: Option<LetGo>,
}

/// What a command lets go of beside its store, run at each let go.
pub type LetGo = Arc<dyn Fn() + Send + Sync>;

impl Clone for Client {
    fn clone(&self) -> Client {
        Client {
            state: self.state.clone(),
            drive: self.drive.clone(),
            repository: self.repository.clone(),
            roots: RefCell::new(self.roots.borrow().clone()),
            synced: self.synced,
            job: self.job.clone(),
            reaching: self.reaching.clone(),
            said: self.said.clone(),
            answered: None,
            wait: self.wait,
            published: self.published,
            pause: self.pause.clone(),
            syncing: self.syncing,
            way: self.way.clone(),
            reached: self.reached.clone(),
            each_act: self.each_act,
            also: self.also.clone(),
        }
    }
}

/// A host's registry statement, which signs the host in to the cloud's
/// registry for 300 seconds: a credential, so its debug text holds none of
/// it (no-tool-repeats-a-secret-or-a-private-name).
#[derive(Clone, PartialEq, Eq)]
pub struct HostStatement(String);

impl HostStatement {
    /// The statement's text, the credential itself.
    pub fn into_text(self) -> String {
        self.0
    }
}

impl fmt::Debug for HostStatement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostStatement(not shown)")
    }
}

/// How the command reaches the store: through the serving process, or
/// alone.
enum Way {
    Asking(Asking),
    Alone(Box<Alone>),
}

impl Client {
    /// The drive store of `repository`'s records, read across `roots`, in
    /// `drive`'s store of timber's state folder `state`. In the job `job`,
    /// the store syncs with the job's sync and is held alone, and no
    /// `host.toml` is read; outside a job, it syncs where a `host.toml` of
    /// the accounts folder `accounts` names the drive, and `start` starts
    /// the serving process for a write to it.
    pub fn new(
        state: &Path,
        drive: &DriveId,
        repository: &RepositoryName,
        roots: &[RepositoryName],
        accounts: Option<&Path>,
        job: Option<JobSync>,
        start: Starter,
    ) -> Client {
        Client::of(
            state,
            drive,
            Ok(repository.clone()),
            roots,
            accounts,
            job,
            start,
        )
    }

    /// [`Client::new`] for the repository a binding names, `repository`:
    /// where it names no owner and name, every operation is unreadable
    /// naming the landing's remote, since every event names its repository
    /// so ([`Keeping::of`]).
    pub fn of(
        state: &Path,
        drive: &DriveId,
        repository: SeamResult<RepositoryName>,
        roots: &[RepositoryName],
        accounts: Option<&Path>,
        job: Option<JobSync>,
        start: Starter,
    ) -> Client {
        let synced = job.is_none()
            && accounts.is_some_and(|folder| Accounts::at(folder).naming(drive).is_some());
        Client {
            state: state.to_path_buf(),
            drive: drive.clone(),
            repository,
            roots: RefCell::new(roots.to_vec()),
            synced,
            job,
            reaching: Reaching::new(state, start),
            said: Arc::new(AtomicBool::new(false)),
            wait: WAIT,
            published: PUBLISHED_WAIT,
            pause: Arc::new(|| std::thread::sleep(LOOK_EVERY)),
            answered: None,
            syncing: job::WAIT,
            way: Arc::new(Mutex::new(None)),
            reached: Arc::new(AtomicBool::new(false)),
            each_act: false,
            also: None,
        }
    }

    /// The drive store of `root`'s records alone, a root the repository left,
    /// sharing this client's way to the store
    /// (a-root-left-refuses-every-write-of-history).
    pub fn for_root(&self, root: &RepositoryName) -> Client {
        Client {
            repository: Ok(root.clone()),
            roots: RefCell::new(vec![root.clone()]),
            ..self.clone()
        }
    }

    /// The records this client keeps, and the roots it reads across.
    fn keeping(&self) -> SeamResult<Keeping> {
        Keeping::of(&self.repository, &self.roots.borrow())
    }

    /// The client waiting `wait` for a held store and for the serving
    /// process that follows one that ended, in place of [`WAIT`] and
    /// [`PUBLISHED_WAIT`].
    pub fn waiting(mut self, wait: Duration) -> Client {
        self.wait = wait;
        self.published = wait;
        self.reaching = self.reaching.waiting(wait);
        self
    }

    /// The client waiting `limit` for the answer to each ask, in place of
    /// for as long as the serving process runs: a test's, so that a fault
    /// fails it.
    pub fn answered_within(mut self, limit: Duration) -> Client {
        self.answered = Some(limit);
        self
    }

    /// The client of a timber of `version`, empty for none, in place of this
    /// binary's own.
    pub fn of_version(mut self, version: &str) -> Client {
        self.reaching = self.reaching.of_version(version);
        self
    }

    /// The client that says to `say` what it says on standard error.
    pub fn saying(mut self, say: Say) -> Client {
        self.reaching = self.reaching.saying(say);
        self
    }

    /// The client that lets go with `also` whenever it lets its store go,
    /// as the command's reads of the ledgers go, so an act after a wait on
    /// a person reads them again.
    pub fn letting_go(mut self, also: LetGo) -> Client {
        self.also = Some(also);
        self
    }

    /// The client waiting `wait` in a job for its store's source and for
    /// each write's push, in place of [`job::WAIT`].
    pub fn syncing(mut self, wait: Duration) -> Client {
        self.syncing = wait;
        self
    }

    /// The client holding its way to the store for each act alone where
    /// `each_act` says so, and it and its siblings let the way go as the act
    /// is answered or fails, in place of keeping it for the command's
    /// length. In a job it keeps its store all the same
    /// (a-call-that-can-wait-never-holds-a-queue).
    pub fn holding_for_each_act(mut self, each_act: bool) -> Client {
        self.each_act = each_act;
        self
    }

    /// The registry the job's trade answered for the drive, once the store
    /// is reached in a job, its trade made; none outside a job, and before
    /// the store is reached
    /// (timber-binds-the-registry-of-the-checkouts-drive).
    pub fn registry(&self) -> Option<job::JobRegistry> {
        self.job
            .as_ref()
            .filter(|_| self.reached.load(Ordering::SeqCst))
            .map(JobSync::registry)
    }

    /// The registry that the cloud names for the drive to this attached
    /// host, asked of the serving process, which holds the store's sync and
    /// is started where none answers; the ask is over by `within`, where it
    /// is given
    /// (timber-binds-the-registry-of-the-checkouts-drive).
    pub fn attached_registry(&self, within: Option<Duration>) -> SeamResult<job::JobRegistry> {
        let asking = self.asking_within(within);
        let answered: serde_json::Value = asking.ask(true, Ask::Registry)?;
        Ok(job::JobRegistry::of(Some(&answered)))
    }

    /// The statement that signs this attached host in to the cloud's
    /// registry at `origin`, asked of the serving process, which reads the
    /// host's key and signs through weir, and is started where none answers;
    /// each ask is over by `within`, where it is given. The statement is
    /// kept nowhere
    /// (a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token,
    /// a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
    pub fn registry_statement(
        &self,
        origin: &str,
        within: Option<Duration>,
    ) -> SeamResult<HostStatement> {
        let asking = self.asking_within(within);
        let origin = origin.to_string();
        let answered: serde_json::Value = asking.ask(
            true,
            Ask::RegistryStatement {
                origin: origin.clone(),
            },
        )?;
        match answered {
            serde_json::Value::String(text) if !text.is_empty() => Ok(HostStatement(text)),
            _ => Err(SeamError::unreadable(
                &self.source(),
                statement_for(&origin),
                Some("the serving process answered none".into()),
            )),
        }
    }

    /// The client whose each ask is over by `within`, where it is given.
    fn asking_within(&self, within: Option<Duration>) -> Client {
        let mut asking = self.clone();
        asking.answered = within.or(self.answered);
        match within {
            Some(within) => asking.waiting(self.wait.min(within)),
            None => asking,
        }
    }

    /// The store reached: its way taken, and in a job the store held alone
    /// with the job's sync and read from its source, waiting for it as a
    /// first act does; unreadable naming the store where it is not. A
    /// job's writing command reaches its store so in binding, before it
    /// acts on anything else.
    pub fn reach(&self) -> SeamResult<()> {
        self.way(false).map(drop)
    }

    /// [`Client::reach`] by the way a write takes, so a synced store is
    /// reached through the serving process, started where none answers.
    pub fn reach_to_write(&self) -> SeamResult<()> {
        self.way(true).map(drop)
    }

    fn source(&self) -> Source {
        Source::new(
            Seam::DriveStore,
            format!("drive, {}", open::store_id(&self.drive)),
        )
    }

    /// The store opened alone, waiting up to the client's wait while
    /// another holds it: in a job, with the job's sync, read as synced;
    /// otherwise with no backend, or the serving process where it comes to
    /// answer meanwhile. Unreadable naming the store past the wait, and
    /// where a job's sync does not read, opening nothing.
    fn alone(&self) -> SeamResult<Way> {
        let until = Instant::now() + self.wait;
        loop {
            let opened = Alone::open(
                &self.state,
                &self.drive,
                self.job.clone().map(SyncBy::Job),
                self.keeping()?,
                Reading::new(&self.state, &self.drive, self.synced),
            );
            match opened {
                Ok(alone) => return Ok(Way::Alone(Box::new(alone))),
                Err(OpenError::Held(_)) if Instant::now() < until => {
                    if self.job.is_none() {
                        if let Some(asking) = self.reaching.store(&self.repository.clone()?)? {
                            return Ok(Way::Asking(asking));
                        }
                    }
                    (self.pause)();
                }
                Err(OpenError::Held(folder)) => {
                    return Err(SeamError::unreadable(
                        &self.source(),
                        format!("the store {}", open::store_id(&self.drive)),
                        Some(format!(
                            "another process holds the store at {}, and timber waited {} seconds for it",
                            folder.display(),
                            self.wait.as_secs()
                        )),
                    ))
                }
                Err(error) => {
                    return Err(SeamError::unreadable(
                        &self.source(),
                        format!("the store {}", open::store_id(&self.drive)),
                        Some(error.to_string()),
                    ))
                }
            }
        }
    }

    /// The serving process started for a write to a synced drive; or the
    /// store alone where this timber may start none, saying why one time,
    /// so its events wait on the host for the next process
    /// (an-older-client-never-ends-a-newer-resident).
    fn started(&self) -> SeamResult<Way> {
        let Some(refused) = self.reaching.may_not_start() else {
            let started = self.reaching.started(&self.repository.clone()?)?;
            return Ok(Way::Asking(started));
        };
        if !self.said.swap(true, Ordering::SeqCst) {
            self.reaching.say(&format!(
                "timber starts no serving process: {refused}. What this command records waits on \
                 this computer, and syncs once a serving process runs."
            ));
        }
        self.alone()
    }

    /// `wait` on the sync of the store `alone` holds, looking every
    /// [`job::LOOK_EVERY`], until it is no longer waiting or the client's sync wait
    /// runs out: unreadable naming `what` with its words where it ends so.
    fn waited(
        &self,
        alone: &Alone,
        wait: fn(&SyncHealth, &str, Duration, Duration) -> Wait,
        what: &str,
    ) -> SeamResult<()> {
        let id = open::store_id(&self.drive);
        let started = Instant::now();
        alone.block_on(async {
            loop {
                match wait(&alone.health(), &id, started.elapsed(), self.syncing) {
                    Wait::Done => return Ok(()),
                    Wait::Ended(said) => {
                        return Err(SeamError::unreadable(&self.source(), what, Some(said)))
                    }
                    Wait::Waiting => tokio::time::sleep(job::LOOK_EVERY).await,
                }
            }
        })
    }

    /// The way to the store for an operation that `writes` or reads: in a
    /// job, the store held alone with the job's sync, read from its source
    /// once before the first act; else the one taken already, but that a
    /// write to a synced drive held alone lets it go for the serving
    /// process; else the serving process where it answers; else, for a
    /// write to a synced drive, the serving process started; else the
    /// store alone.
    fn way(&self, writes: bool) -> SeamResult<MutexGuard<'_, Option<Way>>> {
        let mut way = self.way.lock().unwrap_or_else(PoisonError::into_inner);
        if self.job.is_some() {
            if way.is_none() {
                *way = Some(self.alone()?);
            }
            if !self.reached.load(Ordering::SeqCst) {
                if let Some(Way::Alone(alone)) = way.as_ref() {
                    let what = format!(
                        "the store {}, read from its source",
                        open::store_id(&self.drive)
                    );
                    self.waited(alone, job::reached, &what)?;
                    // A later read, while an event of the job's own is on its
                    // way, is as of this one
                    // (timbers-store-is-read-from-its-source-only-while-its-sync-is-connected-with-nothing-waiting).
                    alone.was_read();
                }
                self.reached.store(true, Ordering::SeqCst);
            }
            return Ok(way);
        }
        let alone_synced = matches!(*way, Some(Way::Alone(_))) && writes && self.synced;
        if alone_synced {
            *way = None;
        }
        if way.is_none() {
            *way = Some(match self.reaching.store(&self.repository.clone()?)? {
                Some(asking) => Way::Asking(asking),
                None if writes && self.synced => self.started()?,
                None => self.alone()?,
            });
        }
        Ok(way)
    }

    /// The way to the store let go, but in a job, whose command keeps its
    /// store for its own length.
    fn let_way_go(&self) {
        if self.job.is_none() {
            *self.way.lock().unwrap_or_else(PoisonError::into_inner) = None;
        }
    }

    /// `ask` answered ([`Client::answer`]), and the way to the store let go
    /// then where the client holds it for each act alone.
    fn ask<T: DeserializeOwned>(&self, writes: bool, ask: Ask) -> SeamResult<T> {
        let answer = self.answer(writes, ask);
        if self.each_act {
            self.let_way_go();
        }
        answer
    }

    /// `ask` answered through the way an operation that `writes` or reads
    /// takes, as `T`. Where the serving process ends and did not take the
    /// ask, the command takes a way again, as its first act did, or waits
    /// for the service manager's next process where a service manager
    /// started that one, and sends the ask again, all within the client's
    /// wait. An ask that the process may have taken is never sent again.
    fn answer<T: DeserializeOwned>(&self, writes: bool, ask: Ask) -> SeamResult<T> {
        let keeping = self.keeping()?;
        let until = Instant::now() + self.wait;
        let mut way = self.way(writes)?;
        loop {
            let asking = match way.as_mut().expect("the way is taken") {
                Way::Alone(alone) => {
                    let answer = alone.with_keeping(&keeping, |drive_store| {
                        alone.block_on(super::protocol::answer(drive_store, ask))
                    })?;
                    if writes && self.job.is_some() {
                        let what = format!(
                            "the store {}, its object taking the write",
                            open::store_id(&self.drive)
                        );
                        self.waited(alone, job::taken, &what)?;
                    }
                    return Ok(serde_json::from_value(answer)
                        .expect("the drive store's answer reads back"));
                }
                Way::Asking(asking) => asking,
            };
            let repository = self.repository.clone()?;
            let asked = Asked {
                drive: self.drive.as_str().to_string(),
                repository: repository.clone(),
                roots: self.roots.borrow().clone(),
                ask: ask.clone(),
            };
            let line = serde_json::to_string(&asked).expect("an ask is plain data");
            match asking.put(&line, self.answered) {
                Put::Answered(answer) => {
                    return serde_json::from_value(answer.answer?)
                        .map_err(|e| self.reaching.unread(e.to_string()))
                }
                Put::Lost(said) => {
                    *way = None;
                    return Err(self.reaching.unread(said));
                }
                Put::Unread { why, line } => {
                    *way = None;
                    return Err(self.reaching.unread(if ask.answers_a_credential() {
                        "its line is no answer, and is not shown, since it may hold a credential"
                            .into()
                    } else {
                        format!("{why}: {line}")
                    }));
                }
                Put::NotTaken => {}
            }
            let ended = asking.hello().clone();
            *way = None;
            if Instant::now() >= until {
                return Err(self.reaching.unread(format!(
                    "each process that answered in {} seconds ended before it took the ask",
                    self.wait.as_secs()
                )));
            }
            if ended.managed {
                let next = self.reaching.next(&ended, &repository, until)?;
                *way = Some(Way::Asking(next));
            } else {
                drop(way);
                way = self.way(writes)?;
            }
        }
    }

    /// The client that calls `pause` between two looks at a held store.
    #[cfg(test)]
    fn pausing(mut self, pause: Pause) -> Client {
        self.pause = pause;
        self
    }

    /// Whether the command holds no way to the store, for a test.
    #[cfg(test)]
    fn holds_nothing(&self) -> bool {
        self.way
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_none()
    }

    /// Whether the command holds the store alone, for a test.
    #[cfg(test)]
    fn holds_alone(&self) -> bool {
        matches!(
            *self.way.lock().unwrap_or_else(PoisonError::into_inner),
            Some(Way::Alone(_))
        )
    }
}

impl DriveStore for Client {
    fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest> {
        self.ask(
            true,
            Ask::Append {
                channel: channel.clone(),
                promotion: promotion.clone(),
                predecessor: predecessor.cloned(),
            },
        )
    }

    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        self.ask(
            false,
            Ask::Chain {
                channel: channel.clone(),
            },
        )
    }

    /// The record of a publish waits [`PUBLISHED_WAIT`] for a held store,
    /// since its version is out already.
    fn record(&self, record: &Record) -> SeamResult<()> {
        let published = matches!(record, Record::Publish(_)).then(|| Client {
            wait: self.published,
            answered: self.answered,
            ..self.clone()
        });
        published.as_ref().unwrap_or(self).ask(
            true,
            Ask::Record {
                record: record.clone(),
            },
        )
    }

    fn record_apply(&self, record: &timber_seams::ApplyRecord) -> SeamResult<timber_seams::Stood> {
        self.ask(
            true,
            Ask::RecordApply {
                record: record.clone(),
            },
        )
    }

    fn apply_events(
        &self,
        of: Option<&timber_seams::AppliedTo>,
    ) -> SeamResult<timber_seams::ApplyEvents> {
        self.ask(false, Ask::ApplyEvents { of: of.cloned() })
    }

    fn published(&self, component: Option<&ComponentName>) -> SeamResult<Vec<Publish>> {
        self.ask(
            false,
            Ask::Published {
                component: component.cloned(),
            },
        )
    }

    fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports> {
        self.ask(
            false,
            Ask::Reports {
                installation: installation.clone(),
                component: component.clone(),
            },
        )
    }

    fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
        self.ask(false, Ask::Refusals)
    }

    fn taken(&self, repository: &RepositoryName) -> SeamResult<timber_seams::Taken> {
        self.ask(
            false,
            Ask::Taken {
                of: repository.clone(),
            },
        )
    }

    fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>> {
        self.ask(false, Ask::Policies)
    }

    fn signed_policies(&self) -> SeamResult<timber_seams::HeldSignedPolicies> {
        self.ask(false, Ask::SignedPolicies)
    }

    fn sync(&self) -> SeamResult<StoreSync> {
        self.ask(false, Ask::Sync)
    }

    fn place(&self, envelope: &Digest) -> SeamResult<timber_seams::Placed> {
        self.ask(
            false,
            Ask::Place {
                envelope: envelope.clone(),
            },
        )
    }

    fn read(&self) -> SeamResult<Read> {
        self.ask(false, Ask::Read)
    }

    fn tree(&self) -> SeamResult<Tree> {
        self.ask(false, Ask::Tree)
    }

    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<Root>>> {
        self.ask(
            false,
            Ask::Roots {
                sizes: sizes.to_vec(),
            },
        )
    }

    fn across(&self, roots: &[RepositoryName]) {
        *self.roots.borrow_mut() = roots.to_vec();
    }

    /// The way to the store let go, the store held alone shut and its
    /// lock freed, or the socket to the serving process closed, so the
    /// next act takes a way again as the first did: the serving process
    /// where it answers then, else the store alone. A job's command keeps
    /// its store alone with the job's sync for its own length, and no one
    /// in a job is waited on, so in a job nothing is let go.
    fn let_go(&self) {
        self.let_way_go();
        if let Some(also) = self.also.as_ref().filter(|_| self.job.is_none()) {
            also();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::os::unix::net::UnixListener;
    use std::pin::Pin;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    use tempfile::TempDir;
    use timber_seams::{
        AppliedBy, Branch, ChannelName, PolicyChannel, PolicyInstallation, Revision, Version,
    };
    use weir_attach::{HostKey, KeyError, KeyName, KeyStore};
    use weir_bounded::Halt;

    use serde_json::json;

    use super::*;
    use crate::commands::serve::drive_store::Leading;
    use crate::commands::serve::host::Host;
    use crate::profiles::drive_store::drive::conformance::nth;
    use crate::profiles::drive_store::drive::job::stand_ins::{self, standing_in, token_endpoint};
    use crate::profiles::drive_store::drive::open::{local, HOST_TOML};
    use crate::profiles::drive_store::drive::protocol::{PROTOCOL, SOCKET};
    use crate::profiles::drive_store::drive::stand_in::{
        hearing, hello, ok, takes_over, until, waiting, Does, StandIn,
    };
    use crate::profiles::loopback::Loopback;
    use crate::profiles::signer::workflow::{TOKEN_BEARER, TOKEN_URL};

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

    fn beta() -> ChannelId {
        ChannelId::new(None, ChannelName::new("beta"))
    }

    /// The policy of `4f2a9c1` declaring `srv` of `lib`, following `beta`
    /// and applied by the kind `timber/apply`, and the channel `beta`.
    fn policy() -> DeclaredPolicy {
        DeclaredPolicy {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            installations: vec![PolicyInstallation {
                component: ComponentName::new("lib"),
                installation: InstallationName::new("srv"),
                channel: ChannelName::new("beta"),
                applied_by: Some(AppliedBy::Kind("timber/apply".into())),
                machine: None,
                address: None,
                agents: timber_seams::AgentRules::default(),
            }],
            channels: vec![PolicyChannel {
                component: ComponentName::new("lib"),
                channel: ChannelName::new("beta"),
                promotes_from: None,
                after: vec![],
                policy: None,
                require: vec![],
                approvers: vec![],
                followers_see: vec![],
            }],
            publish: None,
            waits: vec![],
        }
    }

    /// A publish of `version` of `lib` with its link, signed by `main`.
    /// `casey`'s signed policy over `4f2a9c1`, as made.
    fn signed() -> timber_seams::SignedPolicy {
        timber_seams::SignedPolicy {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            policy: Digest::of(b"the policy file"),
            envelope: Envelope::signed(
                timber_seams::IN_TOTO,
                b"the policy at 4f2a9c1".to_vec(),
                timber_seams::Signature {
                    signer: timber_seams::SignerId::new("casey"),
                    keyid: String::new(),
                    sig: vec![7],
                    material: None,
                },
            ),
            channels: vec![beta()],
            installations: vec![],
        }
    }

    fn linked(version: &str) -> Publish {
        let claim = timber_seams::Link {
            index: Digest::of(version.as_bytes()),
            revision: Revision::new("4f2a9c1"),
            verdicts: vec![Digest::of(b"a verdict")],
        }
        .claim();
        Publish {
            link: Some(timber_seams::Envelope::signed(
                timber_seams::IN_TOTO,
                claim.payload(),
                timber_seams::Signature {
                    signer: timber_seams::SignerId::new("main"),
                    keyid: String::new(),
                    sig: vec![1, 2, 3],
                    material: None,
                },
            )),
            ..publish(version)
        }
    }

    /// A credential store that keeps no key.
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

    /// The accounts folder of `state`, its account naming `d1`.
    fn attached(state: &Path) -> PathBuf {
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
        accounts
    }

    /// A serving process of this test's own, leading the stores of `state`
    /// on its socket from a thread of its own.
    fn serving(state: &Path, accounts: Option<&Path>) -> Arc<Leading> {
        let leading = Arc::new(
            Leading::new(
                state,
                accounts.map(|folder| Accounts::with_keys(folder, Arc::new(NoKeys))),
            )
            .unwrap(),
        );
        let listener = UnixListener::bind(state.join(SOCKET)).unwrap();
        let host = Host::of_state(state);
        let served = Arc::clone(&leading);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (served, host) = (Arc::clone(&served), host.clone());
                std::thread::spawn(move || served.serve(stream, &host));
            }
        });
        leading
    }

    /// A starter that counts its starts and starts nothing.
    fn counting() -> (Starter, Arc<AtomicUsize>) {
        let starts = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&starts);
        let start: Starter = Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(())
        });
        (start, starts)
    }

    // Requirement: A process that a command starts takes no cloud

    #[test]
    fn a_serving_process_that_a_command_starts_is_handed_no_timber_cloud() {
        let state = TempDir::new().unwrap();
        let command = super::serving(Path::new("timber"), state.path());
        let settings: Vec<_> = command.get_envs().collect();
        assert_eq!(settings, [(std::ffi::OsStr::new(job::TIMBER_CLOUD), None)]);
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, ["serve"]);
    }

    // Requirement: The host's statement goes only to the cloud's realm

    #[test]
    fn a_registry_statement_is_never_printed() {
        const STATEMENT: &str = "host.a-key.1796000000.a-signature";
        const CLOUD: &str = "https://app.timber.dev";
        let within = Some(Duration::from_secs(20));
        let state = TempDir::new().unwrap();
        let first = process(state.path(), false, |_| ok(json!(STATEMENT)));
        let (client, _) = asking(state.path());
        let statement = client.registry_statement(CLOUD, within).unwrap();
        assert_eq!(format!("{statement:?}"), "HostStatement(not shown)");
        assert_eq!(statement.into_text(), STATEMENT);
        let heard = first.heard();
        let ask: serde_json::Value = serde_json::from_str(&heard[0]).unwrap();
        assert_eq!(
            ask["ask"],
            json!({ "op": "registry_statement", "origin": CLOUD })
        );
        first.end();

        // A line cut off within the statement, and an answer of another form.
        let cut = format!(r#"{{"answer":{{"Ok":"{STATEMENT}"#);
        let other = json!({ "answer": { "Ok": { "statement": STATEMENT } } }).to_string();
        for line in [cut, other] {
            let state = TempDir::new().unwrap();
            let _process = process(state.path(), false, move |_| Does::Says(line.clone()));
            let (client, _) = asking(state.path());
            let not = client.registry_statement(CLOUD, within).unwrap_err();
            for told in [format!("{not}"), format!("{not:?}")] {
                assert!(!told.contains("a-signature"), "{told}");
                assert!(!told.contains("a-key"), "{told}");
            }
        }
    }

    #[test]
    fn a_store_held_alone_gives_no_registry_statement() {
        let state = TempDir::new().unwrap();
        let (client, _) = asking(state.path());
        let not = client.registry_statement("https://app.timber.dev", None);
        let (what, said) = unreadable(not.map(drop));
        assert!(what.contains("https://app.timber.dev"), "{what}");
        assert!(said.contains("the serving process alone"), "{said}");
    }

    #[test]
    fn a_command_asks_the_serving_process_where_one_answers() {
        let state = TempDir::new().unwrap();
        let leading = serving(state.path(), None);
        let (start, starts) = counting();
        let client = Client::new(state.path(), &local(), &app(), &[], None, None, start);
        assert!(matches!(client.policies(), Err(SeamError::Absent(_))));
        client.record(&Record::Publish(linked("0.2.0"))).unwrap();
        client.record(&Record::Publish(publish("0.1.0"))).unwrap();
        client.record(&Record::Policy(policy())).unwrap();
        assert_eq!(
            client.published(None).unwrap(),
            [linked("0.2.0"), publish("0.1.0")]
        );
        assert_eq!(client.policies().unwrap(), [policy()]);
        assert_eq!(client.read(), Ok(timber_seams::Read::Source));
        assert!(matches!(client.refusals(), Err(SeamError::Absent(_))));
        let refused = ActRefused {
            act: timber_seams::Act::Apply,
            branch: Some(Branch::new("main")),
            revision: Some(Revision::new("4f2a9c1")),
            component: Some(ComponentName::new("lib")),
            version: Some(Version::new("0.2.0")),
            channel: Some(ChannelName::new("beta")),
            installation: Some(timber_seams::InstallationName::new("srv")),
            index: Some(Digest::of(b"0.2.0")),
            source: Source::new(Seam::Policy, "file"),
            words: "refused: the claim `rebuild` is wanting".into(),
            at: 1_793_000_000,
        };
        client.record(&Record::Refusal(refused.clone())).unwrap();
        assert_eq!(client.refusals().unwrap(), [refused]);
        let tree = client.tree().unwrap();
        assert_eq!(
            (tree.store.as_str(), tree.drive.as_str(), tree.size),
            ("timber", "local", 4),
            "the serving process answered another tree"
        );
        assert!(matches!(
            client.signed_policies(),
            Err(SeamError::Absent(_))
        ));
        client.record(&Record::SignedPolicy(signed())).unwrap();
        let held = client.signed_policies().unwrap();
        assert_eq!(held.signed, [signed()]);
        assert_eq!(held.read, timber_seams::Read::Source);
        assert!(!client.holds_alone(), "the command opened the store");
        assert_eq!(leading.drives(), ["local"]);
        assert_eq!(starts.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn where_none_answers_a_read_opens_the_store_alone_with_no_backend_and_starts_none() {
        let state = TempDir::new().unwrap();
        let accounts = attached(state.path());
        let (start, starts) = counting();
        let d1 = DriveId::new("d1").unwrap();
        let client = Client::new(
            state.path(),
            &d1,
            &app(),
            &[],
            Some(&accounts),
            None,
            start.clone(),
        );
        match client.chain(&beta()) {
            Err(SeamError::Unreadable(u)) => {
                let said = u.said.unwrap();
                assert!(said.contains("no serving process syncs"), "{said}");
            }
            other => panic!("a synced drive's chain read alone answered {other:?}"),
        }
        assert!(client.holds_alone());
        assert!(matches!(client.sync(), Ok(StoreSync::NoBackend)));
        let local = Client::new(
            state.path(),
            &local(),
            &app(),
            &[],
            Some(&accounts),
            None,
            start,
        );
        assert!(matches!(local.chain(&beta()), Err(SeamError::Absent(_))));
        assert!(local.holds_alone());
        assert_eq!(
            starts.load(Ordering::SeqCst),
            0,
            "a read started the serving process"
        );
    }

    #[test]
    fn a_write_where_none_answers_to_a_drive_no_host_toml_names_is_held_alone() {
        let state = TempDir::new().unwrap();
        let (start, starts) = counting();
        let client = Client::new(state.path(), &local(), &app(), &[], None, None, start);
        client.record(&Record::Publish(linked("0.2.0"))).unwrap();
        client.record(&Record::Policy(policy())).unwrap();
        client.record(&Record::SignedPolicy(signed())).unwrap();
        assert!(client.holds_alone());
        assert_eq!(starts.load(Ordering::SeqCst), 0);
        let tree = client.tree().unwrap();
        assert_eq!(tree.size, 3, "the store held alone answered {tree:?}");
        drop(client);
        let (start, _) = counting();
        let again = Client::new(state.path(), &local(), &app(), &[], None, None, start);
        assert_eq!(
            again.tree().unwrap(),
            tree,
            "the store opened again answered another tree"
        );
        assert_eq!(again.published(None).unwrap(), [linked("0.2.0")]);
        assert_eq!(again.policies().unwrap(), [policy()]);
        assert_eq!(again.signed_policies().unwrap().signed, [signed()]);
        assert!(matches!(again.chain(&beta()), Err(SeamError::Absent(_))));
    }

    #[test]
    fn a_write_to_a_synced_drive_where_none_answers_starts_the_serving_process() {
        let state = TempDir::new().unwrap();
        let accounts = attached(state.path());
        let led: Arc<Mutex<Option<Arc<Leading>>>> = Arc::default();
        let (folder, kept, folders) = (
            state.path().to_path_buf(),
            Arc::clone(&led),
            accounts.clone(),
        );
        let start: Starter = Arc::new(move || {
            *kept.lock().unwrap() = Some(serving(&folder, Some(&folders)));
            Ok(())
        });
        let d1 = DriveId::new("d1").unwrap();
        let client = Client::new(state.path(), &d1, &app(), &[], Some(&accounts), None, start);
        client.record(&Record::Publish(publish("0.2.0"))).unwrap();
        assert!(!client.holds_alone());
        let leading = led
            .lock()
            .unwrap()
            .clone()
            .expect("the serving process was started");
        assert_eq!(leading.drives(), ["d1"]);
        assert!(
            leading.waiting(),
            "the publish does not wait to sync with d1's object"
        );
    }

    #[test]
    fn a_store_held_past_the_wait_is_unreadable_naming_it() {
        let state = TempDir::new().unwrap();
        let holder = Alone::open(
            state.path(),
            &local(),
            None,
            Keeping::new(&app(), &[]),
            Reading::new(state.path(), &local(), false),
        )
        .unwrap();
        let (start, _) = counting();
        let client = Client::new(state.path(), &local(), &app(), &[], None, None, start)
            .waiting(Duration::from_millis(100));
        match client.chain(&beta()) {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.contains("timber_local"), "{u:?}");
                assert!(u.said.unwrap().contains("another process holds the store"));
            }
            other => panic!("a held store answered {other:?}"),
        }
        drop(holder);
        assert!(matches!(client.chain(&beta()), Err(SeamError::Absent(_))));
    }

    /// The record of a publish waits on past an ordinary act's wait, which
    /// is none here, until the test's own hand lets the held store go; and
    /// where nobody lets it go within its own wait, it is unreadable.
    #[test]
    fn the_record_of_a_publish_waits_for_a_held_store_longer_than_any_other_act() {
        let state = TempDir::new().unwrap();
        let hold = || {
            Alone::open(
                state.path(),
                &local(),
                None,
                Keeping::new(&app(), &[]),
                Reading::new(state.path(), &local(), false),
            )
            .unwrap()
        };
        let holder = Arc::new(Mutex::new(Some(hold())));
        let lets_go = Arc::clone(&holder);
        let (start, _) = counting();
        let mut client = Client::new(state.path(), &local(), &app(), &[], None, None, start)
            .holding_for_each_act(true)
            .pausing(Arc::new(move || drop(lets_go.lock().unwrap().take())));
        client.wait = Duration::ZERO;
        let held = |answer: SeamResult<()>| match answer {
            Err(SeamError::Unreadable(u)) => assert!(u.what.contains("timber_local"), "{u:?}"),
            other => panic!("a held store answered {other:?}"),
        };
        held(client.record(&Record::Policy(policy())));
        assert!(holder.lock().unwrap().is_some(), "another act waited");
        client.record(&Record::Publish(publish("0.1.0"))).unwrap();
        assert!(holder.lock().unwrap().is_none(), "nothing held the store");
        assert_eq!(client.published(None).unwrap(), [publish("0.1.0")]);

        *holder.lock().unwrap() = Some(hold());
        client.published = Duration::ZERO;
        held(client.record(&Record::Publish(publish("0.2.0"))));
    }

    #[test]
    fn a_command_lets_its_store_go_and_takes_a_way_again_at_its_next_act() {
        let state = TempDir::new().unwrap();
        let (start, _) = counting();
        let client = Client::new(state.path(), &local(), &app(), &[], None, None, start)
            .waiting(Duration::from_millis(100));
        client.record(&Record::Publish(publish("0.1.0"))).unwrap();
        assert!(client.holds_alone());
        client.let_go();
        assert!(client.holds_nothing(), "the store was kept");
        // Another command takes the store at once while this one waits.
        let (start, _) = counting();
        let other = Client::new(state.path(), &local(), &app(), &[], None, None, start)
            .waiting(Duration::from_millis(100));
        other.record(&Record::Publish(publish("0.2.0"))).unwrap();
        drop(other);
        assert_eq!(
            client.published(None).unwrap(),
            [publish("0.1.0"), publish("0.2.0")]
        );
        assert!(client.holds_alone(), "the next act opened no store");

        let leading = serving(state.path(), None);
        client.let_go();
        assert!(matches!(client.chain(&beta()), Err(SeamError::Absent(_))));
        assert!(!client.holds_alone(), "the serving process was not asked");
        assert_eq!(leading.drives(), ["local"]);
        client.let_go();
        assert!(client.holds_nothing(), "the socket was kept");
        assert_eq!(
            client.published(None).unwrap(),
            [publish("0.1.0"), publish("0.2.0")]
        );

        // One that holds the store for each act alone lets it go itself, and
        // so does a root left's.
        drop(leading);
        let state = TempDir::new().unwrap();
        let (start, _) = counting();
        let client = Client::new(state.path(), &local(), &app(), &[], None, None, start)
            .holding_for_each_act(true);
        for client in [client.for_root(&app()), client] {
            assert!(matches!(client.chain(&beta()), Err(SeamError::Absent(_))));
            assert!(client.holds_nothing(), "a read kept the store");
            client.record(&Record::Publish(publish("0.1.0"))).unwrap();
            assert!(client.holds_nothing(), "a write kept the store");
        }
    }

    #[test]
    fn a_jobs_command_lets_nothing_go() {
        let state = TempDir::new().unwrap();
        let (start, _) = counting();
        let (endpoint, cloud) = (token_endpoint(), refusing());
        let job = standing_in(&endpoint, &cloud);
        let client = Client::new(state.path(), &local(), &app(), &[], None, Some(job), start)
            .holding_for_each_act(true);
        client.append(&beta(), &nth(&beta(), 1), None).unwrap();
        assert!(client.holds_alone(), "the job's act let its store go");
        client.let_go();
        assert!(client.holds_alone(), "the job's command let its store go");
    }

    // Requirement: A job's command holds its store alone

    /// The cloud's words where it refuses a trade for a repository that no
    /// drive of the owner's holds.
    const NO_DRIVE: &str = "No drive of yours holds this repository.";

    /// A stand-in cloud that refuses each trade so.
    fn refusing() -> Loopback {
        stand_ins::cloud(404, json!({ "refused": "store", "words": NO_DRIVE }))
    }

    fn d1() -> DriveId {
        DriveId::new("d1").unwrap()
    }

    /// `client`'s answer to an act, unreadable, with what it names and
    /// what it says.
    fn unreadable<T: std::fmt::Debug>(answer: SeamResult<T>) -> (String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => (u.what, u.said.unwrap_or_default()),
            other => panic!("the act answered {other:?}"),
        }
    }

    #[test]
    fn a_jobs_command_holds_its_store_alone_and_neither_asks_nor_starts_the_serving_process() {
        let state = TempDir::new().unwrap();
        let leading = serving(state.path(), None);
        let (start, starts) = counting();
        let (endpoint, cloud) = (token_endpoint(), refusing());
        let job = standing_in(&endpoint, &cloud);
        let client = Client::new(
            state.path(),
            &local(),
            &app(),
            &[],
            None,
            Some(job.clone()),
            start.clone(),
        );
        let first = nth(&beta(), 1);
        client.append(&beta(), &first, None).unwrap();
        assert_eq!(
            client.chain(&beta()).unwrap().claims,
            std::slice::from_ref(&first)
        );
        assert!(
            client.holds_alone(),
            "the job's command asked the serving process"
        );

        let synced = Client::new(state.path(), &d1(), &app(), &[], None, Some(job), start);
        let (what, said) = unreadable(synced.append(&beta(), &first, None));
        assert!(what.contains("timber_d1"), "{what}");
        assert!(said.contains(NO_DRIVE), "{said}");
        assert!(synced.holds_alone());
        assert_eq!(
            leading.drives(),
            Vec::<String>::new(),
            "the serving process was asked"
        );
        assert_eq!(starts.load(Ordering::SeqCst), 0);
        assert!(
            !endpoint.asked_at("/token").is_empty(),
            "the job's sync traded nothing"
        );
    }

    // Requirement: A job that gives no identity token reaches no store

    #[test]
    fn a_job_that_gives_no_token_url_reads_nothing_naming_the_setting_and_opens_no_store() {
        let state = TempDir::new().unwrap();
        let (start, _) = counting();
        let job = stand_ins::job(&[
            (job::GITHUB_ACTIONS, "true"),
            (job::GITHUB_REPOSITORY_ID, "7"),
            (TOKEN_BEARER, "the job's bearer"),
        ]);
        let client = Client::new(state.path(), &d1(), &app(), &[], None, job, start);
        let (what, said) = unreadable(client.chain(&beta()));
        assert!(what.contains("timber_d1"), "{what}");
        assert!(said.contains(TOKEN_URL), "{said}");
        assert!(!open::folder(state.path(), &d1()).exists());
        assert!(!client.holds_alone());
    }

    // Requirement: A job's command reaches its store before it acts

    #[test]
    fn the_clouds_refusal_of_the_trade_ends_the_first_act_at_once_with_its_words() {
        let state = TempDir::new().unwrap();
        let (start, _) = counting();
        let (endpoint, cloud) = (token_endpoint(), refusing());
        let job = standing_in(&endpoint, &cloud);
        let client = Client::new(state.path(), &d1(), &app(), &[], None, Some(job), start);
        let began = Instant::now();
        let (what, said) = unreadable(client.published(None));
        assert!(
            began.elapsed() < job::WAIT / 2,
            "the refusal ended the wait after {:?}",
            began.elapsed()
        );
        assert!(what.contains("timber_d1"), "{what}");
        assert!(said.contains(NO_DRIVE), "{said}");
        assert_eq!(cloud.asked_at(job::TRADE).len(), 1);
        assert!(
            client.reach().is_err(),
            "the store was reached after the refusal"
        );
    }

    // Requirement: A drive's store syncs while an account's host.toml names it

    #[test]
    fn a_jobs_opening_passes_over_a_host_toml_that_names_its_drive() {
        let state = TempDir::new().unwrap();
        let accounts = attached(state.path());
        std::fs::write(
            accounts.join("acc-a").join(HOST_TOML),
            "drives = [{ id = \"d1\" }]\nnot toml [",
        )
        .unwrap();
        let (start, _) = counting();
        let (endpoint, cloud) = (token_endpoint(), refusing());
        let job = standing_in(&endpoint, &cloud);
        let client = Client::new(
            state.path(),
            &d1(),
            &app(),
            &[],
            Some(&accounts),
            Some(job),
            start,
        );
        let (_, said) = unreadable(client.chain(&beta()));
        assert!(said.contains(NO_DRIVE), "{said}");
        assert!(!said.contains(HOST_TOML), "{said}");
        assert_eq!(cloud.asked_at(job::TRADE).len(), 1);
    }

    // Requirement: A job syncs its drive's store by its identity

    #[test]
    fn no_file_holds_a_jobs_tokens() {
        const IDENTITY: &str = "the-jobs-identity-token-7f3a91";
        const TOKEN: &str = "bdj1.the-clouds-sync-token-9c2e47";
        let home = TempDir::new().unwrap();
        let state = home.path().join(".local/state/timber");
        std::fs::create_dir_all(&state).unwrap();
        let endpoint =
            Loopback::start(|_| (200, json!({ "count": 1, "value": IDENTITY }).to_string()));
        let cloud = Loopback::start(|asked| {
            match asked.path.as_str() {
            job::TRADE => (
                200,
                json!({ "token": TOKEN, "store": "timber_d1", "expires_at": "2099-01-01T00:00:00Z" })
                    .to_string(),
            ),
            _ => (404, json!({ "message": "no socket here" }).to_string()),
        }
        });
        let job = standing_in(&endpoint, &cloud);
        let (start, _) = counting();
        let client = Client::new(&state, &d1(), &app(), &[], None, Some(job), start)
            .syncing(Duration::from_secs(3));
        let (what, _) = unreadable(client.chain(&beta()));
        assert!(what.contains("timber_d1"), "{what}");
        assert_eq!(
            cloud.asked_at(job::TRADE).len(),
            1,
            "the store traded no token"
        );
        assert!(
            cloud.asked().iter().any(|asked| asked.path == "/sync"
                && asked.header("authorization") == Some(&format!("Bearer {TOKEN}"))),
            "the sync carried no token: {:?}",
            cloud.asked()
        );
        drop(client);
        let mut folders = vec![home.path().to_path_buf()];
        let mut files = 0;
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                files += 1;
                let bytes = std::fs::read(&path).unwrap_or_default();
                for secret in [IDENTITY, TOKEN] {
                    assert!(
                        !bytes.windows(secret.len()).any(|w| w == secret.as_bytes()),
                        "{} holds {secret}",
                        path.display()
                    );
                }
            }
        }
        assert!(files > 0, "the store wrote no file");
    }

    // Requirement: A command too old to start the serving process holds the
    // store alone

    /// 0.51.0 recorded in `state` as a version that has run.
    fn has_run(state: &Path) {
        weir_resident::version::Newest {
            version: weir_resident::version::Version::new(0, 51, 0),
            program: None,
        }
        .raise(state)
        .unwrap();
    }

    #[test]
    fn a_build_with_no_version_writes_alone_and_says_one_time_why() {
        let state = TempDir::new().unwrap();
        let accounts = attached(state.path());
        has_run(state.path());
        let (start, starts) = counting();
        let (say, said) = hearing();
        let client = Client::new(
            state.path(),
            &d1(),
            &app(),
            &[],
            Some(&accounts),
            None,
            start,
        )
        .saying(say);
        for version in ["0.1.0", "0.2.0"] {
            client.record(&Record::Publish(publish(version))).unwrap();
            assert!(client.holds_alone());
        }
        assert_eq!(starts.load(Ordering::SeqCst), 0);
        let said = said.lock().unwrap().clone();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].contains("0.51.0"), "{said:?}");
        drop(client);
        let leading = Leading::new(state.path(), None).unwrap();
        let published = leading.ask(Asked {
            drive: "d1".into(),
            repository: app(),
            roots: vec![],
            ask: Ask::Published { component: None },
        });
        let held: Vec<Publish> = serde_json::from_value(published.unwrap()).unwrap();
        assert_eq!(held, [publish("0.1.0"), publish("0.2.0")]);
    }

    #[test]
    fn a_build_with_no_version_reads_alone_and_says_nothing() {
        let state = TempDir::new().unwrap();
        let accounts = attached(state.path());
        has_run(state.path());
        let (start, starts) = counting();
        let (say, said) = hearing();
        let client = Client::new(
            state.path(),
            &d1(),
            &app(),
            &[],
            Some(&accounts),
            None,
            start,
        )
        .saying(say);
        assert!(client.chain(&beta()).is_err());
        assert!(client.holds_alone());
        assert_eq!(starts.load(Ordering::SeqCst), 0);
        assert_eq!(*said.lock().unwrap(), Vec::<String>::new());
    }

    // Requirement: A command whose connection closed takes a way again

    /// A client of 0.51.0 for the drive `local`, which counts its starts.
    fn asking(state: &Path) -> (Client, Arc<AtomicUsize>) {
        let (start, starts) = counting();
        let client = Client::new(state, &local(), &app(), &[], None, None, start);
        (
            client
                .of_version("0.51.0")
                .answered_within(Duration::from_secs(20)),
            starts,
        )
    }

    /// A process of 0.51.0 in `state` that does `does` with each line.
    fn process(
        state: &Path,
        managed: bool,
        does: impl Fn(&str) -> Does + Send + Sync + 'static,
    ) -> StandIn {
        StandIn::start(state, hello(PROTOCOL, "0.51.0", managed), None, does)
    }

    fn records(_: &str) -> Does {
        ok(serde_json::Value::Null)
    }

    /// The serving process that leads the stores of `state`, started once
    /// `ended` is gone and `after` has passed, beside `act`.
    fn beside<T>(
        state: &Path,
        ended: &StandIn,
        after: Duration,
        act: impl FnOnce() -> T,
    ) -> (T, Arc<Leading>) {
        std::thread::scope(|scope| {
            let next = scope.spawn(|| {
                until(|| ended.is_gone());
                std::thread::sleep(after);
                serving(state, None)
            });
            let answer = act();
            (answer, next.join().unwrap())
        })
    }

    #[test]
    fn a_process_that_ended_between_two_acts_is_followed_by_the_next() {
        let state = TempDir::new().unwrap();
        let first = process(state.path(), false, records);
        let (client, starts) = asking(state.path());
        client.record(&Record::Publish(publish("0.1.0"))).unwrap();
        first.end();
        let leading = serving(state.path(), None);
        client.append(&beta(), &nth(&beta(), 1), None).unwrap();
        assert_eq!(client.chain(&beta()).unwrap().claims, [nth(&beta(), 1)]);
        assert!(!client.holds_alone());
        assert_eq!(leading.drives(), ["local"]);
        assert_eq!(first.heard().len(), 1);
        assert_eq!(starts.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_service_managers_process_that_ended_between_two_acts_is_waited_for() {
        let state = TempDir::new().unwrap();
        let first = process(state.path(), true, records);
        let (client, starts) = asking(state.path());
        client.record(&Record::Publish(publish("0.1.0"))).unwrap();
        first.end();
        let after = Duration::from_millis(300);
        let (appended, leading) = beside(state.path(), &first, after, || {
            client.append(&beta(), &nth(&beta(), 1), None)
        });
        appended.unwrap();
        assert!(!client.holds_alone(), "the command held the store alone");
        assert_eq!(leading.drives(), ["local"]);
        assert_eq!(starts.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn an_ask_that_the_process_did_not_take_as_it_ended_is_sent_to_the_next_one_time() {
        for managed in [false, true] {
            let state = TempDir::new().unwrap();
            let lock = crate::commands::serve::host::serving_lock(state.path()).unwrap();
            lock.try_lock().unwrap();
            let first = process(state.path(), managed, |_| Does::Ends);
            let accounts = attached(state.path());
            let (start, starts) = counting();
            let client = Client::new(
                state.path(),
                &d1(),
                &app(),
                &[],
                Some(&accounts),
                None,
                start,
            )
            .of_version("0.51.0")
            .answered_within(Duration::from_secs(20));
            let after = Duration::from_millis(100);
            let (recorded, _leading) = beside(state.path(), &first, after, || {
                client.record(&Record::Publish(publish("0.2.0")))
            });
            recorded.unwrap();
            assert_eq!(first.heard().len(), 1);
            assert_eq!(client.published(None).unwrap(), [publish("0.2.0")]);
            assert_eq!(starts.load(Ordering::SeqCst), 0);
            drop(lock);
        }
    }

    #[test]
    fn an_ask_of_a_killed_process_is_unreadable_and_sent_to_no_other() {
        let state = TempDir::new().unwrap();
        let first = process(state.path(), true, |_| Does::Killed);
        let (client, _) = asking(state.path());
        let (what, said) = unreadable(client.record(&Record::Publish(publish("0.2.0"))));
        assert!(what.contains("the serving process on"), "{what}");
        assert!(said.contains("no answer"), "{said}");
        assert_eq!(first.heard().len(), 1);
        let next = process(state.path(), true, |_| ok(json!([])));
        assert_eq!(client.published(None), Ok(vec![]));
        let heard = next.heard();
        assert_eq!(heard.len(), 1, "{heard:?}");
        assert!(heard[0].contains("published"), "{heard:?}");
    }

    #[test]
    fn a_read_has_an_older_process_end_and_starts_one() {
        let state = TempDir::new().unwrap();
        let first = StandIn::start(
            state.path(),
            hello(PROTOCOL, "0.50.0", false),
            None,
            |line| {
                assert!(takes_over(line), "the older process was asked {line}");
                waiting(&[])
            },
        );
        let starts = Arc::new(AtomicUsize::new(0));
        let (counted, folder) = (Arc::clone(&starts), state.path().to_path_buf());
        let start: Starter = Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            serving(&folder, None);
            Ok(())
        });
        let client = Client::new(state.path(), &local(), &app(), &[], None, None, start)
            .of_version("0.51.0")
            .answered_within(Duration::from_secs(20));
        assert!(matches!(client.chain(&beta()), Err(SeamError::Absent(_))));
        assert!(matches!(client.published(None), Err(SeamError::Absent(_))));
        assert!(!client.holds_alone());
        assert_eq!(first.heard().len(), 1);
        assert_eq!(starts.load(Ordering::SeqCst), 1);
    }
}
