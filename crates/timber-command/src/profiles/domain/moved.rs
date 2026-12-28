//! A ledger's store found where timber kept it before, in `stores/` of its
//! state folder, moved once and whole to the ledger's own folder
//! (a-history-that-only-its-host-holds-lives-in-the-data-folder).
//!
//! The move is one rename, so a process that ends in it leaves the store in
//! one of the two places, whole. Where the two folders lie on two file
//! systems, the store is copied beside its new place, written through to
//! the disk, renamed into place, and only then taken from the old one. It
//! runs under the lock that a store's leader holds, so no store is moved
//! while a process has it open, and it writes over nothing: a store in each
//! place is refused, and a person says which one counts.

use std::fs::{self, File, TryLockError};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use weir_resident::store::{OpenError, LEADER_LOCK};

/// Moves the store in the folder `from` to the folder `to`, where `from`
/// holds one. A store that a process has open is [`OpenError::Held`], and
/// one that cannot be moved, or a store in both folders, is
/// [`OpenError::Folder`]; either way both folders are left as they were.
pub fn moved(from: &Path, to: &Path) -> Result<(), OpenError> {
    let not = |why: String| OpenError::Folder {
        folder: from.to_path_buf(),
        why,
    };
    let there = |folder: &Path| {
        folder
            .try_exists()
            .map_err(|error| not(format!("{}: {error}", folder.display())))
    };
    if !there(from)? {
        return Ok(());
    }
    // Held until the store is in its new place.
    let _led = match File::open(from.join(LEADER_LOCK)) {
        Ok(lock) => match lock.try_lock() {
            Ok(()) => Some(lock),
            Err(TryLockError::WouldBlock) => return Err(OpenError::Held(from.to_path_buf())),
            Err(TryLockError::Error(error)) => {
                return Err(not(format!("its lock could not be taken: {error}")))
            }
        },
        // No process has opened the store, or another has just moved it.
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(not(format!("its lock could not be opened: {error}"))),
    };
    // Another process may have moved it since the first look.
    if there(to)? {
        if !there(from)? {
            return Ok(());
        }
        return Err(not(format!(
            "the ledger lies there and at {} too, and timber reads neither until one is taken away",
            to.display()
        )));
    }
    let unmoved = |error: io::Error| {
        not(format!(
            "the ledger could not be moved to {}: {error}",
            to.display()
        ))
    };
    let parent = to.parent().expect("a store's folder has a parent");
    fs::create_dir_all(parent).map_err(unmoved)?;
    match fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::CrossesDevices => {
            across(from, to).map_err(unmoved)
        }
        // Another process moved it first.
        Err(error) if error.kind() == ErrorKind::NotFound && there(to)? => Ok(()),
        Err(error) => Err(unmoved(error)),
    }
}

/// The folder `from` moved to `to` on another file system: copied beside
/// `to`, renamed into place, and then taken from its old place.
fn across(from: &Path, to: &Path) -> io::Result<()> {
    let beside = beside(to);
    let copied = copy(from, &beside).and_then(|()| fs::rename(&beside, to));
    if let Err(error) = copied {
        let _ = fs::remove_dir_all(&beside);
        return Err(error);
    }
    fs::remove_dir_all(from)
}

/// Where a copy for `to` is made, of this process alone.
fn beside(to: &Path) -> PathBuf {
    let mut name = to.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".moving-{}", std::process::id()));
    to.with_file_name(name)
}

/// The folder `from` copied to `to` with every folder and file in it, each
/// file written through to the disk.
fn copy(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
            File::open(&target)?.sync_all()?;
        }
    }
    File::open(to)?.sync_all()
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    /// A store of two files, one in a folder of its own, at `folder`.
    fn store(folder: &Path) {
        fs::create_dir_all(folder.join("inner")).unwrap();
        fs::write(folder.join(LEADER_LOCK), "").unwrap();
        fs::write(folder.join("eventlog.db"), "the log").unwrap();
        fs::write(folder.join("inner/state.db"), "the tables").unwrap();
    }

    fn whole(folder: &Path) {
        for (file, text) in [("eventlog.db", "the log"), ("inner/state.db", "the tables")] {
            assert_eq!(fs::read_to_string(folder.join(file)).unwrap(), text);
        }
    }

    fn places(dir: &TempDir) -> (PathBuf, PathBuf) {
        (
            dir.path().join("state/stores/ledger_local"),
            dir.path().join("data/ledger/host/stores/ledger_local"),
        )
    }

    #[test]
    fn a_store_in_the_old_place_is_moved_whole_and_once() {
        let dir = TempDir::new().unwrap();
        let (from, to) = places(&dir);
        store(&from);
        moved(&from, &to).unwrap();
        whole(&to);
        assert!(!from.exists(), "the old place still holds it");
        moved(&from, &to).unwrap();
        whole(&to);
    }

    #[test]
    fn no_store_in_the_old_place_makes_nothing() {
        let dir = TempDir::new().unwrap();
        let (from, to) = places(&dir);
        moved(&from, &to).unwrap();
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_store_in_each_place_is_refused_and_neither_is_changed() {
        let dir = TempDir::new().unwrap();
        let (from, to) = places(&dir);
        store(&from);
        fs::create_dir_all(&to).unwrap();
        fs::write(to.join("eventlog.db"), "another log").unwrap();
        let refused = moved(&from, &to).unwrap_err().to_string();
        for part in [&from, &to] {
            assert!(refused.contains(&part.display().to_string()), "{refused}");
        }
        whole(&from);
        assert_eq!(
            fs::read_to_string(to.join("eventlog.db")).unwrap(),
            "another log"
        );
    }

    #[test]
    fn a_store_that_a_process_has_open_stays_where_it_is() {
        let dir = TempDir::new().unwrap();
        let (from, to) = places(&dir);
        store(&from);
        let led = File::open(from.join(LEADER_LOCK)).unwrap();
        led.try_lock().unwrap();
        assert!(matches!(moved(&from, &to), Err(OpenError::Held(at)) if at == from));
        whole(&from);
        assert!(!to.exists(), "an open store was moved");
        led.unlock().unwrap();
        moved(&from, &to).unwrap();
        whole(&to);
    }

    #[test]
    fn a_move_to_another_file_system_copies_the_whole_store_and_takes_the_old_one_away() {
        let dir = TempDir::new().unwrap();
        let (from, to) = places(&dir);
        store(&from);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        across(&from, &to).unwrap();
        whole(&to);
        assert!(!from.exists(), "the old place still holds it");
        let left = fs::read_dir(to.parent().unwrap()).unwrap().count();
        assert_eq!(left, 1, "the copy beside it was left");
    }
}
