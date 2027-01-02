//! A pseudo-terminal of its own for the runs of one place. A provider's app
//! that asks the person once for each terminal asks them anew there, though
//! they used its command in timber's own a minute before. The runs have it as
//! their controlling terminal and their output on pipes, so nothing that they
//! print goes there.

use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};
use std::time::Duration;

/// How long the reader of a terminal that nothing holds open waits before it
/// reads again.
const PAUSE: Duration = Duration::from_millis(20);

/// The terminal, there until this drops.
#[derive(Debug)]
pub struct Apart {
    path: PathBuf,
    /// Gone before the runs' side is closed, so the reader ends then alone.
    _stands: Arc<()>,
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
        let stands = Arc::new(());
        drain(leader, Arc::downgrade(&stands));
        Ok(Apart {
            path,
            _stands: stands,
            _side: side,
        })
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
/// reader, until `stands` is gone. macOS closes each hold on a terminal as the
/// run that leads its session ends, and the read then ends too: the leader
/// stays open past that, since the terminal would otherwise be gone for the
/// next run.
fn drain(mut leader: File, stands: Weak<()>) {
    std::thread::spawn(move || {
        let mut dropped = [0u8; 1024];
        loop {
            if matches!(leader.read(&mut dropped), Ok(read) if read > 0) {
                continue;
            }
            if stands.strong_count() == 0 {
                return;
            }
            std::thread::sleep(PAUSE);
        }
    });
}
