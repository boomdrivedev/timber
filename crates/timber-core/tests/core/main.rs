//! The core's tests over the fakes, in one binary: each seam a fake, the
//! history a scratch repository in git, which the core reads and pushes
//! to with git (rule logic-is-tested-as-units-and-few-tests-run-the-binary).

mod common;
mod world;

mod actions;
mod after;
mod apply;
mod cache;
mod carry;
mod check;
mod claim;
mod counted;
mod domain;
mod follow;
mod history;
mod in_force;
mod machines;
mod notes;
mod promotion;
mod prune;
mod publish;
mod push;
mod record;
mod render;
mod soak;
mod standing;
mod status;
mod stored;
mod verify;
mod version;
