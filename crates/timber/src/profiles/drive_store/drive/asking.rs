//! A command's connection to the host's serving process on
//! `drive-store.sock`: made where one answers, or once one is started, each
//! ask one line and its answer the next. The drive store's client and the
//! keys' profile each hold one of their own
//! (the-first-asker-starts-the-hosts-serving-process,
//! residents-speak-json-lines-over-a-unix-socket).

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde::Serialize;
use timber_seams::{SeamError, SeamResult, Source};

use super::client::Starter;
use super::protocol::{Answer, Hello, SOCKET};

/// How long a command that started the serving process waits for it to
/// answer on its socket.
const STARTING: Duration = Duration::from_secs(5);

/// How long a command waits between two looks at the socket.
const LOOK_EVERY: Duration = Duration::from_millis(25);

/// A connection to the serving process on its socket, past its `hello`,
/// each of its failures unreadable from the source that asks.
pub struct Asking {
    source: Source,
    socket: PathBuf,
    reader: BufReader<UnixStream>,
    writer: UnixStream,
}

/// The serving process on `socket` not read by `source`, with why.
fn unread(source: &Source, socket: &Path, said: impl Into<String>) -> SeamError {
    SeamError::unreadable(
        source,
        format!("the serving process on {}", socket.display()),
        Some(said.into()),
    )
}

impl Asking {
    /// The serving process of timber's state folder `state`, past its
    /// `hello`: none where nothing answers on its socket; unreadable where
    /// what answers is not timber's or speaks the protocol at another
    /// version, naming both.
    pub fn connect(state: &Path, source: &Source) -> SeamResult<Option<Asking>> {
        let socket = state.join(SOCKET);
        let Ok(stream) = UnixStream::connect(&socket) else {
            return Ok(None);
        };
        let writer = stream
            .try_clone()
            .map_err(|e| unread(source, &socket, e.to_string()))?;
        let mut reader = BufReader::new(stream);
        let mut hello = String::new();
        reader
            .read_line(&mut hello)
            .map_err(|e| unread(source, &socket, e.to_string()))?;
        let ours = Hello::ours();
        match serde_json::from_str::<Hello>(&hello) {
            Ok(said) if said == ours => Ok(Some(Asking {
                source: source.clone(),
                socket,
                reader,
                writer,
            })),
            Ok(said) if said.hello == ours.hello => Err(unread(
                source,
                &socket,
                format!(
                    "it speaks version {} of timber's protocol, and this timber speaks version {}",
                    said.protocol, ours.protocol
                ),
            )),
            _ => Err(unread(
                source,
                &socket,
                format!("it said {:?}", hello.trim_end()),
            )),
        }
    }

    /// The serving process of `state` started by `start`, once it answers.
    pub fn started(state: &Path, source: &Source, start: &Starter) -> SeamResult<Asking> {
        start()?;
        let until = Instant::now() + STARTING;
        loop {
            if let Some(asking) = Asking::connect(state, source)? {
                return Ok(asking);
            }
            if Instant::now() >= until {
                return Err(unread(
                    source,
                    &state.join(SOCKET),
                    format!(
                        "it was started and did not answer in {} seconds",
                        STARTING.as_secs()
                    ),
                ));
            }
            std::thread::sleep(LOOK_EVERY);
        }
    }

    /// `asked` written as one line, and the line answered, as `T`.
    pub fn ask<T: DeserializeOwned>(&mut self, asked: &impl Serialize) -> SeamResult<T> {
        let unread = |said: String| unread(&self.source, &self.socket, said);
        let line = serde_json::to_string(asked).expect("an ask is plain data");
        writeln!(self.writer, "{line}").map_err(|e| unread(e.to_string()))?;
        let mut answer = String::new();
        self.reader
            .read_line(&mut answer)
            .map_err(|e| unread(e.to_string()))?;
        let answer: Answer =
            serde_json::from_str(&answer).map_err(|e| unread(format!("{e}: {answer}")))?;
        serde_json::from_value(answer.answer?).map_err(|e| unread(e.to_string()))
    }
}
