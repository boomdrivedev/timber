//! The store of one installation's credentials, and the token that opens
//! it, found before SecretSpec is asked anything: in a CI job, as its
//! variables name them; on a host, as the entry
//! `<component>-<installation>` of `[defaults.providers]` in SecretSpec's
//! own file names the store, and as weir's store keeps the token
//! (timber-gets-each-credential-through-secretspec,
//! a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec).
//!
//! A host with no such entry reads no other store in its place, and a
//! store that a token opens is asked nothing without one, so its tool
//! never falls back to a person's own sign-in. What is not found answers
//! in words that name the file, the entry or the variable, and hold no
//! address, since an address may hold a credential.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use timber_seams::Secret;
use weir_attach::{SecretName, SecretStore};

use super::{host, token_variable, SECRETSPEC_PROVIDER};

/// An installation's store as SecretSpec is told it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// What SecretSpec is told: an entry of its own file on a host, and an
    /// address in a job.
    pub store: String,
    /// The store's address.
    pub address: String,
    /// The token that opens it, with its variable, where one does.
    pub token: Option<(&'static str, Secret)>,
}

/// SecretSpec's own file, as SecretSpec finds it: in `config_home`, this
/// process's `XDG_CONFIG_HOME`, where that is an absolute path, and in
/// `.config` under `home` where it is not.
pub fn file(config_home: Option<OsString>, home: Option<&Path>) -> Option<PathBuf> {
    let folder = config_home
        .map(PathBuf::from)
        .filter(|folder| folder.is_absolute())
        .or_else(|| Some(home?.join(".config")))?;
    Some(folder.join("secretspec").join("config.toml"))
}

/// The store of a job, whose variables `variable` reads.
pub fn in_job(variable: &dyn Fn(&str) -> Option<OsString>) -> Result<Found, String> {
    let given = |name: &str| variable(name).filter(|value| !blank(value.as_encoded_bytes()));
    let address = given(SECRETSPEC_PROVIDER).ok_or_else(|| {
        format!(
            "the job's variable {SECRETSPEC_PROVIDER} is unset or empty, and it names the \
             installation's store"
        )
    })?;
    let address = address
        .into_string()
        .map_err(|_| format!("the job's variable {SECRETSPEC_PROVIDER} is not UTF-8"))?;
    let address = address.trim();
    // A bare name is a store's scheme here and never an entry of
    // SecretSpec's own file, which holds no name with `://`.
    let address = match address.contains(':') {
        true => address.to_string(),
        false => format!("{address}://"),
    };
    let token = match token_variable(&address) {
        None => None,
        Some(name) => {
            let token = given(name).ok_or_else(|| {
                format!(
                    "the job's variable {name} is unset or empty, and it holds the token of the \
                     store that {SECRETSPEC_PROVIDER} names"
                )
            })?;
            Some((name, trimmed(token.as_encoded_bytes())))
        }
    };
    Ok(Found {
        store: address.clone(),
        address,
        token,
    })
}

/// The store that `entry` names in `file`, SecretSpec's own, its token
/// read from `weirs`, weir's store, under timber's configuration folder
/// `folder`.
pub fn on_host(
    file: &Path,
    folder: &Path,
    entry: &str,
    weirs: &dyn SecretStore,
) -> Result<Found, String> {
    let address = named(file, entry)?;
    let token = match token_variable(&address) {
        None => None,
        Some(variable) => {
            let token = SecretName::of(folder, host::TOOL, &host::token_name(entry))
                .and_then(|name| weirs.read_secret(&name))
                .map_err(|e| {
                    format!("weir's store cannot give the token of the store {entry}: {e}")
                })?
                .filter(|token| !blank(token.as_bytes()))
                .ok_or_else(|| {
                    format!("weir's store holds no token of the store {entry}, which a token opens")
                })?;
            Some((variable, trimmed(token.as_bytes())))
        }
    };
    Ok(Found {
        store: entry.to_string(),
        address,
        token,
    })
}

/// The address of the store that `entry` names in `file`: the entry's
/// text, or its `uri`, beside which SecretSpec's `ref` alone may stand,
/// since a store that names a `cache` would keep the credential, one that
/// names a `fallback` is no one store, and one that names its
/// `credentials` would take its token from elsewhere than weir's store.
fn named(file: &Path, entry: &str) -> Result<String, String> {
    let shown = file.display();
    let missing = |said: &str| {
        format!(
            "{shown}{said} names no {entry} under [defaults.providers], the store of this \
             installation's credentials, and no other store is read in its place"
        )
    };
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(missing(", which is not there,"))
        }
        Err(e) => return Err(format!("{shown}, which names the store {entry}: {e}")),
    };
    // The parser's words quote the line, which may hold a credential.
    let read: toml::Table = toml::from_str(&text)
        .map_err(|_| format!("{shown}, which names the store {entry}, is no TOML document"))?;
    let named = read
        .get("defaults")
        .and_then(|defaults| defaults.get("providers"))
        .and_then(|providers| providers.get(entry))
        .ok_or_else(|| missing(""))?;
    let address = match named {
        toml::Value::String(address) => address,
        toml::Value::Table(table) => {
            if let Some(key) = table
                .keys()
                .find(|key| !["uri", "ref"].contains(&key.as_str()))
            {
                return Err(format!(
                    "the entry {entry} of {shown} holds {key}, and timber reads one store of an \
                     installation, by its uri, with its token in weir's store"
                ));
            }
            table
                .get("uri")
                .and_then(toml::Value::as_str)
                .unwrap_or_default()
        }
        _ => "",
    };
    match address.trim() {
        "" => Err(format!("the entry {entry} of {shown} names no store")),
        address => Ok(address.to_string()),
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
    use std::cell::Cell;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use proptest::prelude::*;
    use weir_attach::KeyError;

    use super::*;

    const FOLDER: &str = "/home/a/.config/timber";
    const TOKEN: &str = "ops_9a8b7c";

    /// weir's store in memory, which counts what it is asked.
    #[derive(Default)]
    struct Weirs {
        held: Mutex<BTreeMap<String, String>>,
        asked: Mutex<Cell<u32>>,
        fails: bool,
    }

    impl Weirs {
        fn holding(entry: &str, token: &str) -> Weirs {
            let weirs = Weirs::default();
            let name = SecretName::of(Path::new(FOLDER), "timber", &host::token_name(entry));
            weirs
                .held
                .lock()
                .unwrap()
                .insert(name.unwrap().service(), token.to_string());
            weirs
        }

        fn asked(&self) -> u32 {
            self.asked.lock().unwrap().get()
        }
    }

    impl SecretStore for Weirs {
        fn keep_secret(&self, _: &SecretName, _: &weir_attach::Secret) -> Result<(), KeyError> {
            panic!("an apply keeps no token")
        }

        fn read_secret(&self, name: &SecretName) -> Result<Option<weir_attach::Secret>, KeyError> {
            let asked = self.asked.lock().unwrap();
            asked.set(asked.get() + 1);
            assert_eq!(name.folder(), Path::new(FOLDER));
            if self.fails {
                return Err(KeyError::NoStore("plan9".into()));
            }
            Ok(self
                .held
                .lock()
                .unwrap()
                .get(&name.service())
                .map(|token| weir_attach::Secret::new(token.as_bytes().to_vec()).unwrap()))
        }
    }

    /// SecretSpec's own file, holding `text`, in a folder of the test's.
    fn written(text: &str) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::TempDir::new().unwrap();
        let file = dir.path().join("config.toml");
        std::fs::write(&file, text).unwrap();
        (dir, file)
    }

    fn found(text: &str, weirs: &Weirs) -> Result<Found, String> {
        let (_dir, file) = written(text);
        on_host(&file, Path::new(FOLDER), "site-live", weirs)
            .map_err(|said| said.replace(&file.display().to_string(), "FILE"))
    }

    fn opened(token: &str) -> Option<(&'static str, Secret)> {
        Some((
            "OP_SERVICE_ACCOUNT_TOKEN",
            Secret::new(token.as_bytes().to_vec()),
        ))
    }

    // Requirement: A host reads the store that SecretSpec's own file names

    #[test]
    fn the_entry_of_the_installation_names_its_store_and_weirs_store_its_token() {
        let weirs = Weirs::holding("site-live", &format!("{TOKEN}\n"));
        for entry in [
            "site-live = \"onepassword+token://boomdrive-site-live\"",
            "site-live = { uri = \"onepassword+token://boomdrive-site-live\" }",
        ] {
            assert_eq!(
                found(&format!("[defaults.providers]\n{entry}\n"), &weirs),
                Ok(Found {
                    store: "site-live".into(),
                    address: "onepassword+token://boomdrive-site-live".into(),
                    token: opened(TOKEN),
                })
            );
        }
    }

    #[test]
    fn a_file_with_no_entry_names_the_file_and_the_entry_and_reads_no_default() {
        let weirs = Weirs::holding("site-live", TOKEN);
        let said = found(
            "[defaults]\nprovider = \"dotenv://default\"\n[defaults.providers]\nother = \"env\"\n",
            &weirs,
        )
        .unwrap_err();
        assert!(said.starts_with("FILE names no site-live"), "{said}");
        assert!(!said.contains("dotenv"), "{said}");
        assert_eq!(weirs.asked(), 0);
    }

    #[test]
    fn a_file_that_is_not_there_names_the_file_and_the_entry() {
        let file = Path::new("/nonexistent/secretspec/config.toml");
        let weirs = Weirs::default();
        let said = on_host(file, Path::new(FOLDER), "site-live", &weirs).unwrap_err();
        assert!(
            said.contains("/nonexistent/secretspec/config.toml"),
            "{said}"
        );
        assert!(said.contains("site-live"), "{said}");
    }

    #[test]
    fn an_entry_of_more_than_one_store_is_not_read() {
        let weirs = Weirs::holding("site-live", TOKEN);
        for (key, rest) in [
            (
                "cache",
                "cache = { provider = \"dotenv://c\", max_age = \"8h\" }",
            ),
            ("credentials", "credentials = { token = \"env://\" }"),
        ] {
            let said = found(
                &format!("[defaults.providers]\nsite-live = {{ uri = \"op://v\", {rest} }}\n"),
                &weirs,
            )
            .unwrap_err();
            assert!(said.contains(&format!("holds {key}")), "{said}");
        }
        for empty in ["\"\"", "3", "{}"] {
            let said = found(
                &format!("[defaults.providers]\nsite-live = {empty}\n"),
                &weirs,
            )
            .unwrap_err();
            assert!(said.contains("names no store"), "{said}");
        }
        let said = found("[defaults\nsite-live = \"op://user:pass@v\"", &weirs).unwrap_err();
        assert!(!said.contains("pass@"), "{said}");
    }

    #[test]
    fn secretspecs_file_is_where_secretspec_finds_it() {
        let home = Path::new("/home/a");
        let given = |xdg: Option<&str>| file(xdg.map(OsString::from), Some(home));
        let at = |path: &str| Some(PathBuf::from(path));
        assert_eq!(given(None), at("/home/a/.config/secretspec/config.toml"));
        assert_eq!(given(Some("/x")), at("/x/secretspec/config.toml"));
        assert_eq!(
            given(Some("relative")),
            at("/home/a/.config/secretspec/config.toml")
        );
        assert_eq!(file(None, None), None);
    }

    // Requirement: A host's store token comes from weir's store

    #[test]
    fn a_token_weirs_store_lacks_or_cannot_give_names_weirs_store_and_the_entry() {
        let text = "[defaults.providers]\nsite-live = \"onepassword://v\"\n";
        let fails = Weirs {
            fails: true,
            ..Weirs::default()
        };
        for weirs in [
            Weirs::default(),
            Weirs::holding("site-other", TOKEN),
            Weirs::holding("site-live", "\n"),
            fails,
        ] {
            let said = found(text, &weirs).unwrap_err();
            assert!(said.starts_with("weir's store"), "{said}");
            assert!(said.contains("site-live"), "{said}");
        }
    }

    #[test]
    fn a_store_that_takes_no_token_asks_weirs_store_nothing() {
        let weirs = Weirs::default();
        let text = "[defaults.providers]\nsite-live = \"dotenv:///srv/site.env\"\n";
        assert_eq!(
            found(text, &weirs),
            Ok(Found {
                store: "site-live".into(),
                address: "dotenv:///srv/site.env".into(),
                token: None,
            })
        );
        assert_eq!(weirs.asked(), 0);
    }

    proptest! {
        /// weir takes the token's name whatever the entry's length and
        /// characters.
        #[test]
        fn a_tokens_name_is_one_weir_takes(entry in "\\PC{0,200}") {
            let name = host::token_name(&entry);
            prop_assert!(SecretName::of(Path::new(FOLDER), "timber", &name).is_ok(), "{}", name);
            prop_assert_eq!(name.len(), 32);
        }
    }

    // Requirement: A CI job reads the store its variables name

    fn job(variables: &[(&str, &str)]) -> Result<Found, String> {
        in_job(&|name| {
            variables
                .iter()
                .find(|(held, _)| *held == name)
                .map(|(_, value)| OsString::from(value))
        })
    }

    #[test]
    fn a_jobs_variables_name_its_store_and_its_token() {
        let vault = "onepassword+token://boomdrive-site-live";
        assert_eq!(
            job(&[
                ("SECRETSPEC_PROVIDER", vault),
                ("OP_SERVICE_ACCOUNT_TOKEN", TOKEN)
            ]),
            Ok(Found {
                store: vault.into(),
                address: vault.into(),
                token: opened(TOKEN),
            })
        );
        for env in ["env", "env://"] {
            let found = job(&[("SECRETSPEC_PROVIDER", env)]).unwrap();
            assert_eq!((found.store.as_str(), found.token), ("env://", None));
        }
    }

    #[test]
    fn a_job_that_names_no_store_names_the_variable() {
        for variables in [&[][..], &[("SECRETSPEC_PROVIDER", "")]] {
            let said = job(variables).unwrap_err();
            assert!(said.contains("SECRETSPEC_PROVIDER"), "{said}");
        }
    }

    #[test]
    fn a_job_whose_token_is_empty_names_its_variable() {
        for (store, variable) in [
            ("onepassword://v", "OP_SERVICE_ACCOUNT_TOKEN"),
            ("bws://p", "BWS_ACCESS_TOKEN"),
            ("doppler", "DOPPLER_TOKEN"),
        ] {
            for variables in [
                &[("SECRETSPEC_PROVIDER", store)][..],
                &[("SECRETSPEC_PROVIDER", store), (variable, "")],
            ] {
                let said = job(variables).unwrap_err();
                assert!(said.contains(variable), "{said}");
            }
        }
    }
}
