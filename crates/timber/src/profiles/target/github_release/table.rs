//! The installation's `github_release` table, read at every operation of
//! the target: `credential`, the name of the host's credential its
//! `[credentials]` gives the path of; and `assets`, the component's
//! outputs whose file artifacts the release carries, each under its
//! output's name, possibly none. Both are required, and no other key is
//! read, so no token, path, host or repository sits in the table
//! (timber-keeps-no-credential). A key found wanting is named with the
//! two the table reads, and a value that may be a credential is in no
//! words.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::Value;
use timber_seams::{Installation, OutputName, SeamError, SeamResult, Source};

use super::PROFILE;

/// The key naming the host's credential.
pub(super) const CREDENTIAL: &str = "credential";

/// The key naming the outputs the release carries as its assets.
pub(super) const ASSETS: &str = "assets";

/// What an installation's table names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Table {
    pub credential: String,
    pub assets: Vec<OutputName>,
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

/// The words every refusal of the table ends with.
fn reads() -> String {
    format!("the {PROFILE} target reads {CREDENTIAL} and {ASSETS}")
}

impl Table {
    /// `installation`'s settings read as the table, or unreadable naming
    /// the installation, the first key found wanting and the two the table
    /// reads: one the target does not read, or a required one missing or
    /// of another form.
    pub fn read(installation: &Installation, source: &Source) -> SeamResult<Table> {
        let named = Named(installation);
        let wanting = |key: &str, said: String| {
            SeamError::unreadable(
                source,
                format!("setting {key} of {named}"),
                Some(format!("{said}; {}", reads())),
            )
        };
        let Some(settings) = installation.settings.as_object() else {
            return Err(SeamError::unreadable(
                source,
                format!("the {PROFILE} table of {named}"),
                Some(format!("the settings are no table, and {}", reads())),
            ));
        };
        let known = [CREDENTIAL, ASSETS];
        if let Some(key) = settings.keys().find(|k| !known.contains(&k.as_str())) {
            return Err(wanting(
                key,
                format!(
                    "the table names {key}, which the {PROFILE} target does not read: the token \
                     is the host's, named by {CREDENTIAL} in the host's [credentials], and the \
                     release is the checkout's repository's on github.com"
                ),
            ));
        }
        let what = "name of a credential the host's [credentials] gives";
        let credential = match settings.get(CREDENTIAL) {
            None => {
                return Err(wanting(
                    CREDENTIAL,
                    format!("the table names no {CREDENTIAL}, which is required: a {what}"),
                ))
            }
            Some(Value::String(text)) => match credential_problem(text) {
                None => text.clone(),
                Some(problem) => {
                    return Err(wanting(
                        CREDENTIAL,
                        format!("{CREDENTIAL} is no {what}: {problem}"),
                    ))
                }
            },
            Some(_) => {
                return Err(wanting(
                    CREDENTIAL,
                    format!("{CREDENTIAL} is no {what}: it is not a string"),
                ))
            }
        };
        let what = "list of the component's outputs the release carries as its assets";
        let assets = match settings.get(ASSETS) {
            None => {
                return Err(wanting(
                    ASSETS,
                    format!(
                        "the table names no {ASSETS}, which is required: a {what}, `[]` for a \
                         release of notes alone"
                    ),
                ))
            }
            Some(value) => assets(value)
                .map_err(|problem| wanting(ASSETS, format!("{ASSETS} is no {what}: {problem}")))?,
        };
        Ok(Table { credential, assets })
    }
}

/// What keeps `credential` from being a credential's name: nothing, or
/// whitespace.
fn credential_problem(credential: &str) -> Option<String> {
    if credential.is_empty() {
        return Some("it is empty".into());
    }
    credential
        .chars()
        .any(char::is_whitespace)
        .then(|| "it holds whitespace".into())
}

/// `value` read as a list of output names, possibly empty, each named
/// once and each a name GitHub keeps as it is given; what keeps it from
/// being one, by the items' places, otherwise.
fn assets(value: &Value) -> Result<Vec<OutputName>, String> {
    let Value::Array(items) = value else {
        return Err("it is not a list".into());
    };
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let mut names = Vec::new();
    for (place, item) in (1..).zip(items) {
        let name = match item {
            Value::String(name) if !name.is_empty() => name.as_str(),
            _ => return Err(format!("its item {place} is no output's name")),
        };
        if let Some(problem) = renamed(name) {
            return Err(format!(
                "its item {place}, {name:?}, {problem}, which GitHub would rename: an asset's \
                 name is letters, digits, `.`, `-` and `_`, neither beginning nor ending with `.`"
            ));
        }
        if let Some(first) = seen.insert(name, place) {
            return Err(format!(
                "its items {first} and {place} name one output, {name:?}"
            ));
        }
        names.push(OutputName::new(name));
    }
    Ok(names)
}

/// What GitHub would rename in `name`, an asset's: a character other
/// than a letter, a digit, `.`, `-` or `_`, or a `.` it begins or ends
/// with.
fn renamed(name: &str) -> Option<String> {
    if let Some(c) = name
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')))
    {
        return Some(format!("holds {c:?}"));
    }
    if name.starts_with('.') {
        return Some("begins with `.`".into());
    }
    if name.ends_with('.') {
        return Some("ends with `.`".into());
    }
    None
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_seams::{ChannelId, ChannelName, ComponentName, InstallationName, Seam};

    use super::*;

    fn source() -> Source {
        Source::new(Seam::Target, PROFILE)
    }

    fn github(settings: Value) -> Installation {
        Installation {
            name: InstallationName::new("github"),
            channel: ChannelId::new(
                Some(ComponentName::new("flume")),
                ChannelName::new("stable"),
            ),
            waits: false,
            settings,
        }
    }

    fn table() -> Value {
        json!({
            "credential": "flume-releases",
            "assets": ["flume-x86_64-linux.tar.gz"],
        })
    }

    /// The table with `key` set to `value`.
    fn with(key: &str, value: Value) -> Value {
        let mut settings = table();
        settings[key] = value;
        settings
    }

    // Requirement: The table names the credential and the assets

    #[test]
    fn the_two_keys_are_read() {
        let settings = with(
            "assets",
            json!([
                "flume-aarch64-darwin.tar.gz",
                "flume-aarch64-linux.tar.gz",
                "flume_x86-64.linux.tar.gz"
            ]),
        );
        assert_eq!(
            Table::read(&github(settings), &source()),
            Ok(Table {
                credential: "flume-releases".into(),
                assets: vec![
                    OutputName::new("flume-aarch64-darwin.tar.gz"),
                    OutputName::new("flume-aarch64-linux.tar.gz"),
                    OutputName::new("flume_x86-64.linux.tar.gz"),
                ],
            })
        );
    }

    #[test]
    fn an_empty_assets_is_a_release_of_notes_alone() {
        let read = Table::read(&github(with("assets", json!([]))), &source());
        assert_eq!(read.map(|t| t.assets), Ok(vec![]));
    }

    // Requirement: A table that breaks its form is unreadable, naming the
    // key

    /// Each case of `wrong/`, a github_release table with one kind of refusal,
    /// read for its installation and the answer compared with its
    /// snapshot (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn each_wrong_table_answers_as_its_snapshot() {
        insta::with_settings!({ prepend_module_to_snapshot => false }, {
            insta::glob!("wrong/*.toml", |case| {
                let read = Table::read(&github(crate::wrong::settings(case)), &source());
                insta::assert_snapshot!(crate::wrong::answers([("read".to_string(), read)]));
            });
        });
    }
}
