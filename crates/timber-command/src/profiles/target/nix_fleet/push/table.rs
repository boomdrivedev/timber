//! The installation's `clan` table, read at every operation of the
//! target: `machine`, the machine's name in the fleet's inventory, and
//! `closure`, the component's output whose file names the machine's
//! closure, both required strings; `pass_env`, the host's variables that the
//! runs see beside those that clan needs; and no other key. The machine is
//! reached as the fleet reaches it, so no host, user, key or credential
//! is read from the table (timber-keeps-no-credential).

use std::fmt;

use serde_json::Value;
use timber_seams::{Installation, OutputName, SeamError, SeamResult, Source};
use timber_verify::policy::PASS_ENV;

use super::PROFILE;
use crate::profiles::target::adapter::table::named_in;

/// The key naming the machine.
pub(super) const MACHINE: &str = "machine";

/// The key naming the closure's output.
pub(super) const CLOSURE: &str = "closure";

/// What an installation's table names: the machine, the closure's output, and
/// the host's variables that its runs see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Table {
    pub machine: String,
    pub closure: OutputName,
    pub pass_env: Vec<String>,
}

/// An installation as an answer names it: by its name and its component.
pub(super) struct Named<'a>(pub &'a Installation);

impl fmt::Display for Named<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let installation = self.0;
        write!(
            f,
            "installation {} of {}",
            installation.name,
            installation.channel.component_name()
        )
    }
}

impl Table {
    /// `installation`'s settings read as the table, or unreadable naming
    /// the installation and the first key found wanting: one the target
    /// does not read, with the two it reads, or a required one missing,
    /// no string, or naming nothing. A machine's name is letters, digits,
    /// `-` and `_`, beginning with a letter or a digit, as it is a part
    /// of a Nix attribute path and an argument of clan's.
    pub fn read(installation: &Installation, source: &Source) -> SeamResult<Table> {
        let named = Named(installation);
        let wanting = |key: &str, said: String| {
            SeamError::unreadable(source, format!("setting {key} of {named}"), Some(said))
        };
        let Some(settings) = installation.settings.as_object() else {
            return Err(SeamError::unreadable(
                source,
                format!("the {PROFILE} table of {named}"),
                Some(format!(
                    "it is {}, and the {PROFILE} target reads a table naming {MACHINE} and \
                     {CLOSURE}",
                    installation.settings
                )),
            ));
        };
        let known = [MACHINE, CLOSURE, PASS_ENV];
        if let Some(key) = settings.keys().find(|k| !known.contains(&k.as_str())) {
            return Err(wanting(
                key,
                format!(
                    "the {PROFILE} target reads {MACHINE}, {CLOSURE} and {PASS_ENV} and no setting {key}; \
                     clan reaches the machine as the fleet's own inventory names it, with this \
                     host's own ssh"
                ),
            ));
        }
        let text = |key: &str, what: &str| match settings.get(key) {
            None => Err(wanting(
                key,
                format!("the table names no {key}, which is required: {what}"),
            )),
            Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
            Some(other) => Err(wanting(key, format!("{key} is {other}, and names {what}"))),
        };
        let machine = text(MACHINE, "the machine's name in the fleet")?;
        let closure = text(CLOSURE, "the output whose file names the machine's closure")?;
        if let Some(problem) = machine_problem(&machine) {
            return Err(wanting(
                MACHINE,
                format!(
                    "{MACHINE} is {machine:?}, and a machine is named by letters, digits, `-` \
                     and `_`: {problem}"
                ),
            ));
        }
        let pass_env = settings.get(PASS_ENV).map_or(Ok(Vec::new()), named_in);
        Ok(Table {
            machine,
            closure: OutputName::new(closure),
            pass_env: pass_env.map_err(|why| wanting(PASS_ENV, format!("the table {why}")))?,
        })
    }
}

/// What keeps `machine` from naming a machine: a first character that is
/// no letter or digit, or another that is no letter, digit, `-` or `_`.
fn machine_problem(machine: &str) -> Option<String> {
    if !machine.starts_with(|c: char| c.is_ascii_alphanumeric()) {
        return Some("it begins with no letter or digit".into());
    }
    machine
        .chars()
        .find(|&c| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .map(|c| format!("it holds `{c}`"))
}

#[cfg(test)]
mod tests {
    use timber_seams::{ChannelId, ChannelName, ComponentName, InstallationName, Seam};

    use super::*;

    fn source() -> Source {
        Source::new(Seam::Target, PROFILE)
    }

    fn srv(settings: Value) -> Installation {
        Installation {
            name: InstallationName::new("srv"),
            channel: ChannelId::new(
                Some(ComponentName::new("swancloud-srv")),
                ChannelName::new("stable"),
            ),
            waits: true,
            settings,
        }
    }

    // Requirement: A table that breaks its form is unreadable, naming the
    // key

    /// Each case of `wrong/`, a clan table with one kind of refusal,
    /// read for its installation and the answer compared with its
    /// snapshot (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn each_wrong_table_answers_as_its_snapshot() {
        insta::with_settings!({ prepend_module_to_snapshot => false }, {
            insta::glob!("wrong/*.toml", |case| {
                let read = Table::read(&srv(timber_fakes::wrong::settings(case)), &source());
                insta::assert_snapshot!(timber_fakes::wrong::answers([("read".to_string(), read)]));
            });
        });
    }
}
