//! A port on the loopback interface nothing listens on, for a test that
//! asks what a client is told there. A port a listener on port 0 was
//! handed and then dropped will not do: the host hands it again, to
//! another test's listener or to a connection's own end, and the asking
//! then reaches that. And the range of each other taker of a port by its
//! number, in one place, so that no two takers are handed one port.

use std::net::{Ipv4Addr, SocketAddr};
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

/// The serving processes that the tests start.
pub const SERVING: Range<u16> = 20_000..27_000;
/// The ports that nothing listens on.
const UNANSWERED: Range<u16> = 27_000..28_000;
/// The cache's server, atticd.
pub const CACHE: Range<u16> = 28_000..30_000;
/// The registries.
pub const REGISTRIES: Range<u16> = 30_000..32_700;
/// The first port that a host hands a listener on port 0 or a connection's
/// own end: 32768 on Linux, and 49152 on macOS.
const HANDED: u16 = 32_768;

// Each range ends before the next begins, and the last before the host's.
const _: () = assert!(
    SERVING.end <= UNANSWERED.start
        && UNANSWERED.end <= CACHE.start
        && CACHE.end <= REGISTRIES.start
        && REGISTRIES.end <= HANDED
);

/// The port of `range` that the taker's number `n` gives, each number in
/// turn another until the range is through.
pub fn nth(range: &Range<u16>, n: u64) -> u16 {
    let ports = u64::from(range.end - range.start);
    range.start + (n % ports) as u16
}

/// A port nothing listens on, of a range that no server of the tests and no
/// host takes, so nothing takes it once chosen. The check binds it without
/// listening, so no asking is ever answered there, even while it is
/// checked.
pub fn unanswered() -> u16 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed) + u64::from(std::process::id()) * 131;
        let port = nth(&UNANSWERED, n);
        let free = tokio::net::TcpSocket::new_v4()
            .and_then(|socket| socket.bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port))));
        if free.is_ok() {
            return port;
        }
    }
}
