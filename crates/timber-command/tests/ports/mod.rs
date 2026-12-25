//! The ports on the loopback interface that the tests take by number, in
//! one place, so that no two takers' ranges meet: a server that a test
//! starts is given its port before it binds it, and a test that asks what
//! a client is told where nothing listens names one. A port a listener on
//! port 0 was handed and then dropped will not do for either: the host
//! hands it again, to another test's listener or to a connection's own
//! end.

// Each test program takes a part of them.
#![allow(dead_code)]

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicU16, Ordering};

/// Where the first range begins, above the port timber serves on.
const FIRST: u16 = 20_000;

/// How many ports each range holds.
const EACH: u16 = 1_500;

/// Below the ranges every host hands a listener on port 0 or a
/// connection's own end from: 32768 on Linux, 49152 on macOS.
const END: u16 = 32_768;

/// Who takes ports, each from the range of its place in this list.
#[derive(Clone, Copy)]
pub enum Ports {
    /// The serving process of `end_to_end/serve.rs`.
    Serve,
    /// The serving process of `end_to_end/cargo_served.rs`.
    CargoServed,
    /// The serving process of `end_to_end/npm_served.rs`.
    NpmServed,
    /// The serving process of `end_to_end/status_across_machines.rs`.
    StatusAcrossMachines,
    /// The serving process of `end_to_end/adapter.rs`.
    Adapter,
    /// The registries of `end_to_end/registry`.
    Registry,
    /// The attic server of `end_to_end/nix_cache.rs`.
    NixCache,
    /// [`unanswered`].
    Unanswered,
}

/// How many takers there are.
const TAKERS: usize = Ports::Unanswered as usize + 1;

// The last range ends below the ports a host hands out.
const _: () = assert!(FIRST as usize + TAKERS * EACH as usize <= END as usize);

impl Ports {
    /// The taker's next port, one that this process has not given yet, and
    /// apart from the ones that a process started near it gives.
    pub fn next(self) -> u16 {
        static NEXT: [AtomicU16; TAKERS] = [const { AtomicU16::new(0) }; TAKERS];
        let given = NEXT[self as usize].fetch_add(1, Ordering::Relaxed);
        assert!(given < EACH, "the taker's range ran out of ports");
        let start = std::process::id() % u32::from(EACH) * 131;
        let at = (start + u32::from(given)) % u32::from(EACH);
        FIRST + self as u16 * EACH + at as u16
    }

    /// The loopback address at [`Ports::next`]. Nothing binds it to see it
    /// free: a git a test runs at that moment could inherit the socket and
    /// hold the port after it is let go.
    pub fn address(self) -> SocketAddr {
        SocketAddr::from((Ipv4Addr::LOCALHOST, self.next()))
    }
}

/// A port nothing listens on, and that no test starts a server on, so
/// nothing takes it once chosen. The check binds it without listening, so
/// no asking is ever answered there, even while it is checked.
pub fn unanswered() -> u16 {
    loop {
        let port = Ports::Unanswered.next();
        let free = tokio::net::TcpSocket::new_v4()
            .and_then(|socket| socket.bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port))));
        if free.is_ok() {
            return port;
        }
    }
}
