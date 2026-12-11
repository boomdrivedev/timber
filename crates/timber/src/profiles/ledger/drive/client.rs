//! A command's keeper: timber's store for its drive asked of the host's
//! serving process over `keeper.sock`, or, where none answers, opened alone
//! with no backend for the command's own length, waiting up to 30 seconds
//! while another command holds it; a write to a drive that an account's
//! `host.toml` names starts the serving process as the first asker does,
//! and a read starts none
//! (timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers,
//! the-first-asker-starts-the-hosts-serving-process,
//! the-service-manager-starts-each-resident). It follows boom's own
//! (boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers).

use std::cell::RefCell;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use timber_seams::{
    ActRefused, Chain, ChannelId, ComponentName, DeclaredPolicy, Digest, Envelope, HeldReports,
    InstallationName, Ledger, Publish, Read, Record, RepositoryName, Seam, SeamError, SeamResult,
    Source, StoreSync,
};
use weir_resident::store::{DriveId, OpenError};

use super::alone::Alone;
use super::keeper::{Keeping, Reading};
use super::open::{self, Accounts};
use super::protocol::{Answer, Ask, Asked, Hello, SOCKET};

/// How long a command waits for a store another command holds alone.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long a command waits between two looks at a held store.
const LOOK_EVERY: Duration = Duration::from_millis(25);

/// How long a command that started the serving process waits for it to
/// answer on its socket.
const STARTING: Duration = Duration::from_secs(5);

/// What starts the host's serving process and returns once it is
/// started: the binary's `timber serve`, detached, for a command.
pub type Starter = Arc<dyn Fn() -> SeamResult<()> + Send + Sync>;

/// `timber serve` started from this binary, detached from the asker's
/// terminal and its signals, its working directory timber's state folder
/// `state`, never a checkout, and not waited for
/// (the-first-asker-starts-the-hosts-serving-process).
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
        let mut command = Command::new(binary);
        command
            .arg("serve")
            .current_dir(&state)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        // The process runs on alone; the asker ends without waiting.
        command
            .spawn()
            .map(drop)
            .map_err(|e| unstarted(e.to_string()))
    })
}

/// A command's keeper of one repository's records in one drive's store.
/// Its siblings, [`Client::for_root`]'s and its clones, share its way to
/// the store, so one command opens the store once.
pub struct Client {
    state: PathBuf,
    drive: DriveId,
    repository: SeamResult<RepositoryName>,
    roots: RefCell<Vec<RepositoryName>>,
    synced: bool,
    start: Starter,
    wait: Duration,
    way: Arc<Mutex<Option<Way>>>,
}

impl Clone for Client {
    fn clone(&self) -> Client {
        Client {
            state: self.state.clone(),
            drive: self.drive.clone(),
            repository: self.repository.clone(),
            roots: RefCell::new(self.roots.borrow().clone()),
            synced: self.synced,
            start: self.start.clone(),
            wait: self.wait,
            way: self.way.clone(),
        }
    }
}

/// How the command reaches the store: through the serving process, or
/// alone.
enum Way {
    Asking(Asking),
    Alone(Box<Alone>),
}

/// A connection to the serving process on its socket, past its `hello`.
struct Asking {
    reader: BufReader<UnixStream>,
    writer: UnixStream,
}

impl Client {
    /// The keeper of `repository`'s records, read across `roots`, in
    /// `drive`'s store of timber's state folder `state`; the store syncs
    /// where a `host.toml` of the accounts folder `accounts` names the
    /// drive, and `start` starts the serving process for a write to it.
    pub fn new(
        state: &Path,
        drive: &DriveId,
        repository: &RepositoryName,
        roots: &[RepositoryName],
        accounts: Option<&Path>,
        start: Starter,
    ) -> Client {
        Client::of(state, drive, Ok(repository.clone()), roots, accounts, start)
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
        start: Starter,
    ) -> Client {
        let synced = accounts.is_some_and(|folder| Accounts::at(folder).naming(drive).is_some());
        Client {
            state: state.to_path_buf(),
            drive: drive.clone(),
            repository,
            roots: RefCell::new(roots.to_vec()),
            synced,
            start,
            wait: WAIT,
            way: Arc::new(Mutex::new(None)),
        }
    }

    /// The keeper of `root`'s records alone, a root the repository left,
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

    /// The client waiting `wait` for a held store, in place of [`WAIT`].
    pub fn waiting(mut self, wait: Duration) -> Client {
        self.wait = wait;
        self
    }

    fn source(&self) -> Source {
        Source::new(
            Seam::Ledger,
            format!("drive, {}", open::store_id(&self.drive)),
        )
    }

    fn socket(&self) -> PathBuf {
        self.state.join(SOCKET)
    }

    /// The serving process on its socket, past its `hello`: none where
    /// nothing answers there; unreadable where what answers speaks another
    /// protocol.
    fn connect(&self) -> SeamResult<Option<Asking>> {
        let Ok(stream) = UnixStream::connect(self.socket()) else {
            return Ok(None);
        };
        let unread = |said: String| {
            SeamError::unreadable(
                &self.source(),
                format!("the serving process on {}", self.socket().display()),
                Some(said),
            )
        };
        let writer = stream.try_clone().map_err(|e| unread(e.to_string()))?;
        let mut reader = BufReader::new(stream);
        let mut hello = String::new();
        reader
            .read_line(&mut hello)
            .map_err(|e| unread(e.to_string()))?;
        match serde_json::from_str::<Hello>(&hello) {
            Ok(said) if said == Hello::ours() => Ok(Some(Asking { reader, writer })),
            _ => Err(unread(format!("it said {:?}", hello.trim_end()))),
        }
    }

    /// The store opened alone with no backend, waiting up to the client's
    /// wait while another holds it, or the serving process where it comes
    /// to answer meanwhile; unreadable naming the store past the wait.
    fn alone(&self) -> SeamResult<Way> {
        let until = Instant::now() + self.wait;
        loop {
            let opened = Alone::open(
                &self.state,
                &self.drive,
                None,
                self.keeping()?,
                Reading::new(&self.state, &self.drive, self.synced),
            );
            match opened {
                Ok(alone) => return Ok(Way::Alone(Box::new(alone))),
                Err(OpenError::Held(_)) if Instant::now() < until => {
                    if let Some(asking) = self.connect()? {
                        return Ok(Way::Asking(asking));
                    }
                    std::thread::sleep(LOOK_EVERY);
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

    /// The serving process started, and its socket once it answers.
    fn started(&self) -> SeamResult<Way> {
        (self.start)()?;
        let until = Instant::now() + STARTING;
        loop {
            if let Some(asking) = self.connect()? {
                return Ok(Way::Asking(asking));
            }
            if Instant::now() >= until {
                return Err(SeamError::unreadable(
                    &self.source(),
                    format!("the serving process on {}", self.socket().display()),
                    Some(format!(
                        "it was started and did not answer in {} seconds",
                        STARTING.as_secs()
                    )),
                ));
            }
            std::thread::sleep(LOOK_EVERY);
        }
    }

    /// The way to the store for an operation that `writes` or reads: the
    /// one taken already, but that a write to a synced drive held alone
    /// lets it go for the serving process; else the serving process where
    /// it answers; else, for a write to a synced drive, the serving process
    /// started; else the store alone.
    fn way(&self, writes: bool) -> SeamResult<MutexGuard<'_, Option<Way>>> {
        let mut way = self.way.lock().unwrap_or_else(PoisonError::into_inner);
        let alone_synced = matches!(*way, Some(Way::Alone(_))) && writes && self.synced;
        if alone_synced {
            *way = None;
        }
        if way.is_none() {
            *way = Some(match self.connect()? {
                Some(asking) => Way::Asking(asking),
                None if writes && self.synced => self.started()?,
                None => self.alone()?,
            });
        }
        Ok(way)
    }

    /// `ask` answered through the way an operation that `writes` or reads
    /// takes, as `T`.
    fn ask<T: DeserializeOwned>(&self, writes: bool, ask: Ask) -> SeamResult<T> {
        let keeping = self.keeping()?;
        let mut way = self.way(writes)?;
        match way.as_mut().expect("the way is taken") {
            Way::Alone(alone) => {
                let answer = alone.with_keeping(&keeping, |keeper| {
                    alone.block_on(super::protocol::answer(keeper, ask))
                })?;
                Ok(serde_json::from_value(answer).expect("the keeper's answer reads back"))
            }
            Way::Asking(asking) => {
                let unread = |said: String| {
                    SeamError::unreadable(
                        &self.source(),
                        format!("the serving process on {}", self.socket().display()),
                        Some(said),
                    )
                };
                let asked = Asked {
                    drive: self.drive.as_str().to_string(),
                    repository: self.repository.clone()?,
                    roots: self.roots.borrow().clone(),
                    ask,
                };
                let line = serde_json::to_string(&asked).expect("an ask is plain data");
                writeln!(asking.writer, "{line}").map_err(|e| unread(e.to_string()))?;
                let mut answer = String::new();
                asking
                    .reader
                    .read_line(&mut answer)
                    .map_err(|e| unread(e.to_string()))?;
                let answer: Answer =
                    serde_json::from_str(&answer).map_err(|e| unread(format!("{e}: {answer}")))?;
                serde_json::from_value(answer.answer?).map_err(|e| unread(e.to_string()))
            }
        }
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

impl Ledger for Client {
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

    fn record(&self, record: &Record) -> SeamResult<()> {
        self.ask(
            true,
            Ask::Record {
                record: record.clone(),
            },
        )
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

    fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>> {
        self.ask(false, Ask::Policies)
    }

    fn sync(&self) -> SeamResult<StoreSync> {
        self.ask(false, Ask::Sync)
    }

    fn read(&self) -> SeamResult<Read> {
        self.ask(false, Ask::Read)
    }

    fn across(&self, roots: &[RepositoryName]) {
        *self.roots.borrow_mut() = roots.to_vec();
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    use tempfile::TempDir;
    use timber_seams::{
        AppliedBy, Branch, ChannelName, PolicyChannel, PolicyInstallation, Revision, Version,
    };
    use weir_attach::{HostKey, KeyError, KeyName, KeyStore};

    use super::*;
    use crate::commands::serve::keeper::Leading;
    use crate::profiles::ledger::drive::open::{local, HOST_TOML};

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
                address: None,
            }],
            channels: vec![PolicyChannel {
                component: ComponentName::new("lib"),
                channel: ChannelName::new("beta"),
                bound_to: None,
                after: vec![],
            }],
        }
    }

    #[test]
    fn a_policy_recorded_through_the_serving_process_reads_back() {
        let state = TempDir::new().unwrap();
        let leading = serving(state.path(), None);
        let (start, starts) = counting();
        let client = Client::new(state.path(), &local(), &app(), &[], None, start);
        assert!(matches!(client.policies(), Err(SeamError::Absent(_))));
        client.record(&Record::Policy(policy())).unwrap();
        assert_eq!(client.policies().unwrap(), [policy()]);
        assert!(!client.holds_alone(), "the command opened the store");
        assert_eq!(leading.drives(), ["local"]);
        assert_eq!(starts.load(Ordering::SeqCst), 0);
    }

    /// A publish of `version` of `lib` with its link, signed by `main`.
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

    #[test]
    fn a_publish_recorded_through_the_serving_process_reads_back_with_its_link() {
        let state = TempDir::new().unwrap();
        let leading = serving(state.path(), None);
        let (start, starts) = counting();
        let client = Client::new(state.path(), &local(), &app(), &[], None, start);
        client.record(&Record::Publish(linked("0.2.0"))).unwrap();
        client.record(&Record::Publish(publish("0.1.0"))).unwrap();
        let held = client.published(None).unwrap();
        assert_eq!(held, [linked("0.2.0"), publish("0.1.0")]);
        assert_eq!(
            held[0].link.as_ref().map(timber_seams::Envelope::digest),
            linked("0.2.0")
                .link
                .as_ref()
                .map(timber_seams::Envelope::digest)
        );
        assert!(!client.holds_alone(), "the command opened the store");
        assert_eq!(leading.drives(), ["local"]);
        assert_eq!(starts.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_publish_recorded_in_a_store_opened_alone_reads_back_with_its_link() {
        let state = TempDir::new().unwrap();
        let (start, _) = counting();
        let client = Client::new(state.path(), &local(), &app(), &[], None, start);
        client.record(&Record::Publish(linked("0.2.0"))).unwrap();
        assert!(client.holds_alone());
        assert_eq!(client.published(None).unwrap(), [linked("0.2.0")]);
        drop(client);
        let (start, _) = counting();
        let again = Client::new(state.path(), &local(), &app(), &[], None, start);
        assert_eq!(again.published(None).unwrap(), [linked("0.2.0")]);
    }

    #[test]
    fn a_policy_recorded_in_a_store_opened_alone_reads_back() {
        let state = TempDir::new().unwrap();
        let (start, _) = counting();
        let client = Client::new(state.path(), &local(), &app(), &[], None, start);
        client.record(&Record::Policy(policy())).unwrap();
        assert!(client.holds_alone());
        assert_eq!(client.policies().unwrap(), [policy()]);
        drop(client);
        let (start, _) = counting();
        let again = Client::new(state.path(), &local(), &app(), &[], None, start);
        assert_eq!(again.policies().unwrap(), [policy()]);
    }

    /// A credential store that keeps no key.
    struct NoKeys;

    impl KeyStore for NoKeys {
        fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
            Err(KeyError::NoStore("no key".into()))
        }

        fn read(&self, _: &KeyName) -> Result<Option<HostKey>, KeyError> {
            Err(KeyError::NoStore("no key".into()))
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
        let served = Arc::clone(&leading);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let served = Arc::clone(&served);
                std::thread::spawn(move || served.serve(stream));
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

    #[test]
    fn a_command_asks_the_serving_process_where_one_answers() {
        let state = TempDir::new().unwrap();
        let leading = serving(state.path(), None);
        let (start, starts) = counting();
        let client = Client::new(state.path(), &local(), &app(), &[], None, start);
        client.record(&Record::Publish(publish("0.2.0"))).unwrap();
        assert_eq!(client.published(None).unwrap(), [publish("0.2.0")]);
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
        let local = Client::new(state.path(), &local(), &app(), &[], Some(&accounts), start);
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
        let client = Client::new(state.path(), &local(), &app(), &[], None, start);
        client.record(&Record::Publish(publish("0.2.0"))).unwrap();
        assert!(client.holds_alone());
        assert_eq!(starts.load(Ordering::SeqCst), 0);
        drop(client);
        let (start, _) = counting();
        let again = Client::new(state.path(), &local(), &app(), &[], None, start);
        assert_eq!(again.published(None).unwrap(), [publish("0.2.0")]);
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
        let client = Client::new(state.path(), &d1, &app(), &[], Some(&accounts), start);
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
        let client = Client::new(state.path(), &local(), &app(), &[], None, start)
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
}
