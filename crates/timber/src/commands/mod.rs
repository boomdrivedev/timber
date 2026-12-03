//! One module per command: its arguments, the one question it puts to
//! the core, and its answer as text
//! (every-surface-renders-the-one-cores-answer). A command reads the
//! asker's time from the clock and hands it to the core, which reads
//! none.

pub mod apply;
pub mod policy;
pub mod promote;
pub mod prune;
pub mod publish;
pub mod push;
pub mod rebuild;
pub mod serve;
pub mod status;
pub mod sync;
pub mod verify;

#[cfg(test)]
mod command_line;

/// The moment asked, in seconds since the Unix epoch, by this host's
/// clock.
#[cfg(not(test))]
pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The moment asked in a unit test: [`MOMENT`], read from no clock
/// (logic-is-tested-as-units-and-few-tests-run-the-binary).
#[cfg(test)]
pub(crate) fn now() -> u64 {
    MOMENT
}

/// The one moment every command asks at in a unit test,
/// 2026-12-03T12:34:56Z.
#[cfg(test)]
pub(crate) const MOMENT: u64 = 1_796_301_296;
