//! Hosts served in the test's own process, for the registry store's unit
//! tests: a unit test opens no socket and connects to none
//! (logic-is-tested-as-units-and-few-tests-run-the-binary), so in them
//! the client's every connection is made here. A host a test serves is
//! `127.0.0.1` at a port no socket holds, and is handed each request
//! whole as it came off the wire, or a name of the test's own at such a
//! port, over `http` or over `https` with no TLS made, its answer read
//! back as a server's off the wire; a connection it closes without an answer reads as one
//! the far side closed. A host no test serves refuses the connection,
//! in the operating system's words, as a port nothing listens on does,
//! and no name is ever looked up.

use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicU16, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{
    Buffers, ConnectionDetails, Connector, LazyBuffers, NextTimeout, Transport,
};

/// One request a served host was handed: the number of the connection
/// it came on, from 1, its number on that connection, from 0, its head as
/// it was sent, the request line and every header line, each ending in
/// CRLF, and its body.
pub(crate) struct Request {
    pub connection: usize,
    pub at: usize,
    pub head: String,
    pub body: Vec<u8>,
}

impl Request {
    /// The request line: method, path with query, and version.
    pub(crate) fn line(&self) -> &str {
        self.head.lines().next().unwrap_or_default()
    }

    /// The method.
    pub(crate) fn method(&self) -> &str {
        self.line().split(' ').next().unwrap_or_default()
    }

    /// The path, with its query.
    pub(crate) fn path(&self) -> &str {
        self.line().split(' ').nth(1).unwrap_or_default()
    }

    /// Every header, its name lowercased and its value trimmed.
    pub(crate) fn headers(&self) -> Vec<(String, String)> {
        self.head
            .lines()
            .skip(1)
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.trim().to_lowercase(), value.trim().to_string()))
            .collect()
    }
}

/// What a served host makes of a request: the bytes it answers on the
/// wire, or none where it closes the connection without an answer.
type Answer = Arc<dyn Fn(&Request) -> Option<Vec<u8>> + Send + Sync>;

/// A served host: its answer, and how many connections it was asked.
#[derive(Clone)]
struct Host {
    /// Its scheme and its name, `<scheme>://<name>`.
    origin: &'static str,
    answer: Answer,
    connections: Arc<AtomicUsize>,
    /// For a host that answers nothing, how long each read of it was to
    /// wait, which ends at once as if that time were over.
    hangs: Option<Waits>,
}

/// How long each read of a host that hangs was to wait.
type Waits = Arc<Mutex<Vec<std::time::Duration>>>;

/// Every host served in this process, by its port.
static HOSTS: Mutex<BTreeMap<u16, Host>> = Mutex::new(BTreeMap::new());

/// Where a host is served that is given no name.
const LOOPBACK: &str = "http://127.0.0.1";

/// The port the next host is given: none of them is a socket's, and no
/// two hosts share one.
static NEXT: AtomicU16 = AtomicU16::new(10_000);

/// A port at `127.0.0.1` no host is served at.
fn port() -> u16 {
    let port = NEXT.fetch_add(1, Ordering::Relaxed);
    assert!(port != 0, "the served hosts ran out of ports");
    port
}

/// A host served at `127.0.0.1` until the process ends, answering each
/// request with what `answer` makes of it; answers its port.
pub(crate) fn serve(answer: impl Fn(&Request) -> Option<Vec<u8>> + Send + Sync + 'static) -> u16 {
    serve_at(LOOPBACK, answer)
}

/// A host served as [`serve`] serves one, at `origin`, `<scheme>://<name>`;
/// answers its port.
pub(crate) fn serve_at(
    origin: &'static str,
    answer: impl Fn(&Request) -> Option<Vec<u8>> + Send + Sync + 'static,
) -> u16 {
    serve_as(Host {
        origin,
        answer: Arc::new(answer),
        connections: Arc::new(AtomicUsize::new(0)),
        hangs: None,
    })
}

/// A host served as [`serve`] serves one, which takes each request and never
/// answers it; answers its port and how long each read was to wait.
pub(crate) fn hanging() -> (u16, Waits) {
    let waits = Waits::default();
    let port = serve_as(Host {
        origin: LOOPBACK,
        answer: Arc::new(|_| None),
        connections: Arc::new(AtomicUsize::new(0)),
        hangs: Some(waits.clone()),
    });
    (port, waits)
}

fn serve_as(host: Host) -> u16 {
    let port = port();
    let mut hosts = HOSTS.lock().unwrap_or_else(|e| e.into_inner());
    hosts.insert(port, host);
    port
}

/// A port at `127.0.0.1` no host is served at, where every connection is
/// refused.
pub(crate) fn unanswered() -> u16 {
    port()
}

/// The host `uri` names, where it is one served here.
fn served(uri: &Uri) -> Option<Host> {
    let authority = uri.authority()?;
    let origin = format!("{}://{}", uri.scheme_str()?, authority.host());
    let hosts = HOSTS.lock().unwrap_or_else(|e| e.into_inner());
    let host = hosts.get(&authority.port_u16()?)?;
    host.origin
        .eq_ignore_ascii_case(&origin)
        .then(|| host.clone())
}

/// The connector of a unit test's client: a connection to a host served
/// here, every other refused.
#[derive(Debug)]
pub(crate) struct Served;

impl Connector for Served {
    type Out = Wire;

    fn connect(
        &self,
        details: &ConnectionDetails,
        _: Option<()>,
    ) -> Result<Option<Wire>, ureq::Error> {
        let Some(host) = served(details.uri) else {
            return Err(ureq::Error::Io(io::Error::from_raw_os_error(
                libc::ECONNREFUSED,
            )));
        };
        let connection = host.connections.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(Some(Wire {
            buffers: LazyBuffers::new(
                details.config.input_buffer_size(),
                details.config.output_buffer_size(),
            ),
            host,
            connection,
            at: 0,
            sent: Vec::new(),
            answer: Vec::new(),
            closed: false,
        }))
    }
}

/// The resolver of a unit test's client, which looks no name up: every
/// host is reached through [`Served`], which reads the URI alone.
#[derive(Debug)]
pub(crate) struct Unresolved;

impl Resolver for Unresolved {
    fn resolve(
        &self,
        uri: &Uri,
        _: &Config,
        _: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let port = uri.authority().and_then(|a| a.port_u16()).unwrap_or(80);
        let mut addrs = self.empty();
        addrs.push(SocketAddr::from((Ipv4Addr::LOCALHOST, port)));
        Ok(addrs)
    }
}

/// One connection to a served host: what the client sent and the host
/// has not yet been handed, and what the host answered and the client
/// has not yet read.
pub(crate) struct Wire {
    buffers: LazyBuffers,
    host: Host,
    connection: usize,
    at: usize,
    sent: Vec<u8>,
    answer: Vec<u8>,
    closed: bool,
}

impl fmt::Debug for Wire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Wire")
            .field("connection", &self.connection)
            .field("at", &self.at)
            .field("closed", &self.closed)
            .finish()
    }
}

impl Wire {
    /// The first whole request in what was sent, taken from it: its head
    /// and its body, as long as its `content-length` says.
    fn request(&mut self) -> Option<(String, Vec<u8>)> {
        let end = self.sent.windows(4).position(|w| w == b"\r\n\r\n")?;
        let head = String::from_utf8_lossy(&self.sent[..end + 2]).into_owned();
        let length: usize = head
            .lines()
            .skip(1)
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
            .and_then(|(_, value)| value.trim().parse().ok())
            .unwrap_or(0);
        let body = end + 4;
        if self.sent.len() < body + length {
            return None;
        }
        let rest = self.sent.split_off(body + length);
        let body = self.sent[body..].to_vec();
        self.sent = rest;
        Some((head, body))
    }
}

impl Transport for Wire {
    fn buffers(&mut self) -> &mut dyn Buffers {
        &mut self.buffers
    }

    fn transmit_output(&mut self, amount: usize, _: NextTimeout) -> Result<(), ureq::Error> {
        if self.closed {
            return Err(ureq::Error::Io(io::Error::from(io::ErrorKind::BrokenPipe)));
        }
        let output = &self.buffers.output()[..amount];
        self.sent.extend_from_slice(output);
        Ok(())
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
        if let Some(waits) = &self.host.hangs {
            assert!(
                !timeout.after.is_not_happening(),
                "a read with no limit waits on a host that hangs"
            );
            waits.lock().unwrap().push(*timeout.after);
            return Err(ureq::Error::Timeout(timeout.reason));
        }
        if self.answer.is_empty() && !self.closed {
            if let Some((head, body)) = self.request() {
                let request = Request {
                    connection: self.connection,
                    at: self.at,
                    head,
                    body,
                };
                self.at += 1;
                match (self.host.answer)(&request) {
                    Some(answer) => self.answer = answer,
                    None => self.closed = true,
                }
            }
        }
        let input = self.buffers.input_append_buf();
        let amount = input.len().min(self.answer.len());
        input[..amount].copy_from_slice(&self.answer[..amount]);
        self.buffers.input_appended(amount);
        self.answer.drain(..amount);
        Ok(amount > 0)
    }

    fn is_open(&mut self) -> bool {
        !self.closed
    }

    fn is_tls(&self) -> bool {
        self.host.origin.starts_with("https://")
    }
}
