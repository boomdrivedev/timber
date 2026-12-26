//! A stand-in of an HTTP service on the loopback, for the library's unit
//! tests: each request read whole and kept, and answered by the test's
//! own function, one request to a connection. A job's token endpoint and
//! the cloud's trade of a job's identity token stand in so, and nothing
//! of the host's network is reached.

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// One request the stand-in was sent: its method, its path, its query's
/// pairs as decoded, its headers by their lowercase names, and its body.
#[derive(Clone, Debug)]
pub(crate) struct Asked {
    pub method: String,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl Asked {
    /// The first value of the query's pair `name`.
    pub fn query(&self, name: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// The header `name`, by its lowercase name.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }
}

/// What one request is answered with: a status, headers beside those of
/// every answer, and a body, sent as JSON; or nothing, where it is `lost` and
/// the connection is closed under the request.
#[derive(Default)]
pub(crate) struct Reply {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: String,
    pub lost: bool,
}

impl From<(u16, String)> for Reply {
    fn from((status, body): (u16, String)) -> Reply {
        Reply {
            status,
            body,
            ..Reply::default()
        }
    }
}

/// What answers one request.
pub(crate) type Answering = dyn Fn(&Asked) -> Reply + Send + Sync;

/// A stand-in serving on a port of the loopback until it is dropped.
pub(crate) struct Loopback {
    address: String,
    asked: Arc<Mutex<Vec<Asked>>>,
    done: Arc<AtomicBool>,
}

impl Loopback {
    /// A stand-in on a free port of `127.0.0.1`, each request answered by
    /// `answer`.
    pub fn start<R: Into<Reply>>(answer: impl Fn(&Asked) -> R + Send + Sync + 'static) -> Loopback {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port of the loopback");
        let address = format!(
            "http://127.0.0.1:{}",
            listener.local_addr().expect("the port bound").port()
        );
        let asked: Arc<Mutex<Vec<Asked>>> = Arc::default();
        let done = Arc::new(AtomicBool::new(false));
        let answer: Arc<Answering> = Arc::new(move |asked| answer(asked).into());
        let (kept, ended) = (Arc::clone(&asked), Arc::clone(&done));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if ended.load(Ordering::SeqCst) {
                    return;
                }
                let Ok(stream) = stream else { continue };
                let (kept, answer) = (Arc::clone(&kept), Arc::clone(&answer));
                std::thread::spawn(move || {
                    let _ = serve(stream, &kept, answer.as_ref());
                });
            }
        });
        Loopback {
            address,
            asked,
            done,
        }
    }

    /// The stand-in's origin, `http://127.0.0.1:<port>`.
    pub fn address(&self) -> &str {
        &self.address
    }

    /// Each request sent so far, in the order it was read.
    pub fn asked(&self) -> Vec<Asked> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The requests sent so far to `path`.
    pub fn asked_at(&self, path: &str) -> Vec<Asked> {
        self.asked()
            .into_iter()
            .filter(|asked| asked.path == path)
            .collect()
    }
}

impl Drop for Loopback {
    /// Ends the stand-in's listening, waking it with one connection.
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.address.trim_start_matches("http://"));
    }
}

/// One request off `stream`, kept in `asked`, answered by `answer`, and
/// the connection closed.
fn serve(stream: TcpStream, asked: &Mutex<Vec<Asked>>, answer: &Answering) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split(' ');
    let method = parts.next().unwrap_or_default().to_string();
    let target = parts.next().unwrap_or_default().to_string();
    let mut headers = BTreeMap::new();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            headers.insert(name.trim().to_lowercase(), value.trim().to_string());
        }
    }
    let length: usize = headers
        .get("content-length")
        .and_then(|length| length.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    let request = Asked {
        method,
        path: path.to_string(),
        query: url::form_urlencoded::parse(query.as_bytes())
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect(),
        headers,
        body,
    };
    asked
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(request.clone());
    let reply = answer(&request);
    if reply.lost {
        return Ok(());
    }
    let mut stream = stream;
    write!(stream, "HTTP/1.1 {} Answered\r\n", reply.status)?;
    for (name, value) in &reply.headers {
        write!(stream, "{name}: {value}\r\n")?;
    }
    write!(
        stream,
        "Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        reply.body.len(),
        reply.body
    )?;
    stream.flush()
}
