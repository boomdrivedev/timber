//! `timber serve`: the host's one serving process
//! (one-serving-process-answers-a-host). It answers HTTP at the core's
//! address, which no setting, flag or variable moves, for as long as it
//! holds the host's serving lock, and ends when nothing has asked it for
//! ten minutes; a second that finds the lock held says where the first
//! answers and ends. One that a service manager started, `timber serve
//! --managed`, stays up while nothing asks it, and takes the place of one
//! that a command started (the-service-manager-starts-each-resident).
//!
//! A computer has one such address and can have a process for each of its
//! users. One that finds the address taken stays up, leads its stores and
//! answers its own commands on its socket, says who holds the address in its
//! `hello`, and takes the address once it is free, never from what listens
//! there.
//!
//! Each request is answered anew from the one core and written nothing for
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
//! every-surface-renders-the-one-cores-answer): `/serving.json` names the
//! process, `/<owner>/<name>/status.json` is the status answer in the
//! checkout that last named the repository, as `timber status --json`
//! prints it there, and `/<owner>/<name>/status` its page; `/status.json`
//! is every repository the host's file names, one row each made by the
//! core from its status answer, and `/` their page. No row is kept between
//! requests and no timer renders one. Under `/<owner>/<name>/<ecosystem>/`
//! it answers that checkout's served layout of the ecosystem: the request
//! is handed, with the base it was asked at, the address the process is
//! bound at with that prefix, to the projection the checkout binds for the
//! ecosystem, which answers it in its client's own protocol, a version the
//! layout lacks rendered into it by the core on the request, and the
//! response is answered as given, bytes and all
//! (sync-renders-each-ecosystems-own-layout-under-the-policy,
//! one-serving-process-answers-a-host). The process holds no layout of its
//! own. What the host's ledger of keys tells a person and that refuses nothing
//! is on the page that they opened. A layout has no place for it, and a
//! `status.json` is asked again every few seconds by the herdr pane, which
//! shows no such words, so there it waits for the next answer that gives it
//! ([`telling`]). Its working directory is the state directory, never a checkout.

use std::fs::Permissions;
use std::io::{self, BufRead as _, BufReader, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use clap::Args;
use serde::Serialize;
use timber_core::{
    answer_json, miss, place, row, Layouts, MissAsk, Overview, Repositories, RepositoryName,
    SERVING_HOST, SERVING_PORT,
};
use timber_seams::{
    no_serving, Branch, Ecosystem, Layout, Pinned, Request, Seam, SeamError, SeamResult, Source,
};
use tokio::net::TcpSocket;

use crate::bindings::For;
use crate::commands::now;
use crate::commands::status::overview_in;
use crate::{render, Binding};

pub mod drive_store;
pub mod host;
pub mod lock;
pub mod page;
pub mod resident;
#[cfg(test)]
mod serving_process;
#[cfg(test)]
mod tests;
pub mod versions;

use crate::profiles::domain::telling;
use crate::profiles::drive_store::drive::job::TIMBER_CLOUD;
use crate::profiles::drive_store::drive::open::Accounts;
use crate::profiles::drive_store::drive::protocol::{Holder, SOCKET};
use crate::profiles::drive_store::drive::reach;
use drive_store::Leading;
use host::{Host, Serving};
use lock::Took;
use resident::Resident;
use weir_resident::run::Why;

/// How long the process waits with nothing asked before it ends.
pub const IDLE: Duration = Duration::from_secs(600);

/// How often the process looks for a connection while none waits.
const POLL: Duration = Duration::from_millis(25);

/// How often the process tries for an address that another holds.
const TRY: Duration = Duration::from_secs(1);

/// How long the process, as it ends, waits for the asks and the requests in
/// progress. A service manager may kill it 20 seconds after it asks it to
/// stop, and the stores shut after this.
const ENDING: Duration = Duration::from_secs(10);

/// How many connections wait at the address to be taken, as the standard
/// library's listener has it.
const BACKLOG: u32 = 128;

/// The most of a request's head the process reads.
const HEAD: u64 = 64 * 1024;

/// `timber serve` takes no argument that moves its address
/// (one-serving-process-answers-a-host).
#[derive(Debug, Args)]
pub struct ServeArgs {
    /// The host's service manager started this process and starts it again
    /// each time it ends. It then stays up while nothing asks it.
    #[arg(long)]
    pub managed: bool,
}

/// The core's address, where the host's one process answers.
pub fn address() -> SocketAddr {
    let ip: IpAddr = SERVING_HOST
        .parse()
        .expect("the core's address is an address");
    SocketAddr::new(ip, SERVING_PORT)
}

/// How a serving process ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Served {
    /// Nothing asked it for the idle time.
    Idle,
    /// An asker or a signal had it end.
    Ended(Why),
    /// Another process holds the host's serving lock and answers. It
    /// `cannot_end` where it is of a timber that knows no ask to end.
    Held { cannot_end: bool },
}

/// The host's process at the core's address, over the host the
/// installation places; exits 0 once it ends or where another answers, and
/// with the answer's code where it cannot serve. It reads its version before
/// anything else, since an installer may replace the file while it runs.
pub fn run(args: &ServeArgs, out: &mut dyn Write) -> i32 {
    let started = Started::by(args, |setting| std::env::var(setting).ok());
    let host = Host::of_environment();
    let answer = host
        .as_ref()
        .map_err(SeamError::clone)
        .and_then(|host| serve_on(address(), host, IDLE, &started));
    match answer {
        Ok(Served::Idle | Served::Ended(_)) => render::OK,
        Ok(Served::Held { cannot_end }) => {
            let warning = host
                .ok()
                .and_then(|host| host::address_warning(&host.state));
            let _ = match warning {
                Some(warning) => writeln!(out, "the host's timber serve runs. {warning}"),
                None => writeln!(
                    out,
                    "the host's timber serve answers at http://{}",
                    address()
                ),
            };
            if cannot_end {
                let _ = writeln!(out, "{}", reach::cannot_end());
            }
            render::OK
        }
        Err(not) => {
            let _ = render::not(out, "", &not);
            render::code(&not)
        }
    }
}

fn serving(address: SocketAddr) -> Source {
    Source::new(Seam::Host, format!("serve at http://{address}"))
}

/// How the serving process was started.
#[derive(Clone, Default)]
pub struct Started {
    /// The version of timber that runs, empty for none.
    pub version: String,
    /// Whether the host's service manager started it, and starts it again
    /// each time it ends (the-service-manager-starts-each-resident).
    pub managed: bool,
    /// Whether SIGTERM and SIGINT end it with a line. The command does so
    /// alone, since a program that serves on a thread keeps its signals.
    pub signals: bool,
    /// The accounts whose drives sync, in place of the host's: a test's own,
    /// which reach no credential store.
    pub accounts: Option<Accounts>,
    /// `TIMBER_CLOUD`'s value, whose origin is the one the host's registry
    /// statements are signed for.
    pub cloud: Option<String>,
}

impl Started {
    /// The start of `timber serve` with `args`, its cloud
    /// [`TIMBER_CLOUD`]'s value as `setting` gives it.
    fn by(args: &ServeArgs, setting: impl Fn(&str) -> Option<String>) -> Started {
        Started {
            version: crate::version::word(),
            managed: args.managed,
            signals: true,
            accounts: None,
            cloud: setting(TIMBER_CLOUD),
        }
    }
}

/// The serving process at `address` over `host`, each checkout bound as
/// the host binds it ([`Host::bind_for`]), leading timber's store of each
/// drive a command asks of it on `drive-store.sock` in the host's state folder
/// ([`drive_store::Leading`]). One that no service manager started ends
/// once nothing has asked for `idle`, no event of a store it leads waits to
/// sync, and no checkout the host's file names holds a rendered layout its
/// projection serves ([`host::serves_a_layout`]); while one does, the idle
/// time starts again, since the ecosystem's client cannot start the process
/// (one-serving-process-answers-a-host). Any ends as an asker has it end, or
/// for an error, which the last line of its log names
/// ([`resident::Resident`]). It takes the host's serving lock before it
/// binds the address ([`lock::take`]), and answers [`Served::Held`] where
/// another keeps it. It serves without an address that another holds, which
/// it takes once that is free ([`Listening`]); one that cannot be bound for
/// any other reason is unreadable naming it with the system's words
/// (absent-refused-and-unreadable-are-three-answers).
/// The lock is let go as it returns.
pub fn serve_on(
    address: SocketAddr,
    host: &Host,
    idle: Duration,
    started: &Started,
) -> SeamResult<Served> {
    let bound = host.clone();
    serve_with(
        address,
        host,
        idle,
        started,
        Arc::new(move |checkout: &Path, command| bound.bind_for(checkout, command)),
    )
}

/// How the process binds a checkout on any of its threads.
pub type Binder = Arc<dyn Fn(&Path, For) -> SeamResult<Binding> + Send + Sync>;

/// [`serve_on`] with each checkout bound by `bind`, for its requests and
/// for whether a layout is served: a test binds over fakes. A question on
/// `drive-store.sock` names a drive, so its checkouts are bound as `host`
/// binds one for a drive ([`Host::bind_of`]).
///
/// Its end, in this order: it takes no other connection; it answers what is
/// in progress, up to [`ENDING`], and closes each connection; it writes why
/// it ends, before the stores shut, so a service manager that loses patience
/// still leaves the line; and it shuts the stores and lets the lock go.
pub fn serve_with(
    address: SocketAddr,
    host: &Host,
    idle: Duration,
    started: &Started,
    bind: Binder,
) -> SeamResult<Served> {
    let wait = match started.managed {
        true => lock::MANAGED,
        false => lock::MOMENT,
    };
    let (lock, waiting) = match lock::take(&host.state, &started.version, started.managed, wait)? {
        Took::Taken { lock, waiting } => (lock, waiting),
        Took::Held { cannot_end } => return Ok(Served::Held { cannot_end }),
    };
    let resident = Arc::new(Resident::start(
        &host.state,
        &started.version,
        started.managed,
    )?);
    let ended = |not: SeamError| {
        resident.ending().set(Why::Error(not.to_string()));
        resident.end();
        not
    };
    let leading = leading(host, &resident, started).map_err(ended)?;
    let failed = match Listening::on(address, host) {
        Ok(mut listening) => {
            lead_waiting(&leading, waiting);
            let failed = listening.serve(host, idle, &leading, &bind).err();
            if let Some(not) = &failed {
                resident.ending().set(Why::Error(not.to_string()));
            }
            // Its socket is removed first, so what answers next on it is the
            // next process.
            drop(listening);
            leading.end_connections(Instant::now() + ENDING);
            failed
        }
        Err(not) => {
            resident.ending().set(Why::Error(not.to_string()));
            Some(not)
        }
    };
    let why = resident.ending().why();
    resident.end();
    leading.shut();
    drop(lock);
    match (failed, why) {
        (Some(not), _) => Err(not),
        (None, Some(Why::Idle(_)) | None) => Ok(Served::Idle),
        (None, Some(why)) => Ok(Served::Ended(why)),
    }
}

/// The lead of `host`'s stores by `resident`, which SIGTERM and SIGINT end
/// where `started` says so.
fn leading(host: &Host, resident: &Arc<Resident>, started: &Started) -> SeamResult<Arc<Leading>> {
    let unled = |e: io::Error| {
        SeamError::unreadable(
            &Source::host(&host.state),
            "the lead of timber's stores",
            Some(e.to_string()),
        )
    };
    let hosts = || host.accounts().map(|folder| Accounts::at(&folder));
    let accounts = started.accounts.clone().or_else(hosts);
    let leading = Leading::by(&host.state, accounts, Arc::clone(resident))
        .map_err(unled)?
        .at_cloud(started.cloud.as_deref());
    if started.signals {
        leading.end_on_signals().map_err(unled)?;
    }
    Ok(Arc::new(leading))
}

/// The stores of the drives `waiting` led from a thread, so the events that
/// a process that ended left there go with no ask of a command.
fn lead_waiting(leading: &Arc<Leading>, waiting: Vec<String>) {
    if waiting.is_empty() {
        return;
    }
    let leading = Arc::clone(leading);
    thread::spawn(move || {
        for drive in waiting {
            if let Err(not) = leading.lead(&drive) {
                eprintln!("timber serve: the store of the drive {drive} is not led: {not}");
            }
        }
    });
}

/// `address` listened on, or who holds it. The first bind fails where any
/// socket has the address or every address of its port, so no other program
/// loses it: macOS lets a bind that reuses an address, as the standard
/// library's does, take the one address from a listener on all of them. It
/// fails too while a connection of a process before is still closing, so
/// where nothing listens there an address is reused.
fn bound(address: SocketAddr) -> io::Result<Result<TcpListener, Holder>> {
    let free = |bound: io::Result<TcpListener>| match bound {
        Ok(listener) => Ok(Some(listener)),
        Err(e) if e.kind() == io::ErrorKind::AddrInUse => Ok(None),
        Err(e) => Err(e),
    };
    if let Some(listener) = free(bound_alone(address))? {
        return Ok(Ok(listener));
    }
    if let Some(holder) = host::holder(address) {
        return Ok(Err(holder));
    }
    Ok(free(TcpListener::bind(address))?.ok_or(Holder::Program))
}

/// What a bind gave, whose listener's accept waits for nothing.
fn unblocked(bound: Result<TcpListener, Holder>) -> io::Result<Result<TcpListener, Holder>> {
    if let Ok(listener) = &bound {
        listener.set_nonblocking(true)?;
    }
    Ok(bound)
}

/// [`bound`] tried again where `holder` had `address`. What listens there is
/// asked nothing, since a connection starts the idle time of a timber again.
/// A timber listens on the one address, so once a bind that reuses it goes
/// through, that timber has ended and only its last connections still close:
/// then [`bound`] looks at what listens there now.
fn bound_after(address: SocketAddr, holder: Holder) -> io::Result<Result<TcpListener, Holder>> {
    match bound_alone(address) {
        Ok(listener) => Ok(Ok(listener)),
        Err(_) if holder == Holder::Timber && socket(address, true).is_ok() => bound(address),
        Err(_) => Ok(Err(holder)),
    }
}

/// `address` listened on by a bind that reuses none.
fn bound_alone(address: SocketAddr) -> io::Result<TcpListener> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()?;
    let _on = runtime.enter();
    socket(address, false)?.listen(BACKLOG)?.into_std()
}

/// A socket bound to `address`, which listens to nothing yet.
fn socket(address: SocketAddr, reuses: bool) -> io::Result<TcpSocket> {
    let socket = match address {
        SocketAddr::V4(_) => TcpSocket::new_v4()?,
        SocketAddr::V6(_) => TcpSocket::new_v6()?,
    };
    socket.set_reuseaddr(reuses)?;
    socket.bind(address)?;
    Ok(socket)
}

/// The process's address, where no other holds it, and its stores' socket,
/// listened on until it is dropped, which removes the socket and then closes
/// both.
struct Listening {
    address: SocketAddr,
    /// The listener at the address, or who holds the address.
    listener: Result<TcpListener, Holder>,
    /// When the address was last tried for.
    tried: Instant,
    socket: PathBuf,
    drive_stores: UnixListener,
}

impl Drop for Listening {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.socket);
    }
}

/// What an accept gives: a connection, none while none waits, or the
/// listener's failure.
fn accepted<T>(accept: io::Result<T>) -> io::Result<Option<T>> {
    match accept {
        Ok(accepted) => Ok(Some(accepted)),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
            ) =>
        {
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

impl Listening {
    /// `address` and `host`'s socket bound, the socket made again over one
    /// that a process before left: the lock is this process's, so no other
    /// answers on it. The socket and its folder are this user's alone,
    /// whatever the process's umask, and a connection that came before its
    /// mode was set is told by its user ([`Leading::serve`]).
    fn on(address: SocketAddr, host: &Host) -> SeamResult<Listening> {
        let listener = bound(address)
            .and_then(unblocked)
            .map_err(|e| unbound(address, &e))?;
        host::private(&host.state)?;
        let socket = host.state.join(SOCKET);
        let _ = std::fs::remove_file(&socket);
        let drive_stores = UnixListener::bind(&socket)
            .and_then(|listener| {
                std::fs::set_permissions(&socket, Permissions::from_mode(0o600))?;
                listener.set_nonblocking(true).map(|()| listener)
            })
            .map_err(|e| unsocketed(&socket, &e))?;
        Ok(Listening {
            address,
            listener,
            tried: Instant::now(),
            socket,
            drive_stores,
        })
    }

    /// The next connection at the address, none while none waits or while
    /// another holds the address, which is tried for each [`TRY`]
    /// ([`bound_after`]).
    fn client(&mut self, resident: &Resident) -> io::Result<Option<TcpStream>> {
        let holder = match &self.listener {
            Ok(listener) => return Ok(accepted(listener.accept())?.map(|(stream, _)| stream)),
            Err(holder) => *holder,
        };
        if self.tried.elapsed() < TRY {
            return Ok(None);
        }
        self.tried = Instant::now();
        // A try that fails for another reason is made again too.
        self.listener = bound_after(self.address, holder)
            .and_then(unblocked)
            .unwrap_or(Err(holder));
        resident.set_address_taken(self.listener.as_ref().err().copied());
        if self.listener.is_ok() {
            eprintln!("timber serve: it answers at http://{} now", self.address);
        }
        Ok(None)
    }

    /// Each connection served on a thread of its own, until the process
    /// ends.
    fn serve(
        &mut self,
        host: &Host,
        idle: Duration,
        leading: &Arc<Leading>,
        bind: &Binder,
    ) -> SeamResult<()> {
        let resident = leading.resident();
        let ending = resident.ending();
        if let Err(holder) = self.listener {
            resident.set_address_taken(Some(holder));
            let words = host::taken_words(self.address, holder);
            eprintln!("timber serve: {words}");
        }
        while !ending.is_set() {
            let asker = accepted(self.drive_stores.accept());
            if let Some((stream, _)) = asker.map_err(|e| unsocketed(&self.socket, &e))? {
                let _ = stream.set_nonblocking(false);
                if let Ok(connection) = leading.connection(stream) {
                    let host = host.clone();
                    thread::spawn(move || {
                        let _ = connection.serve(&host);
                    });
                }
                continue;
            }
            let client = self.client(resident);
            if let Some(stream) = client.map_err(|e| unbound(self.address, &e))? {
                let (address, host, bind) = (self.address, host.clone(), Arc::clone(bind));
                let resident = Arc::clone(resident);
                thread::spawn(move || {
                    if let Some(_begun) = resident.ending().begin() {
                        connection(stream, address, &host, &*bind);
                    }
                });
                continue;
            }
            if !resident.managed() && ending.idle(idle) {
                if host::serves_a_layout(host, &**bind) || leading.waiting() {
                    ending.stay();
                } else {
                    ending.set_idle(idle);
                }
                continue;
            }
            thread::sleep(POLL);
        }
        Ok(())
    }
}

fn unbound(address: SocketAddr, e: &io::Error) -> SeamError {
    SeamError::unreadable(
        &serving(address),
        format!("the address http://{address}"),
        Some(e.to_string()),
    )
}

fn unsocketed(socket: &Path, e: &io::Error) -> SeamError {
    SeamError::unreadable(
        &Source::host(socket),
        socket.display().to_string(),
        Some(e.to_string()),
    )
}

/// One request on `stream`, asked of the process bound at `address`,
/// answered and the connection closed.
fn connection(stream: TcpStream, address: SocketAddr, host: &Host, bind: Bind<'_>) {
    let mut stream = stream;
    let _ = match request(&stream) {
        Ok((method, target)) if method == "HEAD" => {
            respond_with(address, host, bind, &method, &target).write_head(&mut stream)
        }
        Ok((method, target)) => {
            respond_with(address, host, bind, &method, &target).write(&mut stream)
        }
        Err(said) => {
            Response::text(400, format!("a request it cannot read: {said}\n")).write(&mut stream)
        }
    };
}

/// The method and target of the request on `stream`, its head read to
/// the blank line; requests carry no body.
fn request(stream: &TcpStream) -> Result<(String, String), String> {
    stream.set_nonblocking(false).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(io::Read::take(stream, HEAD));
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    let mut parts = line.split_whitespace();
    let (Some(method), Some(target), Some(_)) = (parts.next(), parts.next(), parts.next()) else {
        return Err(format!("{:?} is no request line", line.trim_end()));
    };
    let (method, target) = (method.to_string(), target.to_string());
    loop {
        let mut header = String::new();
        let read = reader.read_line(&mut header).map_err(|e| e.to_string())?;
        if read == 0 || header == "\r\n" || header == "\n" {
            return Ok((method, target));
        }
    }
}

/// What the process answers a request with: its status, the type of its
/// body, and the body's bytes, a projection's as it answered them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
}

impl Response {
    fn text(status: u16, body: String) -> Response {
        Response {
            status,
            content_type: "text/plain; charset=utf-8".into(),
            body: body.into_bytes(),
        }
    }

    fn json<T: Serialize>(status: u16, value: &T) -> Response {
        let mut body = serde_json::to_string_pretty(value).expect("an answer is plain data");
        body.push('\n');
        Response {
            status,
            content_type: "application/json".into(),
            body: body.into_bytes(),
        }
    }

    fn html(status: u16, body: String) -> Response {
        Response {
            status,
            content_type: "text/html; charset=utf-8".into(),
            body: body.into_bytes(),
        }
    }

    fn reason(&self) -> &'static str {
        match self.status {
            200 => "OK",
            400 => "Bad Request",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            502 => "Bad Gateway",
            _ => "Internal Server Error",
        }
    }

    /// The response as HTTP/1.1, its `Content-Length` its body's length
    /// in bytes, the connection closed after it.
    pub fn write(&self, out: &mut dyn Write) -> io::Result<()> {
        self.head(out)?;
        out.write_all(&self.body)?;
        out.flush()
    }

    /// The response to a `HEAD`: its head alone, its `Content-Length` the
    /// length of the body it leaves out.
    pub fn write_head(&self, out: &mut dyn Write) -> io::Result<()> {
        self.head(out)?;
        out.flush()
    }

    fn head(&self, out: &mut dyn Write) -> io::Result<()> {
        write!(
            out,
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            self.status,
            self.reason(),
            self.content_type,
            self.body.len(),
        )
    }
}

/// The status a page or its JSON is served with: 200 for an answer,
/// 404 for an absence, 500 for anything else.
fn status_of<T>(answer: &SeamResult<T>) -> u16 {
    match answer {
        Ok(_) => 200,
        Err(SeamError::Absent(_)) => 404,
        Err(_) => 500,
    }
}

/// How the process binds a checkout for a command: as the host binds it,
/// or, in a test, over fakes.
pub type Bind<'a> = &'a dyn Fn(&Path, For) -> SeamResult<Binding>;

/// `method` of `target` asked of `host`'s process at the core's address,
/// each checkout bound as `host` binds it.
pub fn respond(host: &Host, method: &str, target: &str) -> Response {
    respond_with(
        address(),
        host,
        &|checkout, command| host.bind_for(checkout, command),
        method,
        target,
    )
}

/// `method` of `target` asked of `host`'s process bound at `address`,
/// each checkout bound by `bind`, status's binding for its routes and
/// sync's for a served layout: the status routes, `GET` alone, and the
/// served layout's, whose method its projection answers.
pub fn respond_with(
    address: SocketAddr,
    host: &Host,
    bind: Bind<'_>,
    method: &str,
    target: &str,
) -> Response {
    let path = target.split_once('?').map_or(target, |(path, _)| path);
    if let Some((repository, ecosystem, rest)) = served_layout(path) {
        return telling::with_no_words(|| {
            layout(address, host, bind, &repository, &ecosystem, method, rest)
        });
    }
    if method != "GET" {
        return Response::text(405, format!("{method} is not answered; only GET is\n"));
    }
    if path == "/serving.json" {
        return Response::json(200, &Serving::ours());
    }
    if path == "/status.json" {
        let answer = telling::with_no_words(|| repositories(host, bind));
        return Response::json(status_of(&answer), &answer_json(&answer));
    }
    if path == "/" {
        let (answer, words) = telling::with_words(|| repositories(host, bind));
        return Response::html(status_of(&answer), page::root(&answer, &words));
    }
    let parts: Vec<&str> = path.strip_prefix('/').unwrap_or(path).split('/').collect();
    match parts[..] {
        [owner, name, last] if !owner.is_empty() && !name.is_empty() => {
            let repository = RepositoryName {
                owner: owner.to_string(),
                name: name.to_string(),
            };
            match last {
                "status.json" => {
                    let (answer, drive) =
                        telling::with_no_words(|| overview_of(host, bind, &repository));
                    Response::json(
                        status_of(&answer),
                        &crate::commands::status::document(&answer, drive.as_ref()),
                    )
                }
                "status" => {
                    let ((answer, drive), words) =
                        telling::with_words(|| overview_of(host, bind, &repository));
                    Response::html(
                        status_of(&answer),
                        page::repository(&repository, &answer, drive.as_ref(), &words),
                    )
                }
                _ => not_found(path),
            }
        }
        _ => not_found(path),
    }
}

/// The repository, ecosystem and the rest of `path` where it names a
/// served layout: `/<owner>/<name>/<ecosystem>/<rest>`, or exactly
/// `/<owner>/<name>/<ecosystem>` with `rest` empty, `<ecosystem>` any
/// name but the status routes' own three-part paths.
fn served_layout(path: &str) -> Option<(RepositoryName, Ecosystem, &str)> {
    let parts: Vec<&str> = path.strip_prefix('/')?.splitn(4, '/').collect();
    let (owner, name, ecosystem, rest) = match parts[..] {
        [_, _, "status" | "status.json"] => return None,
        [owner, name, ecosystem] => (owner, name, ecosystem, ""),
        [owner, name, ecosystem, rest] => (owner, name, ecosystem, rest),
        _ => return None,
    };
    if owner.is_empty() || name.is_empty() || ecosystem.is_empty() {
        return None;
    }
    let repository = RepositoryName {
        owner: owner.to_string(),
        name: name.to_string(),
    };
    Some((repository, Ecosystem::new(ecosystem), rest))
}

/// `method` of `rest` below the served layout of `ecosystem` in the
/// checkout that last named `repository`, bound for sync: handed to the
/// projection bound for the ecosystem with the base it was asked at,
/// `http://<address>/<owner>/<name>/<ecosystem>`, `address` the one the
/// process is bound at, which on a host is the core's, since nothing else
/// binds it (one-serving-process-answers-a-host), and in a test the test's
/// own (sync-renders-each-ecosystems-own-layout-under-the-policy). The
/// projection answers the method as its client's protocol does, and its
/// response is answered as given. A version the layout lacks is rendered
/// into it by the core on the request, under the policy a sync with no
/// argument would use there. A repository none named is its absent answer
/// and a checkout that cannot be bound its binding's, each in text; an
/// ecosystem the checkout binds no projection for, or whose projection
/// serves none, `404` naming it.
fn layout(
    address: SocketAddr,
    host: &Host,
    bind: Bind<'_>,
    repository: &RepositoryName,
    ecosystem: &Ecosystem,
    method: &str,
    rest: &str,
) -> Response {
    let words =
        |not: SeamError| Response::text(status_of(&Err::<(), _>(not.clone())), format!("{not}\n"));
    let checkout = match host::checkout_of(host, repository) {
        Ok(checkout) => checkout,
        // A package manager of another home on this computer asks here too.
        Err(not @ SeamError::Absent(_)) => {
            return Response::text(
                404,
                format!(
                    "{not}\nWhere you synced it, the timber that answers here is of another user \
                     or home on this computer: run `timber status`.\n"
                ),
            )
        }
        Err(not) => return words(not),
    };
    let binding = match bind(&checkout, For::Sync) {
        Ok(binding) => binding,
        Err(not) => return words(not),
    };
    let serves_none = || {
        Response::text(
            404,
            format!("the checkout of {repository} serves no {ecosystem} layout\n"),
        )
    };
    let Some(projection) = binding.seams.projection(ecosystem) else {
        return serves_none();
    };
    let history = match binding.history(&checkout) {
        Ok(history) => history,
        Err(not) => return words(not),
    };
    let tree = history.workdir().unwrap_or_else(|| checkout.clone());
    let main = Branch::new("main");
    let on_miss = |pin: &Pinned| {
        let ask = MissAsk {
            branch: main.clone(),
            revision: history.base(&main)?,
            ecosystem: ecosystem.clone(),
            tree: tree.clone(),
            pin: pin.clone(),
            trusted: binding.trust.clone(),
            when: now(),
            upstreams: binding.upstreams.clone(),
            fetcher: binding.signer.clone(),
        };
        miss(&binding.seams, &history, &Layouts::at(&history), &ask).map(|_| ())
    };
    let request = Request {
        method: method.to_string(),
        path: rest.to_string(),
        base: format!(
            "http://{address}/{}/{}/{ecosystem}",
            repository.owner, repository.name
        ),
    };
    let at = Layout {
        at: place(&tree, ecosystem).display().to_string(),
    };
    match projection.serve(&at, &request, &on_miss) {
        Ok(response) => Response {
            status: response.status,
            content_type: response.content_type,
            body: response.body,
        },
        Err(not) if not == no_serving(not.source()) => serves_none(),
        Err(not) => words(not),
    }
}

fn not_found(path: &str) -> Response {
    Response::text(404, format!("{path} is not answered here\n"))
}

/// The status answer in the checkout that last named `repository`, as
/// `timber status --json` makes it there, and the drive whose store its
/// binding read, none where no checkout names it or its binding failed
/// (timber-takes-the-named-drive-else-its-repositorys-else-the-default).
fn overview_of(
    host: &Host,
    bind: Bind<'_>,
    repository: &RepositoryName,
) -> (SeamResult<Overview>, Option<weir_resident::store::DriveId>) {
    let checkout = match host::checkout_of(host, repository) {
        Ok(checkout) => checkout,
        Err(not) => return (Err(not), None),
    };
    let binding = bind(&checkout, For::Status);
    let drive = binding.as_ref().ok().map(|b| b.drive.clone());
    (
        overview_in(&binding, &checkout, "main", None, None, None),
        drive,
    )
}

/// Every repository the host's file names, in turn, each row made by the
/// core from its checkout's status answer, or that row's own answer
/// where its checkout is gone or its status cannot be asked; none where
/// the file is not there, and unreadable with the parser's words where
/// it cannot be read.
fn repositories(host: &Host, bind: Bind<'_>) -> SeamResult<Repositories> {
    let asked_at = now();
    let repositories = host::named(host)?
        .into_iter()
        .map(|(repository, checkout)| {
            let checkout = checkout?;
            let overview = overview_in(
                &bind(&checkout, For::Status),
                &checkout,
                "main",
                None,
                None,
                None,
            )?;
            Ok(row(&repository, &overview))
        })
        .collect();
    Ok(Repositories {
        asked_at,
        repositories,
    })
}

#[cfg(test)]
mod listening {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    // Requirement: The process answers its own user alone

    #[test]
    fn the_socket_and_its_folder_are_the_users_own_whatever_the_umask() {
        let state = TempDir::new().unwrap();
        fs::set_permissions(state.path(), Permissions::from_mode(0o755)).unwrap();
        let host = Host::of_state(state.path());
        // SAFETY: it sets the process's mask and never fails; the mask is
        // put back at once, and no other test reads a mode it did not set.
        let before = unsafe { libc::umask(0) };
        let listening = Listening::on("127.0.0.1:0".parse().unwrap(), &host);
        unsafe { libc::umask(before) };
        let listening = listening.unwrap_or_else(|not| panic!("nothing listens: {not}"));
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(state.path()), 0o700);
        assert_eq!(mode(&listening.socket), 0o600);
    }
}
