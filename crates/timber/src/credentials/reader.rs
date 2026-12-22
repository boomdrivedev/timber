//! The one process in which SecretSpec reads: timber's own binary, run
//! again as `timber __read-credentials` by [`super::secretspec`], with the
//! store's token in its variables and in no other program's
//! (timber-keeps-no-credential).
//!
//! It is asked by one JSON document on its standard input, [`Request`],
//! and answers one on its standard output, [`Answer`]: each credential
//! with its fingerprint, or the first that could not be read, where
//! SecretSpec looked and its words.
//!
//! The declaration SecretSpec reads by is made here from the names the
//! installation's table gives, the project `timber` and the profile
//! `default`, so no `secretspec.toml` is read
//! (timber-gets-each-credential-through-secretspec). The credentials are
//! read first, making nothing, and the fingerprints' key last, which
//! SecretSpec makes where the store lacks it and takes a write; the key
//! never leaves this process
//! (each-report-names-a-fingerprint-of-each-credential-it-used).

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::PathBuf;

use ::secretspec::{
    CallerContext, Generation, NamedResolution, Provider, SecretBytes, SecretSpecError, Secrets,
    Spec,
};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use timber_seams::{CredentialName, Fingerprint, FINGERPRINT_KEY};
use zeroize::Zeroizing;

use super::store::blank;
use super::{scheme, ENV};

/// The word timber's own binary is run with to read; it is in no help.
pub const WORD: &str = "__read-credentials";

/// SecretSpec's project and profile for every credential of timber's.
const PROJECT: &str = "timber";
const PROFILE: &str = "default";

/// SecretSpec's store that holds nothing and keeps nothing, where a key is
/// made for one run alone.
const NULL: &str = "null";

/// What the reader is asked: the store SecretSpec is told and its address,
/// whether a CI job asks, where SecretSpec's own file is not read, the
/// installation it reads for, and the names, in the order read.
#[derive(Debug, Serialize, Deserialize)]
pub struct Request {
    pub store: String,
    pub address: String,
    pub in_job: bool,
    pub component: String,
    pub installation: String,
    pub names: Vec<CredentialName>,
}

/// One credential read: its value in base64, and its fingerprint.
#[derive(Serialize, Deserialize)]
pub struct Value {
    pub value: Zeroizing<String>,
    pub fingerprint: Fingerprint,
}

/// What could not be read: the credential, or the fingerprints' key, by
/// its name, the credential-free address SecretSpec looked at, and why, in
/// SecretSpec's own words where it gave any.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unread {
    pub name: String,
    pub place: String,
    pub said: String,
}

/// What the reader answers.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Read(BTreeMap<CredentialName, Value>),
    Unread(Unread),
}

/// A value SecretSpec gave, `None` where the store holds none.
type Got = Result<Option<Zeroizing<Vec<u8>>>, SecretSpecError>;

/// What the reader reads: each credential, making nothing, and the
/// fingerprints' key, made where the store lacks it.
trait Reads {
    fn credential(&self, name: &str) -> Got;
    fn key(&self) -> Got;
}

/// SecretSpec over the declaration of one request: the installation's
/// store, and the store that a key is made in for the one run, where the
/// installation's is the run's own variables and they hold no key.
struct Declared {
    secrets: Secrets,
    made_for_the_run: Option<Secrets>,
}

impl Declared {
    /// Both made here, before anything is read, since making one in a job
    /// changes this process's variables for that moment.
    fn new(request: &Request) -> Result<Declared, SecretSpecError> {
        let unkeyed = scheme(&request.address) == ENV
            && std::env::var_os(FINGERPRINT_KEY).is_none_or(|key| key.is_empty());
        let both = || -> Result<Declared, SecretSpecError> {
            Ok(Declared {
                secrets: secrets(request, &request.store)?,
                made_for_the_run: unkeyed.then(|| secrets(request, NULL)).transpose()?,
            })
        };
        match request.in_job {
            true => without_its_own_file(both)?,
            false => both(),
        }
    }
}

/// What `make` answers with SecretSpec's own file out of its reach, as it
/// is in a job: SecretSpec reads that file whenever it is made, from under
/// `XDG_CONFIG_HOME` or `HOME`, so both name an empty folder meanwhile,
/// and `XDG_STATE_HOME` the folder it would have been, where the audit log
/// stays. Each is as it was after, so a store's tool sees the job's own.
/// The reader has no thread but this one yet, so no other reads them.
fn without_its_own_file<T>(make: impl FnOnce() -> T) -> std::io::Result<T> {
    const PLACES: [&str; 3] = ["HOME", "XDG_CONFIG_HOME", "XDG_STATE_HOME"];
    let empty = tempfile::Builder::new()
        .prefix("timber-secretspec-")
        .tempdir()?;
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|folder| folder.is_absolute())
        .or_else(|| Some(std::env::home_dir()?.join(".local/state")));
    let own = PLACES.map(|name| (name, std::env::var_os(name)));
    std::env::set_var("HOME", empty.path());
    std::env::set_var("XDG_CONFIG_HOME", empty.path());
    if let Some(state) = state {
        std::env::set_var("XDG_STATE_HOME", state);
    }
    let made = make();
    for (name, value) in own {
        match value {
            Some(value) => std::env::set_var(name, value),
            None => std::env::remove_var(name),
        }
    }
    Ok(made)
}

/// SecretSpec's reader of `request`'s names and the key in `store`, with
/// its reason and its caller.
fn secrets(request: &Request, store: &str) -> Result<Secrets, SecretSpecError> {
    let resource = format!("{}/{}", request.component, request.installation);
    let mut spec = Spec::builder(PROJECT).secret(
        FINGERPRINT_KEY,
        ::secretspec::Secret::required("the key of each fingerprint in timber's reports")
            .generate(Generation::Hex { bytes: Some(32) }),
    );
    for name in &request.names {
        spec = spec.secret(
            name.as_str(),
            ::secretspec::Secret::required(format!("a credential of {resource}")),
        );
    }
    let mut secrets = Secrets::from_spec_at(spec.build()?, ".")?;
    secrets.set_provider(store);
    secrets.set_profile(PROFILE);
    secrets.set_ignore_ambient_scope(true);
    Ok(secrets
        .with_reason(format!("timber apply {resource}"))
        .with_caller(
            CallerContext::new("timber")
                .with_operation("apply")
                .with_resource(resource),
        ))
}

/// The value `resolution` holds.
fn got(resolution: NamedResolution<SecretBytes>) -> Option<Zeroizing<Vec<u8>>> {
    match resolution {
        NamedResolution::Resolved(resolved) => resolved
            .value
            .map(|value| Zeroizing::new(value.expose_secret().to_vec())),
        _ => None,
    }
}

impl Reads for Declared {
    fn credential(&self, name: &str) -> Got {
        self.secrets.resolve_named_bytes_read_only(name).map(got)
    }

    /// The key the store holds, or the one SecretSpec makes and keeps
    /// there; and, where the store is the run's own variables, which keep
    /// nothing after it, the one they hold, or one made for the run.
    fn key(&self) -> Got {
        self.made_for_the_run
            .as_ref()
            .unwrap_or(&self.secrets)
            .resolve_named_bytes(FINGERPRINT_KEY)
            .map(got)
    }
}

/// Each of `names` read through `reads` in order, and then the key, or the
/// first that could not be, looked for at `place`.
fn read(names: &[CredentialName], place: &str, reads: &dyn Reads) -> Answer {
    let one = |name: &str, got: Got| -> Result<Zeroizing<Vec<u8>>, Unread> {
        let said = match got {
            Ok(Some(value)) if !blank(&value) => return Ok(value),
            Ok(Some(_)) => "the store gives it empty, or as whitespace alone".into(),
            Ok(None) => "the store holds none".into(),
            Err(e) => e.to_string(),
        };
        Err(Unread {
            name: name.to_string(),
            place: place.to_string(),
            said,
        })
    };
    let every = || -> Result<BTreeMap<CredentialName, Value>, Unread> {
        let mut values = Vec::new();
        for name in names {
            values.push((name, one(name.as_str(), reads.credential(name.as_str()))?));
        }
        let key = one(FINGERPRINT_KEY, reads.key())?;
        Ok(values
            .into_iter()
            .map(|(name, value)| {
                let fingerprint = fingerprint(&key, name, &value);
                let value = Zeroizing::new(STANDARD.encode(value.as_slice()));
                (name.clone(), Value { value, fingerprint })
            })
            .collect())
    };
    every().map_or_else(Answer::Unread, Answer::Read)
}

/// The fingerprint of `value` under `name`: the HMAC-SHA-256 of the name,
/// a zero byte and the value as the store gave it, keyed by `key`. The
/// name is in it, so two names that hold one value do not show it
/// (each-report-names-a-fingerprint-of-each-credential-it-used).
fn fingerprint(key: &[u8], name: &CredentialName, value: &[u8]) -> Fingerprint {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("HMAC takes a key of any size");
    mac.update(name.as_str().as_bytes());
    mac.update(&[0]);
    mac.update(value);
    let digest: String = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    Fingerprint::new(format!("hmac-sha256:{digest}"))
}

/// The credential-free address of the store at `address`, as SecretSpec
/// writes it, or its scheme alone where SecretSpec does not take it.
fn place(address: &str) -> String {
    match <Box<dyn Provider>>::try_from(address) {
        Ok(store) => store.uri(),
        Err(_) => format!("{}://", scheme(address)),
    }
}

/// The answer to `request`.
fn answer(request: &Request) -> Answer {
    // Made first, while this process has one thread.
    let declared = Declared::new(request);
    let place = place(&request.address);
    match declared {
        Ok(declared) => read(&request.names, &place, &declared),
        Err(e) => Answer::Unread(Unread {
            name: request
                .names
                .first()
                .map(ToString::to_string)
                .unwrap_or_default(),
            place,
            said: e.to_string(),
        }),
    }
}

/// Where this process was run as the reader, its one request answered and
/// the code to exit with; `None` where it was not. `main` asks it before
/// it reads its command line.
pub fn maybe_read() -> Option<i32> {
    if std::env::args_os().nth(1)? != WORD {
        return None;
    }
    let mut asked = String::new();
    let answered = std::io::stdin()
        .lock()
        .read_to_string(&mut asked)
        .map_err(|e| e.to_string())
        .and_then(|_| serde_json::from_str::<Request>(&asked).map_err(|e| e.to_string()))
        .and_then(|request| {
            let written = Zeroizing::new(
                serde_json::to_vec(&answer(&request)).expect("an answer is plain data"),
            );
            std::io::stdout()
                .lock()
                .write_all(&written)
                .map_err(|e| e.to_string())
        });
    Some(match answered {
        Ok(()) => 0,
        Err(said) => {
            eprintln!("{WORD}: {said}");
            1
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> CredentialName {
        CredentialName::of(text).unwrap()
    }

    /// A store in memory, each name answering as the test sets it.
    #[derive(Default)]
    struct Holds(BTreeMap<&'static str, fn() -> Got>);

    impl Reads for Holds {
        fn credential(&self, name: &str) -> Got {
            self.0.get(name).map_or(Ok(None), |got| got())
        }

        fn key(&self) -> Got {
            self.credential(FINGERPRINT_KEY)
        }
    }

    fn value(text: &str) -> Got {
        Ok(Some(Zeroizing::new(text.as_bytes().to_vec())))
    }

    fn unread(names: &[&str], holds: Holds) -> Unread {
        let names: Vec<_> = names.iter().map(|n| name(n)).collect();
        match read(&names, "onepassword://boomdrive-site-live", &holds) {
            Answer::Unread(unread) => unread,
            Answer::Read(read) => panic!("read {:?}", read.keys()),
        }
    }

    // Requirement: A fingerprint is keyed by a secret of the installation's
    // store

    /// RFC 4231's second case, whose key is `Jefe`: its data is split
    /// where a name ends, so the zero byte stands in no published vector,
    /// and the expected value of timber's form is OpenSSL's, of
    /// `printf 'CF\0token' | openssl dgst -sha256 -hmac Jefe`.
    #[test]
    fn a_fingerprint_is_the_hmac_of_the_name_a_zero_byte_and_the_value() {
        let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(b"Jefe").unwrap();
        mac.update(b"what do ya want for nothing?");
        let digest: String = mac
            .finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            digest,
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        assert_eq!(
            fingerprint(b"Jefe", &name("CF"), b"token").as_str(),
            "hmac-sha256:bb33778b1c7730d71d2a26b9d7b806a0df074357dfcdf4f38e826dd8baf90db0"
        );
    }

    #[test]
    fn a_fingerprint_changes_with_the_name_the_value_and_the_key() {
        let of = |key: &str, n: &str, v: &str| fingerprint(key.as_bytes(), &name(n), v.as_bytes());
        let one = of("key", "CLOUDFLARE_SITES", "token");
        assert_eq!(one, of("key", "CLOUDFLARE_SITES", "token"));
        assert_ne!(one, of("key", "CF_PRODUCTION", "token"));
        assert_ne!(one, of("key", "CLOUDFLARE_SITES", "token2"));
        assert_ne!(one, of("other", "CLOUDFLARE_SITES", "token"));
        assert_eq!(one.as_str().len(), "hmac-sha256:".len() + 64);
    }

    #[test]
    fn each_credential_is_answered_with_its_fingerprint_and_the_key_is_not() {
        let holds = Holds(BTreeMap::from([
            ("CF_PRODUCTION", (|| value("cf-token\n")) as fn() -> Got),
            (FINGERPRINT_KEY, || value("a-key")),
        ]));
        let answer = read(&[name("CF_PRODUCTION")], "env://", &holds);
        let written = serde_json::to_string(&answer).unwrap();
        assert!(!written.contains("a-key"), "{written}");
        assert!(!written.contains(&STANDARD.encode("a-key")), "{written}");
        let Answer::Read(values) = serde_json::from_str(&written).unwrap() else {
            panic!("{written}")
        };
        let given = &values[&name("CF_PRODUCTION")];
        assert_eq!(
            STANDARD.decode(given.value.as_str()).unwrap(),
            b"cf-token\n"
        );
        assert_eq!(
            given.fingerprint,
            fingerprint(b"a-key", &name("CF_PRODUCTION"), b"cf-token\n")
        );
    }

    // Requirement: A credential that cannot be read is unreadable, naming
    // it and where timber looked

    #[test]
    fn each_error_of_secretspecs_is_the_names_the_places_and_its_words() {
        let errors: [(fn() -> Got, &str); 4] = [
            (|| Ok(None), "holds none"),
            (|| value("\n"), "whitespace alone"),
            (
                || {
                    Err(SecretSpecError::ProviderOperationFailed(
                        "op is not installed".into(),
                    ))
                },
                "op is not installed",
            ),
            (
                || Err(SecretSpecError::ProviderNotFound("nowhere".into())),
                "nowhere",
            ),
        ];
        for (got, words) in errors {
            let holds = Holds(BTreeMap::from([
                ("AWS_STAGING", (|| value("staging")) as fn() -> Got),
                ("CF_PRODUCTION", got),
            ]));
            let unread = unread(&["AWS_STAGING", "CF_PRODUCTION"], holds);
            assert_eq!(unread.name, "CF_PRODUCTION");
            assert_eq!(unread.place, "onepassword://boomdrive-site-live");
            assert!(unread.said.contains(words), "{unread:?}");
        }
    }

    #[test]
    fn a_key_that_cannot_be_read_or_made_is_named() {
        let holds = Holds(BTreeMap::from([
            ("CF_PRODUCTION", (|| value("token")) as fn() -> Got),
            (FINGERPRINT_KEY, || {
                Err(SecretSpecError::ProviderOperationFailed(
                    "you do not have permission".into(),
                ))
            }),
        ]));
        let unread = unread(&["CF_PRODUCTION"], holds);
        assert_eq!(unread.name, FINGERPRINT_KEY);
        assert!(unread.said.contains("permission"), "{unread:?}");
    }

    #[test]
    fn a_place_holds_no_credential() {
        assert_eq!(
            place("onepassword://boomdrive-site-live"),
            "onepassword://boomdrive-site-live"
        );
        let refused = place("onepassword://a:hunter2@v");
        assert!(!refused.contains("hunter2"), "{refused}");
    }
}
