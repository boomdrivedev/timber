//! The workflows that a CI service runs timber by, one profile for each
//! service. A command that writes or reads a service's workflow names its
//! profile, since the choice of the service is the command's own and the
//! policy's `runs` (each-tool-takes-github-where-it-already-makes-a-choice).
//! No seam stands before them, as none does before [`super::setup`]'s. A
//! target asks one whether its service runs an installation, so that the
//! service's name is written here alone.

pub mod github;
