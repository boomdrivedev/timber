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
            user: peer.map(|peer| peer.uid()).or_else(|| user_of(stream)),
            pid: pid.and_then(|pid| pid.try_into().ok()).unwrap_or(0),
        }
    }

    /// [`Peer::on`] for a command, which has no runtime of its own.
    pub fn of(stream: &UnixStream) -> io::Result<Peer> {
        let runtime = Builder::new_current_thread().enable_io().build()?;
        Ok(Peer::on(runtime.handle(), stream))
    }
}

/// The user of the process at the other end where tokio gives no peer. tokio
/// asks macOS for the process id too, which macOS gives only while the other
/// end is open, and drops the user with it; macOS still gives the user of an
/// end that has closed.
#[cfg(target_os = "macos")]
fn user_of(stream: &UnixStream) -> Option<u32> {
    use std::os::fd::AsRawFd as _;

    let (mut user, mut group) = (0, 0);
    // SAFETY: the descriptor is open while `stream` is borrowed, and both
    // pointers are to values that live through the call.
    let read = unsafe { libc::getpeereid(stream.as_raw_fd(), &mut user, &mut group) };
    (read == 0).then_some(user)
}

/// Linux gives a peer whole or not at all, its other end closed or open.
#[cfg(not(target_os = "macos"))]
fn user_of(_: &UnixStream) -> Option<u32> {
    None
}

/// The user that this process runs as.
pub fn own_user() -> u32 {
    // SAFETY: it takes nothing, reads the process's own user and never fails.
    unsafe { libc::geteuid() }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;

    use super::*;

    /// A process that ends right after its `hello` is still known by its
    /// user, so what it said is read.
    #[test]
    fn the_user_of_an_end_that_has_closed_is_given() {
        let folder = tempfile::TempDir::new().unwrap();
        let path = folder.path().join("peer.sock");
        let listener = UnixListener::bind(&path).unwrap();
        let stream = UnixStream::connect(&path).unwrap();
        let (other, _) = listener.accept().unwrap();
        assert_eq!(Peer::of(&stream).unwrap().user, Some(own_user()));
        drop(other);
        assert_eq!(Peer::of(&stream).unwrap().user, Some(own_user()));
    }
}
