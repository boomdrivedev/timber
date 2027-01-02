//! The core's tests over the fakes, in one binary: each seam a fake, the
//! history a scratch repository in git, which the core reads and pushes
//! to with git (rule logic-is-tested-as-units-and-few-tests-run-the-binary).

mod common;
mod computer;
mod world;

mod actions;
mod after;
mod apply;
mod cache;
mod carry;
mod causes;
mod check;
mod checks;
mod claim;
mod counted;
mod declared;
mod domain;
mod follow;
mod followed;
mod given;
mod governed;
mod heads;
mod history;
mod in_force;
mod machines;
mod moved;
mod moves;
mod named;
mod notes;
mod promotion;
mod prune;
mod publish;
mod push;
mod qualify;
mod reading;
mod record;
mod release;
mod render;
mod results;
mod runs;
mod setup;
mod soak;
mod standing;
mod status;
mod stored;
mod times;
mod touch;
mod verify;
mod version;
mod waiting;
mod way_back;
mod withdrawn;
