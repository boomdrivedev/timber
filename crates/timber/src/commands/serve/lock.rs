//! The host's serving lock, and how a process takes it
//! (one-serving-process-answers-a-host,
//! the-first-asker-starts-the-hosts-serving-process).
//!
//! A process that a command started asks for the lock for a moment, and
//! ends where another holds it. One that a service manager started asks for
//! longer, and asks a holder that a command started to end, one time, where
//! that one is not newer (the-service-manager-starts-each-resident). It
//! keeps its connection to the holder open: once that closes, the holder has
//! ended, and the next one that answers is another.

use std::collections::BTreeSet;
use std::fs::{File, TryLockError};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use timber_seams::{SeamError, SeamResult, Source};
use weir_resident::version::{Version, FOLDER};

use super::host;
use crate::profiles::drive_store::drive::protocol::TAKES_OVER;
use crate::profiles::drive_store::drive::reach::{Asking, Handed};

/// How long a process that a command started asks for the lock: a process
/// spawned at the moment the last holder let go may hold a copy of the
/// lock's descriptor until it runs.
pub const MOMENT: Duration = Duration::from_millis(250);

/// How long a process that a service manager started asks for the lock, and
/// how long it waits for it from an ask to end that the holder took.
pub const MANAGED: Duration = Duration::from_secs(30);

/// How often the lock is asked for.
const POLL: Duration = Duration::from_millis(25);

/// The serving lock as this process took it, let go as it is dropped, on
/// each return of the process. It is unlocked, not only closed: the lock is
/// held by every copy of its descriptor, and a process another thread spawns
/// holds one until it runs.
#[derive(Debug)]
pub struct Lock(pub(crate) File);

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

/// What became of the ask for the lock.
#[derive(Debug)]
pub enum Took {
    /// The lock is taken. An event waits in the stores of the drives
    /// `waiting`, as each process that was had end said.
    Taken { lock: Lock, waiting: Vec<String> },
    /// Another process holds the lock. It `cannot_end` where it is of a
    /// timber that knows no ask to end.
    Held { cannot_end: bool },
}

/// Whether the serving lock in `state` is free, taken and let go at once; a
/// lock that cannot be opened is free, and what starts then says why.
pub fn free(state: &Path) -> bool {
    match host::serving_lock(state) {
        Ok(lock) => match lock.try_lock() {
            Ok(()) => {
                drop(Lock(lock));
                true
            }
            Err(_) => false,
        },
        Err(_) => true,
    }
}

/// The serving lock in `state` taken by a process of `version`, empty for
/// none, asked for until `wait` has passed. One that a service manager
/// started, where it is `managed`, has a holder end as the module says, and
/// waits `wait` from an ask that the holder took.
pub fn take(state: &Path, version: &str, managed: bool, wait: Duration) -> SeamResult<Took> {
    let lock = host::serving_lock(state)?;
    let mut holder = Holder::none(state, version, wait);
    loop {
        match lock.try_lock() {
            Ok(()) => {
                return Ok(Took::Taken {
                    lock: Lock(lock),
                    waiting: holder.waiting.into_iter().collect(),
                })
            }
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(e)) => {
                let path = state.join(host::SERVING);
                return Err(SeamError::unreadable(
                    &Source::host(&path),
                    path.display().to_string(),
                    Some(e.to_string()),
                ));
            }
        }
        if Instant::now() >= holder.until {
            return Ok(Took::Held {
                cannot_end: holder.cannot_end,
            });
        }
        if managed {
            holder.look();
        }
        thread::sleep(POLL);
    }
}

/// The process that holds the lock, as a service manager's start knows it.
struct Holder<'a> {
    state: &'a Path,
    version: &'a str,
    wait: Duration,
    /// When the last ask of a holder may be made.
    asks_until: Instant,
    /// When the lock is given up.
    until: Instant,
    /// The connection to the holder, open while the same one runs.
    asking: Option<Asking>,
    waiting: BTreeSet<String>,
    cannot_end: bool,
}

impl Holder<'_> {
    fn none<'a>(state: &'a Path, version: &'a str, wait: Duration) -> Holder<'a> {
        let until = Instant::now() + wait;
        Holder {
            state,
            version,
            wait,
            asks_until: until,
            until,
            asking: None,
            waiting: BTreeSet::new(),
            cannot_end: false,
        }
    }

    /// The holder looked at: where it is another than the last look's, asked
    /// one time to end, unless a service manager started it, it is newer, or
    /// this process has no version, which ends none.
    fn look(&mut self) {
        if self.asking.as_mut().is_some_and(|asking| !asking.closed()) {
            return;
        }
        self.asking = None;
        let now = Instant::now();
        if now >= self.asks_until {
            return;
        }
        // A process that knows no ask to end marks no run, and a connection
        // starts its idle time again, so it is left alone.
        if !self
            .state
            .join(FOLDER)
            .join(weir_resident::run::FILE)
            .exists()
        {
            self.cannot_end = true;
            return;
        }
        let Ok(Some(mut asking)) = Asking::open(self.state, self.until - now) else {
            return;
        };
        let hello = asking.hello();
        self.cannot_end = hello.protocol < TAKES_OVER;
        let own = Version::parse(self.version);
        let leaves = hello.managed || own.is_none() || Version::parse(&hello.version) > own;
        if !self.cannot_end && !leaves {
            let asked = Instant::now();
            let left = self.until.saturating_duration_since(asked);
            if let Handed::Ends(waiting) = asking.take_over(self.version, true, left) {
                self.waiting.extend(waiting);
                self.until = asked + self.wait;
            }
        }
        self.asking = Some(asking);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::Arc;

    use tempfile::TempDir;

    use super::*;
    use crate::profiles::drive_store::drive::stand_in::{
        hello, refusal, until, waiting, Does, StandIn,
    };

    /// A wait that no step of a test reaches.
    const LONG: Duration = Duration::from_secs(60);

    /// A wait that a test lets pass.
    const SHORT: Duration = Duration::from_millis(300);

    const ASK: &str = r#"{"take_over":{"version":"0.51.0","managed":true}}"#;

    /// A state folder whose serving lock the test holds.
    fn held() -> (TempDir, Lock) {
        let state = TempDir::new().unwrap();
        let lock = host::serving_lock(state.path()).unwrap();
        lock.try_lock().unwrap();
        (state, Lock(lock))
    }

    /// The mark of a run, which a process of protocol 9 or later leaves.
    fn marked(state: &TempDir) {
        fs::create_dir_all(state.path().join("resident")).unwrap();
        fs::write(state.path().join("resident/run"), "").unwrap();
    }

    fn refuses(_: &str) -> Does {
        refusal("it runs on")
    }

    /// What a start of 0.51.0 by a service manager gets within `wait`.
    fn managed(state: &TempDir, wait: Duration) -> Took {
        take(state.path(), "0.51.0", true, wait).unwrap()
    }

    fn assert_held(took: Took, expected: bool) {
        match took {
            Took::Held { cannot_end } => assert_eq!(cannot_end, expected),
            Took::Taken { .. } => panic!("the lock was taken from its holder"),
        }
    }

    fn assert_taken(took: Took, expected: &[&str]) {
        match took {
            Took::Taken { waiting, .. } => assert_eq!(waiting, expected),
            Took::Held { .. } => panic!("the lock was not taken"),
        }
    }

    #[test]
    fn a_commands_process_that_ends_lets_the_lock_go_to_the_service_managers() {
        let (state, lock) = held();
        marked(&state);
        let first = StandIn::start(state.path(), hello(9, "0.51.0", false), Some(lock), |_| {
            waiting(&["d1"])
        });
        assert_taken(managed(&state, LONG), &["d1"]);
        assert_eq!(first.heard(), [ASK]);
    }

    #[test]
    fn a_holder_is_asked_one_time() {
        let (state, _lock) = held();
        marked(&state);
        let holder = StandIn::start(state.path(), hello(9, "0.50.0", false), None, refuses);
        assert_held(managed(&state, SHORT), false);
        assert_eq!(holder.heard(), [ASK]);
        assert_eq!(holder.connections(), 1);
    }

    #[test]
    fn a_new_holder_is_asked_once_too() {
        let (state, lock) = held();
        marked(&state);
        let first = StandIn::start(state.path(), hello(9, "0.51.0", false), None, |_| {
            waiting(&["d2"])
        });
        let first = Arc::new(first);
        let folder = state.path().to_path_buf();
        let ended = Arc::clone(&first);
        // The next holder has the lock before the start under test can.
        let second = thread::spawn(move || {
            until(|| ended.is_gone());
            StandIn::start(&folder, hello(9, "", false), Some(lock), |_| {
                waiting(&["d1"])
            })
        });
        assert_taken(managed(&state, LONG), &["d1", "d2"]);
        assert_eq!(first.heard(), [ASK]);
        assert_eq!(second.join().unwrap().heard(), [ASK]);
    }

    #[test]
    fn a_service_managers_process_and_a_newer_one_are_asked_nothing() {
        for hello in [hello(9, "0.50.0", true), hello(9, "0.52.0", false)] {
            let (state, _lock) = held();
            marked(&state);
            let holder = StandIn::start(state.path(), hello, None, refuses);
            assert_held(managed(&state, SHORT), false);
            assert_eq!(holder.heard(), Vec::<String>::new());
            assert_eq!(holder.connections(), 1);
        }
    }

    #[test]
    fn a_start_of_no_version_asks_nothing() {
        let (state, _lock) = held();
        marked(&state);
        let holder = StandIn::start(state.path(), hello(9, "", false), None, refuses);
        assert_held(take(state.path(), "", true, SHORT).unwrap(), false);
        assert_eq!(holder.heard(), Vec::<String>::new());
    }

    #[test]
    fn a_holder_that_marks_no_run_is_not_connected_to() {
        let (state, _lock) = held();
        let holder = StandIn::start(state.path(), hello(8, "", false), None, refuses);
        assert_held(managed(&state, SHORT), true);
        assert_eq!(holder.connections(), 0);
    }

    #[test]
    fn an_older_protocol_beside_a_mark_that_was_left_is_asked_nothing() {
        let (state, _lock) = held();
        marked(&state);
        let holder = StandIn::start(state.path(), hello(8, "", false), None, refuses);
        assert_held(managed(&state, SHORT), true);
        assert_eq!(holder.heard(), Vec::<String>::new());
    }

    #[test]
    fn a_holder_that_never_answers_holds_the_start_no_longer_than_its_wait() {
        let (state, _lock) = held();
        marked(&state);
        let holder = StandIn::start(state.path(), hello(9, "0.51.0", false), None, |_| {
            Does::Nothing
        });
        let began = Instant::now();
        assert_held(managed(&state, SHORT), false);
        assert!(began.elapsed() >= SHORT);
        assert_eq!(holder.heard(), [ASK]);
    }

    #[test]
    fn the_lock_let_go_within_the_wait_is_taken() {
        let (state, lock) = held();
        marked(&state);
        let _holder = StandIn::start(state.path(), hello(9, "0.51.0", true), None, refuses);
        let lets_go = thread::spawn(move || {
            thread::sleep(MOMENT * 2);
            drop(lock);
        });
        assert_taken(managed(&state, LONG), &[]);
        lets_go.join().unwrap();
    }

    #[test]
    fn a_commands_start_asks_for_the_lock_alone() {
        let (state, lock) = held();
        marked(&state);
        let holder = StandIn::start(state.path(), hello(9, "0.50.0", false), None, refuses);
        assert_held(take(state.path(), "0.51.0", false, SHORT).unwrap(), false);
        assert_eq!(holder.connections(), 0);
        assert!(!free(state.path()));
        drop(lock);
        assert!(free(state.path()));
        assert_taken(take(state.path(), "0.51.0", false, SHORT).unwrap(), &[]);
    }
}
