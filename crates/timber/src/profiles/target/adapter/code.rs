//! timber's codes: the parts of timber's own code that a definition names
//! by `code`, each for a system where one run does not say enough
//! (timber-meets-each-system-through-an-adapter, its point 4). A code
//! holds no program, argument, variable or credential: its definition
//! names, under `runs`, each run the code asks for by its role, and the
//! code picks which run runs, fills the placeholders that only a read can
//! answer, and reads each run's answer.
//!
//! Each code declares here what the one reader checks a definition
//! against: each role it asks for, with the placeholders it fills there,
//! those it fills with a list, and whether the role runs in an apply
//! alone, where it may name the version; and each setting it reads, by
//! its name and its kind.

use super::definition::Kind;
use crate::profiles::target::github_release;

/// One run a code asks for, by its role.
#[derive(Debug, PartialEq, Eq)]
pub struct Role {
    /// The role's name, its key under `runs`.
    pub name: &'static str,
    /// The placeholders the code fills in this role.
    pub fills: &'static [&'static str],
    /// Those of them it fills with a list, one argument for each item,
    /// each standing as a whole argument.
    pub lists: &'static [&'static str],
    /// Whether the role runs in an apply alone, where it may name the
    /// version's placeholders.
    pub applies: bool,
}

/// What a code declares: its name, each role it asks for, and each
/// setting it reads with its kind.
#[derive(Debug, PartialEq, Eq)]
pub struct Declared {
    pub name: &'static str,
    pub roles: &'static [Role],
    pub settings: &'static [(&'static str, Kind)],
}

impl Declared {
    /// The role named `name`, where the code asks for one.
    pub fn role(&self, name: &str) -> Option<&'static Role> {
        self.roles.iter().find(|role| role.name == name)
    }
}

/// Every code timber holds.
pub const CODES: [&Declared; 1] = [&github_release::DECLARED];

/// The code named `name`, where timber holds one.
pub fn declared(name: &str) -> Option<&'static Declared> {
    CODES.into_iter().find(|code| code.name == name)
}
