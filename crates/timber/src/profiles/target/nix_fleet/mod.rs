//! The Nix fleet's target profiles: a fleet's machines, each an
//! installation, converged on the one closure a version names. [`push`]
//! converges one machine from the host that holds its key, with the
//! fleet's own deploy tool; a pull profile, each machine reading its own
//! channel, takes its place beside it
//! (an-environment-kinds-instances-are-the-targets-roster). Each reads
//! the version's closure through the family's
//! [`nix_closure`](super::nix_closure), so none calls another
//! (each-seam-is-reached-through-one-interface).

pub mod push;
