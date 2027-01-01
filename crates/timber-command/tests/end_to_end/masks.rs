//! A stand-in for the side of timber's action that masks a job's keys.

use std::io::{BufRead, BufReader, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::Command;

/// The variable that names the socket.
pub const MASKS: &str = "TIMBER_MASKS_FD";

/// `command` given the socket on which each of its keys is answered `masked`.
pub fn answered(command: &mut Command) {
    let (timbers, actions) = UnixStream::pair().unwrap();
    let number = timbers.as_raw_fd();
    command.env(MASKS, number.to_string());
    // SAFETY: fcntl alone is called in the child, which a fork allows. Only there is
    // the socket left open for a program, so no other test's program has it.
    unsafe {
        command.pre_exec(
            move || match libc::fcntl(timbers.as_raw_fd(), libc::F_SETFD, 0) {
                -1 => Err(std::io::Error::last_os_error()),
                _ => Ok(()),
            },
        );
    }
    std::thread::spawn(move || {
        for line in BufReader::new(actions.try_clone().unwrap()).lines() {
            let Ok(line) = line else { return };
            assert!(line.starts_with("mask "), "timber asked for another thing");
            if (&actions).write_all(b"masked\n").is_err() {
                return;
            }
        }
    });
}
