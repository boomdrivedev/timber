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
//!
//! The adapter over a definition that names a code hands it current,
//! report and apply, each once the table is read, the checkout's
//! repository is read and the operation is begun, its credentials read;
//! an apply once the index is read, the checkout checked at its revision
//! where the definition says so, and the version's files and notes
//! written. Where the code keeps the version's moves beside it, the adapter
//! hands it a version that runs already too. desired and credentials stay the adapter's.

use std::ffi::OsStr;
use std::path::Path;

use timber_core::stored::Reach;
use timber_seams::{
    Digest, IndexMeta, Installation, RepositoryName, Running, SeamResult, Source, Verified,
};

use super::definition::Kind;
use super::runs::{Answer, Applying, Fill, Operation};
use super::table::Table;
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
    /// Whether the role changes what is there, so that its failure is a deploy's
    /// and no read's.
    pub writes: bool,
}

/// What a code declares: its name, each role it asks for, each setting it
/// reads with its kind, and the maker of the code itself.
pub struct Declared {
    pub name: &'static str,
    pub roles: &'static [Role],
    pub settings: &'static [(&'static str, Kind)],
    pub make: fn() -> Box<dyn Code>,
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

/// The code named `name`, as timber holds it, where it holds one.
pub fn made(name: &str) -> Option<Box<dyn Code>> {
    declared(name).map(|code| (code.make)())
}

/// What a code reads, picks and runs for current, report and apply: it
/// holds no program, argument, variable or credential, and reaches its
/// system only through the runs its definition names by role.
pub trait Code {
    /// The index of the version the installation runs.
    fn current(&self, handed: &Handed<'_>) -> SeamResult<Digest>;

    /// The index of the version the installation runs, and when it
    /// converged.
    fn report(&self, handed: &Handed<'_>) -> SeamResult<Running>;

    /// The verified version applied, and one line in timber's words that says
    /// what was not done, none where all was: the report that follows holds
    /// it.
    fn apply(&self, handed: &Handed<'_>, applied: &Applied<'_>) -> SeamResult<Option<String>>;

    /// Whether an installation of `table` keeps its version's moves beside it.
    fn keeps(&self, _table: &Table) -> bool {
        false
    }

    /// The moves and the proof of the version, which runs already, kept beside
    /// it, with no more of it written; and the line, as [`Code::apply`]
    /// answers it. The version's notes are not written for it.
    fn keep(&self, _handed: &Handed<'_>, _applied: &Applied<'_>) -> SeamResult<Option<String>> {
        Ok(None)
    }
}

/// What the adapter hands its code for each operation: the installation's
/// table as read, the installation, what the adapter finds a version by
/// its tag through, its own (a-published-version-stays-where-it-was-published),
/// the checkout's repository, the source the adapter's answers name, and
/// the operation's runs by role.
pub struct Handed<'a> {
    pub table: &'a Table,
    pub installation: &'a Installation,
    pub reach: Reach<'a>,
    pub repository: &'a RepositoryName,
    pub source: &'a Source,
    pub roles: Roles<'a>,
}

/// What an apply hands its code beside: the verified version, its index
/// read by digest, and the folder holding its files, each under its
/// output's name.
pub struct Applied<'a> {
    pub version: &'a Verified,
    pub index: &'a IndexMeta,
    pub files: &'a Path,
}

/// The operation's runs by role, as its code runs them: for an apply, the
/// version handed to each.
pub struct Roles<'a> {
    operation: &'a Operation<'a>,
    applying: Option<&'a Applying<'a>>,
}

impl<'a> Roles<'a> {
    pub(crate) fn new(operation: &'a Operation<'a>, applying: Option<&'a Applying<'a>>) -> Self {
        Roles {
            operation,
            applying,
        }
    }

    /// The definition's run of `role`, filled with `fills`, run as every
    /// run of the operation is, and how it exited and what it printed.
    pub(crate) fn run(&self, role: &str, fills: &[(&str, Fill)]) -> SeamResult<Answer> {
        self.operation.role(role, fills, self.applying)
    }

    /// The credential the operation hands its runs in `variable`, where
    /// it hands one there.
    pub fn handed(&self, variable: &str) -> Option<&OsStr> {
        self.operation.handed(variable)
    }

    /// The source the operation's answers name.
    pub fn source(&self) -> &Source {
        self.operation.source()
    }

    /// The file holding the version's notes, which an apply's runs are
    /// handed as `{{notes}}`, where the definition names them.
    pub fn notes(&self) -> Option<&Path> {
        self.applying.and_then(|applying| applying.notes)
    }
}
