//! timber's store for a drive led by this process: opened on a runtime of
//! its own, the drive store over it, and its end, which shuts the store and
//! waits for its tasks so its locks are free once it is let go
//! (timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers).
//! The serving process leads each store so; a command leads one so only
//! where no serving process answers.
//!
//! The sync of a store runs on a thread of its own, so it goes on while the
//! command does something else: a CI job waits for the cloud to take the end of
//! its deploy by looking at its store between two sleeps.

use std::cell::RefCell;
use std::future::Future;
use std::path::Path;

use timber_seams::domain::{Root, Tree};
use timber_seams::{
    ActRefused, Chain, ChannelId, ComponentName, DeclaredPolicy, Digest, DriveStore, Envelope,
    HeldReports, InstallationName, Publish, Read, Record, RepositoryName, SeamResult, StoreSync,
};
use tokio::runtime::Runtime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_resident::health::SyncHealth;
use weir_resident::store::{DriveId, OpenError, OpenStore};

use super::live::{Keeping, LiveDriveStore, Reading};
use super::open::{self, SyncBy};

/// A drive's store this process leads, with the records it keeps for one
/// repository.
pub struct Alone {
    runtime: Runtime,
    tasks: TaskTracker,
    stop: CancellationToken,
    store: Option<OpenStore>,
    keeping: RefCell<Keeping>,
    reading: Reading,
}

impl Alone {
    /// Opens `drive`'s store in timber's state folder `state`, synced as
    /// `sync` says ([`open::open`]), keeping `keeping`'s records, read as
    /// `reading` says. Another leader holding it is [`OpenError::Held`].
    pub fn open(
        state: &Path,
        drive: &DriveId,
        sync: Option<SyncBy>,
        keeping: Keeping,
        reading: Reading,
    ) -> Result<Alone, OpenError> {
        // A runtime of the caller's thread alone would run the sync only inside
        // [`Alone::block_on`].
        let mut builder = match &sync {
            Some(_) => tokio::runtime::Builder::new_multi_thread(),
            None => tokio::runtime::Builder::new_current_thread(),
        };
        let runtime = builder
            .worker_threads(1)
            .enable_all()
            .build()
            .map_err(|error| OpenError::Folder {
                folder: open::folder(state, drive),
                why: format!("no runtime could be made: {error}"),
            })?;
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let store = runtime.block_on(open::open(state, drive, sync, &tasks, stop.child_token()))?;
        Ok(Alone {
            runtime,
            tasks,
            stop,
            store: Some(store),
            keeping: RefCell::new(keeping),
            reading,
        })
    }

    /// The open store.
    pub fn store(&self) -> &OpenStore {
        self.store
            .as_ref()
            .expect("the store is open until its end")
    }

    /// `act` run with the drive store over the store.
    pub fn with_drive_store<T>(&self, act: impl FnOnce(&LiveDriveStore<'_>) -> T) -> T {
        let keeping = self.keeping.borrow().clone();
        self.with_keeping(&keeping, act)
    }

    /// `act` run with the drive store of `keeping`'s records over the store,
    /// whatever records the store was opened keeping: one command's
    /// drive stores of a bound root and a root left share the one store.
    pub fn with_keeping<T>(
        &self,
        keeping: &Keeping,
        act: impl FnOnce(&LiveDriveStore<'_>) -> T,
    ) -> T {
        act(&LiveDriveStore::new(self.store(), keeping, &self.reading))
    }

    /// Writes that the store was read from its source now, for a caller that saw
    /// so in its sync's health.
    pub fn was_read(&self) {
        self.reading.keep();
    }

    /// The store's sync's health now.
    pub fn health(&self) -> SyncHealth {
        self.store().health()
    }

    /// Runs `future` to its end on the store's runtime.
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        self.runtime.block_on(future)
    }
}

impl DriveStore for Alone {
    fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest> {
        self.with_drive_store(|drive_store| {
            self.block_on(drive_store.append(channel, promotion, predecessor))
        })
    }

    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        self.with_drive_store(|drive_store| drive_store.chain(channel))
    }

    fn record(&self, record: &Record) -> SeamResult<()> {
        self.with_drive_store(|drive_store| self.block_on(drive_store.record(record)))
    }

    fn record_apply(&self, record: &timber_seams::ApplyRecord) -> SeamResult<timber_seams::Stood> {
        self.with_drive_store(|drive_store| self.block_on(drive_store.record_apply(record)))
    }

    fn apply_events(
        &self,
        of: Option<&timber_seams::AppliedTo>,
    ) -> SeamResult<timber_seams::ApplyEvents> {
        self.with_drive_store(|drive_store| drive_store.apply_events(of))
    }

    fn published(&self, component: Option<&ComponentName>) -> SeamResult<Vec<Publish>> {
        self.with_drive_store(|drive_store| drive_store.published(component))
    }

    fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports> {
        self.with_drive_store(|drive_store| drive_store.reports(installation, component))
    }

    fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
        self.with_drive_store(|drive_store| drive_store.refusals())
    }

    fn taken(&self, repository: &RepositoryName) -> SeamResult<timber_seams::Taken> {
        self.with_drive_store(|drive_store| drive_store.taken(repository))
    }

    fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>> {
        self.with_drive_store(|drive_store| drive_store.policies())
    }

    fn signed_policies(&self) -> SeamResult<timber_seams::HeldSignedPolicies> {
        self.with_drive_store(|drive_store| drive_store.signed_policies())
    }

    fn sync(&self) -> SeamResult<StoreSync> {
        self.with_drive_store(|drive_store| drive_store.sync())
    }

    fn place(&self, envelope: &Digest) -> SeamResult<timber_seams::Placed> {
        self.with_drive_store(|drive_store| drive_store.place(envelope))
    }
    fn read(&self) -> SeamResult<Read> {
        self.with_drive_store(|drive_store| drive_store.read_now())
    }

    fn tree(&self) -> SeamResult<Tree> {
        self.with_drive_store(|drive_store| drive_store.tree())
    }

    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<Root>>> {
        self.with_drive_store(|drive_store| drive_store.roots(sizes))
    }

    fn across(&self, roots: &[RepositoryName]) {
        let across = self.keeping.borrow().across(roots);
        *self.keeping.borrow_mut() = across;
    }
}

impl Drop for Alone {
    /// Shuts the store and waits for its tasks, so its locks are free once
    /// the process lets it go.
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
