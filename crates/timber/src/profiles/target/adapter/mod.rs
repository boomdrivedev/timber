//! Adapters: an environment's target reached through a definition in
//! TOML of the programs its apply runs, its settings, its credentials and
//! how it reads what runs, timber's own, the host's or the repository's
//! (timber-meets-each-system-through-an-adapter). [`definition`] is the
//! one reader of a definition.

pub mod definition;
