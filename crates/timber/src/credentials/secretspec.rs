//! The binding's reader of an installation's credentials, bound for apply
//! alone: it finds the installation's store and its token ([`store`]) and
//! runs timber's own binary as the reader ([`super::reader`]), handing it
//! the names on its standard input and the token in the one variable the
//! store reads (timber-gets-each-credential-through-secretspec).
//!
//! That run sees no variable that would choose another store, profile or
//! scope of SecretSpec's, and no token of any store but the installation's
//! own, so a token of the host's or of the person's is never read in its
//! place. Whatever stops the read is unreadable, naming the credential,
//! the installation and where timber looked
//! (an-apply-that-cannot-read-its-credential-changes-nothing).

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use timber_seams::{
    CredentialName, Credentials, Given, Installation, Seam, SeamError, SeamResult, Secret, Source,
};
use weir_attach::{KeyError, SecretName, SecretStore};
use zeroize::Zeroizing;

use super::reader::{Answer, Request, WORD};
use super::store::{self, Found};
use super::{host, job, scheme, token_variables, ENV, SECRETSPEC_PROVIDER};
use crate::profiles::run::Tool;
use crate::profiles::target::adapter::table::Named;

/// The profile name its answers carry.
pub const PROFILE: &str = "secretspec";

/// SecretSpec's own variables that choose what is read, and 1Password's
/// other ways to sign in, which `op` would take before a token.
const CHOOSING: [&str; 6] = [
    SECRETSPEC_PROVIDER,
    "SECRETSPEC_PROFILE",
    "SECRETSPEC_SCOPE",
    "SECRETSPEC_REASON",
    "OP_CONNECT_*",
    "OP_SESSION_*",
];

/// Where an installation's store is named.
pub enum Place {
    /// In a CI job, by its variables.
    Job,
    /// On a host, by SecretSpec's own file, its token kept in weir's store
    /// under timber's configuration folder.
    Host {
        file: Option<PathBuf>,
        folder: PathBuf,
        weirs: Box<dyn SecretStore>,
    },
}

/// weir's store of this operating system, opened at a read alone, so an
/// apply whose store takes no token asks it nothing.
pub struct Weirs;

impl SecretStore for Weirs {
    fn keep_secret(&self, name: &SecretName, secret: &weir_attach::Secret) -> Result<(), KeyError> {
        weir_attach::secret_store()?.keep_secret(name, secret)
    }

    fn read_secret(&self, name: &SecretName) -> Result<Option<weir_attach::Secret>, KeyError> {
        weir_attach::secret_store()?.read_secret(name)
    }
}

/// The reader of credentials over SecretSpec.
pub struct SecretSpec {
    tool: Tool,
    place: Place,
}

impl SecretSpec {
    /// The reader over the stores `place` names, running timber's own
    /// binary at `program`.
    pub fn new(program: impl Into<PathBuf>, place: Place) -> SecretSpec {
        SecretSpec {
            tool: Tool::new(program, SecretSpec::source()),
            place,
        }
    }

    /// The reader of this process: a job's where `in_job`, and a host's
    /// otherwise, whose bindings file is `bindings` and whose person's
    /// home is `home`.
    pub fn bound(in_job: bool, bindings: &Path, home: Option<&Path>) -> SecretSpec {
        let place = match in_job {
            true => Place::Job,
            false => Place::Host {
                file: store::file(std::env::var_os("XDG_CONFIG_HOME"), home),
                folder: bindings.parent().unwrap_or(bindings).to_path_buf(),
                weirs: Box::new(Weirs),
            },
        };
        // An executable that cannot be named is run by its own name, whose
        // failure is the answer.
        let program = std::env::current_exe().unwrap_or_else(|_| "timber".into());
        SecretSpec::new(program, place)
    }

    /// The host and this profile, as every answer names them.
    pub fn source() -> Source {
        Source::new(Seam::Host, PROFILE)
    }

    /// The store of `installation`, or why none is found.
    fn found(&self, installation: &Installation) -> Result<Found, String> {
        match &self.place {
            Place::Job => store::in_job(&job::variable),
            Place::Host {
                file,
                folder,
                weirs,
            } => {
                let entry = host::entry(
                    &installation.channel.component_name().to_string(),
                    installation.name.as_str(),
                );
                let file = file.as_deref().ok_or_else(|| {
                    format!(
                        "neither XDG_CONFIG_HOME nor HOME places SecretSpec's own file, which \
                         names the store {entry}"
                    )
                })?;
                store::on_host(file, folder, &entry, weirs.as_ref())
            }
        }
    }
}

impl Credentials for SecretSpec {
    fn read(&self, installation: &Installation, names: &[CredentialName]) -> SeamResult<Given> {
        let named = Named(installation);
        let unread = |name: &str, said: String| {
            SeamError::unreadable(
                &SecretSpec::source(),
                format!("credential {name} of {named}"),
                Some(said),
            )
        };
        let Some(first) = names.first() else {
            return Ok(Given::none());
        };
        let found = self
            .found(installation)
            .map_err(|said| unread(first.as_str(), said))?;
        let request = Request {
            store: found.store.clone(),
            address: found.address.clone(),
            in_job: matches!(self.place, Place::Job),
            component: installation.channel.component_name().to_string(),
            installation: installation.name.to_string(),
            names: names.to_vec(),
        };
        let asked = serde_json::to_vec(&request).expect("a request is plain data");
        // The variables of a store that is the run's own variables are what
        // it holds, a credential of a token's own name among them.
        let of_env = scheme(&found.address) == ENV;
        let held = |variable: &str| of_env && names.iter().any(|name| name.as_str() == variable);
        let drop: Vec<&str> = CHOOSING
            .into_iter()
            .chain(token_variables())
            .filter(|variable| !held(variable))
            .collect();
        let set: Vec<(&str, &OsStr)> = found
            .token
            .iter()
            .map(|(variable, token)| (*variable, OsStr::from_bytes(token.as_bytes())))
            .collect();
        let args = [WORD];
        let ran = self.tool.fed(None, &args, &drop, &set, &asked)?;
        if ran.code != Some(0) {
            return Err(self.tool.failed(&args, &ran));
        }
        let printed = Zeroizing::new(ran.stdout);
        let answer: Answer = serde_json::from_slice(&printed).map_err(|_| {
            // The parser's words may quote a value.
            unread(
                first.as_str(),
                "timber's own reader answered no answer of its form".into(),
            )
        })?;
        let mut values = match answer {
            Answer::Read(values) => values,
            Answer::Unread(not) => {
                return Err(unread(&not.name, format!("{}: {}", not.place, not.said)))
            }
        };
        names.iter().try_fold(Given::none(), |given, name| {
            let value = values
                .remove(name)
                .and_then(|read| Some((STANDARD.decode(&*read.value).ok()?, read.fingerprint)));
            let (value, fingerprint) = value.ok_or_else(|| {
                unread(
                    name.as_str(),
                    "timber's own reader answered no value of it".into(),
                )
            })?;
            Ok(given.with(name.clone(), Secret::new(value), fingerprint))
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_seams::{ChannelId, ChannelName, ComponentName, InstallationName};

    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Call, Ran};

    const TIMBER: &str = "/bin/timber-under-test";
    const TOKEN: &str = "ops_9a8b7c";

    /// weir's store, which gives every name `TOKEN`.
    struct Keeps;

    impl SecretStore for Keeps {
        fn keep_secret(&self, _: &SecretName, _: &weir_attach::Secret) -> Result<(), KeyError> {
            panic!("an apply keeps no token")
        }

        fn read_secret(&self, _: &SecretName) -> Result<Option<weir_attach::Secret>, KeyError> {
            weir_attach::Secret::new(TOKEN.as_bytes().to_vec()).map(Some)
        }
    }

    fn live() -> Installation {
        Installation {
            name: InstallationName::new("live"),
            channel: ChannelId::new(Some(ComponentName::new("site")), ChannelName::new("beta")),
            waits: false,
            settings: json!({}),
        }
    }

    fn names(names: &[&str]) -> Vec<CredentialName> {
        names
            .iter()
            .map(|name| CredentialName::of(*name).unwrap())
            .collect()
    }

    fn answering(answer: serde_json::Value) -> impl Fn(&Call) -> std::io::Result<Ran> {
        move |_| Ok(printed(0, answer.to_string().as_bytes(), b""))
    }

    fn printed(code: i32, stdout: &[u8], stderr: &[u8]) -> Ran {
        Ran {
            code: Some(code),
            status: format!("exit status: {code}"),
            stdout: stdout.to_vec(),
            stderr: stderr.to_vec(),
        }
    }

    /// What the host whose `site-live` is `address` reads for `live`.
    fn on_host(address: &str, asked: &[&str]) -> SeamResult<Given> {
        let dir = tempfile::TempDir::new().unwrap();
        let file = dir.path().join("config.toml");
        let text = format!("[defaults.providers]\nsite-live = \"{address}\"\n");
        std::fs::write(&file, text).unwrap();
        let place = Place::Host {
            file: Some(file),
            folder: "/home/a/.config/timber".into(),
            weirs: Box::new(Keeps),
        };
        SecretSpec::new(TIMBER, place).read(&live(), &names(asked))
    }

    fn read_one(name: &str) -> serde_json::Value {
        json!({ "read": { name: {
            "value": STANDARD.encode("cf-token\n"),
            "fingerprint": "hmac-sha256:00",
        } } })
    }

    fn unreadable(answer: SeamResult<Given>) -> (String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, SecretSpec::source());
                (u.what, u.said.unwrap_or_default())
            }
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    // Requirement: The store's token reaches SecretSpec's read alone

    #[test]
    fn the_reader_sees_the_stores_token_and_no_other_and_no_argument_holds_it() {
        let reader = StandIn::new(TIMBER, answering(read_one("CLOUDFLARE_SITES")));
        let host = [
            ("SECRETSPEC_PROVIDER", "dotenv://the-hosts"),
            ("SECRETSPEC_PROFILE", "the-hosts"),
            ("SECRETSPEC_SCOPE", "the-hosts"),
            ("SECRETSPEC_REASON", "the-hosts"),
            ("OP_SERVICE_ACCOUNT_TOKEN", "the-hosts"),
            ("OP_CONNECT_TOKEN", "the-hosts"),
            ("CLOUDFLARE_API_TOKEN", "the-hosts"),
            ("DOPPLER_TOKEN", "the-hosts"),
        ];
        let given = under_env(&host, || {
            on_host("onepassword://boomdrive-site-live", &["CLOUDFLARE_SITES"])
        })
        .unwrap();
        let name = &names(&["CLOUDFLARE_SITES"])[0];
        assert_eq!(given.secret(name).unwrap().as_bytes(), b"cf-token\n");
        assert_eq!(given.fingerprints()[name].as_str(), "hmac-sha256:00");

        let call = reader.calls().remove(0);
        assert_eq!(call.args_text(), [WORD]);
        assert_eq!(
            call.var("OP_SERVICE_ACCOUNT_TOKEN"),
            Some(OsStr::new(TOKEN))
        );
        for (variable, _) in host {
            if variable != "OP_SERVICE_ACCOUNT_TOKEN" {
                assert_eq!(call.var(variable), None, "{variable}");
            }
        }
        let asked: serde_json::Value = serde_json::from_slice(&call.input.unwrap()).unwrap();
        assert_eq!(
            asked,
            json!({
                "store": "site-live",
                "address": "onepassword://boomdrive-site-live",
                "in_job": false,
                "component": "site",
                "installation": "live",
                "names": ["CLOUDFLARE_SITES"],
            })
        );
    }

    #[test]
    fn a_store_of_the_runs_variables_keeps_a_credential_of_a_tokens_own_name() {
        let reader = StandIn::new(TIMBER, answering(read_one("CLOUDFLARE_API_TOKEN")));
        let host = [
            ("CLOUDFLARE_API_TOKEN", "the run's"),
            ("DOPPLER_TOKEN", "the run's"),
        ];
        under_env(&host, || on_host("env://", &["CLOUDFLARE_API_TOKEN"])).unwrap();
        let call = reader.calls().remove(0);
        assert_eq!(
            call.var("CLOUDFLARE_API_TOKEN"),
            Some(OsStr::new("the run's"))
        );
        assert_eq!(call.var("DOPPLER_TOKEN"), None);
    }

    // Requirement: A credential that cannot be read is unreadable, naming
    // it and where timber looked

    #[test]
    fn what_the_reader_could_not_read_names_it_the_installation_and_the_place() {
        let _reader = StandIn::new(
            TIMBER,
            answering(json!({ "unread": {
                "name": "CLOUDFLARE_SITES",
                "place": "onepassword://boomdrive-site-live",
                "said": "the store holds none",
            } })),
        );
        let (what, said) = unreadable(on_host("op://v", &["CLOUDFLARE_SITES"]));
        assert_eq!(
            what,
            "credential CLOUDFLARE_SITES of installation live of site"
        );
        assert_eq!(
            said,
            "onepassword://boomdrive-site-live: the store holds none"
        );
    }

    #[test]
    fn a_reader_that_fails_or_answers_another_form_is_unreadable_with_no_value() {
        let failing = StandIn::new(TIMBER, |_| Ok(printed(101, b"", b"it stopped")));
        let (what, said) = unreadable(on_host("env://", &["CLOUDFLARE_SITES"]));
        assert_eq!(
            (what, said),
            (format!("{TIMBER} {WORD}"), "it stopped".into())
        );
        drop(failing);
        for answer in ["{\"read\": {\"cf-token-9a8b7c\": 1}}", "{\"read\": {}}"] {
            let _reader = StandIn::new(TIMBER, move |_| Ok(printed(0, answer.as_bytes(), b"")));
            let (what, said) = unreadable(on_host("env://", &["CLOUDFLARE_SITES"]));
            assert!(what.contains("CLOUDFLARE_SITES"), "{what}");
            assert!(!said.contains("cf-token-9a8b7c"), "{said}");
        }
    }

    #[test]
    fn a_store_that_is_not_found_runs_no_reader() {
        let reader = StandIn::quiet(TIMBER);
        let place = Place::Host {
            file: Some("/nonexistent/config.toml".into()),
            folder: "/home/a/.config/timber".into(),
            weirs: Box::new(Keeps),
        };
        let read = SecretSpec::new(TIMBER, place).read(&live(), &names(&["CLOUDFLARE_SITES"]));
        let (what, said) = unreadable(read);
        assert_eq!(
            what,
            "credential CLOUDFLARE_SITES of installation live of site"
        );
        assert!(said.contains("site-live"), "{said}");
        assert!(reader.calls().is_empty(), "the reader was run");
    }
}
