//! An upstream on the loopback for the projections that fetch, which the
//! projection group's npm and Cargo rigs serve from what they make: each
//! path answered with the bytes a test set for it, `404` for every other,
//! and once it is down every path `500` with the words
//! [`DOWN`](timber_conformance::seams::projection::UPSTREAM_DOWN), one
//! request to a connection
//! (timber-reads-public-packages-through-a-pull-through-cache).

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use timber_conformance::seams::projection::UPSTREAM_DOWN;

/// What the upstream holds and has been asked.
#[derive(Default)]
struct State {
    paths: BTreeMap<String, Vec<u8>>,
    asked: Vec<String>,
}

/// An upstream serving on a port of the loopback until it is dropped.
pub struct Served {
    address: String,
    state: Arc<Mutex<State>>,
    down: Arc<AtomicBool>,
    done: Arc<AtomicBool>,
}

impl Served {
    /// An upstream on a free port of `127.0.0.1`, holding nothing.
    pub fn start() -> Served {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port of the loopback");
        let address = format!(
            "http://127.0.0.1:{}",
            listener.local_addr().expect("the port bound").port()
        );
        let state: Arc<Mutex<State>> = Arc::default();
        let (down, done) = (
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        );
        let (held, failing, ended) = (Arc::clone(&state), Arc::clone(&down), Arc::clone(&done));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if ended.load(Ordering::SeqCst) {
                    return;
                }
                let Ok(stream) = stream else { continue };
                let (held, failing) = (Arc::clone(&held), Arc::clone(&failing));
                std::thread::spawn(move || {
                    let _ = answer(stream, &held, &failing);
                });
            }
        });
        Served {
            address,
            state,
            down,
            done,
        }
    }

    /// The upstream's origin, `http://127.0.0.1:<port>`.
    pub fn address(&self) -> &str {
        &self.address
    }

    /// `path`, below the origin and beginning `/`, answered with `bytes`.
    pub fn serve(&self, path: &str, bytes: impl Into<Vec<u8>>) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .paths
            .insert(path.to_string(), bytes.into());
    }

    /// Every path answered `500` with the words of an upstream down from
    /// now on.
    pub fn down(&self) {
        self.down.store(true, Ordering::SeqCst);
    }

    /// Each path asked so far, in order.
    pub fn asked(&self) -> Vec<String> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .asked
            .clone()
    }
}

impl Drop for Served {
    /// Ends the listening, waking it with one connection.
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.address.trim_start_matches("http://"));
    }
}

/// One request off `stream` answered from `state`, and the connection
/// closed.
fn answer(stream: TcpStream, state: &Mutex<State>, down: &AtomicBool) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let path = line.split(' ').nth(1).unwrap_or_default().to_string();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        if header.trim_end().is_empty() {
            break;
        }
    }
    let held = {
        let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
        state.asked.push(path.clone());
        state.paths.get(&path).cloned()
    };
    let (status, body) = match (down.load(Ordering::SeqCst), held) {
        (true, _) => (
            "500 Internal Server Error",
            UPSTREAM_DOWN.as_bytes().to_vec(),
        ),
        (false, Some(bytes)) => ("200 OK", bytes),
        (false, None) => ("404 Not Found", b"{\"error\":\"Not found\"}".to_vec()),
    };
    let mut stream = stream;
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)?;
    stream.flush()
}
