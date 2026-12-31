//! An installation's credentials: the name a target's table gives each,
//! its value as an apply holds it, its fingerprint, and the binding's one
//! reader of them. It is no seam: an apply gets each credential through
//! SecretSpec from the installation's own place, and a GitHub release's in
//! a job from the job itself
//! (timber-gets-each-credential-through-secretspec), and the core asks
//! for them all once, before the target's tool starts
//! (an-apply-that-cannot-read-its-credential-changes-nothing). timber
//! holds each for the one run and writes it nowhere
//! (timber-keeps-no-credential).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::{Installation, Place, SeamResult};

/// The name of timber's own secret in each installation's store, the key
/// that each fingerprint is made with, which no target's table names
/// (each-report-names-a-fingerprint-of-each-credential-it-used).
pub const FINGERPRINT_KEY: &str = "TIMBER_FINGERPRINT_KEY";

/// The name of one of an installation's credentials, as its target table
/// gives it: a SecretSpec name, under which the installation's store
/// holds the credential
/// (timber-gets-each-credential-through-secretspec).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CredentialName(String);

impl CredentialName {
    /// The name `text` is, where it is letters, digits and underscores,
    /// beginning with no digit, and not timber's own [`FINGERPRINT_KEY`];
    /// else what a name is, with none of `text`, since it may be the
    /// credential itself.
    pub fn of(text: impl Into<String>) -> Result<CredentialName, &'static str> {
        let text = text.into();
        let formed = !text.is_empty()
            && !text.starts_with(|c: char| c.is_ascii_digit())
            && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !formed {
            return Err("a name is letters, digits and underscores, beginning with no digit");
        }
        if text == FINGERPRINT_KEY {
            return Err("TIMBER_FINGERPRINT_KEY is timber's own, the key of each fingerprint");
        }
        Ok(CredentialName(text))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for CredentialName {
    type Error = &'static str;

    fn try_from(text: String) -> Result<CredentialName, &'static str> {
        CredentialName::of(text)
    }
}

impl From<CredentialName> for String {
    fn from(name: CredentialName) -> String {
        name.0
    }
}

impl fmt::Display for CredentialName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A credential's value, as its store gave it: bytes wiped as they are
/// dropped, in no debug form and with no written form
/// (timber-keeps-no-credential).
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(Zeroizing<Vec<u8>>);

impl Secret {
    pub fn new(bytes: impl Into<Zeroizing<Vec<u8>>>) -> Secret {
        Secret(bytes.into())
    }

    /// The value itself, handed to the target's tool alone.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(..)")
    }
}

text! {
    /// A credential's keyed fingerprint, by which two reports tell
    /// whether a credential changed and neither tells what it is
    /// (each-report-names-a-fingerprint-of-each-credential-it-used).
    Fingerprint
}

/// The credentials an apply read, each by its name, a key with its
/// fingerprint and the job's own token with none: what a target is handed
/// for current, apply and report. Its debug form holds no value. For a version
/// that a bolt wrote it says too what the target's programs may not see.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Given {
    held: BTreeMap<CredentialName, (Secret, Option<Fingerprint>)>,
    withheld: Option<BTreeSet<CredentialName>>,
}

impl Given {
    /// No credential, as a target that names none is handed.
    pub fn none() -> Given {
        Given::default()
    }

    /// These and `name`'s, `secret` with its fingerprint.
    pub fn with(mut self, name: CredentialName, secret: Secret, fingerprint: Fingerprint) -> Given {
        self.held.insert(name, (secret, Some(fingerprint)));
        self
    }

    /// These and `name`'s, `secret` with no fingerprint, as the job's own
    /// token has none: GitHub makes it anew for each run, so one would say
    /// that it changed at each
    /// (each-report-names-a-fingerprint-of-each-credential-it-used).
    pub fn with_job_token(mut self, name: CredentialName, secret: Secret) -> Given {
        self.held.insert(name, (secret, None));
        self
    }

    /// These, for a version that a bolt wrote, whose program the target runs: it
    /// may see nothing by which the job or the computer proves who it is, and no
    /// variable of a name in `others`, each credential that the policy names
    /// (timber-keeps-no-credential).
    pub fn for_a_bolts_version(mut self, others: BTreeSet<CredentialName>) -> Given {
        self.withheld = Some(others);
        self
    }

    /// The names whose variables the target's programs may not see, beside
    /// what proves who runs them; none for the default branch's own version,
    /// whose programs see what the host holds.
    pub fn withheld(&self) -> Option<&BTreeSet<CredentialName>> {
        self.withheld.as_ref()
    }

    /// The value of the credential `name`, where it was read.
    pub fn secret(&self, name: &CredentialName) -> Option<&Secret> {
        self.held.get(name).map(|(secret, _)| secret)
    }

    /// Each credential's name, in order.
    pub fn names(&self) -> impl Iterator<Item = &CredentialName> {
        self.held.keys()
    }

    /// Each fingerprint there is, by its credential's name.
    pub fn fingerprints(&self) -> BTreeMap<CredentialName, Fingerprint> {
        self.held
            .iter()
            .filter_map(|(name, (_, fingerprint))| Some((name.clone(), fingerprint.clone()?)))
            .collect()
    }
}

/// The binding's one reader of an installation's credentials.
pub trait Credentials {
    /// Each of `names`, a key read from `place`, the place of
    /// `installation` that the core has held to the one kept where this
    /// runs, with its fingerprint: all of them, or unreadable naming the
    /// first that could not be read and where it was looked for
    /// (an-apply-that-cannot-read-its-credential-changes-nothing).
    fn read(
        &self,
        installation: &Installation,
        place: &Place,
        names: &[CredentialName],
    ) -> SeamResult<Given>;

    /// Each of `names`, a credential of `installation` that is the job's
    /// own token, read from the job's variable of its name with no
    /// fingerprint; unreadable naming the first where this is no job, or
    /// the job holds none.
    fn job_token(&self, installation: &Installation, names: &[CredentialName])
        -> SeamResult<Given>;
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn a_credentials_name_is_letters_digits_and_underscores(
            name in "[A-Za-z_][A-Za-z0-9_]{0,30}",
            other in "[^A-Za-z0-9_]",
            at in 0usize..30,
        ) {
            prop_assume!(name != FINGERPRINT_KEY);
            prop_assert_eq!(CredentialName::of(name.as_str()).map(|n| n.to_string()), Ok(name.clone()));
            let mut wrong = name.clone();
            wrong.insert_str(at.min(name.len()), &other);
            let said = CredentialName::of(wrong).unwrap_err();
            prop_assert_eq!(said, "a name is letters, digits and underscores, beginning with no digit");
            let digit_first = format!("1{name}");
            prop_assert!(CredentialName::of(digit_first).is_err());
        }
    }

    // Requirement: A target names a credential by its SecretSpec name
    #[test]
    fn a_credentials_name_is_never_empty_nor_timbers_own() {
        assert!(CredentialName::of("").is_err());
        let said = CredentialName::of(FINGERPRINT_KEY).unwrap_err();
        assert!(said.contains("timber's own"), "{said}");
        assert!(serde_json::from_str::<CredentialName>("\"cloudflare-sites\"").is_err());
        crate::round_trip(CredentialName::of("CLOUDFLARE_SITES").unwrap());
    }

    #[test]
    fn a_credentials_debug_form_holds_no_value() {
        let name = CredentialName::of("CF_PRODUCTION").unwrap();
        let given = Given::none().with(
            name.clone(),
            Secret::new(b"cf-token-9a8b7c".to_vec()),
            Fingerprint::new("hmac-sha256:00"),
        );
        assert_eq!(format!("{:?}", given.secret(&name)), "Some(Secret(..))");
        let shown = format!("{given:?}");
        assert!(!shown.contains("cf-token-9a8b7c"), "{shown}");
        assert!(!shown.contains("99, 102"), "{shown}");
        assert_eq!(given.secret(&name).unwrap().as_bytes(), b"cf-token-9a8b7c");
        assert_eq!(given.names().collect::<Vec<_>>(), [&name]);
        assert_eq!(given.fingerprints()[&name].as_str(), "hmac-sha256:00");
    }

    // Requirement: A report names a fingerprint of each credential, never
    // the credential
    #[test]
    fn the_jobs_own_token_has_no_fingerprint() {
        let (key, token) = (
            CredentialName::of("CF_PRODUCTION").unwrap(),
            CredentialName::of("TIMBER_RELEASES").unwrap(),
        );
        let secret = |text: &str| Secret::new(text.as_bytes().to_vec());
        let alone = Given::none().with_job_token(token.clone(), secret("ghs_1"));
        assert!(alone.fingerprints().is_empty());
        assert_eq!(alone.secret(&token), Some(&secret("ghs_1")));

        let print = Fingerprint::new("hmac-sha256:00");
        let mixed = alone.with(key.clone(), secret("cf"), print.clone());
        assert_eq!(mixed.fingerprints(), BTreeMap::from([(key.clone(), print)]));
        assert_eq!(mixed.names().collect::<Vec<_>>(), [&key, &token]);
    }
}
