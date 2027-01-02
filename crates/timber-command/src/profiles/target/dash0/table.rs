//! The installation's `dash0` table, read at every operation of the
//! target: `api`, the address of Dash0's API, `https://` alone, since the
//! token goes there; `dataset`, the dataset's identifier; `credential`,
//! the SecretSpec name of the installation's credential that holds it;
//! and `dashboards`, the component's outputs whose files are
//! dashboard files. All four are required. `pass_env` names the host's variables
//! that the CLI sees beside the few that every program of an adapter sees. No
//! other key is read, so no token, path or profile sits in the table
//! (timber-keeps-no-credential). A key found wanting is named with
//! those the table reads, and its value is in no words, since a value of
//! another form may be a credential.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::Value;
use timber_seams::{CredentialName, Installation, OutputName, SeamError, SeamResult, Source};
use timber_verify::policy::PASS_ENV;

use super::PROFILE;
use crate::profiles::target::adapter::table::named_in;

/// The key naming the address of Dash0's API.
pub(super) const API: &str = "api";

/// The key naming the dataset.
pub(super) const DATASET: &str = "dataset";

/// The key giving the credential's SecretSpec name.
pub(super) const CREDENTIAL: &str = "credential";

/// The key naming the outputs whose files are dashboard files.
pub(super) const DASHBOARDS: &str = "dashboards";

/// The scheme an address of Dash0's API begins with.
const HTTPS: &str = "https://";

/// What an installation's table names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Table {
    pub api: String,
    pub dataset: String,
    pub credential: CredentialName,
    pub dashboards: Vec<OutputName>,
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

/// The words every refusal of the table ends with.
fn reads() -> String {
    format!(
        "the {PROFILE} target reads {API}, {DATASET}, {CREDENTIAL}, {DASHBOARDS} and {PASS_ENV}"
    )
}

impl Table {
    /// `installation`'s settings read as the table, or unreadable naming
    /// the installation, the first key found wanting and those the table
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
        let known = [API, DATASET, CREDENTIAL, DASHBOARDS, PASS_ENV];
        if let Some(key) = settings.keys().find(|k| !known.contains(&k.as_str())) {
            return Err(wanting(
                key,
                format!(
                    "the table names {key}, which the {PROFILE} target does not read: the token \
                     is in the installation's store, under the SecretSpec name {CREDENTIAL} gives"
                ),
            ));
        }
        let text =
            |key: &str, what: &str, problem: fn(&str) -> Option<String>| match settings.get(key) {
                None => Err(wanting(
                    key,
                    format!("the table names no {key}, which is required: {what}"),
                )),
                Some(Value::String(text)) => match problem(text) {
                    None => Ok(text.clone()),
                    Some(problem) => Err(wanting(key, format!("{key} is no {what}: {problem}"))),
                },
                Some(_) => Err(wanting(
                    key,
                    format!("{key} is no {what}: it is not a string"),
                )),
            };
        let api = text(API, "address https://<host> of Dash0's API", api_problem)?;
        let dataset = text(DATASET, "dataset's identifier", dataset_problem)?;
        let credential = text(
            CREDENTIAL,
            "SecretSpec name of a credential in the installation's store",
            |name| CredentialName::of(name).err().map(String::from),
        )?;
        let credential = CredentialName::of(credential).expect("its form was just read");
        let what = "list of the component's outputs whose files are dashboard files";
        let dashboards = match settings.get(DASHBOARDS) {
            None => {
                return Err(wanting(
                    DASHBOARDS,
                    format!("the table names no {DASHBOARDS}, which is required: a {what}"),
                ))
            }
            Some(value) => outputs(value).map_err(|problem| {
                wanting(DASHBOARDS, format!("{DASHBOARDS} is no {what}: {problem}"))
            })?,
        };
        let pass_env = settings.get(PASS_ENV).map_or(Ok(Vec::new()), named_in);
        Ok(Table {
            api,
            dataset,
            credential,
            dashboards,
            pass_env: pass_env.map_err(|why| wanting(PASS_ENV, format!("the table {why}")))?,
        })
    }
}

/// What keeps `api` from being an address of Dash0's API: no `https://`,
/// no host after it, or whitespace.
fn api_problem(api: &str) -> Option<String> {
    let Some(host) = api.strip_prefix(HTTPS) else {
        return Some(format!(
            "it does not begin {HTTPS}, and the token is sent to it"
        ));
    };
    if host.is_empty() || host.starts_with('/') {
        return Some(format!("it names no host after {HTTPS}"));
    }
    whitespace(api)
}

/// What keeps `dataset` from being a dataset's identifier: nothing, a
/// `/`, a leading `-`, or whitespace.
fn dataset_problem(dataset: &str) -> Option<String> {
    if dataset.is_empty() {
        return Some("it is empty".into());
    }
    if dataset.contains('/') {
        return Some("it holds `/`".into());
    }
    if dataset.starts_with('-') {
        return Some("it begins with `-`".into());
    }
    whitespace(dataset)
}

fn whitespace(text: &str) -> Option<String> {
    text.chars()
        .any(char::is_whitespace)
        .then(|| "it holds whitespace".into())
}

/// `value` read as a non-empty list of output names, each a non-empty
/// string named once; what keeps it from being one, by the items'
/// places, otherwise.
fn outputs(value: &Value) -> Result<Vec<OutputName>, String> {
    let Value::Array(items) = value else {
        return Err("it is not a list".into());
    };
    if items.is_empty() {
        return Err("it names no output".into());
    }
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let mut names = Vec::new();
    for (place, item) in (1..).zip(items) {
        let name = match item {
            Value::String(name) if !name.is_empty() => name.as_str(),
            _ => return Err(format!("its item {place} is no output's name")),
        };
        if let Some(first) = seen.insert(name, place) {
            return Err(format!("its items {first} and {place} name one output"));
        }
        names.push(OutputName::new(name));
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_seams::{ChannelId, ChannelName, ComponentName, InstallationName, Seam};

    use super::*;

    const ADDRESS: &str = "https://api.us-east-1.aws.dash0.com";

    fn source() -> Source {
        Source::new(Seam::Target, PROFILE)
    }

    fn production(settings: Value) -> Installation {
        Installation {
            name: InstallationName::new("production"),
            channel: ChannelId::new(
                Some(ComponentName::new("dashboards")),
                ChannelName::new("stable"),
            ),
            waits: false,
            settings,
        }
    }

    fn table() -> Value {
        json!({
            "api": ADDRESS,
            "dataset": "production",
            "credential": "DASH0_DASHBOARDS",
            "dashboards": ["dashboards"],
        })
    }

    /// The table with `key` set to `value`.
    fn with(key: &str, value: Value) -> Value {
        let mut settings = table();
        settings[key] = value;
        settings
    }

    // Requirement: The table names the API, the dataset, the credential
    // and the dashboards

    #[test]
    fn each_key_is_read() {
        let mut settings = with("dashboards", json!(["overview", "sluice"]));
        settings["pass_env"] = json!(["DASH0_REGION"]);
        assert_eq!(
            Table::read(&production(settings), &source()),
            Ok(Table {
                api: ADDRESS.into(),
                dataset: "production".into(),
                credential: CredentialName::of("DASH0_DASHBOARDS").unwrap(),
                dashboards: vec![OutputName::new("overview"), OutputName::new("sluice")],
                pass_env: vec!["DASH0_REGION".into()],
            })
        );
    }

    // Requirement: A table that breaks its form is unreadable, naming the
    // key

    /// Each case of `wrong/`, a dash0 table with one kind of refusal,
    /// read for its installation and the answer compared with its
    /// snapshot (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn each_wrong_table_answers_as_its_snapshot() {
        insta::with_settings!({ prepend_module_to_snapshot => false }, {
            insta::glob!("wrong/*.toml", |case| {
                let read = Table::read(&production(timber_fakes::wrong::settings(case)), &source());
                insta::assert_snapshot!(timber_fakes::wrong::answers([("read".to_string(), read)]));
            });
        });
    }
}
