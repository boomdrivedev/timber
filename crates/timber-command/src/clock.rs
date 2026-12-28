//! The system's clock, which the library reads here alone. In the
//! library's unit tests it reads [`MOMENT`], and no real clock
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::time::SystemTime;

/// The moment now, by the system's clock.
#[cfg(not(test))]
pub(crate) fn now() -> SystemTime {
    SystemTime::now()
}

/// [`MOMENT`], in a unit test.
#[cfg(test)]
pub(crate) fn now() -> SystemTime {
    std::time::UNIX_EPOCH + std::time::Duration::from_secs(MOMENT)
}

/// The one moment the library's unit tests read the system's clock at,
/// 2026-12-03T12:34:56Z, in seconds since the Unix epoch.
#[cfg(test)]
pub(crate) const MOMENT: u64 = 1_796_301_296;
