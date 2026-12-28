//! A ledger's store found where timber kept it before, in `stores/` of its
//! state folder, moved once and whole to the ledger's own folder
//! (a-history-that-only-its-host-holds-lives-in-the-data-folder).
//!
//! The move is one rename, so a process that ends in it leaves the store in
//! one of the two places, whole. Where the two folders lie on two file
//! systems, the store is copied beside its new place with a mark in it,
//! written through to the disk and renamed into place; the old folder's
//! name is then taken away in one rename, and only then is what it held
//! deleted. The mark says that the store in the new place is such a copy,
//! which no process has opened yet, so a process that ends at any step
//! leaves a move that the next one finishes. The mark goes last, before the
//! store is opened.
//!
//! It runs under the lock that a store's leader holds, so no store is moved
//! while a process has it open, and it writes over nothing: a store in each
//! place with no mark, or whose files differ, is refused, and a person says
//! which one counts.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use weir_resident::store::{OpenError, LEADER_LOCK};

/// The file in a copy put in the new place until the old one is taken away.
const MARK: &str = ".moving";

/// How long an old folder with no lock file beside a new one is looked at
/// again, since a process that moved the store may be deleting it.
const DELETING: Duration = Duration::from_secs(2);

/// Moves the store in the folder `from` to the folder `to`, where `from`
/// holds one, and finishes a move that another process began. A store that
/// a process has open is [`OpenError::Held`], and one that cannot be moved,
/// or a store in both folders, is [`OpenError::Folder`]; either way both
/// folders are left as they were.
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
    let unmoved = |error: io::Error| {
        not(format!(
            "the ledger could not be moved to {}: {error}",
            to.display()
        ))
    };
    if !there(from)? {
        return finished(from, to).map_err(unmoved);
    }
    let lock_file = from.join(LEADER_LOCK);
    if there(to)? {
        let until = Instant::now() + DELETING;
        while !there(&lock_file)? && there(from)? && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    // Held until the store is in its new place. It is made where no process
    // has opened the store, so that one process alone moves it.
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock_file);
    let lock = match lock {
        Ok(lock) => lock,
        // Another process has just moved it.
        Err(error) if error.kind() == ErrorKind::NotFound && !there(from)? => {
            return finished(from, to).map_err(unmoved);
        }
        Err(error) => return Err(not(format!("its lock could not be opened: {error}"))),
    };
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Err(OpenError::Held(from.to_path_buf())),
        Err(TryLockError::Error(error)) => {
            return Err(not(format!("its lock could not be taken: {error}")))
        }
    }
    // Another process may have moved it since the first look.
    if !there(from)? {
        return finished(from, to).map_err(unmoved);
    }
    if there(to)? {
        if there(&to.join(MARK))? && same(from, to).map_err(unmoved)? {
            return taken_away(from, to).map_err(unmoved);
        }
        return Err(not(format!(
            "the ledger lies there and at {} too, and timber reads neither until one is taken away",
            to.display()
        )));
    }
    let made = to.ancestors().skip(1).find(|folder| folder.exists());
    let made = made.map(Path::to_path_buf);
    let parent = parent(to);
    fs::create_dir_all(parent).map_err(unmoved)?;
    for folder in parent.ancestors() {
        written(folder).map_err(unmoved)?;
        if made.as_deref() == Some(folder) {
            break;
        }
    }
    match fs::rename(from, to) {
        Ok(()) => written(parent)
            .and_then(|()| written(self::parent(from)))
            .map_err(unmoved),
        Err(error) if error.kind() == ErrorKind::CrossesDevices => {
            across(from, to).map_err(unmoved)
        }
        Err(error) => Err(unmoved(error)),
    }
}

/// The folder that holds `folder`.
fn parent(folder: &Path) -> &Path {
    folder.parent().expect("a store's folder has a parent")
}

/// The names in `folder` written through to the disk.
fn written(folder: &Path) -> io::Result<()> {
    File::open(folder)?.sync_all()
}

/// The folder `from` moved to `to` on another file system: copied with the
/// mark beside `to`, renamed into place, and then taken from its old place.
fn across(from: &Path, to: &Path) -> io::Result<()> {
    // What a process that ended while it copied left; the lock of `from`
    // says that no other copies now.
    for left in copies(to)? {
        fs::remove_dir_all(left)?;
    }
    let beside = named(to, &format!("{MARK}-{}", std::process::id()));
    let copied = copy(from, &beside)
        .and_then(|()| File::create(beside.join(MARK))?.sync_all())
        .and_then(|()| written(&beside))
        .and_then(|()| fs::rename(&beside, to))
        .and_then(|()| written(parent(to)));
    if let Err(error) = copied {
        let _ = fs::remove_dir_all(&beside);
        return Err(error);
    }
    taken_away(from, to)
}

/// `folder`'s name with `ending` after it.
fn named(folder: &Path, ending: &str) -> PathBuf {
    let mut name = folder.file_name().unwrap_or_default().to_os_string();
    name.push(ending);
    folder.with_file_name(name)
}

/// The copies for `to` beside it, each of a process that did not end its
/// move.
fn copies(to: &Path) -> io::Result<Vec<PathBuf>> {
    let begins = named(to, &format!("{MARK}-"));
    let begins = begins.file_name().unwrap_or_default().to_string_lossy();
    let mut left = Vec::new();
    for entry in fs::read_dir(parent(to))? {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with(&*begins) {
            left.push(entry.path());
        }
    }
    Ok(left)
}

/// The old folder's name once its store is in the new place.
fn old(from: &Path) -> PathBuf {
    named(from, ".moved")
}

/// The store in `to`, a marked copy of the one in `from`, left the only
/// one: `from` loses its name in one step, and the move is then finished.
fn taken_away(from: &Path, to: &Path) -> io::Result<()> {
    let old = old(from);
    if old.exists() {
        fs::remove_dir_all(&old)?;
    }
    fs::rename(from, &old)?;
    written(parent(from))?;
    finished(from, to)
}

/// What a move leaves once `from` has lost its name: what it held deleted,
/// and the mark in `to` taken away. Another process may do the same now, so
/// what is gone already is no failure.
fn finished(from: &Path, to: &Path) -> io::Result<()> {
    let gone = |answer: io::Result<()>| match answer {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        answer => answer,
    };
    gone(fs::remove_dir_all(old(from)))?;
    gone(fs::remove_file(to.join(MARK)))
}

/// Whether each file of `from` lies in `to` with the same bytes, and `to`
/// holds nothing else but the mark: the copy that the mark names, which no
/// process wrote to since, nor to the store it was made of. The lock files
/// hold nothing.
fn same(from: &Path, to: &Path) -> io::Result<bool> {
    let names = |folder: &Path| -> io::Result<Vec<_>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(folder)? {
            let name = entry?.file_name();
            if name != MARK && name != LEADER_LOCK {
                names.push(name);
            }
        }
        names.sort();
        Ok(names)
    };
    let held = names(from)?;
    if held != names(to)? {
        return Ok(false);
    }
    for name in held {
        let (one, other) = (from.join(&name), to.join(&name));
        let alike = match (one.is_dir(), other.is_dir()) {
            (true, true) => same(&one, &other)?,
            (false, false) => fs::read(&one)? == fs::read(&other)?,
            _ => false,
        };
        if !alike {
            return Ok(false);
        }
    }
    Ok(true)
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
    written(to)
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

    /// The names in the folder that holds `folder`.
    fn beside(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// The marked copy of the store in `from`, as a process that ended once
    /// it was in place leaves it.
    fn copied(from: &Path, to: &Path) {
        copy(from, to).unwrap();
        fs::write(to.join(MARK), "").unwrap();
    }

    /// A move that ended once the copy was in place is finished by the next
    /// process.
    #[test]
    fn a_marked_copy_beside_the_old_store_is_kept_and_the_old_one_taken_away() {
        let dir = TempDir::new().unwrap();
        let (from, to) = places(&dir);
        store(&from);
        copied(&from, &to);
        moved(&from, &to).unwrap();
        whole(&to);
        assert!(!to.join(MARK).exists());
        assert_eq!(beside(&from), Vec::<String>::new());
    }

    /// A move that ended while it deleted the old store, which had lost its
    /// name, is finished by the next process.
    #[test]
    fn what_is_left_of_the_old_store_is_deleted_by_the_next_open() {
        let dir = TempDir::new().unwrap();
        let (from, to) = places(&dir);
        store(&from);
        copied(&from, &to);
        fs::rename(&from, old(&from)).unwrap();
        fs::remove_file(old(&from).join("eventlog.db")).unwrap();
        moved(&from, &to).unwrap();
        whole(&to);
        assert!(!to.join(MARK).exists());
        assert_eq!(beside(&from), Vec::<String>::new());
    }

    /// A store written to after its marked copy was made is no copy of it.
    #[test]
    fn a_marked_copy_of_a_store_written_to_since_is_refused_and_neither_is_changed() {
        let dir = TempDir::new().unwrap();
        let (from, to) = places(&dir);
        store(&from);
        copied(&from, &to);
        fs::write(from.join("eventlog.db"), "the log, and one more").unwrap();
        let refused = moved(&from, &to).unwrap_err().to_string();
        assert!(refused.contains("timber reads neither"), "{refused}");
        whole(&to);
        assert_eq!(
            fs::read_to_string(from.join("eventlog.db")).unwrap(),
            "the log, and one more"
        );
    }

    /// A copy that a process began and did not end is no store.
    #[test]
    fn a_copy_that_was_not_ended_is_taken_away_by_the_next_move() {
        let dir = TempDir::new().unwrap();
        let (from, to) = places(&dir);
        store(&from);
        let begun = to.with_file_name("ledger_local.moving-1");
        fs::create_dir_all(&begun).unwrap();
        fs::write(begun.join("eventlog.db"), "the l").unwrap();
        across(&from, &to).unwrap();
        whole(&to);
        assert_eq!(beside(&to), ["ledger_local"]);
    }

    /// An old store that another process deletes now, its lock file gone
    /// first, is looked at again and not refused.
    #[test]
    fn an_old_store_that_is_being_deleted_is_waited_for() {
        let dir = TempDir::new().unwrap();
        let (from, to) = places(&dir);
        store(&from);
        copy(&from, &to).unwrap();
        fs::remove_file(from.join(LEADER_LOCK)).unwrap();
        let deletes = {
            let from = from.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(200));
                fs::remove_dir_all(from).unwrap();
            })
        };
        moved(&from, &to).unwrap();
        deletes.join().unwrap();
        whole(&to);
    }

    /// Two processes that start at once leave one whole store.
    #[test]
    fn two_that_move_a_store_at_once_leave_it_whole_in_the_new_place() {
        let dir = TempDir::new().unwrap();
        let (from, to) = places(&dir);
        store(&from);
        std::thread::scope(|scope| {
            for _ in 0..2 {
                scope.spawn(|| loop {
                    match moved(&from, &to) {
                        Err(OpenError::Held(_)) => std::thread::yield_now(),
                        answer => break answer.unwrap(),
                    }
                });
            }
        });
        whole(&to);
        assert!(!from.exists());
    }
}
