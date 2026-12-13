//! timber's store for a drive led by this process: opened on a runtime of
//! its own, the keeper over it, and its end, which shuts the store and
//! waits for its tasks so its locks are free once it is let go
//! (timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers).
//! The serving process leads each store so; a command leads one so only
//! where no serving process answers.

use std::cell::RefCell;
use std::future::Future;
use std::path::Path;

use timber_seams::{
    ActRefused, Chain, ChannelId, ComponentName, DeclaredPolicy, Digest, Envelope, HeldReports,
    InstallationName, Keeper, Publish, Read, Record, RepositoryName, SeamResult, StoreSync,
};
use tokio::runtime::Runtime;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_resident::health::SyncHealth;
use weir_resident::store::{DriveId, OpenError, OpenStore};
use weir_resident::sync::Attached;

use super::keeper::{Keeping, Reading, StoreKeeper};
use super::open;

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
    /// Opens `drive`'s store in timber's state folder `state`, attached
    /// through `attached`, keeping `keeping`'s records, read as `reading`
    /// says. Another leader holding it is [`OpenError::Held`].
    pub fn open(
        state: &Path,
        drive: &DriveId,
        attached: Option<Attached>,
        keeping: Keeping,
        reading: Reading,
    ) -> Result<Alone, OpenError> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| OpenError::Folder {
                folder: open::folder(state, drive),
                why: format!("no runtime could be made: {error}"),
            })?;
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let store = runtime.block_on(open::open(
            state,
            drive,
            attached,
            &tasks,
            stop.child_token(),
        ))?;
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

    /// `act` run with the keeper over the store.
    pub fn with_keeper<T>(&self, act: impl FnOnce(&StoreKeeper<'_>) -> T) -> T {
        let keeping = self.keeping.borrow().clone();
        self.with_keeping(&keeping, act)
    }

    /// `act` run with the keeper of `keeping`'s records over the store,
    /// whatever records the store was opened keeping: one command's
    /// keepers of a bound root and a root left share the one store.
    pub fn with_keeping<T>(&self, keeping: &Keeping, act: impl FnOnce(&StoreKeeper<'_>) -> T) -> T {
        act(&StoreKeeper::new(self.store(), keeping, &self.reading))
    }

    /// The store's sync's health now.
    pub fn health(&self) -> SyncHealth {
        self.store().health()
    }

    /// Runs `future` to its end on the store's runtime, which runs the
    /// store's sync meanwhile.
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        self.runtime.block_on(future)
    }
}

impl Keeper for Alone {
    fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest> {
        self.with_keeper(|keeper| self.block_on(keeper.append(channel, promotion, predecessor)))
    }

    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        self.with_keeper(|keeper| keeper.chain(channel))
    }

    fn record(&self, record: &Record) -> SeamResult<()> {
        self.with_keeper(|keeper| self.block_on(keeper.record(record)))
    }

    fn published(&self, component: Option<&ComponentName>) -> SeamResult<Vec<Publish>> {
        self.with_keeper(|keeper| keeper.published(component))
    }

    fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports> {
        self.with_keeper(|keeper| keeper.reports(installation, component))
    }

    fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
        self.with_keeper(|keeper| keeper.refusals())
    }

    fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>> {
        self.with_keeper(|keeper| keeper.policies())
    }

    fn signed_policies(&self) -> SeamResult<timber_seams::HeldSignedPolicies> {
        self.with_keeper(|keeper| keeper.signed_policies())
    }

    fn sync(&self) -> SeamResult<StoreSync> {
        self.with_keeper(|keeper| keeper.sync())
    }

    fn read(&self) -> SeamResult<Read> {
        self.with_keeper(|keeper| keeper.read_now())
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
