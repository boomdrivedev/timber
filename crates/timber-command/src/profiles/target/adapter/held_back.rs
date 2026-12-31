//! What the programs of an installation see of the host's variables beside the
//! few that every program sees, and what timber says of them.
//!
//! A definition serves the installation that is live and a preview alike, and an
//! installation's table speaks of that installation alone, as the default
//! branch's policy writes it. So a variable is passed where the installation's own
//! `pass_env` names it, whichever branch wrote the version, and never by a
//! definition, whoever wrote that and whatever the variable is
//! (an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version@7ae9f7b3580e).
//!
//! An apply that goes well says on standard error what was held back. One whose
//! program fails says it beside the program's words, or, where nothing was held
//! back, what `pass_env` is for. A read whose program fails says what was held back
//! too, and nothing where nothing was. It names no cause, since a program fails for
//! many.

use std::collections::BTreeSet;
use std::io::Write;

use timber_seams::{CredentialName, Given, Installation, SeamError};
use timber_verify::policy::PASS_ENV;

use crate::profiles::run::{names, Tool, SEEN, SESSIONS};

/// The part of the reference that says what a run sees.
pub(crate) const PAGE: &str = "https://timber.dev/guides/integrations/targets/#what-a-run-sees";

/// The variables of the host's that are named for the programs of an
/// installation: those of `table`, its own `pass_env`, less, where `given` is for a
/// bolt's version, each that is a credential's name in the policy.
pub(crate) fn passed<'a>(table: &'a [String], given: &Given) -> Vec<&'a str> {
    let is_withheld = |name: &str| given.withheld().is_some_and(|names| is_in(names, name));
    let table = table.iter().map(String::as_str);
    table.filter(|name| !is_withheld(name)).collect()
}

/// `git` where it writes or reads the tree of a version: for a bolt's, whose
/// attributes pick the filters that git runs, it sees what the version's programs
/// see ([`passed`]).
pub(crate) fn git(git: &Tool, table: &[String], given: &Given) -> Tool {
    match given.withheld() {
        Some(_) => git.clone().seeing(passed(table, given)),
        None => git.clone(),
    }
}

fn is_in(credentials: &BTreeSet<CredentialName>, name: &str) -> bool {
    credentials.iter().any(|one| one.as_str() == name)
}

/// The variables that an installation's programs do not see though the adapter
/// names them and the host sets them, and where to name them.
pub(crate) struct HeldBack<'a> {
    names: Vec<&'a str>,
    installation: &'a Installation,
    adapter: &'a str,
    is_a_bolts: bool,
}

impl<'a> HeldBack<'a> {
    /// None yet, for a program of `installation` through `adapter`.
    pub fn none(installation: &'a Installation, adapter: &'a str) -> HeldBack<'a> {
        HeldBack {
            names: Vec::new(),
            installation,
            adapter,
            is_a_bolts: false,
        }
    }

    /// Those of `by_it`, which the adapter names, that `table` does not. One that
    /// every program sees, that each terminal sets ([`SESSIONS`]) or that timber sets
    /// itself, as `is_set` says, is not among them, nor, for a bolt's version, a credential's name, which `pass_env` passes
    /// to none.
    pub fn of(
        self,
        by_it: impl IntoIterator<Item = &'a str>,
        table: &[String],
        given: &Given,
        is_set: impl Fn(&str) -> bool,
    ) -> HeldBack<'a> {
        let credentials = given.withheld();
        let is_held = |name: &&str| {
            !SEEN.iter().any(|seen| names(seen, name))
                && !SESSIONS.contains(name)
                && !table.iter().any(|named| named == name)
                && !credentials.is_some_and(|names| is_in(names, name))
                && !is_set(name)
                && std::env::var_os(name).is_some()
        };
        HeldBack {
            names: by_it.into_iter().filter(is_held).collect(),
            is_a_bolts: credentials.is_some(),
            ..self
        }
    }

    /// What was held back and where to name it; none where nothing was.
    pub fn line(&self) -> Option<String> {
        if self.names.is_empty() {
            return None;
        }
        let Installation { name, channel, .. } = self.installation;
        let component = channel.component.as_ref();
        let of = component.map_or_else(String::new, |component| format!("{component}."));
        Some(format!(
            "timber held back {} from the {}version on {}: to pass one, name it in \
             {PASS_ENV} of [installations.{of}{name}.target.{}], in the default branch's policy",
            self.names.join(", "),
            if self.is_a_bolts { "bolt's " } else { "" },
            channel.name,
            self.adapter,
        ))
    }

    /// The line on standard error, where something was held back.
    pub fn say(&self) {
        if let Some(line) = self.line() {
            // A closed standard error takes no deploy down.
            let _ = writeln!(std::io::stderr().lock(), "{line}");
        }
    }

    /// `not` with timber's words after the program's own, where it is of a
    /// program that ran and failed; any other as it is.
    pub fn beside(&self, not: SeamError) -> SeamError {
        match &not {
            SeamError::Unreadable(u) if u.ended.is_some() => self.beside_words(not),
            _ => not,
        }
    }

    /// [`beside`](HeldBack::beside) of a read, whose failure keeps the program's
    /// words alone where nothing was held back.
    pub fn beside_a_read(&self, not: SeamError) -> SeamError {
        match self.names.is_empty() {
            true => not,
            false => self.beside(not),
        }
    }

    /// [`beside`](HeldBack::beside) of a refusal whose words are a program's.
    pub fn beside_refusal(&self, not: SeamError) -> SeamError {
        match &not {
            SeamError::Refused(_) => self.beside_words(not),
            _ => self.beside(not),
        }
    }

    fn beside_words(&self, mut not: SeamError) -> SeamError {
        let said = match &mut not {
            SeamError::Unreadable(u) => &mut u.said,
            SeamError::Refused(r) => &mut r.said,
            SeamError::Absent(_) => return not,
        };
        let line = self.line().unwrap_or_else(|| {
            format!("a program sees few of the host's variables, and {PASS_ENV} names more for it")
        });
        let words = said.take().map_or_else(String::new, |said| said + "\n");
        *said = Some(format!("{words}{line}: {PAGE}"));
        not
    }
}
