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

use std::collections::BTreeMap;
use std::io::{self, BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use timber_seams::{Seam, SeamError, SeamResult, Source};
use tokio::runtime::Runtime;
use weir_resident::health::SyncHealth;
use weir_resident::store::{DriveId, OpenError, OpenStore};
use weir_resident::tasks::Tasks;

use crate::profiles::drive_store::drive::live::{Keeping, LiveDriveStore, Reading};
use crate::profiles::drive_store::drive::open::{self, Accounts, HostCredentials, SyncBy};
use crate::profiles::drive_store::drive::protocol::{answer, Answer, Asked, Hello};

/// How long the serving process waits for a store a command holds alone
/// before it answers that store unreadable.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long it waits between two looks at a store a command holds.
const LOOK_EVERY: Duration = Duration::from_millis(25);

/// A store the serving process leads, behind its one lock.
type Led = Arc<Mutex<OpenStore>>;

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
        })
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
        let reading = Reading::new(&self.state, &drive, false);
        let drive_store = LiveDriveStore::new(&store, &keeping, &reading);
        self.runtime.block_on(answer(&drive_store, asked.ask))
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
        for asked in BufReader::new(stream).lines() {
            let asked = asked?;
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
    use timber_seams::{
        Branch, ComponentName, Digest, Publish, Record, RepositoryName, Revision, Seam, SeamError,
        Source, Version,
    };
    use weir_attach::{HostKey, KeyError, KeyName, KeyStore};
    use weir_bounded::Halt;

    use super::*;
    use crate::profiles::drive_store::drive::alone::Alone;
    use crate::profiles::drive_store::drive::open::{local, HOST_TOML};
    use crate::profiles::drive_store::drive::protocol::Ask;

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
}
