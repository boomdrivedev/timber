//! The sign-ins that open an installation's place, found before SecretSpec
//! is asked anything: in a GitHub Actions job, what the job's variables
//! `TIMBER_SIGN_IN_<NAME>` held; on a host, what `timber init` kept in
//! weir's store there
//! (a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec).
//! A job asks no store of weir's, and a host reads no such variable.
//!
//! One that is missing is the answer, so an apply never falls back to a
//! session of a person's or of the machine's where the policy names a
//! sign-in (an-apply-that-cannot-read-its-credential-changes-nothing). The
//! words name the sign-in, where it was looked for and `timber init`, and
//! hold no value.

use timber_seams::{sign_in_variable, Installation, SeamResult, Secret};

use crate::profiles::setup::host::ThisHost;
use crate::profiles::setup::{mark, Local};

/// Where this process finds a sign-in.
pub enum SignIns {
    /// In a job: what its variable of the name given held.
    Job(Box<dyn Fn(&str) -> Option<Secret>>),
    /// On a host: weir's store there, opened once a sign-in is asked for.
    Host(Box<dyn Fn() -> SeamResult<ThisHost>>),
}

impl SignIns {
    /// Whether this process is a job.
    pub fn in_a_job(&self) -> bool {
        matches!(self, SignIns::Job(_))
    }

    /// The value of each of `names` for `installation`, in their order,
    /// less the whitespace it ends with, each under its variable; or why
    /// the first that has none has none.
    pub fn of(
        &self,
        installation: &Installation,
        names: &[String],
    ) -> Result<Vec<(String, Secret)>, String> {
        names
            .iter()
            .map(|name| {
                let variable = sign_in_variable(name);
                let value = self.one(installation, name, &variable)?;
                Ok((variable, value))
            })
            .collect()
    }

    fn one(
        &self,
        installation: &Installation,
        name: &str,
        variable: &str,
    ) -> Result<Secret, String> {
        let of = mark(&installation.channel.component_name(), &installation.name);
        let value = match self {
            SignIns::Job(held) => held(variable),
            SignIns::Host(host) => host()
                .and_then(|host| host.sign_in(&of, name))
                .map_err(|not| {
                    format!("the sign-in {name} of {of} could not be read from weir's store: {not}")
                })?
                .map(|value| Secret::new(value.secret().to_vec())),
        };
        value
            .filter(|value| !blank(value.as_bytes()))
            .map(|value| trimmed(value.as_bytes()))
            .ok_or_else(|| match self {
                SignIns::Job(_) => format!(
                    "the job's variable {variable}, the sign-in {name} of {of}, is unset or \
                     empty: run timber init on a machine that is signed in to GitHub, which asks \
                     for it, and timber init actions, whose workflow hands it to the job"
                ),
                SignIns::Host(_) => format!(
                    "weir's store on this machine holds no sign-in {name} of {of}: run timber \
                     init on this machine, which asks for it"
                ),
            })
    }
}

/// Whether `bytes` hold whitespace alone, or nothing.
pub(crate) fn blank(bytes: &[u8]) -> bool {
    bytes.trim_ascii().is_empty()
}

/// `bytes` less the whitespace they end with, as a token is written in a
/// variable.
pub(crate) fn trimmed(bytes: &[u8]) -> Secret {
    Secret::new(bytes.trim_ascii_end().to_vec())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use tempfile::TempDir;
    use timber_seams::{ChannelId, ChannelName, ComponentName, InstallationName};

    use super::*;
    use crate::profiles::run::under_env;
    use crate::profiles::setup::host::in_memory::{InMemory, Locked};
    use crate::profiles::setup::Hidden;

    const LIVE: &str = "docs/live";

    fn live() -> Installation {
        Installation {
            name: InstallationName::new("live"),
            channel: ChannelId::new(Some(ComponentName::new("docs")), ChannelName::new("beta")),
            waits: false,
            settings: serde_json::json!({}),
        }
    }

    /// The job whose sign-ins `held` are.
    fn job(held: &'static [(&'static str, &'static str)]) -> SignIns {
        SignIns::Job(Box::new(move |asked| {
            let (_, value) = held.iter().find(|(name, _)| *name == asked)?;
            Some(Secret::new(value.as_bytes().to_vec()))
        }))
    }

    /// The host whose weir's store keeps `held` for `docs/live`.
    fn host(root: &Path, held: &[(&str, &str)]) -> SignIns {
        let (store, root) = (InMemory::new(), root.to_path_buf());
        let kept = store.host(&root, "shop");
        for (name, value) in held {
            let value = Hidden::new(value.as_bytes().to_vec());
            kept.keep_sign_in(LIVE, name, &value).unwrap();
        }
        SignIns::Host(Box::new(move || Ok(store.host(&root, "shop"))))
    }

    fn found(sign_ins: &SignIns, names: &[&str]) -> Result<Vec<(String, String)>, String> {
        let names: Vec<String> = names.iter().map(ToString::to_string).collect();
        let found = sign_ins.of(&live(), &names)?;
        Ok(found
            .into_iter()
            .map(|(variable, value)| {
                let value = String::from_utf8(value.as_bytes().to_vec()).unwrap();
                (variable, value)
            })
            .collect())
    }

    fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect()
    }

    // Requirement: A job's sign-in comes from its variables

    /// A job holds no way to weir's store, so it can ask none.
    #[test]
    fn a_jobs_sign_ins_come_from_its_variables_in_the_policys_order() {
        let job = job(&[
            ("TIMBER_SIGN_IN_ROLE_ID", "r1\n"),
            ("TIMBER_SIGN_IN_SECRET_ID", " s1 "),
        ]);
        assert!(job.in_a_job());
        assert_eq!(
            found(&job, &["secret_id", "role_id"]),
            Ok(pairs(&[
                ("TIMBER_SIGN_IN_SECRET_ID", " s1"),
                ("TIMBER_SIGN_IN_ROLE_ID", "r1"),
            ]))
        );
    }

    // Requirement: A host's sign-in comes from weir's store

    #[test]
    fn a_hosts_sign_in_is_what_the_setup_kept() {
        let root = TempDir::new().unwrap();
        let host = host(root.path(), &[("access_token", "s.token\n")]);
        assert!(!host.in_a_job());
        assert_eq!(
            found(&host, &["access_token"]),
            Ok(pairs(&[("TIMBER_SIGN_IN_ACCESS_TOKEN", "s.token")]))
        );
    }

    #[test]
    fn a_hosts_own_variable_is_not_read() {
        let root = TempDir::new().unwrap();
        let host = host(root.path(), &[]);
        let said = under_env(&[("TIMBER_SIGN_IN_ACCESS_TOKEN", "the-shells")], || {
            found(&host, &["access_token"])
        })
        .unwrap_err();
        assert!(said.contains("weir's store"), "{said}");
        assert!(!said.contains("the-shells"), "{said}");
    }

    #[test]
    fn a_store_that_cannot_be_read_is_named_in_its_words() {
        let host = SignIns::Host(Box::new(|| Ok(Locked::host())));
        let said = found(&host, &["access_token"]).unwrap_err();
        for named in ["access_token", LIVE, "weir's store", &Locked::words()] {
            assert!(said.contains(named), "no {named} in {said}");
        }
    }

    // Requirement: A sign-in that is missing is unreadable, and nothing is
    // asked

    #[test]
    fn one_of_two_missing_is_named_with_where_it_was_looked_for() {
        let root = TempDir::new().unwrap();
        let on_a_host = host(root.path(), &[("role_id", "r1")]);
        let in_a_job = job(&[("TIMBER_SIGN_IN_ROLE_ID", "r1")]);
        for (sign_ins, place) in [
            (on_a_host, "weir's store"),
            (in_a_job, "TIMBER_SIGN_IN_SECRET_ID"),
        ] {
            let said = found(&sign_ins, &["role_id", "secret_id"]).unwrap_err();
            for named in ["secret_id", LIVE, place, "timber init"] {
                assert!(said.contains(named), "no {named} in {said}");
            }
            assert!(!said.contains("r1"), "{said}");
        }
    }

    #[test]
    fn a_blank_one_is_missing() {
        let root = TempDir::new().unwrap();
        for sign_ins in [
            job(&[("TIMBER_SIGN_IN_TOKEN", "")]),
            job(&[("TIMBER_SIGN_IN_TOKEN", " \n")]),
            host(root.path(), &[("token", " \n")]),
        ] {
            let said = found(&sign_ins, &["token"]).unwrap_err();
            assert!(said.contains("timber init"), "{said}");
        }
    }

    // Requirement: A place with no sign-in is opened by the provider's own
    // session

    #[test]
    fn no_name_asks_nothing() {
        let unasked = [
            SignIns::Job(Box::new(|_| panic!("a variable was asked for"))),
            SignIns::Host(Box::new(|| panic!("weir's store was asked for"))),
        ];
        for sign_ins in unasked {
            assert_eq!(found(&sign_ins, &[]), Ok(vec![]));
        }
    }
}
