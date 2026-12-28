//! The serving lock as the process lets it go.

use std::fs::File;

use tempfile::TempDir;

use super::host::SERVING;
use super::lock::Lock;

#[test]
fn the_lock_is_let_go_as_it_is_dropped_while_a_copy_of_its_descriptor_is_held() {
    let state = TempDir::new().unwrap();
    let path = state.path().join(SERVING);
    let lock = File::create(&path).unwrap();
    lock.try_lock().unwrap();
    // A copy of the descriptor, as a process spawned while the lock is
    // held keeps one until it runs.
    let copy = lock.try_clone().unwrap();
    drop(Lock(lock));
    File::open(&path)
        .unwrap()
        .try_lock()
        .expect("the lock was let go while a copy of its descriptor is held");
    drop(copy);
}
