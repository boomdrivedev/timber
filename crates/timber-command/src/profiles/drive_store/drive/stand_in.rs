//! A stand-in of the serving process on `drive-store.sock`, for the unit
//! tests of what a command and a service manager's start do with the process
//! that answers: its `hello` and what it does with each line are the test's.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use timber_seams::{Seam, SeamError, Source, Why};

use super::protocol::{Answer, SOCKET};
use super::reach::Say;
use crate::commands::serve::lock::Lock;

/// The last line of a process that ends.
const ENDS: &str = r#"{"ends":true}"#;

/// What the stand-in does with a line that an asker wrote.
#[derive(Clone, Debug)]
pub(crate) enum Does {
    /// It answers this line.
    Says(String),
    /// It answers this line, and then ends.
    SaysAndEnds(String),
    /// It ends, and did not take the line.
    Ends,
    /// It is gone with no line, as a killed process is.
    Killed,
    /// It answers nothing and runs on.
    Nothing,
}

/// The answer that the process ends for an ask to take over, with an event
/// that waits in the stores of `drives`.
pub(crate) fn waiting(drives: &[&str]) -> Does {
    Does::SaysAndEnds(json!({ "answer": { "Ok": { "waiting": drives } } }).to_string())
}

/// The answer `value` to an ask of a store.
pub(crate) fn ok(value: Value) -> Does {
    Does::Says(json!({ "answer": { "Ok": value } }).to_string())
}

/// A refusal, in `words`.
pub(crate) fn refusal(words: &str) -> Does {
    let source = Source::new(Seam::Host, "serve");
    let answer = Err(SeamError::refused(&source, Why::Said, Some(words.into())));
    Does::Says(serde_json::to_string(&Answer { answer }).unwrap())
}

/// Whether `line` asks the process to end.
pub(crate) fn takes_over(line: &str) -> bool {
    line.starts_with(r#"{"take_over":"#)
}

/// The `hello` of a process of `protocol`, of the timber `version`.
pub(crate) fn hello(protocol: u32, version: &str, managed: bool) -> Value {
    if protocol < super::protocol::TAKES_OVER {
        return json!({ "hello": "timber", "protocol": protocol });
    }
    json!({ "hello": "timber", "protocol": protocol, "version": version, "managed": managed })
}

struct Inner {
    socket: PathBuf,
    hello: String,
    does: Box<dyn Fn(&str) -> Does + Send + Sync>,
    heard: Mutex<Vec<String>>,
    connections: AtomicUsize,
    open: Mutex<Vec<UnixStream>>,
    lock: Mutex<Option<Lock>>,
    gone: AtomicBool,
}

/// The stand-in, which runs until it is dropped or does an end.
pub(crate) struct StandIn(Arc<Inner>);

impl StandIn {
    /// A process in `state` that says `hello` and does `does` with each
    /// line. It holds `lock` until it ends, where it is given.
    pub fn start(
        state: &Path,
        hello: Value,
        lock: Option<Lock>,
        does: impl Fn(&str) -> Does + Send + Sync + 'static,
    ) -> StandIn {
        let socket = state.join(SOCKET);
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        let inner = Arc::new(Inner {
            socket,
            hello: hello.to_string(),
            does: Box::new(does),
            heard: Mutex::default(),
            connections: AtomicUsize::new(0),
            open: Mutex::default(),
            lock: Mutex::new(lock),
            gone: AtomicBool::new(false),
        });
        let serving = Arc::clone(&inner);
        std::thread::spawn(move || {
            while !serving.gone.load(Ordering::SeqCst) {
                let Ok((stream, _)) = listener.accept() else {
                    std::thread::sleep(Duration::from_millis(1));
                    continue;
                };
                stream.set_nonblocking(false).unwrap();
                serving.connections.fetch_add(1, Ordering::SeqCst);
                serving
                    .open
                    .lock()
                    .unwrap()
                    .push(stream.try_clone().unwrap());
                let served = Arc::clone(&serving);
                std::thread::spawn(move || served.serve(stream));
            }
        });
        StandIn(inner)
    }

    /// Each line heard, in order.
    pub fn heard(&self) -> Vec<String> {
        self.0.heard.lock().unwrap().clone()
    }

    /// How many connections it took.
    pub fn connections(&self) -> usize {
        self.0.connections.load(Ordering::SeqCst)
    }

    /// Whether it ended.
    pub fn is_gone(&self) -> bool {
        self.0.gone.load(Ordering::SeqCst)
    }

    /// The serving lock that it holds, handed to the test, which holds it
    /// past the stand-in's end.
    pub fn keeps_the_lock(&self) -> Option<Lock> {
        self.0.lock.lock().unwrap().take()
    }

    /// It ends, and says so on each connection.
    pub fn end(&self) {
        self.0.end(true);
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        self.0.end(false);
    }
}

impl Inner {
    fn serve(&self, mut stream: UnixStream) {
        let _ = writeln!(stream, "{}", self.hello);
        let reader = BufReader::new(stream.try_clone().unwrap());
        for line in reader.lines() {
            let Ok(line) = line else { return };
            if self.gone.load(Ordering::SeqCst) {
                return;
            }
            self.heard.lock().unwrap().push(line.clone());
            match (self.does)(&line) {
                Does::Says(answer) => {
                    let _ = writeln!(stream, "{answer}");
                }
                Does::SaysAndEnds(answer) => {
                    let _ = writeln!(stream, "{answer}");
                    return self.end(true);
                }
                Does::Ends => return self.end(true),
                Does::Killed => return self.end(false),
                Does::Nothing => {}
            }
        }
    }

    /// The socket removed, then each connection closed, with the last line
    /// first where it `says` so, then the lock let go.
    fn end(&self, says: bool) {
        if self.gone.swap(true, Ordering::SeqCst) {
            return;
        }
        let _ = std::fs::remove_file(&self.socket);
        for mut stream in self.open.lock().unwrap().drain(..) {
            if says {
                let _ = writeln!(stream, "{ENDS}");
            }
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
        *self.lock.lock().unwrap() = None;
    }
}

/// What a command said on standard error.
pub(crate) fn hearing() -> (Say, Arc<Mutex<Vec<String>>>) {
    let said: Arc<Mutex<Vec<String>>> = Arc::default();
    let kept = Arc::clone(&said);
    let say: Say = Arc::new(move |words| kept.lock().unwrap().push(words.to_string()));
    (say, said)
}

/// Waits until `is` holds, and fails the test after a time that no load of
/// the host reaches.
pub(crate) fn until(is: impl Fn() -> bool) {
    let began = Instant::now();
    while !is() {
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "the test's wait never ended"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}
