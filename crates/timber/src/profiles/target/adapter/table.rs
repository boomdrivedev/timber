//! The installation's `target.<adapter>` table, read against the
//! adapter's definition at every operation: each setting the definition
//! names, a string, its default filled from the installation's component
//! and name where the table gives none; and, where the definition takes
//! credentials, `credentials`, each variable the adapter's programs read
//! a credential in mapped to the name the host's `[credentials]` gives
//! it (timber-keeps-no-credential). No other key is read, so no token or
//! command line sits in the table. A variable a run needs as the host
//! gives it, one the definition's `env` sets, or one of timber's own
//! holds no credential.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::Value;
use timber_seams::{Installation, SeamError, SeamResult, Source};

use super::definition::{filled, Definition};

/// The variables a run needs as the host gives them, which no credential
/// stands in.
const HOSTS: [&str; 3] = ["PATH", "HOME", "TMPDIR"];

/// The prefix of the variables timber sets for an apply's runs.
pub const TIMBER: &str = "TIMBER_";

/// What an installation's table gives the adapter: each setting's value,
/// and each credential's variable with the host's name for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub settings: BTreeMap<String, String>,
    pub credentials: BTreeMap<String, String>,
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

/// The words every refusal of the table ends with: what the adapter
/// reads.
fn reads(definition: &Definition) -> String {
    let mut keys: Vec<&str> = definition.settings.keys().map(String::as_str).collect();
    if definition.credentials.is_some() {
        keys.push("credentials");
    }
    let keys = match keys.as_slice() {
        [] => "no key".to_string(),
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
        for (key, value) in table {
            if key == "credentials" {
                credentials = Table::credentials(definition, value, &named, &wanting)?;
                continue;
            }
            if !definition.settings.contains_key(key) {
                return Err(setting(
                    key,
                    format!(
                        "the table names {key}, which the {} adapter does not read",
                        definition.name
                    ),
                ));
            }
            let Value::String(text) = value else {
                return Err(setting(
                    key,
                    format!("{key} is no string, and every setting of an adapter is a string"),
                ));
            };
            settings.insert(key.clone(), text.clone());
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
            let value =
                filled(default, &given).expect("a default names what an installation gives");
            settings.insert(key.clone(), value);
        }
        Ok(Table {
            settings,
            credentials,
        })
    }

    /// The table's `credentials`, each variable and the host's name of
    /// its credential, or unreadable naming the installation and the
    /// variable where `definition` takes none, the table is of another
    /// form, or the variable is one no credential stands in.
    fn credentials(
        definition: &Definition,
        value: &Value,
        named: &Named<'_>,
        wanting: &dyn Fn(String, String) -> SeamError,
    ) -> SeamResult<BTreeMap<String, String>> {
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
                 credential in, to the name the host's [credentials] gives it"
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
            credentials.insert(variable.clone(), name.to_string());
        }
        Ok(credentials)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_seams::{ChannelId, ChannelName, ComponentName, InstallationName, Seam};

    use super::super::definition;
    use super::*;

    const ORIGIN: &str = "the repository's .config/timber.toml";

    /// A definition of `alchemy`'s form, its credentials handed by value
    /// where `credentialed`.
    fn alchemy(credentialed: bool) -> Definition {
        let credentials = if credentialed {
            "credentials = \"value\"\n"
        } else {
            ""
        };
        let text = format!(
            "{credentials}env = {{ ALCHEMY_HOME = \"{{{{scratch}}}}\" }}\n\
             apply = [[\"alchemy\", \"deploy\", \"--stage\", \"{{{{stage}}}}\"]]\n\
             [settings]\nstage = {{}}\nstack = {{ default = \"{{{{component}}}}-{{{{installation}}}}\" }}\n"
        );
        definition::read(&toml::from_str(&text).unwrap(), "alchemy", ORIGIN).unwrap()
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

    #[test]
    fn a_default_is_filled_from_the_component_and_the_installation() {
        let table = Table::read(
            &alchemy(false),
            &production(json!({ "stage": "production" })),
            &source(),
        )
        .unwrap();
        assert_eq!(
            table,
            Table {
                settings: BTreeMap::from([
                    ("stack".into(), "control-plane-production".into()),
                    ("stage".into(), "production".into()),
                ]),
                credentials: BTreeMap::new(),
            }
        );
        let given = Table::read(
            &alchemy(false),
            &production(json!({ "stage": "production", "stack": "its-own" })),
            &source(),
        )
        .unwrap();
        assert_eq!(given.settings["stack"], "its-own");
    }

    #[test]
    fn a_credential_table_maps_each_variable_to_the_hosts_name() {
        let table = Table::read(
            &alchemy(true),
            &production(json!({
                "stage": "production",
                "credentials": {
                    "CLOUDFLARE_API_TOKEN": "cf-production",
                    "CLOUDFLARE_ACCOUNT_ID": "cf-account",
                },
            })),
            &source(),
        )
        .unwrap();
        assert_eq!(
            table.credentials,
            BTreeMap::from([
                ("CLOUDFLARE_ACCOUNT_ID".into(), "cf-account".into()),
                ("CLOUDFLARE_API_TOKEN".into(), "cf-production".into()),
            ])
        );
    }

    #[test]
    fn no_credential_stands_in_a_variable_a_run_needs_as_the_host_gives_it() {
        for variable in HOSTS {
            let installation = production(json!({
                "stage": "production",
                "credentials": { variable: "cf-production" },
            }));
            match Table::read(&alchemy(true), &installation, &source()) {
                Err(SeamError::Unreadable(u)) => assert_eq!(
                    u.said.as_deref(),
                    Some(
                        format!(
                            "credentials names {variable}, which a run needs as the host gives \
                             it; the alchemy adapter reads stack, stage and credentials"
                        )
                        .as_str()
                    )
                ),
                other => panic!("{variable} answered {other:?}"),
            }
        }
    }

    /// Every case of `wrong/tables/` read as the installation
    /// `production` of `control-plane`'s table against a definition that
    /// takes credentials and one that takes none, each answer compared
    /// with its snapshot (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn every_wrong_table_is_refused_in_its_own_words() {
        insta::with_settings!({ prepend_module_to_snapshot => false }, {
            insta::glob!("wrong/tables/*.toml", |case| {
                let installation = production(crate::wrong::settings(case));
                insta::assert_snapshot!(crate::wrong::answers([
                    (
                        "read".to_string(),
                        Table::read(&alchemy(true), &installation, &source()),
                    ),
                    (
                        "read where the adapter takes no credentials".to_string(),
                        Table::read(&alchemy(false), &installation, &source()),
                    ),
                ]));
            });
        });
    }
}
