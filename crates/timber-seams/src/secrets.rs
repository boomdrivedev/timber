//! Where a repository's keys are, and what opens the place: what the
//! policy's `[secrets]` says once for every installation
//! (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42). The
//! address is SecretSpec's, and each name is the one SecretSpec gives to
//! what opens it, so timber knows no provider and no name of one's.
//!
//! The form is checked where the value is made, from Rust and from JSON
//! alike. An address outside the form is never repeated, since a person
//! may have written a password in it
//! (no-tool-repeats-a-secret-or-a-private-name).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// What stands in a store for one installation's component and name.
pub const INSTALLATION_IN_STORE: &str = "{installation}";

/// What the variable of each sign-in begins with.
pub const SIGN_IN_PREFIX: &str = "TIMBER_SIGN_IN_";

/// The variable that holds the sign-in that the policy names `name`: the
/// secret of an installation's place on GitHub, the variable of a job that
/// GitHub fills from it, and the one in which the process that reads the
/// keys finds it.
pub fn sign_in_variable(name: &str) -> String {
    format!("{SIGN_IN_PREFIX}{}", name.to_ascii_uppercase())
}

/// One installation's place, as an apply opens it: `address`, the store
/// with the installation's name in it, and `sign_in`, the names of what
/// opens it, in the policy's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub address: String,
    pub sign_in: Vec<String>,
}

/// Where a repository's keys are: `store`, the address SecretSpec reads
/// and writes, as written, with [`INSTALLATION_IN_STORE`] in it where each
/// installation has a place of its own; and `sign_in`, the names of what
/// opens it, in their order, none for a provider with a session of its
/// own. Made by [`Secrets::new`] alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Written")]
pub struct Secrets {
    store: String,
    sign_in: Vec<String>,
}

/// The two as written, before their form is checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    store: String,
    sign_in: Vec<String>,
}

impl TryFrom<Written> for Secrets {
    type Error = BadSecrets;

    fn try_from(written: Written) -> Result<Self, BadSecrets> {
        Secrets::new(written.store, written.sign_in)
    }
}

impl Secrets {
    /// `store` and `sign_in` where each has its form: the store
    /// `<scheme>://<rest>` with no password and no brace outside
    /// [`INSTALLATION_IN_STORE`]; each name ASCII letters, digits and `_`
    /// beginning with a letter, no two equal ignoring case, since each
    /// names one secret by its capitals.
    pub fn new(store: impl Into<String>, sign_in: Vec<String>) -> Result<Secrets, BadSecrets> {
        let store = store.into();
        let Some(rest) = rest_of(&store) else {
            return Err(BadSecrets::NoAddress);
        };
        if holds_password(rest) {
            return Err(BadSecrets::Password);
        }
        if store
            .replace(INSTALLATION_IN_STORE, "")
            .contains(['{', '}'])
        {
            return Err(BadSecrets::Braces);
        }
        let mut seen = BTreeSet::new();
        for name in &sign_in {
            let form = name.starts_with(|c: char| c.is_ascii_alphabetic())
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
            if !form {
                return Err(BadSecrets::Name(name.clone()));
            }
            if !seen.insert(name.to_ascii_uppercase()) {
                return Err(BadSecrets::Twice(name.clone()));
            }
        }
        Ok(Secrets { store, sign_in })
    }

    /// The address as written.
    pub fn store(&self) -> &str {
        &self.store
    }

    /// The names of what opens the address, in their order.
    pub fn sign_in(&self) -> &[String] {
        &self.sign_in
    }
}

/// What follows `<scheme>://` in `store`; none where it has no such form.
fn rest_of(store: &str) -> Option<&str> {
    let (scheme, rest) = store.split_once("://")?;
    let form = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'));
    (form && !rest.is_empty()).then_some(rest)
}

/// Whether `rest` holds `<user>:<password>@` before its host does.
fn holds_password(rest: &str) -> bool {
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    authority
        .rsplit_once('@')
        .is_some_and(|(user, _)| user.contains(':'))
}

/// What breaks the form of a [`Secrets`]. Its words name the key and hold
/// no part of an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BadSecrets {
    /// The store is no `<scheme>://<rest>`.
    NoAddress,
    /// The store holds a password.
    Password,
    /// The store holds a brace outside [`INSTALLATION_IN_STORE`].
    Braces,
    /// A name outside its form.
    Name(String),
    /// A name that one before it equals ignoring case.
    Twice(String),
}

impl std::fmt::Display for BadSecrets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BadSecrets::NoAddress => f.write_str(
                "store is no address: it is <scheme>://<rest>, as SecretSpec reads it",
            ),
            BadSecrets::Password => f.write_str(
                "store holds a password, and an address holds none: name what opens it in sign_in, and take the password out of the file",
            ),
            BadSecrets::Braces => write!(
                f,
                "store holds a brace outside {INSTALLATION_IN_STORE}, the one word in braces it takes"
            ),
            BadSecrets::Name(name) => write!(
                f,
                "sign_in names `{name}`, and a name is ASCII letters, digits and _, beginning with a letter"
            ),
            BadSecrets::Twice(name) => write!(
                f,
                "sign_in names `{name}` twice, whatever its case, and one secret would hold both"
            ),
        }
    }
}

impl std::error::Error for BadSecrets {}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::round_trip;

    fn of(store: &str, sign_in: &[&str]) -> Result<Secrets, BadSecrets> {
        Secrets::new(store, sign_in.iter().map(ToString::to_string).collect())
    }

    #[test]
    fn a_store_and_its_sign_in_are_answered_as_written() {
        for (store, sign_in) in [
            (
                "onepassword+token://acme-{installation}",
                &["service_account_token"][..],
            ),
            ("awssm://eu-west-1", &[]),
            ("onepassword://work@Production", &[]),
            ("vault://vault.acme.dev:8200/kv/{installation}", &["token"]),
            ("dotenv:///srv/a:b@c/{installation}", &["a", "B2"]),
        ] {
            let secrets = of(store, sign_in).unwrap();
            assert_eq!(secrets.store(), store);
            assert_eq!(secrets.sign_in(), sign_in);
            assert_eq!(
                serde_json::to_value(&secrets).unwrap(),
                json!({ "store": store, "sign_in": sign_in })
            );
            round_trip(secrets);
        }
    }

    #[test]
    fn a_store_that_is_no_address_is_refused() {
        for store in ["", "acme", "://acme", "vault://", "1p://a", "va ult://a"] {
            assert_eq!(of(store, &[]), Err(BadSecrets::NoAddress), "{store}");
        }
    }

    #[test]
    fn a_store_with_another_word_in_braces_is_refused() {
        for store in [
            "vault://kv/{component}",
            "vault://kv/{installation",
            "vault://kv/}",
            "vault://kv/{{installation}}",
        ] {
            let bad = of(store, &[]).unwrap_err();
            assert_eq!(bad, BadSecrets::Braces, "{store}");
            assert!(bad.to_string().contains("{installation}"));
        }
    }

    #[test]
    fn a_store_with_a_password_is_refused_in_words_that_hold_none_of_it() {
        for store in [
            "vault://ci:s3cret@vault.acme.dev/kv",
            "vault://:s3cret@vault.acme.dev",
            "vault://ci:s3cret@vault.acme.dev/{component}",
        ] {
            let bad = of(store, &[]).unwrap_err();
            assert_eq!(bad, BadSecrets::Password, "{store}");
            let read = serde_json::from_value::<Secrets>(json!({ "store": store, "sign_in": [] }))
                .unwrap_err();
            for said in [bad.to_string(), format!("{bad:?}"), read.to_string()] {
                for part in ["s3cret", "acme", "vault://"] {
                    assert!(!said.contains(part), "{said}");
                }
            }
        }
    }

    #[test]
    fn a_name_outside_its_form_is_refused_by_name() {
        for name in ["", "1token", "_token", "access-token", "tökén", "a b"] {
            assert_eq!(
                of("awssm://eu-west-1", &["token", name]),
                Err(BadSecrets::Name(name.into()))
            );
        }
    }

    #[test]
    fn two_names_that_differ_by_case_are_refused() {
        assert_eq!(
            of("awssm://eu-west-1", &["token", "TOKEN"]),
            Err(BadSecrets::Twice("TOKEN".into()))
        );
    }

    #[test]
    fn a_sign_ins_variable_is_its_name_in_capitals() {
        assert_eq!(
            sign_in_variable("service_account_token"),
            "TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN"
        );
        assert_eq!(sign_in_variable("Token2"), "TIMBER_SIGN_IN_TOKEN2");
    }

    proptest! {
        #[test]
        fn each_accepted_name_gives_a_variables_name(name in "[A-Za-z][A-Za-z0-9_]{0,40}") {
            prop_assert!(of("awssm://eu-west-1", &[&name]).is_ok());
            let variable = sign_in_variable(&name);
            prop_assert!(variable.starts_with(SIGN_IN_PREFIX));
            prop_assert!(variable
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'));
        }
    }
}
