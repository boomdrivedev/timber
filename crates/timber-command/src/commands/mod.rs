//! One module per command: its arguments, the one question it puts to
//! the core, and its answer as text
//! (every-surface-renders-the-one-cores-answer). A command reads the
//! asker's time from the clock and hands it to the core, which reads
//! none.

pub mod apply;
mod asked;
pub mod check;
pub mod follow;
mod in_aws;
pub mod init;
pub mod keys;
pub mod ledger;
pub mod of_host;
mod params;
pub mod policy;
pub mod promote;
pub mod prune;
pub mod publish;
pub mod push;
pub mod qualify;
pub mod rebuild;
pub mod serve;
pub mod signed_file;
pub mod status;
pub mod sync;
pub mod verify;
mod worktree;

#[cfg(test)]
mod command_line;

/// The moment asked, in seconds since the Unix epoch, by the library's
/// clock: the host's, and [`MOMENT`] in a unit test, which reads no real
/// clock (logic-is-tested-as-units-and-few-tests-run-the-binary).
pub(crate) fn now() -> u64 {
    crate::clock::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

#[cfg(test)]
pub(crate) use crate::clock::MOMENT;
