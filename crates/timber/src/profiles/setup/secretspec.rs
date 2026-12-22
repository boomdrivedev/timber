//! A vault's keys through SecretSpec's library, and the ask of one that
//! is missing: the one way the setup reads and stores a key
//! (a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec).
//!
//! The declaration is built in code: one required secret for each key,
//! under the project `timber` and the profile `default`, whose provider is
//! the vault, so an apply that builds the same one reads what the setup
//! stored. Neither the shell's `SECRETSPEC_PROVIDER`, profile nor scope
//! changes it. Each read and write gives SecretSpec its reason, `timber
//! init <component>/<installation>`, which its audit log keeps beside the
//! key's name and never its value.

use inquire::{InquireError, Password};
use secretspec::{ResolutionStatus, Secret, SecretBytes, SecretSpecError, Secrets, Spec};
use timber_seams::{CredentialName, Seam, SeamError, SeamResult, Source};
use zeroize::Zeroizing;

use super::{Hidden, Keys, PROFILE, PROJECT};

fn source() -> Source {
    Source::new(Seam::Host, "SecretSpec")
}

/// SecretSpec's library, in this process.
pub struct SecretSpec;

/// SecretSpec over `keys` in the vault at `address`, asked for the
/// installation `of`.
fn secrets(address: &str, of: &str, keys: &[CredentialName]) -> Result<Secrets, SecretSpecError> {
    let mut spec = Spec::builder(PROJECT);
    for key in keys {
        spec = spec.secret(
            key.as_str(),
            Secret::required(format!("A key of timber's installation {of}")),
        );
    }
    let mut secrets = Secrets::from_spec(spec.build()?)?.with_reason(format!("timber init {of}"));
    secrets.set_provider(address);
    secrets.set_profile(PROFILE);
    secrets.set_ignore_ambient_scope(true);
    Ok(secrets)
}

/// Unreadable naming `what`, in SecretSpec's words.
fn unreadable(what: String) -> impl FnOnce(SecretSpecError) -> SeamError {
    move |e| SeamError::unreadable(&source(), what, Some(e.to_string()))
}

impl Keys for SecretSpec {
    fn missing(
        &self,
        address: &str,
        of: &str,
        keys: &[CredentialName],
    ) -> SeamResult<Vec<CredentialName>> {
        let report = secrets(address, of, keys)
            .and_then(|secrets| secrets.report())
            .map_err(unreadable(format!("the keys of {of} in {address}")))?;
        let there = |key: &CredentialName| {
            report
                .secrets
                .iter()
                .any(|s| s.name == key.as_str() && s.status == ResolutionStatus::Resolved)
        };
        Ok(keys.iter().filter(|key| !there(key)).cloned().collect())
    }

    fn store(
        &self,
        address: &str,
        of: &str,
        key: &CredentialName,
        value: &Hidden,
    ) -> SeamResult<()> {
        secrets(address, of, std::slice::from_ref(key))
            .and_then(|secrets| secrets.set(key.as_str(), SecretBytes::from_slice(value.secret())))
            .map_err(unreadable(format!("{key} of {of} into {address}")))
    }
}

/// One hidden question at a terminal.
pub trait Prompt {
    /// What the person gave for `question`, unseen as they type, with
    /// `help` beside it; none where they cancelled it, and why where the
    /// terminal could not be read.
    fn hidden(&self, question: &str, help: &str) -> Result<Option<Zeroizing<String>>, String>;
}

/// The terminal timber runs in, asked through `inquire`, the crate
/// SecretSpec asks with, on its stderr.
pub struct Terminal;

impl Prompt for Terminal {
    fn hidden(&self, question: &str, help: &str) -> Result<Option<Zeroizing<String>>, String> {
        let asked = Password::new(question)
            .without_confirmation()
            .with_help_message(help)
            .prompt();
        match asked {
            Ok(given) => Ok(Some(Zeroizing::new(given))),
            Err(InquireError::OperationCanceled | InquireError::OperationInterrupted) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }
}

/// The value the person gives for `key` of the installation `of`; none
/// where they cancel the ask. SecretSpec's own ask takes an empty answer,
/// which would leave a key that reads as there and holds nothing, so an
/// empty one is refused here and asked again.
pub fn ask_key(prompt: &dyn Prompt, key: &CredentialName, of: &str) -> SeamResult<Option<Hidden>> {
    let question = format!("{key} for {of}:");
    let mut help = "paste its value, which is not shown; Esc leaves it missing";
    loop {
        let given = prompt.hidden(&question, help).map_err(|said| {
            SeamError::unreadable(
                &Source::new(Seam::Host, "terminal"),
                format!("{key} for {of}"),
                Some(said),
            )
        })?;
        match given {
            None => return Ok(None),
            Some(value) if value.trim().is_empty() => {
                help = "an empty value is no key: paste its value, or Esc leaves it missing";
            }
            Some(value) => return Ok(Some(Hidden::new(value.as_bytes().to_vec()))),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use tempfile::TempDir;

    use super::*;
    use crate::profiles::run::under_env;

    fn names(names: &[&str]) -> Vec<CredentialName> {
        names
            .iter()
            .map(|name| CredentialName::new(*name))
            .collect()
    }

    /// What `f` answers with SecretSpec's file and its audit log in the
    /// scratch folder `home`, and the shell naming another provider and
    /// profile, which the setup never reads.
    fn sealed<T>(home: &Path, f: impl FnOnce() -> T) -> T {
        let at = |folder: &str| home.join(folder).to_str().unwrap().to_string();
        let (config, state, data, cache) = (at("config"), at("state"), at("data"), at("cache"));
        under_env(
            &[
                ("HOME", home.to_str().unwrap()),
                ("XDG_CONFIG_HOME", &config),
                ("XDG_STATE_HOME", &state),
                ("XDG_DATA_HOME", &data),
                ("XDG_CACHE_HOME", &cache),
                ("SECRETSPEC_PROVIDER", "env://"),
                ("SECRETSPEC_PROFILE", "production"),
                ("SECRETSPEC_SCOPE", "web"),
            ],
            f,
        )
    }

    /// The address of the dotenv file `vault` in `home`.
    fn vault(home: &Path) -> String {
        format!("dotenv://{}", home.join("vault").display())
    }

    #[test]
    fn a_vault_that_holds_none_lacks_each_key() {
        let home = TempDir::new().unwrap();
        fs::write(home.path().join("vault"), "").unwrap();
        let keys = names(&["CLOUDFLARE_API", "WORKOS_API_KEY"]);
        let missing = sealed(home.path(), || {
            SecretSpec.missing(&vault(home.path()), "site/live", &keys)
        });
        assert_eq!(missing, Ok(keys));
    }

    #[test]
    fn a_vault_that_holds_one_of_two_lacks_the_other() {
        let home = TempDir::new().unwrap();
        fs::write(home.path().join("vault"), "CLOUDFLARE_API=cf_value\n").unwrap();
        let missing = sealed(home.path(), || {
            SecretSpec.missing(
                &vault(home.path()),
                "site/live",
                &names(&["CLOUDFLARE_API", "WORKOS_API_KEY"]),
            )
        });
        assert_eq!(missing, Ok(names(&["WORKOS_API_KEY"])));
    }

    #[test]
    fn a_key_stored_is_found_and_its_reason_is_logged_without_its_value() {
        let home = TempDir::new().unwrap();
        let keys = names(&["WORKOS_API_KEY"]);
        let address = vault(home.path());
        sealed(home.path(), || {
            let value = Hidden::new(b"sk_live_1".to_vec());
            SecretSpec
                .store(&address, "site/live", &keys[0], &value)
                .unwrap();
            assert_eq!(
                SecretSpec.missing(&address, "site/live", &keys),
                Ok(Vec::new())
            );
        });
        let held = fs::read_to_string(home.path().join("vault")).unwrap();
        assert!(held.contains("sk_live_1"), "{held}");
        let log = fs::read_to_string(home.path().join("state/secretspec/audit.log")).unwrap();
        assert!(log.contains("timber init site/live"), "{log}");
        assert!(!log.contains("sk_live_1"), "{log}");
    }

    #[test]
    fn a_vault_that_cannot_be_read_is_unreadable_in_secretspecs_words() {
        let home = TempDir::new().unwrap();
        fs::create_dir(home.path().join("vault")).unwrap();
        let answer = sealed(home.path(), || {
            SecretSpec.missing(
                &vault(home.path()),
                "site/live",
                &names(&["WORKOS_API_KEY"]),
            )
        });
        let Err(SeamError::Unreadable(u)) = answer else {
            panic!("answered {answer:?}, not unreadable")
        };
        assert!(u.what.contains("site/live"), "{}", u.what);
        assert!(!u.said.expect("SecretSpec's words").is_empty());
    }
}

#[cfg(test)]
mod ask {
    use std::cell::RefCell;

    use super::*;

    /// A terminal that gives each of `answers` in turn, keeping what it was
    /// asked.
    struct Scripted {
        answers: RefCell<Vec<Option<&'static str>>>,
        asked: RefCell<Vec<(String, String)>>,
    }

    impl Scripted {
        fn giving(answers: &[Option<&'static str>]) -> Scripted {
            Scripted {
                answers: RefCell::new(answers.iter().rev().copied().collect()),
                asked: RefCell::default(),
            }
        }
    }

    impl Prompt for Scripted {
        fn hidden(&self, question: &str, help: &str) -> Result<Option<Zeroizing<String>>, String> {
            self.asked
                .borrow_mut()
                .push((question.to_string(), help.to_string()));
            let answer = self.answers.borrow_mut().pop().expect("one ask too many");
            Ok(answer.map(|text| Zeroizing::new(text.to_string())))
        }
    }

    fn key() -> CredentialName {
        CredentialName::new("WORKOS_API_KEY")
    }

    #[test]
    fn an_empty_answer_is_refused_and_asked_again() {
        let terminal = Scripted::giving(&[Some(""), Some("  "), Some("sk_live_1")]);
        let given = ask_key(&terminal, &key(), "control-plane/production").unwrap();
        assert_eq!(given, Some(Hidden::new(b"sk_live_1".to_vec())));
        let asked = terminal.asked.borrow();
        assert_eq!(asked.len(), 3);
        for (question, _) in asked.iter() {
            assert_eq!(question, "WORKOS_API_KEY for control-plane/production:");
        }
        assert!(asked[1].1.contains("an empty value is no key"));
    }

    #[test]
    fn a_cancelled_ask_answers_none() {
        let terminal = Scripted::giving(&[None]);
        assert_eq!(ask_key(&terminal, &key(), "site/live"), Ok(None));
        let terminal = Scripted::giving(&[Some(""), None]);
        assert_eq!(ask_key(&terminal, &key(), "site/live"), Ok(None));
    }
}
