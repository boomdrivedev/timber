//! One module per command: its arguments, the one question it puts to
//! the core, and its answer as text
//! (every-surface-renders-the-one-cores-answer).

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
