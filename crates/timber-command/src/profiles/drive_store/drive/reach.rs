//! What a command does with the serving process that answers, one place for
//! each command that asks it for a store or for its address
//! (an-older-client-never-ends-a-newer-resident,
//! the-service-manager-starts-each-resident). A newer command has an older
//! process end, one time; an older command uses the process as it is.
//!
//! After an end, where a service manager started the process, the command
//! waits for the service manager's next one and starts none; otherwise it
//! starts its own once the lock is let go, unless another answers first
//! (timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers).
//! It then asks the next process for each drive whose event waited, so that
//! the next one leads its store.

use std::fmt;
use std::io::{self, BufRead as _, BufReader, Read as _, Write as _};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use timber_seams::{RepositoryName, Seam, SeamError, SeamResult, Source};
use weir_resident::version::{self, Newest, Reach, Refused, Version};

use super::client::{Starter, LOOK_EVERY, WAIT};
use super::peer::{own_user, Peer};
use super::protocol::{
    Answer, Ask, Asked, AskedToEnd, Ends, Hello, TakeOver, Waiting, HELLO, PROTOCOL, SOCKET,
    TAKES_OVER,
};
use crate::commands::serve::{lock, resident};

/// How long a command that started the serving process waits for it to
/// answer on its socket.
const STARTING: Duration = Duration::from_secs(5);

/// How a command says what is no part of its answer: on standard error, or,
/// in a test, to the test.
pub type Say = Arc<dyn Fn(&str) + Send + Sync>;

/// What a person can do where the process speaks a protocol with no ask to
/// end.
pub fn cannot_end() -> String {
    format!(
        "An older timber runs on this computer, and it cannot be asked to end. It ends by itself \
         once nothing has asked it for ten minutes and it serves no layout. Run this command \
         again then. To go on now, end the process that http://{}/serving.json names, and run \
         this command again.",
        crate::commands::serve::address()
    )
}

/// What became of a line written to the process. Its debug text holds
/// nothing of the line that came back, which can be a credential
/// (no-tool-repeats-a-secret-or-a-private-name).
pub enum Put {
    /// The process answered it.
    Answered(Answer),
    /// The process ends and did not take the line, so another may be sent
    /// it.
    NotTaken,
    /// No answer came, in these words, and the process may have taken the
    /// line.
    Lost(String),
    /// A line came that is no answer: why, and the line, which may hold a
    /// part of the answer.
    Unread { why: String, line: String },
}

impl fmt::Debug for Put {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Put::Answered(answer) => f.debug_tuple("Answered").field(answer).finish(),
            Put::NotTaken => f.write_str("NotTaken"),
            Put::Lost(said) => f.debug_tuple("Lost").field(said).finish(),
            Put::Unread { why, .. } => f
                .debug_struct("Unread")
                .field("why", why)
                .finish_non_exhaustive(),
        }
    }
}

/// A connection to a serving process, past its `hello`.
#[derive(Debug)]
pub struct Asking {
    reader: BufReader<UnixStream>,
    writer: UnixStream,
    hello: Hello,
}

impl Asking {
    /// The process that answers on the socket in `state`, its `hello` waited
    /// for up to `wait`: none where nothing answers, or where what answered
    /// closed before its `hello`, as a process that ends does; and what it
    /// said where that is no `hello` of timber's. A command speaks to a
    /// process of its own user alone: it reads from the system whose process
    /// it reached, and writes nothing to another user's, nor to one whose
    /// user the system does not give.
    pub fn open(state: &Path, wait: Duration) -> Result<Option<Asking>, String> {
        Asking::open_as(state, wait, own_user())
    }

    /// [`Asking::open`] by a command of the user `own`.
    fn open_as(state: &Path, wait: Duration, own: u32) -> Result<Option<Asking>, String> {
        let Ok(writer) = UnixStream::connect(state.join(SOCKET)) else {
            return Ok(None);
        };
        let user = Peer::of(&writer).map_err(|e| e.to_string())?.user;
        if let Some(user) = user.filter(|user| *user != own) {
            return Err(format!(
                "it is a process of another user, {user}, and timber speaks to a process of its \
                 own user, {own}, alone, so nothing was sent to it"
            ));
        }
        let Ok(reader) = writer.try_clone() else {
            return Ok(None);
        };
        let mut reader = BufReader::new(reader);
        let mut said = String::new();
        let read = limited(&writer, Some(wait), || reader.read_line(&mut said));
        match read {
            Ok(0) => return Ok(None),
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::ConnectionReset => return Ok(None),
            Err(e) => return Err(e.to_string()),
        }
        // One that closed before its `hello` was answered as none above.
        if user.is_none() {
            return Err(
                "the system does not give the user of its process, so nothing was sent to it"
                    .into(),
            );
        }
        match serde_json::from_str::<Hello>(&said) {
            Ok(hello) if hello.hello == HELLO => Ok(Some(Asking {
                reader,
                writer,
                hello,
            })),
            _ => Err(format!("it said {:?}", said.trim_end())),
        }
    }

    /// What the process said of itself.
    pub fn hello(&self) -> &Hello {
        &self.hello
    }

    /// `line` written with its end, and the line that answers it, waited for
    /// up to `wait` where it is given. A line that could not be written whole
    /// is never taken, since the process takes no line without its end.
    pub fn put(&mut self, line: &str, wait: Option<Duration>) -> Put {
        if self
            .writer
            .write_all(format!("{line}\n").as_bytes())
            .is_err()
        {
            return Put::NotTaken;
        }
        let mut answer = String::new();
        match limited(&self.writer, wait, || self.reader.read_line(&mut answer)) {
            Ok(0) => Put::Lost("it closed the connection with no answer".into()),
            Ok(_) if Ends::is(&answer) => Put::NotTaken,
            Ok(_) => match serde_json::from_str(&answer) {
                Ok(answer) => Put::Answered(answer),
                Err(e) => Put::Unread {
                    why: e.to_string(),
                    line: answer,
                },
            },
            Err(e) => Put::Lost(e.to_string()),
        }
    }

    /// [`Asking::put`] of the ask that the process end, by a timber of
    /// `version`, which a service manager started where it is `managed`:
    /// the drives in whose stores an event waits.
    pub fn take_over(&mut self, version: &str, managed: bool, wait: Duration) -> Handed {
        let line = serde_json::to_string(&AskedToEnd {
            take_over: TakeOver {
                version: version.into(),
                managed,
            },
        })
        .expect("the ask is plain data");
        match self.put(&line, Some(wait)) {
            Put::Answered(Answer { answer: Ok(value) }) => Handed::Ends(
                serde_json::from_value::<Waiting>(value)
                    .map(|answer| answer.waiting)
                    .unwrap_or_default(),
            ),
            Put::Answered(Answer { answer: Err(_) }) => Handed::Refuses,
            Put::NotTaken => Handed::Ends(Vec::new()),
            Put::Lost(_) | Put::Unread { .. } => Handed::Lost,
        }
    }

    /// Waits until the process says that it ends or closes the connection,
    /// up to `wait`: by then its socket is removed.
    fn ended(&mut self, wait: Duration) {
        let until = Instant::now() + wait;
        loop {
            let mut last = String::new();
            let left = until.saturating_duration_since(Instant::now());
            let read = limited(&self.writer, Some(left), || {
                self.reader.read_line(&mut last)
            });
            if !matches!(read, Ok(1..)) || Ends::is(&last) {
                return;
            }
        }
    }

    /// Whether the process has closed the connection, looked at without a
    /// wait.
    pub fn closed(&mut self) -> bool {
        if self.writer.set_nonblocking(true).is_err() {
            return true;
        }
        let mut read = [0; 256];
        let closed = loop {
            match self.reader.read(&mut read) {
                Ok(0) => break true,
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => break e.kind() != io::ErrorKind::WouldBlock,
            }
        };
        let _ = self.writer.set_nonblocking(false);
        closed
    }
}

/// What the process answered to an ask to end.
#[derive(Debug, PartialEq, Eq)]
pub enum Handed {
    /// It ends, or ends already, and an event waits in the stores of these
    /// drives.
    Ends(Vec<String>),
    /// It refuses and runs on.
    Refuses,
    /// It gave no answer.
    Lost,
}

/// `read` on `stream` with each wait of it limited to `wait`, and with no
/// limit after.
fn limited<T>(
    stream: &UnixStream,
    wait: Option<Duration>,
    read: impl FnOnce() -> io::Result<T>,
) -> io::Result<T> {
    // No wait at all is no limit to the system, so the least is a moment.
    match stream.set_read_timeout(wait.map(|wait| wait.max(Duration::from_millis(1)))) {
        // macOS takes no limit on a stream whose other end has closed. What
        // that end wrote is still there, and a read of it waits for nothing.
        Err(error) if error.kind() == io::ErrorKind::InvalidInput => {}
        set => set?,
    }
    let read = read();
    let _ = stream.set_read_timeout(None);
    read
}

/// How a command reaches the serving process of the state folder: with its
/// own version, and with what starts a process.
#[derive(Clone)]
pub struct Reaching {
    state: PathBuf,
    own: String,
    start: Starter,
    say: Say,
    wait: Duration,
}

impl Reaching {
    /// The reach of this binary, in timber's state folder `state`, with
    /// `start` as what starts a process.
    pub fn new(state: &Path, start: Starter) -> Reaching {
        Reaching {
            state: state.to_path_buf(),
            own: crate::version::word(),
            start,
            say: Arc::new(|words| eprintln!("{words}")),
            wait: WAIT,
        }
    }

    /// The reach of a timber of `version`, empty for none, in place of this
    /// binary's own.
    pub fn of_version(mut self, version: &str) -> Reaching {
        self.own = version.to_string();
        self
    }

    /// The reach that waits `wait`, in place of [`WAIT`], for the process
    /// that follows one that ended.
    pub fn waiting(mut self, wait: Duration) -> Reaching {
        self.wait = wait;
        self
    }

    /// The reach that says to `say` what it says on standard error.
    pub fn saying(mut self, say: Say) -> Reaching {
        self.say = say;
        self
    }

    /// `words` said beside the command's answer.
    pub fn say(&self, words: &str) {
        (self.say)(words);
    }

    /// The process to ask for a store, for a command that reads or records
    /// for `repository`: none where none answers, and unreadable where the
    /// process cannot be used.
    pub fn store(&self, repository: &RepositoryName) -> SeamResult<Option<Asking>> {
        match self.open()? {
            Some(asking) => self.judged(asking, repository, self.until()).map(Some),
            None => Ok(None),
        }
    }

    /// The `hello` of the process made one whose address the command may
    /// use, none where none answers: it says whether the process has the
    /// address. One that cannot be asked to end is used, and the words say
    /// so.
    pub fn address(&self, repository: &RepositoryName) -> SeamResult<Option<Hello>> {
        let Some(asking) = self.open()? else {
            return Ok(None);
        };
        if self.is_older(&asking) && asking.hello.protocol < TAKES_OVER {
            self.say(&cannot_end());
            return Ok(Some(asking.hello));
        }
        let used = self.judged(asking, repository, self.until())?;
        Ok(Some(used.hello))
    }

    /// The process that follows the one of `ended`, which ended with an ask
    /// of the command's not taken and which a service manager started: the
    /// service manager's next, waited for until `until`.
    pub fn next(
        &self,
        ended: &Hello,
        repository: &RepositoryName,
        until: Instant,
    ) -> SeamResult<Asking> {
        let next = self.next_of_service(ended, until)?;
        self.judged(next, repository, until)
    }

    /// A process started where none answers, unless one comes to answer
    /// first.
    pub fn started(&self, repository: &RepositoryName) -> SeamResult<Asking> {
        let until = self.until();
        let started = self.started_or_next(until)?;
        self.judged(started, repository, until)
    }

    /// [`Reaching::started`] for a command that needs the address alone: the
    /// process's `hello`.
    pub fn start(&self) -> SeamResult<Hello> {
        let started = self.started_or_next(self.until())?;
        Ok(started.hello)
    }

    /// Whether no process of this state folder runs, by the serving lock.
    pub fn runs_none(&self) -> bool {
        lock::free(&self.state)
    }

    /// Why this timber may start no process, none where it may.
    pub fn may_not_start(&self) -> Option<Refused> {
        match version::reach(&self.state, &self.own, None) {
            Reach::StartNone(refused) => Some(refused),
            _ => None,
        }
    }

    fn until(&self) -> Instant {
        Instant::now() + self.wait
    }

    /// Unreadable, naming the process on its socket, with `said`.
    pub fn unread(&self, said: String) -> SeamError {
        SeamError::unreadable(
            &Source::new(Seam::DriveStore, "serve"),
            format!(
                "the serving process on {}",
                self.state.join(SOCKET).display()
            ),
            Some(said),
        )
    }

    fn open(&self) -> SeamResult<Option<Asking>> {
        Asking::open(&self.state, self.wait).map_err(|said| self.unread(said))
    }

    /// Whether the process is one that the command would have end.
    fn is_older(&self, asking: &Asking) -> bool {
        version::reach(&self.state, &self.own, Some(&asking.hello.version)) == Reach::TakeOver
    }

    /// The process of `asking` used, or, where the command is newer, the one
    /// that follows it.
    fn judged(
        &self,
        asking: Asking,
        repository: &RepositoryName,
        until: Instant,
    ) -> SeamResult<Asking> {
        if !self.is_older(&asking) {
            return self.used(asking);
        }
        if asking.hello.protocol < TAKES_OVER {
            return Err(self.unread(cannot_end()));
        }
        self.taken_over(asking, repository, until)
    }

    /// The process of `asking` as it is, unreadable where it speaks another
    /// protocol.
    fn used(&self, asking: Asking) -> SeamResult<Asking> {
        let Hello {
            protocol, version, ..
        } = &asking.hello;
        if *protocol == PROTOCOL {
            return Ok(asking);
        }
        let run = match version.as_str() {
            "" => "It gives no version. Run the timber that started it.".to_string(),
            version => format!("It is timber {version}. Run timber {version} or newer."),
        };
        Err(self.unread(format!(
            "it speaks protocol {protocol}, and this timber speaks {PROTOCOL}. {run}"
        )))
    }

    /// The process of `asking` asked one time to end, and the one that
    /// follows it; or `asking` as it is where the process refuses.
    fn taken_over(
        &self,
        mut asking: Asking,
        repository: &RepositoryName,
        until: Instant,
    ) -> SeamResult<Asking> {
        let left = || until.saturating_duration_since(Instant::now());
        let waiting = match asking.take_over(&self.own, false, left()) {
            Handed::Ends(waiting) => waiting,
            Handed::Refuses => return self.used(asking),
            Handed::Lost => Vec::new(),
        };
        asking.ended(left());
        let ended = asking.hello.clone();
        // The connection is let go, so nothing of it holds the process.
        drop(asking);
        let next = if ended.managed {
            self.next_of_service(&ended, until)?
        } else {
            self.started_or_next(until)?
        };
        let next = self.settled(next)?;
        self.hand_on(&waiting, repository, until);
        Ok(next)
    }

    /// The process that follows one that the command had end, never asked to
    /// end itself: where it is older too, both versions are said.
    fn settled(&self, next: Asking) -> SeamResult<Asking> {
        if !self.is_older(&next) {
            return self.used(next);
        }
        let version = match next.hello.version.as_str() {
            "" => "a timber of no version".to_string(),
            version => format!("timber {version}"),
        };
        let words = if next.hello.managed {
            format!(
                "The service manager still starts {version}, which is older than {}. Update the \
                 service.",
                self.own
            )
        } else {
            format!(
                "The next serving process is {version}, which is older than {}.",
                self.own
            )
        };
        if next.hello.protocol != PROTOCOL {
            return Err(self.unread(words));
        }
        self.say(&words);
        Ok(next)
    }

    /// The service manager's next process after that of `ended`, waited for
    /// until `until`; the command starts none.
    fn next_of_service(&self, ended: &Hello, until: Instant) -> SeamResult<Asking> {
        loop {
            if let Some(asking) = self.open()? {
                return Ok(asking);
            }
            if Instant::now() >= until {
                break;
            }
            std::thread::sleep(LOOK_EVERY);
        }
        let mut words = format!(
            "timber's service manager started no new timber in {} seconds. Look at the service, \
             and at {}.",
            self.wait.as_secs(),
            self.state.join(resident::LOG).display()
        );
        if let Ok(Some(newest)) = Newest::read(&self.state) {
            if Some(&newest.version) > Version::parse(&ended.version).as_ref() {
                let service = match ended.version.as_str() {
                    "" => "a timber of no version",
                    version => version,
                };
                words.push_str(&format!(
                    " The service started {service}, and {} has run since, so an older one is \
                     refused. Update the service.",
                    newest.version
                ));
            }
        }
        Err(self.unread(words))
    }

    /// The process that comes to answer, one started once where the serving
    /// lock is free; waited for until `until`, and [`STARTING`] once one was
    /// started.
    fn started_or_next(&self, until: Instant) -> SeamResult<Asking> {
        let mut started: Option<Instant> = None;
        loop {
            if let Some(asking) = self.open()? {
                return Ok(asking);
            }
            match started {
                Some(at) if at.elapsed() >= STARTING => {
                    return Err(self.unread(format!(
                        "it was started and did not answer in {} seconds",
                        STARTING.as_secs()
                    )))
                }
                Some(_) => {}
                None if lock::free(&self.state) => {
                    if let Some(refused) = self.may_not_start() {
                        return Err(self.unread(refused.to_string()));
                    }
                    (self.start)()?;
                    started = Some(Instant::now());
                }
                None if Instant::now() >= until => {
                    return Err(self.unread(format!(
                        "another process holds {}, and none answered in {} seconds",
                        self.state
                            .join(crate::commands::serve::host::SERVING)
                            .display(),
                        self.wait.as_secs()
                    )))
                }
                None => {}
            }
            std::thread::sleep(LOOK_EVERY);
        }
    }

    /// Each drive of `waiting` asked of the process that answers now, so it
    /// leads that drive's store and sends its events. One that is not
    /// answered by `until` is said and fails nothing.
    fn hand_on(&self, waiting: &[String], repository: &RepositoryName, until: Instant) {
        if waiting.is_empty() {
            return;
        }
        let unled = |drive: &str, said: String| {
            self.say(&format!(
                "The events of the drive {drive} wait to sync until a command asks for it: {said}"
            ));
        };
        // A connection of its own, since an answer that comes late would be
        // read as the answer to the command's next ask.
        let mut asking = match self.open() {
            Ok(Some(asking)) => asking,
            Ok(None) => return unled(&waiting.join(", "), "no process answers".into()),
            Err(not) => return unled(&waiting.join(", "), not.to_string()),
        };
        for drive in waiting {
            let line = serde_json::to_string(&Asked {
                drive: drive.clone(),
                repository: repository.clone(),
                roots: Vec::new(),
                ask: Ask::Sync,
            })
            .expect("an ask is plain data");
            let left = until.saturating_duration_since(Instant::now());
            match asking.put(&line, Some(left)) {
                Put::Answered(Answer { answer: Ok(_) }) => {}
                Put::Answered(Answer { answer: Err(not) }) => unled(drive, not.to_string()),
                Put::NotTaken => return unled(drive, "the process ends".into()),
                Put::Lost(said) => return unled(drive, said),
                Put::Unread { why, line } => return unled(drive, format!("{why}: {line}")),
            }
        }
    }
}

/// What the tests of a reach share.
#[cfg(test)]
mod reached {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    use tempfile::TempDir;

    use super::super::stand_in::hearing;
    use super::*;

    /// A wait that no step of a test reaches.
    pub const LONG: Duration = Duration::from_secs(20);

    /// A wait that a test lets pass.
    pub const SHORT: Duration = Duration::from_millis(300);

    pub const ASK: &str = r#"{"take_over":{"version":"0.51.0"}}"#;

    pub fn app() -> RepositoryName {
        RepositoryName {
            owner: "acme".into(),
            name: "app".into(),
        }
    }

    /// A timber in a state folder of its own, which counts its starts and
    /// keeps what it says.
    pub struct Command {
        pub state: TempDir,
        pub reaching: Reaching,
        starts: Arc<AtomicUsize>,
        said: Arc<Mutex<Vec<String>>>,
    }

    impl Command {
        /// A timber of `version` whose start of a process is `start`, given
        /// the state folder.
        pub fn starting(
            version: &str,
            wait: Duration,
            start: impl Fn(&Path) + Send + Sync + 'static,
        ) -> Command {
            let state = TempDir::new().unwrap();
            let starts = Arc::new(AtomicUsize::new(0));
            let (counted, folder) = (Arc::clone(&starts), state.path().to_path_buf());
            let start: Starter = Arc::new(move || {
                counted.fetch_add(1, Ordering::SeqCst);
                start(&folder);
                Ok(())
            });
            let (say, said) = hearing();
            let reaching = Reaching::new(state.path(), start)
                .of_version(version)
                .waiting(wait)
                .saying(say);
            Command {
                state,
                reaching,
                starts,
                said,
            }
        }

        /// A timber of `version` that must start nothing.
        pub fn of(version: &str, wait: Duration) -> Command {
            Command::starting(version, wait, |_| {})
        }

        pub fn starts(&self) -> usize {
            self.starts.load(Ordering::SeqCst)
        }

        pub fn said(&self) -> Vec<String> {
            self.said.lock().unwrap().clone()
        }

        /// The version `version` recorded as one that has run.
        pub fn has_run(&self, version: &str) {
            Newest {
                version: Version::parse(version).unwrap(),
                program: None,
            }
            .raise(self.state.path())
            .unwrap();
        }

        /// The version of the process that the command asks for a store.
        pub fn asks(&self) -> String {
            let asking = self.reaching.store(&app()).unwrap();
            asking.expect("a process answers").hello().version.clone()
        }

        /// The words with which no process can be used.
        pub fn unreadable(&self) -> String {
            match self.reaching.store(&app()) {
                Err(SeamError::Unreadable(u)) => u.said.unwrap(),
                other => panic!("the command was answered {other:?}"),
            }
        }
    }
}

#[cfg(test)]
mod table {
    use super::super::stand_in::{hello, refusal, Does, StandIn};
    use super::reached::{app, Command, ASK, LONG, SHORT};
    use super::*;

    /// A process of `protocol` and `version` that refuses each line.
    fn process(command: &Command, protocol: u32, version: &str) -> StandIn {
        let hello = hello(protocol, version, false);
        StandIn::start(command.state.path(), hello, None, |_| refusal("it runs on"))
    }

    fn assert_asked_nothing(process: &StandIn, command: &Command) {
        assert_eq!(process.heard(), Vec::<String>::new());
        assert!(!process.is_gone());
        assert_eq!(command.starts(), 0);
    }

    #[test]
    fn none_answers() {
        let command = Command::of("0.51.0", LONG);
        assert!(command.reaching.store(&app()).unwrap().is_none());
        assert_eq!(command.reaching.address(&app()), Ok(None));
        assert_eq!(command.starts(), 0);
    }

    #[test]
    fn a_command_that_is_not_newer_uses_the_process_as_it_is() {
        for (own, theirs) in [
            ("0.50.0", "0.51.0"),
            ("0.51.0", "0.51.0"),
            ("", "0.51.0"),
            ("", ""),
        ] {
            let command = Command::of(own, LONG);
            let process = process(&command, PROTOCOL, theirs);
            assert_eq!(command.asks(), theirs, "{own:?}");
            assert!(matches!(command.reaching.address(&app()), Ok(Some(_))));
            assert_asked_nothing(&process, &command);
            assert_eq!(command.said(), Vec::<String>::new());
        }
    }

    #[test]
    fn a_command_older_than_one_that_has_run_uses_an_older_process_as_it_is() {
        let command = Command::of("0.51.0", LONG);
        command.has_run("0.52.0");
        let process = process(&command, PROTOCOL, "0.50.0");
        assert_eq!(command.asks(), "0.50.0");
        assert_asked_nothing(&process, &command);
    }

    #[test]
    fn what_an_answer_holds_is_never_in_its_debug_text() {
        const STATEMENT: &str = "host.a-key.1796000000.a-signature";
        let answered = Put::Answered(Answer {
            answer: Ok(STATEMENT.into()),
        });
        let unread = Put::Unread {
            why: "it was cut off".into(),
            line: STATEMENT.into(),
        };
        for put in [answered, unread] {
            let told = format!("{put:?}");
            assert!(!told.contains("a-signature"), "{told}");
            assert!(!told.contains("a-key"), "{told}");
        }
    }

    #[test]
    fn a_later_protocol_is_unreadable_naming_both_and_the_version_to_run() {
        let command = Command::of("0.51.0", LONG);
        let later = PROTOCOL + 1;
        let process = process(&command, later, "0.60.0");
        let said = command.unreadable();
        let theirs = format!("protocol {later}");
        let ours = format!("this timber speaks {PROTOCOL}");
        for named in [theirs.as_str(), ours.as_str(), "0.60.0"] {
            assert!(said.contains(named), "{said}");
        }
        assert!(command.reaching.address(&app()).is_err());
        assert_asked_nothing(&process, &command);
    }

    #[test]
    fn an_older_protocol_is_unreadable_to_a_command_of_no_version() {
        let command = Command::of("", LONG);
        let process = process(&command, 8, "");
        let said = command.unreadable();
        assert!(said.contains("protocol 8"), "{said}");
        assert!(said.contains("no version"), "{said}");
        assert_asked_nothing(&process, &command);
    }

    #[test]
    fn a_newer_command_asks_the_process_one_time_and_uses_one_that_refuses() {
        let command = Command::of("0.51.0", LONG);
        let process = process(&command, PROTOCOL, "0.50.0");
        assert_eq!(command.asks(), "0.50.0");
        assert_eq!(process.heard(), [ASK]);
        assert_eq!(command.starts(), 0);
    }

    #[test]
    fn a_process_that_knows_no_ask_to_end_is_asked_nothing_and_named_to_the_person() {
        for protocol in [7, 8] {
            let command = Command::of("0.51.0", LONG);
            let process = process(&command, protocol, "");
            assert_eq!(command.unreadable(), cannot_end());
            assert_eq!(command.said(), Vec::<String>::new());
            assert!(matches!(command.reaching.address(&app()), Ok(Some(_))));
            assert_eq!(command.said(), [cannot_end()]);
            assert_asked_nothing(&process, &command);
        }
    }

    #[test]
    fn what_is_no_hello_of_timbers_is_unreadable_with_its_words() {
        let command = Command::of("0.51.0", LONG);
        let other = serde_json::json!({ "hello": "another", "protocol": 9 });
        let _other = StandIn::start(command.state.path(), other, None, |_| Does::Nothing);
        assert!(command.unreadable().contains("another"));
    }

    // Requirement: A command speaks to its own user's process alone

    #[test]
    fn a_process_of_another_user_is_unreadable_naming_both_and_hears_nothing() {
        let command = Command::of("0.51.0", LONG);
        let process = process(&command, PROTOCOL, "0.51.0");
        let own = own_user();
        let open = |user| Asking::open_as(command.state.path(), LONG, user);
        assert!(open(own).unwrap().is_some());
        let said = open(own + 1).unwrap_err();
        for user in [own, own + 1] {
            assert!(said.contains(&user.to_string()), "{said}");
        }
        assert!(said.contains("another user"), "{said}");
        assert_asked_nothing(&process, &command);
    }

    #[test]
    fn a_process_that_says_nothing_holds_the_command_no_longer_than_its_wait() {
        let command = Command::of("0.51.0", SHORT);
        let socket = command.state.path().join(SOCKET);
        let _silent = std::os::unix::net::UnixListener::bind(socket).unwrap();
        let began = Instant::now();
        command.unreadable();
        assert!(began.elapsed() >= SHORT);
    }
}

#[cfg(test)]
mod after_an_end {
    use std::sync::Mutex;

    use serde_json::json;

    use super::super::stand_in::{hello, ok, takes_over, until, waiting, StandIn};
    use super::reached::{app, Command, ASK, LONG, SHORT};
    use super::*;

    /// A process of 0.50.0 that ends for the ask to, with an event that
    /// waits in the stores of `drives`. It holds the serving lock.
    fn older(command: &Command, managed: bool, drives: &'static [&'static str]) -> StandIn {
        let lock = crate::commands::serve::host::serving_lock(command.state.path()).unwrap();
        lock.try_lock().unwrap();
        StandIn::start(
            command.state.path(),
            hello(PROTOCOL, "0.50.0", managed),
            Some(lock::Lock(lock)),
            move |_| waiting(drives),
        )
    }

    /// A process of `version` that answers each ask of a store.
    fn answering(state: &Path, version: &str, managed: bool) -> StandIn {
        StandIn::start(state, hello(PROTOCOL, version, managed), None, |line| {
            assert!(!takes_over(line), "the next process was asked to end");
            ok(json!({ "sync": "no_backend" }))
        })
    }

    /// What a start keeps running until the test ends.
    type Kept = Arc<Mutex<Vec<StandIn>>>;

    /// A timber of 0.51.0 that starts a process of its version.
    fn starting() -> (Command, Kept) {
        let kept: Kept = Arc::default();
        let started = Arc::clone(&kept);
        let command = Command::starting("0.51.0", LONG, move |state| {
            let next = answering(state, "0.51.0", false);
            started.lock().unwrap().push(next);
        });
        (command, kept)
    }

    /// `next` started in the state folder as the service manager starts it
    /// once `ended` is gone, run beside `act`.
    fn beside<T>(
        command: &Command,
        ended: &StandIn,
        next: impl FnOnce(&Path) -> StandIn + Send,
        act: impl FnOnce() -> T,
    ) -> (T, StandIn) {
        std::thread::scope(|scope| {
            let started = scope.spawn(|| {
                until(|| ended.is_gone());
                next(command.state.path())
            });
            let answer = act();
            (answer, started.join().unwrap())
        })
    }

    #[test]
    fn the_command_waits_for_the_service_managers_next_and_starts_none() {
        let command = Command::of("0.51.0", LONG);
        let first = older(&command, true, &[]);
        let next = |state: &Path| {
            std::thread::sleep(SHORT);
            answering(state, "0.51.0", true)
        };
        let (version, _next) = beside(&command, &first, next, || command.asks());
        assert_eq!(version, "0.51.0");
        assert_eq!(first.heard(), [ASK]);
        assert_eq!(command.starts(), 0);
        assert_eq!(command.said(), Vec::<String>::new());
    }

    #[test]
    fn a_service_manager_that_starts_none_is_named_with_what_to_look_at() {
        let command = Command::of("0.51.0", SHORT);
        let _first = older(&command, true, &[]);
        let said = command.unreadable();
        assert!(said.contains("started no new timber"), "{said}");
        let log = command.state.path().join("serve.log");
        assert!(said.contains(&log.display().to_string()), "{said}");
        assert!(!said.contains("Update the service"), "{said}");
        assert_eq!(command.starts(), 0);
    }

    #[test]
    fn a_service_whose_timber_is_older_than_one_that_has_run_is_named_with_both() {
        let command = Command::of("0.51.0", SHORT);
        command.has_run("0.51.0");
        let _first = older(&command, true, &[]);
        let said = command.unreadable();
        for named in ["0.50.0", "0.51.0", "Update the service"] {
            assert!(said.contains(named), "{said}");
        }
    }

    #[test]
    fn the_command_starts_its_own_one_time_where_no_service_manager_does() {
        let (command, kept) = starting();
        let first = older(&command, false, &[]);
        assert_eq!(command.asks(), "0.51.0");
        assert_eq!(command.starts(), 1);
        assert_eq!(first.heard(), [ASK]);
        assert_eq!(kept.lock().unwrap()[0].heard(), Vec::<String>::new());
    }

    #[test]
    fn a_process_that_answers_first_is_used_and_none_is_started() {
        let command = Command::of("0.51.0", LONG);
        let first = older(&command, false, &[]);
        // Another process waits for the lock, as a service manager's does,
        // and has it before the command finds it free.
        let lock = first.keeps_the_lock();
        let next = |state: &Path| {
            std::thread::sleep(SHORT);
            answering(state, "0.51.0", true)
        };
        let (version, _next) = beside(&command, &first, next, || command.asks());
        assert_eq!(version, "0.51.0");
        assert_eq!(command.starts(), 0);
        drop(lock);
    }

    #[test]
    fn a_next_process_that_is_older_too_is_used_and_not_asked_to_end() {
        let command = Command::of("0.51.0", LONG);
        let first = older(&command, true, &[]);
        let next = |state: &Path| answering(state, "0.50.0", true);
        let (version, next) = beside(&command, &first, next, || command.asks());
        assert_eq!(version, "0.50.0");
        assert_eq!(next.heard(), Vec::<String>::new());
        let said = command.said();
        assert_eq!(said.len(), 1, "{said:?}");
        for named in ["0.50.0", "0.51.0", "Update the service"] {
            assert!(said[0].contains(named), "{said:?}");
        }
    }

    #[test]
    fn a_next_process_that_is_older_and_of_another_protocol_is_unreadable() {
        let command = Command::of("0.51.0", LONG);
        let first = older(&command, true, &[]);
        let next = |state: &Path| {
            StandIn::start(state, hello(8, "", true), None, |line| {
                panic!("the next process heard {line}")
            })
        };
        let (said, _next) = beside(&command, &first, next, || command.unreadable());
        assert!(said.contains("0.51.0"), "{said}");
    }

    #[test]
    fn each_drive_whose_event_waits_is_asked_of_the_next_process() {
        let (command, kept) = starting();
        let _first = older(&command, false, &["d1", "d2"]);
        assert!(matches!(command.reaching.address(&app()), Ok(Some(_))));
        let heard = kept.lock().unwrap()[0].heard();
        let drives: Vec<String> = heard
            .iter()
            .map(|line| serde_json::from_str::<Asked>(line).unwrap())
            .map(|asked| {
                assert_eq!(asked.ask, Ask::Sync);
                asked.drive
            })
            .collect();
        assert_eq!(drives, ["d1", "d2"]);
        assert_eq!(command.said(), Vec::<String>::new());
    }

    #[test]
    fn a_drive_that_the_next_process_does_not_lead_is_said_and_fails_nothing() {
        let command = Command::of("0.51.0", LONG);
        let first = older(&command, true, &["d1"]);
        let next = |state: &Path| {
            StandIn::start(state, hello(PROTOCOL, "0.51.0", true), None, |_| {
                super::super::stand_in::refusal("no such drive")
            })
        };
        let (version, _next) = beside(&command, &first, next, || command.asks());
        assert_eq!(version, "0.51.0");
        let said = command.said();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].contains("d1") && said[0].contains("no such drive"));
    }
}
