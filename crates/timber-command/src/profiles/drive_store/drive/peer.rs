//! Who is at the other end of a connection on `drive-store.sock`, as the
//! system gives it, never as the other end says it. The serving process
//! answers its own user alone, and a command speaks to its own user's
//! process alone.

use std::io;
use std::os::unix::net::UnixStream;

use tokio::runtime::{Builder, Handle};

/// The process at the other end of a connection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Peer {
    /// The user it runs as, none where the system gives none.
    pub user: Option<u32>,
    /// Its process id, 0 where the system gives none.
    pub pid: u32,
}

impl Peer {
    /// The process at the other end of `stream`, read on `runtime`, whose
    /// thread nothing else blocks meanwhile. Nothing is read from the
    /// stream or written to it.
    pub fn on(runtime: &Handle, stream: &UnixStream) -> Peer {
        let _on = runtime.enter();
        let read = || {
            // Every copy of the socket is non-blocking while tokio holds one,
            // so nothing reads it meanwhile.
            stream.set_nonblocking(true)?;
            tokio::net::UnixStream::from_std(stream.try_clone()?)?.peer_cred()
        };
        let peer = read().ok();
        let _ = stream.set_nonblocking(false);
        let pid = peer.as_ref().and_then(|peer| peer.pid());
        Peer {
            user: peer.map(|peer| peer.uid()),
            pid: pid.and_then(|pid| pid.try_into().ok()).unwrap_or(0),
        }
    }

    /// [`Peer::on`] for a command, which has no runtime of its own.
    pub fn of(stream: &UnixStream) -> io::Result<Peer> {
        let runtime = Builder::new_current_thread().enable_io().build()?;
        Ok(Peer::on(runtime.handle(), stream))
    }
}

/// The user that this process runs as.
pub fn own_user() -> u32 {
    // SAFETY: it takes nothing, reads the process's own user and never fails.
    unsafe { libc::geteuid() }
}
