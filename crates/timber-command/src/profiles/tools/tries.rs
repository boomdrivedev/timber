//! The tries of one state: a tool that did not take it is told again, after
//! longer and longer waits, until its time is over.

use std::time::{Duration, Instant};

/// How long one state is tried in all, and how long timber waits after each
/// try that failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    pub limit: Duration,
    pub waits: Vec<Duration>,
}

impl Default for Limits {
    /// One minute, and waits of 1, 2, 4, 8 and 16 seconds.
    fn default() -> Limits {
        Limits {
            limit: Duration::from_secs(60),
            waits: [1, 2, 4, 8, 16].map(Duration::from_secs).to_vec(),
        }
    }
}

/// The clock that the tries are held to: how long it has run, and a wait.
pub trait Clock {
    fn now(&self) -> Duration;
    fn wait(&self, wait: Duration);
}

/// The system's own clock.
pub struct System(Instant);

impl Default for System {
    fn default() -> System {
        System(Instant::now())
    }
}

impl Clock for System {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }

    fn wait(&self, wait: Duration) {
        std::thread::sleep(wait);
    }
}

/// `one` tried until it answers well, after each wait of `limits` in turn
/// and within its limit; what the last try answered otherwise. Each try is
/// handed how long it still has.
pub(crate) fn tries(
    limits: &Limits,
    clock: &dyn Clock,
    mut one: impl FnMut(&dyn Fn() -> Duration) -> Result<(), String>,
) -> Result<(), String> {
    let until = clock.now() + limits.limit;
    let left = || until.saturating_sub(clock.now());
    let mut waits = limits.waits.iter();
    loop {
        let Err(why) = one(&left) else {
            return Ok(());
        };
        match waits.next() {
            Some(wait) if *wait < left() => clock.wait(*wait),
            _ => return Err(why),
        }
    }
}
