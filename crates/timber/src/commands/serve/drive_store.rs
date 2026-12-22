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
//! It keeps the host's copy of each attached account's ledger too, opened
//! at the first ask that needs it and synced until the process ends. A
//! connection's first ask of a ledger takes its newest head and reads it
//! once, and each later ask of that connection is answered from that read,
//! so a command counts every act against one head. It writes no event into
//! a copy (each-account-has-one-ledger-of-its-keys-and-its-stores-heads).

use std::collections::BTreeMap;
use std::io::{self, BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use timber_seams::{Digest, Seam, SeamError, SeamResult, Source};
use tokio::runtime::Runtime;
use weir_ledger::Words;
use weir_resident::health::SyncHealth;
use weir_resident::store::{DriveId, OpenError, OpenStore};
use weir_resident::tasks::Tasks;

use crate::profiles::drive_store::drive::live::{Keeping, LiveDriveStore, Reading};
use crate::profiles::drive_store::drive::open::{self, Accounts, HostCredentials, SyncBy};
use crate::profiles::drive_store::drive::protocol::{
    answer, Answer, Ask, AskKeys, Asked, AskedKeys, Hello, Line,
};
use crate::profiles::keys::account::{self, Copy};
use crate::profiles::keys::unheld;

/// How long the serving process waits for a store a command holds alone
/// before it answers that store unreadable.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long it waits between two looks at a store a command holds.
const LOOK_EVERY: Duration = Duration::from_millis(25);

/// A store the serving process leads, behind its one lock.
type Led = Arc<Mutex<OpenStore>>;

/// The one read of each account's ledger that a connection asked, or why
/// it was not read, by the account's id.
type Reads = BTreeMap<String, SeamResult<account::Read>>;

/// The stores the serving process leads, by drive, on its runtime, in
/// timber's state folder, attached through the accounts of flume's
/// configuration folder.
pub struct Leading {
    state: PathBuf,
    accounts: Option<Accounts>,
    credentials: Arc<HostCredentials>,
    runtime: Runtime,
    tasks: Tasks,
    stores: Mutex<BTreeMap<String, Led>>,
    ledgers: Mutex<BTreeMap<String, Arc<Copy>>>,
    words: Words,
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
        let tasks = Tasks::new();
        Ok(Leading {
            state: state.to_path_buf(),
            accounts,
            credentials: Arc::new(HostCredentials::new(state, &tasks)),
            runtime,
            tasks,
            stores: Mutex::default(),
            ledgers: Mutex::default(),
            words: account::words(),
        })
    }

    /// The same lead, its ledgers' heads under `words`, a test's cloud's,
    /// in place of the cloud's own.
    pub fn under(mut self, words: Words) -> Leading {
        self.words = words;
        self
    }

    /// The store of `drive`, led: the one this process leads already,
    /// else opened, with its backend where a `host.toml` names the drive,
    /// waiting up to [`WAIT`] while a command holds it alone.
    fn led(&self, drive: &DriveId) -> SeamResult<Led> {
        let mut stores = self.stores.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(led) = stores.get(drive.as_str()) {
            return Ok(led.clone());
        }
        let attached = || {
            self.accounts
                .as_ref()
                .and_then(|accounts| accounts.attached(drive, &self.credentials))
                .map(SyncBy::Host)
        };
        let until = Instant::now() + WAIT;
        let store = loop {
            let opened = self.runtime.block_on(open::open(
                &self.state,
                drive,
                attached(),
                self.tasks.tracker(),
                self.tasks.token().child_token(),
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
        let led = self.led(&drive)?;
        let store = led.lock().unwrap_or_else(PoisonError::into_inner);
        let keeping = Keeping::new(&asked.repository, &asked.roots);
        let mut reading = Reading::new(&self.state, &drive, false);
        // An act's place names the host as its account does.
        if matches!(asked.ask, Ask::Place { .. }) {
            if let Some(host) = self.accounts.as_ref().and_then(|a| a.host_of(&drive)) {
                reading = reading.on(host);
            }
        }
        let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
        self.runtime.block_on(answer(&drive_store, asked.ask))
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
        let Some(accounts) = &self.accounts else {
            return Err(unheld(domain, "this host keeps no accounts folder"));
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
                Ok(read) if read.domain() == Some(domain.as_str()) => return Ok(account.clone()),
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
        let mut why = if held.is_empty() {
            "this host holds no copy of it: no host.toml attaches it to an account".to_string()
        } else {
            format!("this host holds no copy of it: {}", held.join(", "))
        };
        for host_toml in &attaching.unread {
            why.push_str("; ");
            why.push_str(host_toml);
        }
        Err(unheld(domain, why))
    }

    /// `asked` answered from the one read of the domain's ledger among a
    /// connection's `reads`.
    fn keys(&self, reads: &mut Reads, asked: &AskedKeys) -> SeamResult<serde_json::Value> {
        let drive = open::drive(Some(&asked.drive), None)?;
        let account = self.holding(reads, &drive, asked.keys.domain())?;
        let read = match &reads[&account] {
            Ok(read) => read,
            Err(why) => return Err(why.clone()),
        };
        let value = match &asked.keys {
            AskKeys::Holder { key, .. } => serde_json::to_value(read.holder(key)?),
            AskKeys::Standing {
                key,
                principal,
                place,
                ..
            } => serde_json::to_value(read.standing(key, principal, place.as_ref())?),
        };
        Ok(value.expect("a seam's answer is plain data"))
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
    /// asked answered with one line, until the asker closes it. A line
    /// that is no ask is answered unreadable with the parser's words.
    pub fn serve(&self, stream: UnixStream) -> io::Result<()> {
        let mut writer = stream.try_clone()?;
        writeln!(writer, "{}", line(&Hello::ours())?)?;
        let mut reads = Reads::new();
        for asked in BufReader::new(stream).lines() {
            let asked = asked?;
            let answer = match Line::read(&asked) {
                Ok(Line::Store(asked)) => self.ask(asked),
                Ok(Line::Keys(asked)) => self.keys(&mut reads, &asked),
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
}

/// `value` as one JSON line the socket carries.
fn line(value: &impl serde::Serialize) -> io::Result<String> {
    serde_json::to_string(value).map_err(io::Error::other)
}

impl Drop for Leading {
    /// Shuts each store it leads and each copy it keeps, and waits for their tasks, so their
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
        let ledgers = std::mem::take(
            self.ledgers
                .get_mut()
                .unwrap_or_else(PoisonError::into_inner),
        );
        for copy in ledgers.values() {
            self.runtime.block_on(copy.shut());
        }
        self.tasks.token().cancel();
        self.tasks.tracker().close();
        self.runtime.block_on(self.tasks.tracker().wait());
    }
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::Arc;

    use serde_json::{json, Value};
    use tempfile::TempDir;
    use timber_seams::keys::{Holder, Place, Standing};
    use timber_seams::{
        Branch, ComponentName, Digest, Envelope, Placed, Publish, Record, RepositoryName, Revision,
        Seam, SeamError, Source, Version,
    };
    use weir_attach::{HostKey, KeyError, KeyName, KeyStore};
    use weir_bounded::Halt;
    use weir_resident::kit::cloud::{HOST, TOKEN};

    use super::*;
    use crate::profiles::drive_store::drive::alone::Alone;
    use crate::profiles::drive_store::drive::open::{local, HOST_TOML};
    use crate::profiles::keys::stand_in::{
        act, dana, member, write_to, Host, Log, ACCOUNT, CHUCK, DANA, DRIVE,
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
        std::thread::spawn(move || leading.serve(served));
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

        fn read<'a>(
            &'a self,
            _: &'a KeyName,
            _: &'a Halt,
        ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
            Box::pin(std::future::ready(Err(KeyError::NoStore("no key".into()))))
        }
    }

    #[test]
    fn an_event_that_waits_to_sync_keeps_the_serving_process_from_ending() {
        let state = TempDir::new().unwrap();
        let accounts = state.path().join("accounts");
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
        let leading = Leading::new(
            state.path(),
            Some(Accounts::with_keys(&accounts, Arc::new(NoKeys))),
        )
        .unwrap();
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
        let (host, log) = (Host::new(), chucks());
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
        let (host, log) = (Host::new(), chucks());
        let leading = host.leading();
        let (source, what, said) =
            unreadable(ask_keys(&mut connected(&leading), "local", holder(&log)));
        assert_eq!(source, "ledgers");
        assert!(what.contains(&log.domain()), "{what}");
        assert!(said.contains("holds no copy"), "{said}");
        assert!(!host.state.path().join("stores").exists());
    }

    // Requirement: The copy's head is taken at a command's first ask

    /// Scenarios: One read for a command, and A revocation reaches the
    /// next command.
    #[test]
    fn a_connection_answers_from_one_read_and_the_next_names_the_revocation() {
        let (host, mut log) = (Host::new(), chucks());
        let cloud = host.attach(ACCOUNT, &[], &log);
        let leading = host.leading();
        let mut first = connected(&leading);
        assert_eq!(
            ask_keys(&mut first, "local", holder(&log)),
            held(&log, None)
        );
        let revoked = log.revoke(CHUCK, &member(), &member());
        write_to(&cloud, &log.from(revoked));
        let standing = AskKeys::Standing {
            domain: Digest::parse(&log.domain()).unwrap(),
            key: member().line(),
            principal: Digest::parse(&log.digest(1)).unwrap(),
            place: Some(act(1)),
        };
        assert_eq!(
            ask_keys(&mut first, "local", standing.clone()),
            Ok(serde_json::to_value(Standing::Waits).unwrap())
        );
        let mut next = connected(&leading);
        assert_eq!(
            ask_keys(&mut next, "local", standing),
            Ok(serde_json::to_value(Standing::Revoked { entry: revoked }).unwrap())
        );
        assert_eq!(
            ask_keys(&mut next, "local", holder(&log)),
            held(&log, Some(revoked))
        );
    }

    /// Scenario: The cloud cannot be reached; and a copy that has taken no
    /// head answers why, naming its store, never that no one holds the key.
    #[test]
    fn a_cloud_that_cannot_be_reached_leaves_the_last_head_or_says_why_there_is_none() {
        let (host, log) = (Host::new(), chucks());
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
        let (host, theirs) = (Host::new(), chucks());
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
        let host = Host::new();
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
