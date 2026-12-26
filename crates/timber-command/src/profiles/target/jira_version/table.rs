//! The installation's `jira_version` table, read at every operation of the
//! target: `site`, the address of the Jira Cloud site, `https://` and a host
//! alone, since the key goes there; `project`, the key of the project whose
//! versions the target keeps; and `credential`, the SecretSpec name of the
//! installation's credential that holds the account and its token. All three
//! are required, and no other key is read (timber-keeps-no-credential). A
//! key found wanting is named with the three that the table reads, and its
//! value is in no words, since a value of another form may be a credential.

use std::fmt;

use serde_json::Value;
use timber_seams::{CredentialName, Installation, IssueKey, SeamError, SeamResult, Source};
use timber_verify::policy::{site_host, SITE_FORM};

use super::PROFILE;

const SITE: &str = "site";
const PROJECT: &str = "project";
const CREDENTIAL: &str = "credential";

/// What an installation's table names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Table {
    /// The host of the site.
    pub site: String,
    pub project: String,
    pub credential: CredentialName,
}

/// An installation as an answer names it: by its component and its name.
pub(super) struct Named<'a>(pub &'a Installation);

impl fmt::Display for Named<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.0.channel.component_name(), self.0.name)
    }
}

/// The words every refusal of the table ends with.
fn reads() -> String {
    format!("the {PROFILE} target reads {SITE}, {PROJECT} and {CREDENTIAL}")
}

impl Table {
    /// `installation`'s settings read as the table, or unreadable naming
    /// the installation, the first key found wanting and the three the table
    /// reads: one the target does not read, or a required one missing or of
    /// another form.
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
        let known = [SITE, PROJECT, CREDENTIAL];
        if let Some(key) = settings.keys().find(|k| !known.contains(&k.as_str())) {
            let said = format!(
                "the table names {key}, which the {PROFILE} target does not read: the key is in \
                 the installation's place, under the SecretSpec name that {CREDENTIAL} gives"
            );
            return Err(wanting(key, said));
        }
        let text = |key: &str, form: &str| match settings.get(key) {
            None => Err(wanting(
                key,
                format!("the table names no {key}, which is required: {form}"),
            )),
            Some(Value::String(text)) => Ok(text.as_str()),
            Some(_) => Err(wanting(key, format!("{key} is not a string: {form}"))),
        };
        let site = text(SITE, SITE_FORM)?;
        let site = site_host(site).ok_or_else(|| wanting(SITE, SITE_FORM.into()))?;
        const KEY: &str = "project is a Jira project's key, such as SHOP";
        let project = text(PROJECT, KEY)?;
        if !IssueKey::is_project(project) {
            return Err(wanting(PROJECT, KEY.into()));
        }
        const NAME: &str =
            "credential is the SecretSpec name of a credential in the installation's place";
        let credential = CredentialName::of(text(CREDENTIAL, NAME)?)
            .map_err(|problem| wanting(CREDENTIAL, format!("{NAME}: {problem}")))?;
        Ok(Table {
            site: site.into(),
            project: project.into(),
            credential,
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_seams::{ChannelId, ChannelName, ComponentName, InstallationName, Seam};

    use super::*;

    fn source() -> Source {
        Source::new(Seam::Target, PROFILE)
    }

    fn cli(settings: Value) -> Installation {
        Installation {
            name: InstallationName::new("jira"),
            channel: ChannelId::new(Some(ComponentName::new("cli")), ChannelName::new("stable")),
            waits: false,
            settings,
        }
    }

    // Requirement: The table names the site, the project and the credential

    #[test]
    fn the_three_keys_are_read() {
        let settings = json!({
            "site": "https://acme.atlassian.net",
            "project": "SHOP",
            "credential": "JIRA_VERSIONS",
        });
        assert_eq!(
            Table::read(&cli(settings), &source()),
            Ok(Table {
                site: "acme.atlassian.net".into(),
                project: "SHOP".into(),
                credential: CredentialName::of("JIRA_VERSIONS").unwrap(),
            })
        );
    }

    /// Each case of `wrong/`, a table with one kind of refusal, read for its
    /// installation and the answer compared with its snapshot
    /// (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn each_wrong_table_answers_as_its_snapshot() {
        insta::with_settings!({ prepend_module_to_snapshot => false }, {
            insta::glob!("wrong/*.toml", |case| {
                let read = Table::read(&cli(timber_fakes::wrong::settings(case)), &source());
                insta::assert_snapshot!(timber_fakes::wrong::answers([("read".to_string(), read)]));
            });
        });
    }
}
