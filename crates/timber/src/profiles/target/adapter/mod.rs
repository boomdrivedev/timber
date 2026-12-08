//! Adapters: an environment's target reached through a definition in
//! TOML of the programs its apply runs, its settings, its credentials and
//! how it reads what runs, timber's own, the host's or the repository's
//! (timber-meets-each-system-through-an-adapter). [`definition`] is the
//! one reader of a definition, [`table`] reads an environment's table
//! against it, and [`runs`] runs its runs.

pub mod definition;
pub mod runs;
pub mod table;
