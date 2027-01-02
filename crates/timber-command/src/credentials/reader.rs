//! The one process in which SecretSpec reads: timber's own binary, run
//! again as `timber __read-credentials` by [`super::secretspec`], with each
//! sign-in of the installation's place in its variables and in no other
//! program's of timber's (timber-keeps-no-credential).
//!
//! It is asked by one JSON document on its standard input, [`Request`],
//! and answers one on its standard output, [`Answer`]: each credential
//! with its fingerprint, or the first that could not be read, where
//! SecretSpec looked and its words.
//!
//! The declaration SecretSpec reads by is made here from the names the
//! installation's table gives and the project and the profile that the
//! setup stored under, so no `secretspec.toml` is read
//! (timber-gets-each-credential-through-secretspec). Its one provider is
//! the place's address, and each sign-in is handed to it by SecretSpec's
//! own name for it, from this process's variable `TIMBER_SIGN_IN_<NAME>`,
//! which comes before any the provider would find by itself; a place with
//! no sign-in is opened by the provider's own session
//! (a-repository-names-once-where-its-deploys-keys-are). The credentials are
//! read first, making nothing, and the fingerprints' key last, which
//! SecretSpec makes where the store lacks it and takes a write; the key
//! never leaves this process
//! (each-report-names-a-fingerprint-of-each-credential-it-used).

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use ::secretspec::{
    CallerContext, CredentialSource, Generation, NamedResolution, NativeAddress, Provider,
    ProviderAlias, SecretBytes, SecretSpecError, Secrets, Spec,
};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use timber_seams::{
    keep_out_of_words, sign_in_variable, without_keys, CredentialName, Fingerprint, FINGERPRINT_KEY,
};
use zeroize::Zeroizing;

use super::sign_in::blank;
use crate::profiles::setup::{PROFILE, PROJECT};

/// The word timber's own binary is run with to read; it is in no help.
pub const WORD: &str = "__read-credentials";

/// The declaration's name for the installation's place.
const PLACE: &str = "place";

/// SecretSpec's store of this process's own variables, where it finds each
/// sign-in: the one store that timber's code names, and no place of a key.
const OWN_VARIABLES: &str = "env://";

/// What the reader is asked: the address of the installation's place, the
/// names of what opens it, each one's value in this process's variable
/// [`sign_in_variable`], whether a CI job asks, where SecretSpec's own file
/// is not read, the installation it reads for, and the names, in the order
/// read.
#[derive(Debug, Serialize, Deserialize)]
pub struct Request {
    pub address: String,
    pub sign_in: Vec<String>,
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

/// The provider of `request`'s declaration: the place's address, opened by
/// each sign-in under SecretSpec's own name for it, from this process's
/// variable of that name.
fn opened(request: &Request) -> ProviderAlias {
    let from_its_variable = |name: &String| CredentialSource {
        provider: OWN_VARIABLES.into(),
        reference: Some(NativeAddress {
            item: sign_in_variable(name),
            ..NativeAddress::default()
        }),
    };
    ProviderAlias::leaf(
        request.address.as_str(),
        request
            .sign_in
            .iter()
            .map(|name| (name.clone(), from_its_variable(name)))
            .collect(),
    )
}

/// SecretSpec over the declaration of `request`: its names and the key in
/// the installation's place, with its reason and its caller. Made before
/// anything is read, since making it in a job changes this process's
/// variables for that moment.
fn secrets(request: &Request) -> Result<Secrets, SecretSpecError> {
    match request.in_job {
        true => without_its_own_file(|| declared(request))?,
        false => declared(request),
    }
}

fn declared(request: &Request) -> Result<Secrets, SecretSpecError> {
    let resource = format!("{}/{}", request.component, request.installation);
    let mut spec = Spec::builder(PROJECT)
        .provider(PLACE, opened(request))
        .secret(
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
    secrets.set_provider(PLACE);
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

impl Reads for Secrets {
    fn credential(&self, name: &str) -> Got {
        self.resolve_named_bytes_read_only(name).map(got)
    }

    /// The key the place holds, or the one SecretSpec makes and keeps
    /// there.
    fn key(&self) -> Got {
        self.resolve_named_bytes(FINGERPRINT_KEY).map(got)
    }
}

/// Each of `names` read through `reads` in order, and then the key, or the
/// first that could not be, looked for at `place`, in words that hold none of those
/// read before it.
fn read(names: &[CredentialName], place: &str, reads: &dyn Reads) -> Answer {
    let one = |name: &str, got: Got| -> Result<Zeroizing<Vec<u8>>, Unread> {
        let said = match got {
            Ok(Some(value)) if !blank(&value) => {
                keep_out_of_words(&value);
                return Ok(value);
            }
            Ok(Some(_)) => "the store gives it empty, or as whitespace alone".into(),
            Ok(None) => "the store holds none".into(),
            Err(e) => without_keys(e.to_string()),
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
        Err(_) => {
            let scheme = address.split(':').next().unwrap_or_default();
            format!("{scheme}://")
        }
    }
}

/// Each of `sign_in`, whose value is in this process's variable of its name, kept out
/// of what the store says ([`keep_out_of_words`]).
fn signed_in(sign_in: &[String]) {
    for name in sign_in {
        if let Some(value) = std::env::var_os(sign_in_variable(name)) {
            keep_out_of_words(Zeroizing::new(value.into_vec()).as_slice());
        }
    }
}

/// The answer to `request`.
fn answer(request: &Request) -> Answer {
    signed_in(&request.sign_in);
    // Made first, while this process has one thread.
    let secrets = secrets(request);
    let place = place(&request.address);
    match secrets {
        Ok(secrets) => read(&request.names, &place, &secrets),
        Err(e) => Answer::Unread(Unread {
            name: request
                .names
                .first()
                .map(ToString::to_string)
                .unwrap_or_default(),
            place,
            said: without_keys(e.to_string()),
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
    use std::collections::HashMap;

    use super::*;
    use crate::profiles::run::under_env;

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

    // Requirement: No answer and no record repeats a key that timber read

    /// The store's words repeat a key read before, or a sign-in.
    #[test]
    fn what_a_store_says_holds_no_key_read_before_and_no_sign_in() {
        let holds = Holds(BTreeMap::from([
            ("AWS_STAGING", (|| value("00aa11bb22cc")) as fn() -> Got),
            ("CF_PRODUCTION", || {
                let said = "after 00aa11bb22cc, opened by 99ff88ee";
                Err(SecretSpecError::ProviderOperationFailed(said.into()))
            }),
        ]));
        let sign_in = [("TIMBER_SIGN_IN_TOKEN", "99ff88ee")];
        let unread = under_env(&sign_in, || {
            signed_in(&["token".to_string()]);
            unread(&["AWS_STAGING", "CF_PRODUCTION"], holds)
        });
        let said = "after <secret>, opened by <secret>";
        assert!(unread.said.contains(said), "{unread:?}");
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

    // Requirement: SecretSpec is handed the place's sign-in by its own name

    fn request(address: &str, sign_in: &[&str]) -> Request {
        Request {
            address: address.into(),
            sign_in: sign_in.iter().map(ToString::to_string).collect(),
            in_job: false,
            component: "site".into(),
            installation: "live".into(),
            names: vec![name("CLOUDFLARE_SITES")],
        }
    }

    /// What `f` answers with SecretSpec's own file, its audit log and its
    /// `op` in the scratch folder `home`, where none of them is, and
    /// `more` set.
    fn sealed<T>(home: &std::path::Path, more: &[(&str, &str)], f: impl FnOnce() -> T) -> T {
        let at = |folder: &str| home.join(folder).to_str().unwrap().to_string();
        let (config, state, op) = (at("config"), at("state"), at("no-op"));
        let own = [
            ("HOME", home.to_str().unwrap()),
            ("XDG_CONFIG_HOME", &config),
            ("XDG_STATE_HOME", &state),
            ("SECRETSPEC_OPCLI_PATH", &op),
        ];
        under_env(&[&own[..], more].concat(), f)
    }

    #[test]
    fn each_sign_in_is_handed_by_its_name_from_its_own_variable() {
        let asked = request("vault://kv/site-live", &["role_id", "secret_id"]);
        let from = |variable: &str| CredentialSource {
            provider: "env://".into(),
            reference: Some(NativeAddress {
                item: variable.into(),
                ..NativeAddress::default()
            }),
        };
        let opened = opened(&asked);
        assert_eq!(opened.uri, "vault://kv/site-live");
        assert_eq!(
            opened.credentials,
            HashMap::from([
                ("role_id".to_string(), from("TIMBER_SIGN_IN_ROLE_ID")),
                ("secret_id".to_string(), from("TIMBER_SIGN_IN_SECRET_ID")),
            ])
        );
    }

    #[test]
    fn a_place_with_no_sign_in_is_handed_none() {
        let opened = opened(&request("awssm://eu-west-1", &[]));
        assert_eq!(opened, ProviderAlias::from_uri("awssm://eu-west-1"));
    }

    #[test]
    fn a_name_the_provider_does_not_take_is_answered_in_secretspecs_words() {
        let home = tempfile::TempDir::new().unwrap();
        let file = home.path().join("live.env");
        std::fs::write(&file, "CLOUDFLARE_SITES=cf-token\n").unwrap();
        for (address, takes) in [
            (format!("dotenv://{}", file.display()), "none"),
            ("onepassword://acme".into(), "service_account_token"),
        ] {
            let answer = sealed(
                home.path(),
                &[("TIMBER_SIGN_IN_ACCESS_TOKEN", "s.token")],
                || answer(&request(&address, &["access_token"])),
            );
            let Answer::Unread(unread) = answer else {
                panic!("{address} was read")
            };
            assert_eq!(unread.name, "CLOUDFLARE_SITES");
            for named in ["access_token", takes] {
                assert!(unread.said.contains(named), "{unread:?}");
            }
            assert!(!unread.said.contains("s.token"), "{unread:?}");
        }
    }

    // Requirement: A place with no sign-in is opened by the provider's own
    // session

    #[test]
    fn a_file_is_read_with_no_sign_in_whatever_secretspecs_own_file_names() {
        let home = tempfile::TempDir::new().unwrap();
        let write = |file: &str, text: &str| {
            let file = home.path().join(file);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, text).unwrap();
            format!("dotenv://{}", file.display())
        };
        let policys = write("live.env", "CLOUDFLARE_SITES=cf-token\n");
        let other = write("other.env", "CLOUDFLARE_SITES=another\n");
        write(
            "config/secretspec/config.toml",
            &format!(
                "[defaults]\nprovider = \"{other}\"\n\n[defaults.providers]\n\
                 site-live = \"{other}\"\nplace = \"{other}\"\n"
            ),
        );
        let answer = sealed(home.path(), &[], || answer(&request(&policys, &[])));
        let values = match answer {
            Answer::Read(values) => values,
            Answer::Unread(unread) => panic!("{unread:?}"),
        };
        let value = &values[&name("CLOUDFLARE_SITES")].value;
        assert_eq!(STANDARD.decode(value.as_str()).unwrap(), b"cf-token");
    }
}
