//! The installation's `github_release` table, read at every operation of
//! the target: `credential`, the name of the host's credential its
//! `[credentials]` gives the path of; and `assets`, the component's
//! outputs whose file artifacts the release carries, each under its
//! output's name, possibly none; and `draft`, whether the release is a
//! GitHub Action's, which an apply leaves a draft for a person to publish
//! and whose major version tag, `v<major>`, it sets
//! (a-github-release-target-runs-gh-with-a-token-read-at-use). The first
//! two are required; `draft` is optional, and false where it is not
//! written. No other key is read, so no token, path, host or repository
//! sits in the table (timber-keeps-no-credential). A key found wanting is
//! named with the three the table reads, and a value that may be a
//! credential is in no words.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::Value;
use timber_seams::{Installation, OutputName, SeamError, SeamResult, Source};

use super::PROFILE;

/// The key naming the host's credential.
pub(super) const CREDENTIAL: &str = "credential";

/// The key naming the outputs the release carries as its assets.
pub(super) const ASSETS: &str = "assets";

/// The key marking a GitHub Action's release.
pub(super) const DRAFT: &str = "draft";

/// What an installation's table names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Table {
    pub credential: String,
    pub assets: Vec<OutputName>,
    pub draft: bool,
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
    format!("the {PROFILE} target reads {CREDENTIAL}, {ASSETS} and {DRAFT}")
}

impl Table {
    /// `installation`'s settings read as the table, or unreadable naming
    /// the installation, the first key found wanting and the three the
    /// table reads: one the target does not read, a required one missing,
    /// or one of another form.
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
        let known = [CREDENTIAL, ASSETS, DRAFT];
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
        let draft = match settings.get(DRAFT) {
            None => false,
            Some(Value::Bool(draft)) => *draft,
            Some(_) => {
                return Err(wanting(
                    DRAFT,
                    format!(
                        "{DRAFT} is no boolean: it marks an Action's release, whose apply leaves \
                         it a draft and sets v<major>"
                    ),
                ))
            }
        };
        Ok(Table {
            credential,
            assets,
            draft,
        })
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
    use proptest::prelude::*;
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

    // Requirement: The table names the credential and the assets

    /// Names GitHub keeps an asset under as they are given, each once, in
    /// an order of their own, possibly none: letters, digits, `.`, `-`
    /// and `_`, neither beginning nor ending with `.`.
    fn kept_names() -> impl Strategy<Value = Vec<String>> {
        prop::collection::btree_set("[A-Za-z0-9_-]([A-Za-z0-9._-]{0,20}[A-Za-z0-9_-])?", 0..4)
            .prop_map(Vec::from_iter)
            .prop_shuffle()
    }

    proptest! {
        /// A table naming a credential and assets GitHub keeps as they
        /// are named, none among them for a release of notes alone, reads
        /// as each name was written, so the release carries each asset
        /// under its output's name and an apply finds it held again; its
        /// `draft` reads as written, and false where it is not
        /// (a-github-release-target-runs-gh-with-a-token-read-at-use).
        #[test]
        fn a_table_reads_as_its_credential_assets_and_draft_were_written(
            credential in "[!-~]{1,24}",
            assets in kept_names(),
            draft in proptest::option::of(any::<bool>()),
        ) {
            let mut settings = json!({ "credential": credential, "assets": assets });
            if let Some(draft) = draft {
                settings[DRAFT] = json!(draft);
            }
            prop_assert_eq!(
                Table::read(&github(settings), &source()),
                Ok(Table {
                    credential,
                    assets: assets.iter().map(|a| OutputName::new(a.as_str())).collect(),
                    draft: draft.unwrap_or(false),
                })
            );
        }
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
