//! A stand-in of timber's cloud on the loopback, for the unit tests of two
//! jobs of one drive: the trade of a job's identity token at
//! `/ci/v1/sync-token`, and the store's object at `/sync`, which speaks
//! LiveStore's sync protocol over a WebSocket as the cloud's object does.
//!
//! The trade answers the identity token `<job>-<n>` with the sync token
//! `<job>-<n>.sync`, so the object knows each socket by its job. The object
//! keeps one log. It answers each pull with the events after its cursor in
//! one page, the last there is, and then lists it as live. It takes a push
//! whose first event follows its head, sends the pushed events to each
//! live pull, and then answers the push; a push that does not follow its
//! head it answers that it is ahead. It answers each ping. The test can
//! have it hold each pull of a job with no answer until the test lets them
//! go, as an object that answers a new runner's first pull only after its
//! socket opened, so the runner's copy is behind its object meanwhile. It
//! holds each push of a job in the same way, as an object that is slow to
//! take one.

use std::collections::HashSet;
use std::io::{BufRead as _, BufReader, ErrorKind, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde_json::{json, Value};
use tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tungstenite::Message;

use super::job::TRADE;

/// The object's backend id, which each pull's answer carries.
const BACKEND_ID: &str = "object-1";

/// How long a socket's thread reads before it sends what waits to go.
const TURN: Duration = Duration::from_millis(10);

/// The stand-in cloud, serving until it is dropped.
pub(crate) struct Cloud {
    address: String,
    state: Arc<Mutex<State>>,
    done: Arc<AtomicBool>,
}

/// What the object holds and what the test directs.
#[derive(Default)]
struct State {
    /// The log, in its order, each event as the wire carries it.
    events: Vec<Value>,
    /// Each live pull that the object lists: its socket and its id.
    live: Vec<(Sender<String>, Value)>,
    /// The token of each pull the object took, in its order.
    pulls: Vec<String>,
    /// The jobs whose pulls the object holds with no answer.
    held: HashSet<String>,
    /// Each pull that the object holds: its token, its socket, its id and
    /// the pull.
    holding: Vec<(String, Sender<String>, Value, Value)>,
    /// The jobs whose pushes the object holds with no answer.
    held_pushes: HashSet<String>,
    /// Each push that the object holds, as `holding` has each pull.
    holding_pushes: Vec<(String, Sender<String>, Value, Value)>,
}

impl State {
    /// Whether the object holds the pulls of the socket of `token`.
    fn holds(&self, token: &str) -> bool {
        self.held.contains(job_of(token))
    }
}

/// The job a token or an identity token names: what comes before its
/// first `-`.
fn job_of(token: &str) -> &str {
    token.split('-').next().unwrap_or_default()
}

impl Cloud {
    /// The stand-in on a free port of `127.0.0.1`.
    pub(crate) fn start() -> Cloud {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port of the loopback");
        let address = format!(
            "http://127.0.0.1:{}",
            listener.local_addr().expect("the port bound").port()
        );
        let state: Arc<Mutex<State>> = Arc::default();
        let done = Arc::new(AtomicBool::new(false));
        let (served, ended) = (state.clone(), done.clone());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if ended.load(Ordering::SeqCst) {
                    return;
                }
                let Ok(stream) = stream else { continue };
                let (state, ended) = (served.clone(), ended.clone());
                std::thread::spawn(move || {
                    let _ = serve(stream, &state, &ended);
                });
            }
        });
        Cloud {
            address,
            state,
            done,
        }
    }

    /// The stand-in's origin, `http://127.0.0.1:<port>`.
    pub(crate) fn address(&self) -> &str {
        &self.address
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Holds each pull of `job` with no answer, until
    /// [`Cloud::let_pulls_go`].
    pub(crate) fn hold_pulls_of(&self, job: &str) {
        self.state().held.insert(job.to_string());
    }

    /// Answers each pull of `job` that the object holds, and each later
    /// one, as it answers any pull.
    pub(crate) fn let_pulls_go(&self, job: &str) {
        let mut state = self.state();
        state.held.remove(job);
        let (theirs, others) = std::mem::take(&mut state.holding)
            .into_iter()
            .partition(|(token, ..)| job_of(token) == job);
        state.holding = others;
        for (_, out, id, pull) in theirs {
            answer(&mut state, &out, &id, &pull);
        }
    }

    /// Holds each push of `job` with no answer, until
    /// [`Cloud::let_pushes_go`].
    pub(crate) fn hold_pushes_of(&self, job: &str) {
        self.state().held_pushes.insert(job.to_string());
    }

    /// Takes each push of `job` that the object holds, and each later one,
    /// as it takes any push.
    pub(crate) fn let_pushes_go(&self, job: &str) {
        let mut state = self.state();
        state.held_pushes.remove(job);
        let (theirs, others) = std::mem::take(&mut state.holding_pushes)
            .into_iter()
            .partition(|(token, ..)| job_of(token) == job);
        state.holding_pushes = others;
        for (_, out, id, push) in theirs {
            pushed(&mut state, &out, &id, &push);
        }
    }

    /// How many pulls of `job` the object took.
    pub(crate) fn pulls_of(&self, job: &str) -> usize {
        self.state()
            .pulls
            .iter()
            .filter(|token| job_of(token) == job)
            .count()
    }

    /// The name of each event of the object's log, in its order.
    pub(crate) fn log(&self) -> Vec<String> {
        self.state()
            .events
            .iter()
            .map(|event| event["name"].as_str().unwrap_or_default().to_string())
            .collect()
    }
}

impl Drop for Cloud {
    /// Ends the stand-in's listening, waking it with one connection, and
    /// each socket's thread at its next turn.
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.address.trim_start_matches("http://"));
    }
}

/// Serves one connection: the trade where it is a `POST` to [`TRADE`],
/// and otherwise the object's socket.
fn serve(stream: TcpStream, state: &Mutex<State>, done: &AtomicBool) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut first = [0u8; 64];
    let read = stream.peek(&mut first)?;
    if first[..read].starts_with(format!("POST {TRADE}").as_bytes()) {
        return trade(stream);
    }
    socket(stream, state, done);
    Ok(())
}

/// Answers a trade: the identity token on its bearer, `<job>-<n>`, traded
/// for the sync token `<job>-<n>.sync` of the store its body names, which
/// ends long after the test.
fn trade(stream: TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let (mut identity, mut length) = (String::new(), 0usize);
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            match name.trim().to_lowercase().as_str() {
                "authorization" => {
                    identity = value.trim().trim_start_matches("Bearer ").to_string();
                }
                "content-length" => length = value.trim().parse().unwrap_or(0),
                _ => {}
            }
        }
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    let store = serde_json::from_slice::<Value>(&body).unwrap_or_default()["store"].clone();
    let text = json!({
        "token": format!("{identity}.sync"),
        "store": store,
        "expires_at": "2099-01-01T00:00:00Z",
    })
    .to_string();
    let mut stream = stream;
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
        text.len()
    )?;
    stream.flush()
}

/// Serves the object's socket: takes its upgrade and its token, and then,
/// turn by turn, sends what waits to go to it and answers each frame it
/// sends, until it closes or the stand-in ends.
fn socket(stream: TcpStream, state: &Mutex<State>, done: &AtomicBool) {
    let token: Arc<Mutex<String>> = Arc::default();
    let kept = token.clone();
    // tungstenite defines the callback's type, and its error is a whole
    // HTTP response, hence the large error type.
    #[allow(clippy::result_large_err)]
    let upgrade = move |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
        let bearer = request
            .headers()
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .unwrap_or_default();
        *kept.lock().unwrap_or_else(PoisonError::into_inner) = bearer.to_string();
        Ok(response)
    };
    let Ok(mut socket) = tungstenite::accept_hdr(stream, upgrade) else {
        return;
    };
    let token = token.lock().unwrap_or_else(PoisonError::into_inner).clone();
    if socket.get_ref().set_read_timeout(Some(TURN)).is_err() {
        return;
    }
    let (out, frames): (Sender<String>, Receiver<String>) = mpsc::channel();
    while !done.load(Ordering::SeqCst) {
        for frame in frames.try_iter() {
            if socket.send(Message::text(frame)).is_err() {
                return;
            }
        }
        // Sends the pong of each ping of the socket's own that tungstenite
        // queued.
        let _ = socket.flush();
        match socket.read() {
            Ok(Message::Text(text)) => {
                let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
                took(&mut state, &token, &out, text.as_str());
            }
            Ok(Message::Close(_)) => return,
            Ok(_) => {}
            Err(tungstenite::Error::Io(error))
                if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(_) => return,
        }
    }
}

/// Takes one frame of the socket of `token`, whose frames go to `out`: a
/// ping, a pull or a push.
fn took(state: &mut State, token: &str, out: &Sender<String>, text: &str) {
    if text == r#"{"_tag":"Ping"}"# {
        let _ = out.send(r#"{"_tag":"Pong"}"#.to_string());
        return;
    }
    let Ok(message) = serde_json::from_str::<Value>(text) else {
        return;
    };
    if message["_tag"] != "Request" {
        return;
    }
    let (id, payload) = (&message["id"], &message["payload"]);
    match message["tag"].as_str() {
        Some("SyncWsRpc.Pull") => {
            state.pulls.push(token.to_string());
            if state.holds(token) {
                state
                    .holding
                    .push((token.to_string(), out.clone(), id.clone(), payload.clone()));
            } else {
                answer(state, out, id, payload);
            }
        }
        Some("SyncWsRpc.Push") => {
            if state.held_pushes.contains(job_of(token)) {
                let held = (token.to_string(), out.clone(), id.clone(), payload.clone());
                state.holding_pushes.push(held);
            } else {
                pushed(state, out, id, payload);
            }
        }
        _ => {}
    }
}

/// The number of `event` in the object's log.
fn number(event: &Value) -> i64 {
    event["seqNum"].as_i64().unwrap_or_default()
}

/// Answers the pull `pull` of `id` with the events after its cursor, in
/// one page, the last there is, and then lists it as live where it is.
fn answer(state: &mut State, out: &Sender<String>, id: &Value, pull: &Value) {
    let cursor = &pull["cursor"];
    let from = if cursor["_tag"] == "Some" {
        cursor["value"]["eventSequenceNumber"]
            .as_i64()
            .unwrap_or_default()
    } else {
        0
    };
    let after: Vec<Value> = state
        .events
        .iter()
        .filter(|event| number(event) > from)
        .cloned()
        .collect();
    let _ = out.send(page(id, &after));
    if pull["live"].as_bool() == Some(true) {
        state.live.push((out.clone(), id.clone()));
    }
}

/// Takes the push `push` of `id` where its first event follows the head:
/// sends its events to each live pull, and then answers it; otherwise
/// answers that the object is ahead.
fn pushed(state: &mut State, out: &Sender<String>, id: &Value, push: &Value) {
    let batch = push["batch"].as_array().cloned().unwrap_or_default();
    let head = state.events.last().map_or(0, number);
    let parent = batch
        .first()
        .map_or(head, |event| event["parentSeqNum"].as_i64().unwrap_or(-1));
    if parent != head {
        let error = json!({
            "_tag": "ServerAheadError",
            "minimumExpectedNum": head,
            "providedNum": parent,
        });
        let failure = json!({
            "_tag": "Exit",
            "requestId": id,
            "exit": {"_tag": "Failure", "cause": [{"_tag": "Fail", "error": error}]},
        });
        let _ = out.send(failure.to_string());
        return;
    }
    state.events.extend(batch.iter().cloned());
    state
        .live
        .retain(|(live, id)| live.send(page(id, &batch)).is_ok());
    let _ = out.send(
        json!({"_tag": "Exit", "requestId": id, "exit": {"_tag": "Success", "value": {}}})
            .to_string(),
    );
}

/// The page of the pull `id` that carries `events`, the last page there
/// is.
fn page(id: &Value, events: &[Value]) -> String {
    let batch: Vec<Value> = events
        .iter()
        .map(|event| json!({"eventEncoded": event, "metadata": {"_tag": "None"}}))
        .collect();
    let page = json!({"batch": batch, "pageInfo": {"_tag": "NoMore"}, "backendId": BACKEND_ID});
    json!({"_tag": "Chunk", "requestId": id, "values": [page]}).to_string()
}
