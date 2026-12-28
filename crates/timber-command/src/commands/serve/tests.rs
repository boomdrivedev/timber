//! The serving lock as the process lets it go, and who may reach its socket.

use std::fs::File;
use std::os::unix::fs::PermissionsExt as _;

use tempfile::TempDir;

use super::host::{Host, SERVING};
use super::lock::Lock;
use super::Listening;
use crate::profiles::drive_store::drive::protocol::SOCKET;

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

// Requirement: The process answers its own user alone

#[test]
fn the_socket_is_its_own_users_alone() {
    let state = TempDir::new().unwrap();
    let host = Host::of_state(state.path());
    let _listening = Listening::on(([127, 0, 0, 1], 0).into(), &host).unwrap();
    let socket = std::fs::metadata(state.path().join(SOCKET)).unwrap();
    assert_eq!(socket.permissions().mode() & 0o777, 0o600);
}
