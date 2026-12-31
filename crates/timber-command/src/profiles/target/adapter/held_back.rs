//! What the programs of an installation see of the host's variables beside the
//! few that every program sees, and what timber says of them.
//!
//! A definition serves the installation that is live and a preview alike, and an
//! installation's table speaks of that installation alone, as the default
//! branch's policy writes it. So for a version that a bolt wrote, what proves who
//! runs it ([`PROVES`]) is passed where the installation's own `pass_env` names
//! it, and never by a definition, whoever wrote that
//! (an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version@7ae9f7b3580e).
//!
//! An apply that goes well says on standard error what was held back. One whose
//! program fails says it beside the program's words, or, where nothing was held
//! back, what `pass_env` is for. It names no cause, since a program fails for
//! many.

use std::io::Write;

use timber_seams::{Given, Installation, SeamError};
use timber_verify::policy::PASS_ENV;

use super::table::Named;
use super::PROVES;
use crate::profiles::run::names;

/// The part of the reference that says what a run sees.
pub(crate) const PAGE: &str = "https://timber.dev/guides/integrations/targets/#what-a-run-sees";

/// Whether `name` is a variable that proves who runs a program.
fn proves(name: &str) -> bool {
    PROVES.iter().any(|one| names(one, name))
}

/// The variables of the host's that are named for the programs of an
/// installation: those of `by_it`, which the adapter names, and those of `table`,
/// the installation's own `pass_env`. Where `given` is for a bolt's version, none
/// that proves who runs it is there by the adapter's word.
pub(crate) fn passed<'a>(
    by_it: impl IntoIterator<Item = &'a str>,
    table: &'a [String],
    given: &Given,
) -> Vec<&'a str> {
    let bolts = given.withheld().is_some();
    let by_it = by_it.into_iter().filter(|name| !(bolts && proves(name)));
    by_it.chain(table.iter().map(String::as_str)).collect()
}

/// The variables that an installation's programs do not see though the adapter
/// names them and the host sets them, and where to name them.
pub(crate) struct HeldBack<'a> {
    names: Vec<&'a str>,
    installation: &'a Installation,
    adapter: &'a str,
}

impl<'a> HeldBack<'a> {
    /// None yet, for a program of `installation` through `adapter`.
    pub fn none(installation: &'a Installation, adapter: &'a str) -> HeldBack<'a> {
        HeldBack {
            names: Vec::new(),
            installation,
            adapter,
        }
    }

    /// Those that [`passed`] leaves out of the same `by_it`, `table` and `given`.
    /// One that timber sets itself, as `is_set` says, is not among them, nor a
    /// credential's name, which `pass_env` passes to no bolt's version.
    pub fn of(
        self,
        by_it: impl IntoIterator<Item = &'a str>,
        table: &[String],
        given: &Given,
        is_set: impl Fn(&str) -> bool,
    ) -> HeldBack<'a> {
        let Some(credentials) = given.withheld() else {
            return self;
        };
        let is_held = |name: &&str| {
            proves(name)
                && !table.iter().any(|named| named == name)
                && !credentials.iter().any(|one| one.as_str() == *name)
                && !is_set(name)
                && std::env::var_os(name).is_some()
        };
        HeldBack {
            names: by_it.into_iter().filter(is_held).collect(),
            ..self
        }
    }

    /// What was held back and where to name it; none where nothing was.
    pub fn line(&self) -> Option<String> {
        if self.names.is_empty() {
            return None;
        }
        Some(format!(
            "timber held back {} from the bolt's version on {}: to pass one, name it in \
             {PASS_ENV} of target.{} of {}, in the default branch's policy",
            self.names.join(", "),
            self.installation.channel.name,
            self.adapter,
            Named(self.installation),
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
