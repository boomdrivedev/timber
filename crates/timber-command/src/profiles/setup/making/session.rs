//! The record of each session that timber opened with a provider, in timber's
//! state folder, with no secret: which definition's it is, and whether its
//! opening ended. A run that is cut off leaves the record, and the next run
//! ends the session by it. A key and a sign-in are recorded as they are begun,
//! by the name that their provider lists them by, and until they are kept, so
//! the run after a cut one can name what may stand there. One lock is held by the run that has a session, so
//! no other ends it meanwhile.

use std::collections::BTreeMap;
use std::fs::{self, DirBuilder, File, TryLockError};
use std::io::{self, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use ssh_key::rand_core::{OsRng, RngCore as _};

/// What the name of each session begins with.
const BEGINS: &str = "timber-init-";

/// A name for one run's session. No other run and no person has one of it, so
/// opening it signs in over nothing and closing it ends nothing else.
pub fn fresh() -> io::Result<String> {
    Ok(format!("{BEGINS}{}", digits()?))
}

/// 16 random digits.
fn digits() -> io::Result<String> {
    let mut digits = [0; 8];
    OsRng
        .try_fill_bytes(&mut digits)
        .map_err(|not| io::Error::other(not.to_string()))?;
    Ok(digits.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// The folder of the records in timber's state folder.
const FOLDER: &str = "making";
const LOCK: &str = "lock";
const RECORD: &str = "session";
const BEGUN: &str = "begun";
const ACCOUNTS: &str = "accounts.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub adapter: String,
    /// The variable of the key; none for a place's session.
    pub variable: Option<String>,
    /// Its name, by which the run after a cut one ends it.
    pub session: String,
    /// Whether the opening ended, so a session is there to end.
    pub opened: bool,
}

impl Record {
    /// Whether both are of one definition's one thing.
    pub fn is_of(&self, other: &Record) -> bool {
        self.file() == other.file()
    }

    fn file(&self) -> String {
        let of = self.variable.as_deref().unwrap_or("place");
        format!("{}.{of}.{RECORD}", self.adapter)
    }
}

/// A key or a sign-in whose making began, and which is not known to be kept.
/// It holds no value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Begun {
    /// `key` or `sign-in`.
    pub what: String,
    /// What its provider lists it by.
    pub name: String,
    pub provider: String,
    pub account: Option<String>,
}

/// The records of one state folder.
#[derive(Clone, Debug)]
pub struct Records(PathBuf);

/// The records' lock, let go as this drops: unlocked and not only closed,
/// since a process that another thread starts holds a copy until it runs.
#[derive(Debug)]
pub struct Held(File);

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

impl Records {
    pub fn of(state: &Path) -> Records {
        Records(state.join(FOLDER))
    }

    fn folder(&self) -> io::Result<()> {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.0)
    }

    /// The lock, waited for where another run holds it, once `waiting` said so.
    pub fn lock(&self, waiting: impl FnOnce()) -> io::Result<Held> {
        self.folder()?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.0.join(LOCK))?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                waiting();
                file.lock()?;
            }
            Err(TryLockError::Error(e)) => return Err(e),
        }
        Ok(Held(file))
    }

    /// Every record there; none where no run ever opened a session.
    pub fn all(&self) -> io::Result<Vec<Record>> {
        Ok(self.each(RECORD)?.into_values().collect())
    }

    /// Each file of the extension `of`, read, by its name.
    fn each<T: DeserializeOwned>(&self, of: &str) -> io::Result<BTreeMap<String, T>> {
        let entries = match fs::read_dir(&self.0) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            entries => entries?,
        };
        let mut records = BTreeMap::new();
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            if path.extension().is_none_or(|extension| extension != of) {
                continue;
            }
            match fs::read(&path) {
                // The run that held it dropped it since.
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                read => {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    records.insert(name, serde_json::from_slice(&read?)?);
                }
            }
        }
        Ok(records)
    }

    /// Each thing whose making began and that no run knows to be kept, by its
    /// record.
    pub fn begun(&self) -> io::Result<BTreeMap<String, Begun>> {
        self.each(BEGUN)
    }

    /// `begun` recorded, and its record.
    pub fn begin(&self, begun: &Begun) -> io::Result<String> {
        let record = format!("{}.{BEGUN}", digits()?);
        self.put(&record, &serde_json::to_vec(begun)?)?;
        Ok(record)
    }

    pub fn forget(&self, record: &str) -> io::Result<()> {
        fs::remove_file(self.0.join(record))
    }

    pub fn write(&self, record: &Record) -> io::Result<()> {
        self.put(&record.file(), &serde_json::to_vec(record)?)
    }

    pub fn drop_one(&self, record: &Record) -> io::Result<()> {
        fs::remove_file(self.0.join(record.file()))
    }

    /// Each account that a run found a place in, by the place's address.
    pub fn accounts(&self) -> BTreeMap<String, String> {
        let read = fs::read(self.0.join(ACCOUNTS)).ok();
        read.and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn keep_account(&self, address: &str, account: &str) -> io::Result<()> {
        let mut accounts = self.accounts();
        accounts.insert(address.to_string(), account.to_string());
        self.put(ACCOUNTS, &serde_json::to_vec(&accounts)?)
    }

    /// `bytes` as the file `name`, whole or not at all.
    fn put(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        self.folder()?;
        let mut file = tempfile::NamedTempFile::new_in(&self.0)?;
        file.write_all(bytes)?;
        file.as_file().sync_all()?;
        file.persist(self.0.join(name))?;
        Ok(())
    }
}
