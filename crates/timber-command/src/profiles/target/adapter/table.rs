//! The installation's `target.<adapter>` table, read against the
//! adapter's definition at every operation: each setting the definition
//! names, of its kind, a string, a boolean, an output of the component or
//! a list of its outputs, its default where the table gives none, a
//! string's and an output's filled from the installation's component and name; and, where the definition
//! takes credentials, `credentials`, each variable the adapter's programs
//! read a credential in mapped to its SecretSpec name in the
//! installation's store, or, where the definition names the variable of
//! its one credential, `credential`, that name alone
//! (timber-gets-each-credential-through-secretspec,
//! timber-keeps-no-credential). `pass_env` names the host's
//! variables that this installation's runs see beside those that its
//! definition names. No other key is read, so no token or
//! command line sits in the table. A variable a run needs as the host
//! gives it, one the definition's `env` sets, or one of timber's own
//! holds no credential. A value that may be a credential is in no words.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::Value;
use timber_seams::{ChannelName, CredentialName, Installation, SeamError, SeamResult, Source};
/// The prefix of the variables timber sets for an apply's runs.
pub use timber_verify::policy::TIMBER_VARIABLES as TIMBER;
use timber_verify::policy::{pass_env, HOST_VARIABLES as HOSTS, PASS_ENV};

use super::definition::{
    braced, filled, output, outputs, Definition, Kind, Typed, CHANNEL, CHANNEL_SLUG,
};

/// What an installation's table gives the adapter: each setting's value,
/// of its kind, and each credential's variable with its SecretSpec
/// name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub settings: BTreeMap<String, Typed>,
    pub credentials: BTreeMap<String, CredentialName>,
    /// The host's variables that the installation's runs see beside those that
    /// its definition names.
    pub pass_env: Vec<String>,
}

/// The parts of `path`, a path in the checkout, however it is written.
pub(super) fn parts(path: &str) -> Vec<&str> {
    path.split('/')
        .filter(|part| !matches!(*part, "" | "."))
        .collect()
}

/// An installation as an answer names it: by its name and its component.
pub struct Named<'a>(pub &'a Installation);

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

/// The setting `key` of `installation`'s table as it is written, where it names
/// the channel in either form.
pub fn names_the_channel<'a>(installation: &'a Installation, key: &str) -> Option<&'a str> {
    let written = installation.settings.get(key).and_then(Value::as_str)?;
    let names = [CHANNEL, CHANNEL_SLUG].map(braced);
    names
        .iter()
        .any(|name| written.contains(name))
        .then_some(written)
}

/// `text`, a setting as it is written, with the channel `name` in place of each
/// form of it.
pub fn with_the_channel(text: &str, name: &ChannelName) -> String {
    text.replace(&braced(CHANNEL), name.as_str())
        .replace(&braced(CHANNEL_SLUG), &name.slug())
}

/// The variables that `value`, an installation's `pass_env`, names, or the
/// words that refuse it, which follow the table's name.
pub(crate) fn named_in(value: &Value) -> Result<Vec<String>, String> {
    let items = value.as_array();
    pass_env(items.map(|items| items.iter().map(Value::as_str)))
}

/// The words every refusal of the table ends with: what the adapter
/// reads.
fn reads(definition: &Definition) -> String {
    let mut keys: Vec<&str> = definition.settings.keys().map(String::as_str).collect();
    if definition.credential.is_some() {
        keys.push("credential");
    } else if definition.credentials.is_some() {
        keys.push("credentials");
    }
    keys.push(PASS_ENV);
    let keys = match keys.as_slice() {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    format!("the {} adapter reads {keys}", definition.name)
}

impl Table {
    /// `installation`'s settings read as `definition`'s table, or
    /// unreadable naming the installation and the first key found wanting,
    /// with what the adapter reads.
    pub fn read(
        definition: &Definition,
        installation: &Installation,
        source: &Source,
    ) -> SeamResult<Table> {
        let named = Named(installation);
        let wanting = |what: String, said: String| {
            SeamError::unreadable(source, what, Some(format!("{said}; {}", reads(definition))))
        };
        let setting = |key: &str, said: String| wanting(format!("setting {key} of {named}"), said);
        if !definition.deploys() {
            return Err(SeamError::unreadable(
                source,
                format!("the target of {named}"),
                Some(format!(
                    "it names {}, which makes a place for keys and deploys nothing: name the \
                     adapter that deploys the installation",
                    definition.name
                )),
            ));
        }
        let Some(table) = installation.settings.as_object() else {
            return Err(wanting(
                format!("the {} table of {named}", definition.name),
                "the settings are no table".into(),
            ));
        };
        let given = BTreeMap::from([
            (
                "component".to_string(),
                installation.channel.component_name().to_string(),
            ),
            ("installation".to_string(), installation.name.to_string()),
        ]);
        let mut settings = BTreeMap::new();
        let mut credentials = BTreeMap::new();
        let mut passed = Vec::new();
        for (key, value) in table {
            if key == PASS_ENV {
                passed = named_in(value).map_err(|why| {
                    wanting(format!("{PASS_ENV} of {named}"), format!("the table {why}"))
                })?;
                continue;
            }
            if key == "credentials" {
                if definition.credential.is_some() {
                    return Err(wanting(
                        format!("credentials of {named}"),
                        format!(
                            "the table names credentials, and the {} adapter takes its one \
                             credential by credential, its SecretSpec name in the installation's \
                             store",
                            definition.name
                        ),
                    ));
                }
                credentials = Table::credentials(definition, value, &named, &wanting)?;
                continue;
            }
            if let (Some(variable), "credential") = (&definition.credential, key.as_str()) {
                let name = Table::credential(value).map_err(|problem| {
                    wanting(
                        format!("credential of {named}"),
                        format!(
                            "credential is no SecretSpec name of a credential in the \
                             installation's store: {problem}"
                        ),
                    )
                })?;
                credentials.insert(variable.clone(), name);
                continue;
            }
            let Some(declared) = definition.settings.get(key) else {
                return Err(setting(
                    key,
                    format!(
                        "the table names {key}, which the {} adapter does not read",
                        definition.name
                    ),
                ));
            };
            let read = match (declared.kind, value) {
                // A setting may name the channel, by which one table gives
                // each branch's preview an address of its own.
                (Kind::String, Value::String(text)) => {
                    Typed::String(with_the_channel(text, &installation.channel.name))
                }
                (Kind::String, _) => {
                    return Err(setting(
                        key,
                        format!(
                            "{key} is no string, and the {} adapter reads {key} as a string",
                            definition.name
                        ),
                    ))
                }
                (Kind::Boolean, Value::Bool(b)) => Typed::Boolean(*b),
                (Kind::Boolean, _) => {
                    return Err(setting(
                        key,
                        format!(
                            "{key} is no boolean, and the {} adapter reads {key} as true or false",
                            definition.name
                        ),
                    ))
                }
                (Kind::Output, value) => {
                    let name = match value {
                        Value::String(name) => output(name),
                        _ => Err("it is not a string".to_string()),
                    };
                    Typed::Output(name.map_err(|problem| {
                        setting(
                            key,
                            format!("{key} names no output of the component: {problem}"),
                        )
                    })?)
                }
                (Kind::Outputs, value) => {
                    let items = match value {
                        Value::Array(items) => outputs(items.iter().map(Value::as_str)),
                        _ => Err("it is not a list".to_string()),
                    };
                    Typed::Outputs(items.map_err(|problem| {
                        setting(
                            key,
                            format!("{key} is no list of the component's outputs: {problem}"),
                        )
                    })?)
                }
            };
            settings.insert(key.clone(), read);
        }
        for (key, declared) in &definition.settings {
            if settings.contains_key(key) {
                continue;
            }
            let Some(default) = &declared.default else {
                return Err(setting(
                    key,
                    format!(
                        "the table names no {key}, which the {} adapter requires",
                        definition.name
                    ),
                ));
            };
            let fill = |default: &str| {
                filled(default, &given).expect("a default names what an installation gives")
            };
            let value = match default {
                Typed::String(default) => Typed::String(fill(default)),
                Typed::Output(default) => {
                    Typed::Output(output(&fill(default.as_str())).map_err(|problem| {
                        setting(
                            key,
                            format!("the default of {key} names no output: {problem}"),
                        )
                    })?)
                }
                other => other.clone(),
            };
            settings.insert(key.clone(), value);
        }
        if definition.credential.is_some() && credentials.is_empty() {
            return Err(wanting(
                format!("credential of {named}"),
                format!(
                    "the table names no credential, which the {} adapter requires: the \
                     SecretSpec name of a credential in the installation's store",
                    definition.name
                ),
            ));
        }
        Ok(Table {
            settings,
            credentials,
            pass_env: passed,
        })
    }

    /// The value of the string setting `key`, empty where the table has none.
    pub fn string(&self, key: &str) -> &str {
        match self.settings.get(key) {
            Some(Typed::String(text)) => text,
            _ => "",
        }
    }

    /// Each string setting's value and each output setting's, as the runs' placeholders name it.
    pub fn strings(&self) -> BTreeMap<String, String> {
        self.settings
            .iter()
            .filter_map(|(key, value)| match value {
                Typed::String(text) => Some((key.clone(), text.clone())),
                Typed::Output(name) => Some((key.clone(), name.to_string())),
                _ => None,
            })
            .collect()
    }

    /// The credential's name `value` gives, or what keeps it from being
    /// one, in no words of its own, since it may be a token.
    fn credential(value: &Value) -> Result<CredentialName, &'static str> {
        let Value::String(name) = value else {
            return Err("it is not a string");
        };
        CredentialName::of(name.as_str())
    }

    /// The table's `credentials`, each variable and the name of its
    /// credential, or unreadable naming the installation and the variable
    /// where `definition` takes none, the table is of another form, the
    /// variable is one no credential stands in, or the name is none.
    fn credentials(
        definition: &Definition,
        value: &Value,
        named: &Named<'_>,
        wanting: &dyn Fn(String, String) -> SeamError,
    ) -> SeamResult<BTreeMap<String, CredentialName>> {
        let whole = || format!("credentials of {named}");
        if definition.credentials.is_none() {
            return Err(wanting(
                whole(),
                format!(
                    "the table names credentials, and the {} adapter takes no credentials",
                    definition.name
                ),
            ));
        }
        let no_table = || {
            wanting(
                whole(),
                "credentials is no table of strings: each variable the adapter's programs read a \
                 credential in, to the credential's SecretSpec name in the installation's store"
                    .into(),
            )
        };
        let mut credentials = BTreeMap::new();
        for (variable, name) in value.as_object().ok_or_else(no_table)? {
            let name = name.as_str().ok_or_else(no_table)?;
            let refused = |said: String| wanting(format!("credential {variable} of {named}"), said);
            if variable.is_empty() || variable.contains(['=', '\0']) {
                return Err(refused(format!(
                    "credentials names {variable:?}, which is no variable's name"
                )));
            }
            if HOSTS.contains(&variable.as_str()) {
                return Err(refused(format!(
                    "credentials names {variable}, which a run needs as the host gives it"
                )));
            }
            if definition.env.contains_key(variable) {
                return Err(refused(format!(
                    "credentials names {variable}, which the {} adapter's env sets",
                    definition.name
                )));
            }
            if variable.starts_with(TIMBER) {
                return Err(refused(format!(
                    "credentials names {variable}, and a variable beginning {TIMBER} is timber's \
                     to set"
                )));
            }
            let name = CredentialName::of(name).map_err(|problem| {
                refused(format!(
                    "credentials maps {variable} to no SecretSpec name of a credential in the \
                     installation's store: {problem}"
                ))
            })?;
            credentials.insert(variable.clone(), name);
        }
        Ok(credentials)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;
    use timber_seams::{ChannelId, ChannelName, ComponentName, InstallationName, OutputName, Seam};

    use super::super::definition;
    use super::*;

    const ORIGIN: &str = "the repository's .config/timber.toml";

    /// A definition of `alchemy`'s form, with a boolean and a list of
    /// outputs beside its strings, its credentials named as `credentials`
    /// writes them: none, a map of variables, or one in
    /// `CLOUDFLARE_API_TOKEN`.
    fn alchemy(credentials: &str) -> Definition {
        let text = format!(
            "{credentials}env = {{ ALCHEMY_HOME = \"{{{{scratch}}}}\" }}\n\
             apply = [[\"alchemy\", \"deploy\", \"--stage\", \"{{{{stage}}}}\"]]\n\
             [settings]\nstage = {{}}\nstack = {{ default = \"{{{{component}}}}-{{{{installation}}}}\" }}\n\
             draft = {{ type = \"boolean\", default = false }}\n\
             files = {{ type = \"outputs\", default = [] }}\n"
        );
        definition::read(&toml::from_str(&text).unwrap(), "alchemy", ORIGIN).unwrap()
    }

    /// Credentials handed by value, each in the variable the table names.
    const MAPPED: &str = "credentials = \"value\"\n";

    /// One credential handed by value in `CLOUDFLARE_API_TOKEN`.
    const ONE: &str = "credentials = \"value\"\ncredential = \"CLOUDFLARE_API_TOKEN\"\n";

    proptest! {
        /// A table read against a definition reads each setting as it is
        /// written, of its kind, and each left out as its default; the
        /// one credential it names stands in the definition's variable
        /// (timber-keeps-no-credential).
        #[test]
        fn a_table_reads_each_setting_as_written_and_its_credential_in_the_variable(
            stage in "[a-z][a-z0-9-]{0,12}",
            credential in "[A-Za-z_][A-Za-z0-9_]{0,24}",
            draft in proptest::option::of(any::<bool>()),
            files in prop::collection::btree_set(
                "[A-Za-z0-9_-]([A-Za-z0-9._-]{0,20}[A-Za-z0-9_-])?",
                0..4,
            ),
            passed in prop::collection::vec("[A-SU-Z][A-Z0-9_]{0,12}", 0..3),
        ) {
            let files: Vec<String> = files.into_iter().collect();
            let mut table = json!({
                "stage": stage,
                "files": files,
                "credential": credential,
                "pass_env": passed,
            });
            if let Some(draft) = draft {
                table["draft"] = json!(draft);
            }
            prop_assert_eq!(
                Table::read(&alchemy(ONE), &production(table), &source()),
                Ok(Table {
                    settings: BTreeMap::from([
                        (
                            "files".to_string(),
                            Typed::Outputs(files.iter().map(|a| OutputName::new(a.as_str())).collect()),
                        ),
                        ("draft".to_string(), Typed::Boolean(draft.unwrap_or(false))),
                        ("stack".to_string(), Typed::String("control-plane-production".into())),
                        ("stage".to_string(), Typed::String(stage.clone())),
                    ]),
                    credentials: BTreeMap::from([(
                        "CLOUDFLARE_API_TOKEN".to_string(),
                        CredentialName::of(credential).unwrap(),
                    )]),
                    pass_env: passed,
                })
            );
        }
    }

    fn production(settings: Value) -> Installation {
        Installation {
            name: InstallationName::new("production"),
            channel: ChannelId::new(
                Some(ComponentName::new("control-plane")),
                ChannelName::new("stable"),
            ),
            waits: false,
            settings,
        }
    }

    fn source() -> Source {
        Source::new(Seam::Target, "alchemy")
    }

    /// A definition of one output setting, `archive`, with no default, or
    /// with `default`.
    fn archived(default: Option<&str>) -> Definition {
        let default = default.map_or(String::new(), |d| format!(", default = \"{d}\""));
        let text = format!(
            "apply = [[\"tar\", \"-xzf\", \"{{{{files}}}}/{{{{archive}}}}\"]]\n\
             [settings]\narchive = {{ type = \"output\"{default} }}\n"
        );
        definition::read(&toml::from_str(&text).unwrap(), "pages", ORIGIN).unwrap()
    }

    /// `settings` read against [`archived`]'s definition, unreadable
    /// naming `archive`: its words.
    fn unread(definition: &Definition, settings: Value) -> String {
        match Table::read(definition, &production(settings), &source()) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(
                    u.what,
                    "setting archive of installation production of control-plane"
                );
                u.said.expect("the reader's words")
            }
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    #[test]
    fn an_output_left_out_is_its_default_filled() {
        let table = Table::read(
            &archived(Some("{{component}}.tar.gz")),
            &production(json!({})),
            &source(),
        )
        .unwrap();
        assert_eq!(
            table.settings["archive"],
            Typed::Output(OutputName::new("control-plane.tar.gz"))
        );
        // A default that fills to no output's name is refused where it is
        // filled.
        let said = unread(&archived(Some("dist/{{component}}")), json!({}));
        assert!(said.contains("\"dist/control-plane\""), "{said}");
    }

    #[test]
    fn an_output_fills_a_placeholder() {
        let table = Table::read(
            &archived(None),
            &production(json!({ "archive": "site.tar.gz" })),
            &source(),
        )
        .unwrap();
        assert_eq!(
            table.strings(),
            BTreeMap::from([("archive".to_string(), "site.tar.gz".to_string())])
        );
    }

    #[test]
    fn an_output_with_a_slash_is_unreadable_naming_it() {
        let said = unread(&archived(None), json!({ "archive": "dist/site.tar.gz" }));
        assert!(said.contains("\"dist/site.tar.gz\" holds '/'"), "{said}");
    }

    #[test]
    fn a_list_in_place_of_an_output_is_unreadable() {
        let said = unread(&archived(None), json!({ "archive": ["site.tar.gz"] }));
        assert!(said.contains("archive names no output"), "{said}");
    }

    /// Every case of `wrong/tables/` read as the installation
    /// `production` of `control-plane`'s table against a definition that
    /// takes credentials, one that takes none and one that takes one
    /// credential, each answer compared with its snapshot
    /// (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn every_wrong_table_is_refused_in_its_own_words() {
        insta::with_settings!({ prepend_module_to_snapshot => false }, {
            insta::glob!("wrong/tables/*.toml", |case| {
                let installation = production(timber_fakes::wrong::settings(case));
                insta::assert_snapshot!(timber_fakes::wrong::answers([
                    (
                        "read".to_string(),
                        Table::read(&alchemy(MAPPED), &installation, &source()),
                    ),
                    (
                        "read where the adapter takes no credentials".to_string(),
                        Table::read(&alchemy(""), &installation, &source()),
                    ),
                    (
                        "read where the adapter takes one credential".to_string(),
                        Table::read(&alchemy(ONE), &installation, &source()),
                    ),
                ]));
            });
        });
    }
}
