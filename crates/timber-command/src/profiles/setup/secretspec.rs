//! The keys of an installation's place through SecretSpec's library, and
//! the asks of a key or a sign-in that is missing: the one way the setup
//! reads and stores a key
//! (a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec).
//!
//! The declaration is built in code: one required secret for each key,
//! under the project `timber` and the profile `default`, whose provider is
//! the place's address as the policy gives it, so an apply that builds the
//! same one reads what the setup stored. Neither the shell's
//! `SECRETSPEC_PROVIDER`, profile nor scope changes it. Each read and write
//! gives SecretSpec its reason, `timber init <component>/<installation>`,
//! which its audit log keeps beside the key's name and never its value.

use inquire::{Confirm, InquireError, Password, Select, Text};
use secretspec::{
    Generation, NamedResolution, ResolutionStatus, Secret, SecretBytes, SecretSpecError, Secrets,
    Spec,
};
use timber_seams::{CredentialName, Seam, SeamError, SeamResult, Source, FINGERPRINT_KEY};
use zeroize::Zeroizing;

use super::plain_file::PlainFile;
use super::{as_shown, unseen, Hidden, Keys, Lacks, PROFILE, PROJECT};

fn source() -> Source {
    Source::new(Seam::Host, "SecretSpec")
}

/// SecretSpec's library, in this process.
pub struct SecretSpec;

/// SecretSpec over `declared`, each secret by its name, in the place at
/// `address`, asked for the installation `of`.
fn secrets<'k>(
    address: &str,
    of: &str,
    declared: impl IntoIterator<Item = (&'k str, Secret)>,
) -> Result<Secrets, SecretSpecError> {
    let mut spec = Spec::builder(PROJECT);
    for (name, secret) in declared {
        spec = spec.secret(name, secret);
    }
    let mut secrets = Secrets::from_spec(spec.build()?)?.with_reason(format!("timber init {of}"));
    secrets.set_provider(address);
    secrets.set_profile(PROFILE);
    secrets.set_ignore_ambient_scope(true);
    Ok(secrets)
}

/// The declaration of the key `name` of the installation `of`.
fn key_of<'k>(name: &'k str, of: &str) -> (&'k str, Secret) {
    let what = format!("A key of timber's installation {of}");
    (name, Secret::required(what))
}

/// The declaration of the fingerprint key, which makes none.
fn fingerprint_key() -> Secret {
    Secret::required("The key of each fingerprint in timber's reports")
}

/// Unreadable naming `what`, in SecretSpec's words.
fn unreadable(what: String) -> impl FnOnce(SecretSpecError) -> SeamError {
    move |e| SeamError::unreadable(&source(), what, Some(e.to_string()))
}

impl Keys for SecretSpec {
    fn lacks(&self, address: &str, of: &str, keys: &[CredentialName]) -> SeamResult<Lacks> {
        let declared = keys
            .iter()
            .map(|key| key_of(key.as_str(), of))
            .chain([(FINGERPRINT_KEY, fingerprint_key())]);
        let report = secrets(address, of, declared)
            .and_then(|secrets| secrets.report())
            .map_err(unreadable(format!("the keys of {of} in {address}")))?;
        let there = |key: &str| {
            report
                .secrets
                .iter()
                .any(|s| s.name == key && s.status == ResolutionStatus::Resolved)
        };
        Ok(Lacks {
            keys: keys
                .iter()
                .filter(|key| !there(key.as_str()))
                .cloned()
                .collect(),
            fingerprint_key: !there(FINGERPRINT_KEY),
        })
    }

    fn store(
        &self,
        address: &str,
        of: &str,
        key: &CredentialName,
        value: &Hidden,
    ) -> SeamResult<()> {
        secrets(address, of, [key_of(key.as_str(), of)])
            .and_then(|secrets| secrets.set(key.as_str(), SecretBytes::from_slice(value.secret())))
            .map_err(unreadable(format!("{key} of {of} into {address}")))
    }

    fn plain_file(&self, address: &str, key: &str) -> Option<PlainFile> {
        PlainFile::of(address, key)
    }

    fn make_fingerprint_key(&self, address: &str, of: &str) -> SeamResult<()> {
        let what = || format!("{FINGERPRINT_KEY} of {of} into {address}");
        let declared = fingerprint_key().generate(Generation::hex());
        let made = secrets(address, of, [(FINGERPRINT_KEY, declared)])
            .and_then(|secrets| secrets.resolve_named_bytes(FINGERPRINT_KEY))
            .map_err(unreadable(what()))?;
        match made {
            NamedResolution::Resolved(_) => Ok(()),
            _ => Err(SeamError::unreadable(
                &source(),
                what(),
                Some("SecretSpec made none".into()),
            )),
        }
    }
}

/// The questions of the setup at a terminal.
pub trait Prompt {
    /// `words` shown, on lines of their own.
    fn show(&self, words: &str);

    /// Whether the person says yes to `question`; no answer is a no.
    fn yes(&self, question: &str) -> bool;

    /// Which of `names` the person picks, by its place among them; none where
    /// they cancel it.
    fn pick(&self, question: &str, names: &[String]) -> Result<Option<usize>, String>;

    /// What the person gave for `question`, shown as they type, so for
    /// nothing that is a secret; none where they cancelled it.
    fn shown(&self, question: &str) -> Result<Option<String>, String>;

    /// What the person gave for `question`, unseen as they type, with
    /// `help` beside it; none where they cancelled it, and why where the
    /// terminal could not be read.
    fn hidden(&self, question: &str, help: &str) -> Result<Option<Zeroizing<String>>, String>;
}

/// The terminal timber runs in, asked through `inquire`, the crate
/// SecretSpec asks with, on its stderr.
pub struct Terminal;

/// An answer of `inquire`'s; none where the person cancelled the question.
fn answered<T>(answer: Result<T, InquireError>) -> Result<Option<T>, String> {
    match answer {
        Ok(given) => Ok(Some(given)),
        Err(InquireError::OperationCanceled | InquireError::OperationInterrupted) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

impl Prompt for Terminal {
    fn show(&self, words: &str) {
        eprintln!("{words}");
    }

    fn yes(&self, question: &str) -> bool {
        let asked = unseen::asked(|| Confirm::new(question).with_default(false).prompt());
        matches!(asked, Ok(true))
    }

    fn pick(&self, question: &str, names: &[String]) -> Result<Option<usize>, String> {
        let asked = unseen::asked(|| Select::new(question, names.to_vec()).raw_prompt());
        Ok(answered(asked)?.map(|picked| picked.index))
    }

    fn shown(&self, question: &str) -> Result<Option<String>, String> {
        answered(unseen::asked(|| Text::new(question).prompt()))
    }

    fn hidden(&self, question: &str, help: &str) -> Result<Option<Zeroizing<String>>, String> {
        let asked = unseen::asked(|| {
            Password::new(question)
                .without_confirmation()
                .with_help_message(help)
                .prompt()
        });
        Ok(answered(asked)?.map(Zeroizing::new))
    }
}

/// The value the person gives for `key` of the installation `of`; none
/// where they cancel the ask.
pub fn ask_key(prompt: &dyn Prompt, key: &CredentialName, of: &str) -> SeamResult<Option<Hidden>> {
    ask_for(
        prompt,
        &format!("{key} for {of}"),
        "paste its value, which is not shown; Esc leaves it missing",
    )
}

/// The sign-in `name` that the person gives for the place at `address`;
/// none where they cancel the ask. timber cannot see what a sign-in reads,
/// so the ask says what it must.
pub fn ask_sign_in(prompt: &dyn Prompt, name: &str, address: &str) -> SeamResult<Option<Hidden>> {
    ask_for(
        prompt,
        &format!("the sign-in {name} of {}", as_shown(address)),
        "give one that reads that place alone; it is not shown, and Esc leaves it missing",
    )
}

/// The person's answer for `what`; none where they cancel the ask.
/// SecretSpec's own ask takes an empty answer, which would leave a secret
/// that reads as there and holds nothing, so an empty one is refused here
/// and asked again.
fn ask_for(prompt: &dyn Prompt, what: &str, help: &str) -> SeamResult<Option<Hidden>> {
    let question = format!("{what}:");
    let again = format!("an empty value is none: {help}");
    let mut help = help;
    loop {
        let given = prompt.hidden(&question, help).map_err(|said| {
            SeamError::unreadable(&Source::new(Seam::Host, "terminal"), what, Some(said))
        })?;
        match given {
            None => return Ok(None),
            Some(value) if value.trim().is_empty() => help = &again,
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
            .map(|name| CredentialName::of(*name).unwrap())
            .collect()
    }

    fn lacks(keys: &[&str], fingerprint_key: bool) -> Lacks {
        Lacks {
            keys: names(keys),
            fingerprint_key,
        }
    }

    /// The fingerprint key that the dotenv file `place` in `home` holds.
    fn fingerprint_key_in(home: &Path) -> String {
        let held = fs::read_to_string(home.join("place")).unwrap();
        let line = held
            .lines()
            .find_map(|line| line.strip_prefix("TIMBER_FINGERPRINT_KEY="));
        line.expect("the key").trim_matches(['"', '\'']).to_string()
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

    /// The address of the dotenv file `place` in `home`.
    fn place(home: &Path) -> String {
        format!("dotenv://{}", home.join("place").display())
    }

    #[test]
    fn a_place_that_holds_none_lacks_each_key() {
        let home = TempDir::new().unwrap();
        fs::write(home.path().join("place"), "").unwrap();
        let keys = names(&["CLOUDFLARE_API", "WORKOS_API_KEY"]);
        let missing = sealed(home.path(), || {
            SecretSpec.lacks(&place(home.path()), "site/live", &keys)
        });
        assert_eq!(
            missing,
            Ok(lacks(&["CLOUDFLARE_API", "WORKOS_API_KEY"], true))
        );
    }

    #[test]
    fn a_place_that_holds_one_of_two_lacks_the_other() {
        let home = TempDir::new().unwrap();
        fs::write(
            home.path().join("place"),
            "CLOUDFLARE_API=cf_value\nTIMBER_FINGERPRINT_KEY=00ff\n",
        )
        .unwrap();
        let missing = sealed(home.path(), || {
            SecretSpec.lacks(
                &place(home.path()),
                "site/live",
                &names(&["CLOUDFLARE_API", "WORKOS_API_KEY"]),
            )
        });
        assert_eq!(missing, Ok(lacks(&["WORKOS_API_KEY"], false)));
    }

    #[test]
    fn a_key_stored_is_found_and_its_reason_is_logged_without_its_value() {
        let home = TempDir::new().unwrap();
        let keys = names(&["WORKOS_API_KEY"]);
        let address = place(home.path());
        sealed(home.path(), || {
            let value = Hidden::new(b"sk_live_1".to_vec());
            SecretSpec
                .store(&address, "site/live", &keys[0], &value)
                .unwrap();
            assert_eq!(
                SecretSpec.lacks(&address, "site/live", &keys),
                Ok(lacks(&[], true))
            );
        });
        let held = fs::read_to_string(home.path().join("place")).unwrap();
        assert!(held.contains("sk_live_1"), "{held}");
        let log = fs::read_to_string(home.path().join("state/secretspec/audit.log")).unwrap();
        assert!(log.contains("timber init site/live"), "{log}");
        assert!(!log.contains("sk_live_1"), "{log}");
    }

    #[test]
    fn the_fingerprint_key_is_made_once_and_then_left() {
        let home = TempDir::new().unwrap();
        fs::write(home.path().join("place"), "").unwrap();
        let address = place(home.path());
        sealed(home.path(), || {
            assert_eq!(
                SecretSpec.lacks(&address, "site/live", &[]),
                Ok(lacks(&[], true))
            );
            assert!(fs::read(home.path().join("place")).unwrap().is_empty());
            SecretSpec
                .make_fingerprint_key(&address, "site/live")
                .unwrap();
            let made = fingerprint_key_in(home.path());
            assert_eq!(made.len(), 64, "{made}");
            assert!(made.bytes().all(|b| b.is_ascii_hexdigit()), "{made}");
            assert_eq!(
                SecretSpec.lacks(&address, "site/live", &[]),
                Ok(lacks(&[], false))
            );
            SecretSpec
                .make_fingerprint_key(&address, "site/live")
                .unwrap();
            assert_eq!(fingerprint_key_in(home.path()), made);
        });
    }

    #[test]
    fn a_place_that_cannot_be_read_is_unreadable_in_secretspecs_words() {
        let home = TempDir::new().unwrap();
        fs::create_dir(home.path().join("place")).unwrap();
        let answer = sealed(home.path(), || {
            SecretSpec.lacks(
                &place(home.path()),
                "site/live",
                &names(&["WORKOS_API_KEY"]),
            )
        });
        let Err(SeamError::Unreadable(u)) = answer else {
            panic!("answered {answer:?}, not unreadable")
        };
        assert!(u.what.contains("site/live"), "{}", u.what);
        assert!(u.what.contains(&place(home.path())), "{}", u.what);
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
        fn show(&self, words: &str) {
            panic!("an ask of a secret showed {words}")
        }

        fn yes(&self, question: &str) -> bool {
            panic!("an ask of a secret asked {question}")
        }

        fn pick(&self, question: &str, _: &[String]) -> Result<Option<usize>, String> {
            panic!("an ask of a secret asked {question}")
        }

        fn shown(&self, question: &str) -> Result<Option<String>, String> {
            panic!("an ask of a secret asked {question}")
        }

        fn hidden(&self, question: &str, help: &str) -> Result<Option<Zeroizing<String>>, String> {
            self.asked
                .borrow_mut()
                .push((question.to_string(), help.to_string()));
            let answer = self.answers.borrow_mut().pop().expect("one ask too many");
            Ok(answer.map(|text| Zeroizing::new(text.to_string())))
        }
    }

    fn key() -> CredentialName {
        CredentialName::of("WORKOS_API_KEY").unwrap()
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
        assert!(asked[1].1.contains("an empty value is none"));
    }

    #[test]
    fn a_cancelled_ask_answers_none() {
        let terminal = Scripted::giving(&[None]);
        assert_eq!(ask_key(&terminal, &key(), "site/live"), Ok(None));
        let terminal = Scripted::giving(&[Some(""), None]);
        assert_eq!(ask_key(&terminal, &key(), "site/live"), Ok(None));
    }

    const ADDRESS: &str = "vault://kv/site-live";

    #[test]
    fn a_sign_in_is_asked_for_by_its_name_and_its_place() {
        let terminal = Scripted::giving(&[Some("s.token")]);
        let given = ask_sign_in(&terminal, "access_token", ADDRESS).unwrap();
        assert_eq!(given, Some(Hidden::new(b"s.token".to_vec())));
        let asked = terminal.asked.borrow();
        let (question, help) = &asked[0];
        assert_eq!(
            question,
            "the sign-in access_token of vault://kv/site-live:"
        );
        assert!(help.contains("reads that place alone"), "{help}");
    }

    #[test]
    fn an_empty_sign_in_is_refused_and_a_cancelled_one_is_none() {
        let terminal = Scripted::giving(&[Some(" "), None]);
        assert_eq!(ask_sign_in(&terminal, "access_token", ADDRESS), Ok(None));
        let asked = terminal.asked.borrow();
        assert_eq!(asked.len(), 2);
        assert!(asked[1].1.contains("an empty value is none"));
        assert!(asked[1].1.contains("reads that place alone"));
    }
}
