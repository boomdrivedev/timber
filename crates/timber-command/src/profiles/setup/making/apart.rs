//! A pseudo-terminal of its own for the runs of one place. A provider's app
//! that asks the person once for each terminal asks them anew there, though
//! they used its command in timber's own a minute before. The runs have it as
//! their controlling terminal and their output on pipes, so nothing that they
//! print goes there.

use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};

/// The terminal, there until this drops.
#[derive(Debug)]
pub struct Apart {
    path: PathBuf,
    /// The runs' side, held open so that the terminal outlives each run.
    _side: OwnedFd,
}

impl Apart {
    pub fn new() -> io::Result<Apart> {
        let (mut leader, mut side) = (-1, -1);
        // SAFETY: `openpty` writes to the two integers alone, and takes null
        // for each of the others.
        let opened = unsafe {
            libc::openpty(
                &mut leader,
                &mut side,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if opened != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `openpty` gave both, and nothing else owns either.
        let (leader, side) = unsafe { (File::from_raw_fd(leader), OwnedFd::from_raw_fd(side)) };
        for held in [leader.as_raw_fd(), side.as_raw_fd()] {
            // SAFETY: `fcntl` takes integers here.
            if unsafe { libc::fcntl(held, libc::F_SETFD, libc::FD_CLOEXEC) } == -1 {
                return Err(io::Error::last_os_error());
            }
        }
        let path = path_of(&side)?;
        drain(leader);
        Ok(Apart { path, _side: side })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn path_of(side: &OwnedFd) -> io::Result<PathBuf> {
    let mut name = [0u8; 1024];
    // SAFETY: the pointer and the length are the buffer's own.
    let answered =
        unsafe { libc::ttyname_r(side.as_raw_fd(), name.as_mut_ptr().cast(), name.len()) };
    if answered != 0 {
        return Err(io::Error::from_raw_os_error(answered));
    }
    let end = name.iter().position(|&byte| byte == 0);
    let name = String::from_utf8_lossy(&name[..end.unwrap_or(name.len())]).into_owned();
    Ok(PathBuf::from(name))
}

/// Reads and drops what a run writes to the terminal, so none waits for a
/// reader, until the terminal is gone.
fn drain(mut leader: File) {
    std::thread::spawn(move || {
        let mut dropped = [0u8; 1024];
        while matches!(leader.read(&mut dropped), Ok(read) if read > 0) {}
    });
}
