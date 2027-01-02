//! The serving process's run and its end
//! (a-resident-writes-why-it-ends, the-service-manager-starts-each-resident).
//!
//! [`Resident`] holds weir's run, which keeps the newest version that has
//! run and the mark of the run in `resident/` in timber's state folder,
//! refuses the start of an older timber
//! (an-older-client-never-ends-a-newer-resident), and writes the one line
//! of why the process ends. The lines go to `serve.log` in the state
//! folder, whoever started the process, since what starts it throws its
//! output away.
//!
//! [`Ending`] holds why the process ends, once there is a reason, and the
//! asks in progress. An ask begins only while there is none, so what had
//! not begun was not taken.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::Path;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use timber_seams::{Seam, SeamError, SeamResult, Source, Why as Refusal};
use weir_resident::run::{Ask, Run, Why};
use weir_resident::tasks::Clock;

use crate::profiles::drive_store::drive::protocol::{Holder, TakeOver};

/// The process's log in timber's state folder.
pub const LOG: &str = "serve.log";

/// The log before this one, kept as a start finds the log too long.
pub const LOG_BEFORE: &str = "serve.log.1";

/// How long the log may be at a start.
const LOG_LIMIT: u64 = 1024 * 1024;

/// The name that each line of the log gives the process.
const NAME: &str = "timber serve";

fn source() -> Source {
    Source::new(Seam::Host, "serve")
}

/// The log in `state`, opened to append to; one longer than [`LOG_LIMIT`]
/// is kept first as [`LOG_BEFORE`], in place of the one before it.
fn log(state: &Path) -> io::Result<File> {
    let path = state.join(LOG);
    if fs::metadata(&path).is_ok_and(|held| held.len() > LOG_LIMIT) {
        fs::rename(&path, state.join(LOG_BEFORE))?;
    }
    OpenOptions::new().create(true).append(true).open(&path)
}

/// The serving process as a resident: its version, whether a service
/// manager started it, its run and its [`Ending`].
pub struct Resident {
    version: String,
    managed: bool,
    run: Mutex<Option<Run>>,
    ending: Ending,
    /// Who holds the core's address in the process's place, none where the
    /// process has it.
    address_taken: Mutex<Option<Holder>>,
}

impl Resident {
    /// The run of a process of `version`, empty for none, in the state
    /// folder `state`, once the process holds the serving lock. Unreadable
    /// with weir's words, which name the file to remove, where a newer
    /// version has run there; and naming the log where it cannot be opened.
    pub fn start(state: &Path, version: &str, managed: bool) -> SeamResult<Resident> {
        let unstarted =
            |what: String, said: String| SeamError::unreadable(&source(), what, Some(said));
        let log = log(state)
            .map_err(|e| unstarted(state.join(LOG).display().to_string(), e.to_string()))?;
        let clock = Clock::starting(crate::clock::now().into());
        let run = Run::start(state, NAME, version, clock, Box::new(log)).map_err(|e| {
            unstarted(
                "the start of the host's serving process".into(),
                e.to_string(),
            )
        })?;
        Ok(Resident {
            version: version.to_string(),
            managed,
            run: Mutex::new(Some(run)),
            ending: Ending::new(),
            address_taken: Mutex::new(None),
        })
    }

    /// A lead of the stores by no serving process, which has no run, and
    /// ends for no ask.
    pub fn none() -> Resident {
        Resident {
            version: String::new(),
            managed: false,
            run: Mutex::new(None),
            ending: Ending::new(),
            address_taken: Mutex::new(None),
        }
    }

    /// The version that the process started as, empty for none.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Whether a service manager started the process.
    pub fn managed(&self) -> bool {
        self.managed
    }

    /// Who holds the core's address in the process's place, none where the
    /// process has it.
    pub fn address_taken(&self) -> Option<Holder> {
        *self.taken()
    }

    /// The address held by `holder` from now on, or, for none, by the
    /// process.
    pub fn set_address_taken(&self, holder: Option<Holder>) {
        *self.taken() = holder;
    }

    fn taken(&self) -> MutexGuard<'_, Option<Holder>> {
        self.address_taken
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub fn ending(&self) -> &Ending {
        &self.ending
    }

    /// Why the process ends for `ask`, whose asker's process id is `pid`,
    /// or the refusal. A command takes over where its version is newer. A
    /// service manager's start has a command's process end where it is not
    /// older, and has no other service manager's process end
    /// (the-service-manager-starts-each-resident). It ends nothing itself:
    /// the asker is answered first, and [`Ending::set`] follows.
    pub fn asked(&self, ask: &TakeOver, pid: u32) -> SeamResult<Why> {
        let refused = |said: String| SeamError::refused(&source(), Refusal::Said, Some(said));
        if ask.managed && self.managed {
            return Err(refused(
                "a service manager started this process and starts it again each time it ends, \
                 so another start by a service manager does not end it"
                    .into(),
            ));
        }
        let version = ask.version.clone();
        let ask = match ask.managed {
            true => Ask::End { version, pid },
            false => Ask::TakeOver { version },
        };
        match self.held().as_ref() {
            Some(run) => run.answer(&ask).map_err(|not| refused(not.to_string())),
            None => Err(refused(
                "no run of the serving process is in progress".into(),
            )),
        }
    }

    /// The run ended, with the line of why in the log. A second call does
    /// nothing. Where the log does not take the line, that is said on
    /// standard error, and the next start says that this run left none.
    pub fn end(&self) {
        let Some(run) = self.held().take() else {
            return;
        };
        let why = self
            .ending
            .why()
            .unwrap_or_else(|| Why::Error("it ended with no reason given".into()));
        if let Err(error) = run.end(why) {
            eprintln!("timber serve: {error}");
        }
    }

    fn held(&self) -> MutexGuard<'_, Option<Run>> {
        self.run.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What [`Ending`] holds behind its lock.
#[derive(Debug)]
struct Now {
    why: Option<Why>,
    asks: usize,
    asked: Instant,
}

/// Why the process ends, once there is a reason, the asks and requests in
/// progress, and the moment of the last.
#[derive(Debug)]
pub struct Ending {
    now: Mutex<Now>,
    answered: Condvar,
}

impl Ending {
    fn new() -> Ending {
        Ending {
            now: Mutex::new(Now {
                why: None,
                asks: 0,
                asked: Instant::now(),
            }),
            answered: Condvar::new(),
        }
    }

    fn now(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The process ends for `why`, unless it ends for another reason
    /// already. No ask begins from now on.
    pub fn set(&self, why: Why) {
        self.now().why.get_or_insert(why);
    }

    /// Why the process ends, none while it runs on.
    pub fn why(&self) -> Option<Why> {
        self.now().why.clone()
    }

    /// Whether the process ends.
    pub fn is_set(&self) -> bool {
        self.now().why.is_some()
    }

    /// An ask or a request begun, in progress until what this gives is
    /// dropped: none once the process ends. The idle time starts again as
    /// it begins and as it is dropped.
    pub fn begin(&self) -> Option<Begun<'_>> {
        let mut now = self.now();
        if now.why.is_some() {
            return None;
        }
        now.asks += 1;
        now.asked = Instant::now();
        Some(Begun(self))
    }

    /// Whether nothing is in progress and nothing has asked for `limit`.
    pub fn idle(&self, limit: Duration) -> bool {
        Ending::idle_now(&self.now(), limit)
    }

    fn idle_now(now: &Now, limit: Duration) -> bool {
        now.asks == 0 && now.asked.elapsed() >= limit
    }

    /// The idle time started again, where the process stays for a layout or
    /// for an event.
    pub fn stay(&self) {
        self.now().asked = Instant::now();
    }

    /// The process ends as idle for `limit`, unless something asked since
    /// it was found idle.
    pub fn set_idle(&self, limit: Duration) {
        let mut now = self.now();
        if Ending::idle_now(&now, limit) {
            now.why.get_or_insert(Why::Idle(limit));
        }
    }

    /// Waits until nothing is in progress, or until `until`.
    pub fn answered(&self, until: Instant) {
        let mut now = self.now();
        while now.asks > 0 {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return;
            }
            now = self
                .answered
                .wait_timeout(now, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

/// An ask or a request in progress.
#[derive(Debug)]
pub struct Begun<'a>(&'a Ending);

impl Drop for Begun<'_> {
    fn drop(&mut self) {
        let mut now = self.0.now();
        now.asks -= 1;
        now.asked = Instant::now();
        self.0.answered.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;
    use weir_resident::version::{Newest, Version};

    use super::*;

    const MOMENT: &str = "2026-12-03T12:34:56Z timber serve: ";

    /// The lines of the log in `state`, each without the moment and the
    /// name that start it.
    fn lines(state: &TempDir) -> Vec<String> {
        fs::read_to_string(state.path().join(LOG))
            .unwrap()
            .lines()
            .map(|line| line.strip_prefix(MOMENT).expect(line).to_string())
            .collect()
    }

    fn start(state: &TempDir, version: &str, managed: bool) -> Resident {
        Resident::start(state.path(), version, managed).unwrap()
    }

    fn command(version: &str) -> TakeOver {
        TakeOver {
            version: version.into(),
            managed: false,
        }
    }

    fn service(version: &str) -> TakeOver {
        TakeOver {
            version: version.into(),
            managed: true,
        }
    }

    /// The last line of a process of 0.50.0 that a command started and
    /// that ends for `why`.
    fn ended(why: impl FnOnce(&Resident) -> Why) -> String {
        let state = TempDir::new().unwrap();
        let resident = start(&state, "0.50.0", false);
        let why = why(&resident);
        resident.ending().set(why);
        resident.end();
        assert!(!state.path().join("resident/run").exists());
        lines(&state).pop().unwrap()
    }

    fn unstarted(state: &TempDir, version: &str) -> String {
        match Resident::start(state.path(), version, false) {
            Err(not @ SeamError::Unreadable(_)) => not.to_string(),
            Err(not) => panic!("the start answered {not:?}"),
            Ok(_) => panic!("an older timber started"),
        }
    }

    #[test]
    fn idle_is_its_line() {
        assert_eq!(
            ended(|_| Why::Idle(Duration::from_secs(600))),
            "ends: idle for 600s"
        );
    }

    #[test]
    fn a_newer_command_that_takes_over_is_named_in_the_line() {
        assert_eq!(
            ended(|resident| resident.asked(&command("0.51.0"), 7).unwrap()),
            "ends: 0.51.0 takes over"
        );
    }

    #[test]
    fn a_service_managers_start_is_named_with_its_process_id() {
        assert_eq!(
            ended(|resident| resident.asked(&service("0.50.0"), 4242).unwrap()),
            "ends: asked to end by 0.50.0, pid 4242"
        );
    }

    #[test]
    fn a_signal_is_named_in_the_line() {
        assert_eq!(
            ended(|_| Why::Signal(libc::SIGTERM)),
            "ends: signal SIGTERM"
        );
    }

    #[test]
    fn an_error_is_the_line_in_its_words() {
        assert_eq!(
            ended(|_| Why::Error("the address is in use".into())),
            "ends: error: the address is in use"
        );
    }

    #[test]
    fn a_run_that_left_no_line_is_named_by_the_next_start() {
        let state = TempDir::new().unwrap();
        drop(start(&state, "0.50.0", false));
        start(&state, "0.51.0", false);
        assert_eq!(
            lines(&state),
            [format!(
                "the last run, of 0.50.0, pid {}, started 2026-12-03T12:34:56Z, ended with no line",
                std::process::id()
            )]
        );
    }

    #[test]
    fn an_older_timber_and_one_of_no_version_do_not_start() {
        let state = TempDir::new().unwrap();
        start(&state, "0.51.0", false).end();
        for version in ["0.50.0", ""] {
            let said = unstarted(&state, version);
            assert!(said.contains("0.51.0"), "{said}");
            let file = Newest::file(state.path()).display().to_string();
            assert!(said.contains(&file), "{said}");
            assert!(said.contains(version), "{said}");
        }
        assert_eq!(
            Newest::read(state.path()).unwrap().unwrap().version,
            Version::new(0, 51, 0)
        );
    }

    #[test]
    fn a_timber_of_no_version_starts_where_none_has_run() {
        let state = TempDir::new().unwrap();
        start(&state, "", false).end();
        assert_eq!(Newest::read(state.path()), Ok(None));
        start(&state, "", false);
    }

    #[test]
    fn a_log_longer_than_its_limit_is_kept_beside_the_new_one() {
        let state = TempDir::new().unwrap();
        let (now, before) = (state.path().join(LOG), state.path().join(LOG_BEFORE));
        let long = "x".repeat(LOG_LIMIT as usize);
        fs::write(&before, "older").unwrap();
        fs::write(&now, &long).unwrap();
        start(&state, "", false).end();
        assert_eq!(fs::read_to_string(&before).unwrap(), "older");
        start(&state, "", false).end();
        assert!(fs::read_to_string(&before).unwrap().starts_with(&long));
        assert_eq!(lines(&state).len(), 1);
    }

    #[test]
    fn no_ask_begins_once_the_process_ends_and_the_first_reason_stays() {
        let ending = Ending::new();
        let begun = ending.begin().expect("an ask begins");
        assert!(!ending.idle(Duration::ZERO), "idle with an ask in progress");
        ending.set_idle(Duration::ZERO);
        assert_eq!(ending.why(), None);
        ending.set(Why::Signal(15));
        ending.set(Why::Idle(Duration::ZERO));
        assert_eq!(ending.why(), Some(Why::Signal(15)));
        assert!(ending.begin().is_none(), "an ask began at the end");
        let until = Instant::now() + Duration::from_millis(20);
        ending.answered(until);
        assert!(Instant::now() >= until, "an ask in progress was left");
        drop(begun);
        ending.answered(Instant::now() + Duration::from_secs(60));
    }
}
