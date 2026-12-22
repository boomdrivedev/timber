//! What `timber init` reaches to set an installation up, each system in a
//! module of its own behind a trait of the setup's own, which is no seam:
//! no other command asks for a key (the-core-names-no-outside-system).
//!
//! | module | trait | reaches |
//! |---|---|---|
//! | [`secretspec`] | [`Keys`] | SecretSpec's library: which keys are there, store one |
//! | [`github`] | [`Forge`] | GitHub's `gh`: the repository's places, variables and secrets |
//! | [`host`] | [`Local`] | weir's store on this host |
//! | [`kept`] | `KeptAddresses` | the address kept where an apply runs |
//!
//! Where a repository's keys are, and what opens them, is an address and
//! names that its policy gives, and this code knows no provider by either
//! (a-repository-names-once-where-its-deploys-keys-are).
//!
//! This module makes every name that the setup writes and an apply reads,
//! so neither writes one twice: the variables of a place on GitHub, its
//! mark, SecretSpec's project and profile, and the names in weir's store
//! (timbers-setup-changes-only-the-github-environments-it-marked). <!-- boom: allow environment -->

pub mod github;
pub mod host;
pub mod kept;
pub mod secretspec;

use std::collections::BTreeMap;
use std::fmt;

use sha2::{Digest, Sha256};
use timber_seams::{
    ComponentName, CredentialName, InstallationName, RepositoryName, Seam, SeamError, SeamResult,
    Source, Why,
};
use zeroize::Zeroizing;

/// The variable of a place on GitHub, and of a job, that holds the address
/// the setup kept for its installation.
pub const ADDRESS_VARIABLE: &str = "SECRETSPEC_PROVIDER";

/// What the name of a sign-in's secret on GitHub begins with.
const SIGN_IN_PREFIX: &str = "TIMBER_SIGN_IN_";

/// The variable that marks a place on GitHub as the setup's own, whose
/// value is [`mark`].
pub const MARK_VARIABLE: &str = "TIMBER_INSTALLATION";

/// The repository's variable that names its drive to the workflow.
pub const DRIVE_VARIABLE: &str = "TIMBER_DRIVE";

/// The key of each fingerprint in timber's reports, which each place holds
/// beside its installation's keys
/// (each-report-names-a-fingerprint-of-each-credential-it-used).
pub const FINGERPRINT_KEY: &str = "TIMBER_FINGERPRINT_KEY";

/// SecretSpec's project and profile, under which it files each key.
pub const PROJECT: &str = "timber";
pub const PROFILE: &str = "default";

/// The tool whose secrets a sign-in and an address are in weir's store.
pub const TOOL: &str = "timber";

/// How many hexadecimal digits of a hash a name in weir's store holds: the
/// 32 characters weir takes, less `sign-in-` or `address-`.
const WEIR_DIGITS: usize = 24;

/// The source of a name the setup refuses.
fn names_source() -> Source {
    Source::new(Seam::Policy, "setup")
}

fn refused(source: &Source, said: String) -> SeamError {
    SeamError::refused(source, Why::Said, Some(said))
}

/// The installation as its mark on GitHub, an answer of the setup's and
/// the reason given to SecretSpec name it: `<component>/<installation>`,
/// the component `repository` where the repository declares none.
pub fn mark(component: &ComponentName, name: &InstallationName) -> String {
    format!("{component}/{name}")
}

/// The secret on GitHub that holds the sign-in that the policy names
/// `name`.
pub fn sign_in_variable(name: &str) -> String {
    format!("{SIGN_IN_PREFIX}{}", name.to_ascii_uppercase())
}

/// The name in weir's store of the sign-in `name` of the installation
/// `mark` of `repository`.
pub fn weir_sign_in(repository: &RepositoryName, mark: &str, name: &str) -> String {
    weir_name("sign-in", &[&owner_and_name(repository), mark, name])
}

/// The name in weir's store of the address kept for the installation
/// `mark` of `repository`.
pub fn weir_address(repository: &RepositoryName, mark: &str) -> String {
    weir_name("address", &[&owner_and_name(repository), mark])
}

/// `<owner>/<name>` in lowercase, as GitHub compares them.
fn owner_and_name(repository: &RepositoryName) -> String {
    format!("{}/{}", repository.owner, repository.name).to_lowercase()
}

/// `word` and the first digits of the hash of `parts`, a zero byte between
/// two, since they are longer than a name weir takes and hold more than
/// its letters.
fn weir_name(word: &str, parts: &[&str]) -> String {
    let hash = Sha256::digest(parts.join("\0").as_bytes());
    let hex: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("{word}-{}", &hex[..WEIR_DIGITS])
}

/// Refused where the component's or the installation's name is one that a
/// place cannot be named by: other than ASCII letters, digits, `-`, `_`
/// and `.`, beginning with a letter or a digit.
pub fn check_names(component: &ComponentName, name: &InstallationName) -> SeamResult<()> {
    for (what, name) in [
        ("component", component.as_str()),
        ("installation", name.as_str()),
    ] {
        let holds = name.starts_with(|c: char| c.is_ascii_alphanumeric())
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
        if !holds {
            return Err(refused(
                &names_source(),
                format!(
                    "the {what} {name} cannot be part of its place's name: name it in ASCII letters, digits, -, _ and ., beginning with a letter or a digit"
                ),
            ));
        }
    }
    Ok(())
}

/// Refused naming `key` where it is not a key's name, ASCII letters,
/// digits and `_`, not beginning with a digit, since SecretSpec hands a key
/// in a variable of its name; or where it is [`FINGERPRINT_KEY`].
pub fn check_key(key: &CredentialName) -> SeamResult<()> {
    let name = key.as_str();
    if name == FINGERPRINT_KEY {
        return Err(refused(
            &names_source(),
            format!("the credential {name} is timber's own, the key of the fingerprints in its reports: give the target's another name"),
        ));
    }
    let holds = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if holds {
        return Ok(());
    }
    Err(refused(
        &names_source(),
        format!(
            "the credential {name} cannot name a key: name it in ASCII letters, digits and _, not beginning with a digit, as {}",
            suggested(name)
        ),
    ))
}

/// `name` as a key's name: its letters in capitals, and `_` for each
/// character a key's name does not hold.
fn suggested(name: &str) -> String {
    let made: String = name
        .chars()
        .map(|c| match c {
            c if c.is_ascii_alphanumeric() => c.to_ascii_uppercase(),
            _ => '_',
        })
        .collect();
    if made.starts_with(|c: char| c.is_ascii_digit()) || made.is_empty() {
        format!("_{made}")
    } else {
        made
    }
}

/// A sign-in or a key's value, in memory that is wiped when it
/// drops, its debug form holding nothing of it
/// (timber-keeps-no-credential).
#[derive(Clone, PartialEq, Eq)]
pub struct Hidden(Zeroizing<Vec<u8>>);

impl Hidden {
    pub fn new(bytes: impl Into<Zeroizing<Vec<u8>>>) -> Hidden {
        Hidden(bytes.into())
    }

    /// The bytes, handed to the store that keeps them or to a program's
    /// stdin alone.
    pub fn secret(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for Hidden {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Hidden(..)")
    }
}

/// What a place lacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lacks {
    /// Each of the keys asked for that it does not hold, in their order.
    pub keys: Vec<CredentialName>,
    /// Whether it holds no [`FINGERPRINT_KEY`].
    pub fingerprint_key: bool,
}

/// The keys of an installation's place, read and written through
/// SecretSpec alone, by the person's own session with the provider
/// (a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec).
pub trait Keys {
    /// What the place at `address` lacks of `keys` and the fingerprint
    /// key, read for the installation `of`; nothing is made.
    fn lacks(&self, address: &str, of: &str, keys: &[CredentialName]) -> SeamResult<Lacks>;

    /// `value` stored under `key` in the place at `address`, for the
    /// installation `of`.
    fn store(
        &self,
        address: &str,
        of: &str,
        key: &CredentialName,
        value: &Hidden,
    ) -> SeamResult<()>;

    /// The fingerprint key made in the place at `address`, for the
    /// installation `of`; one that is there stays.
    fn make_fingerprint_key(&self, address: &str, of: &str) -> SeamResult<()>;
}

/// A place on GitHub: the repository's set of secrets of one name, which a
/// job names, with its variables and the rule of what may deploy to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// Its name as GitHub holds it, whose case GitHub ignores.
    pub name: String,
    pub variables: BTreeMap<String, String>,
    pub rule: Rule,
}

impl Place {
    /// The installation the setup made it for; none where no setup did.
    pub fn mark(&self) -> Option<&str> {
        self.variables.get(MARK_VARIABLE).map(String::as_str)
    }

    /// The address the setup kept in it; none where it holds none, or an
    /// empty one.
    pub fn address(&self) -> Option<&str> {
        self.variables
            .get(ADDRESS_VARIABLE)
            .map(String::as_str)
            .filter(|address| !address.is_empty())
    }
}

/// What may deploy to a place, and what a person set beside it, which a
/// write of the rule carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rule {
    /// Whether the place admits the branches and tags its patterns name,
    /// and not every branch or every protected one.
    pub by_pattern: bool,
    /// Who reviews a deploy: each one's kind, `User` or `Team`, and id.
    pub reviewers: Vec<(String, u64)>,
    /// Whether a person may not review their own deploy.
    pub prevent_self_review: bool,
    /// How many minutes a deploy waits.
    pub wait_minutes: u64,
}

/// A pattern of the branches, or of the tags, that a place admits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    pub id: u64,
    pub name: String,
    pub of_tags: bool,
}

/// What a place holds beside what the list of places answers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Holding {
    /// Its patterns; none where its rule goes by none.
    pub patterns: Vec<Pattern>,
    /// Its secrets, by name.
    pub secrets: Vec<String>,
}

/// GitHub, for the one repository, reached by the operator's own sign-in.
pub trait Forge {
    /// The branch GitHub names as the repository's default.
    fn default_branch(&self) -> SeamResult<String>;

    /// Every place of the repository, with its variables and its rule.
    fn places(&self) -> SeamResult<Vec<Place>>;

    /// The patterns and the secrets' names that `place` holds.
    fn holding(&self, place: &Place) -> SeamResult<Holding>;

    /// The repository's variable `name`; none where it holds none.
    fn variable(&self, name: &str) -> SeamResult<Option<String>>;

    /// A new place named `name`, which admits nothing until
    /// [`admit_only`](Forge::admit_only), as GitHub now holds it.
    fn make(&self, name: &str) -> SeamResult<Place>;

    /// `place`, holding `holding`, admitting `branch` alone, every other
    /// rule a person set on it kept.
    fn admit_only(&self, place: &Place, holding: &Holding, branch: &str) -> SeamResult<()>;

    /// The variable `name` of `place` set to `value`.
    fn set_place_variable(&self, place: &Place, name: &str, value: &str) -> SeamResult<()>;

    /// A new variable `name` of the repository, holding `value`.
    fn make_variable(&self, name: &str, value: &str) -> SeamResult<()>;

    /// The secret `name` of `place` set to `value`.
    fn put_secret(&self, place: &Place, name: &str, value: &Hidden) -> SeamResult<()>;

    /// `place` removed, with all it holds.
    fn remove(&self, place: &Place) -> SeamResult<()>;
}

/// The host `timber init` runs on: what weir's store there keeps for each
/// installation of the one repository, each by its [`mark`].
pub trait Local {
    /// The address kept for `installation`; none where none is.
    fn address(&self, installation: &str) -> SeamResult<Option<String>>;

    /// `address` kept for `installation`, and read back.
    fn keep_address(&self, installation: &str, address: &str) -> SeamResult<()>;

    /// Whether `installation`'s sign-in `name` is kept.
    fn holds_sign_in(&self, installation: &str, name: &str) -> SeamResult<bool>;

    /// `value` kept as `installation`'s sign-in `name`, and read back.
    fn keep_sign_in(&self, installation: &str, name: &str, value: &Hidden) -> SeamResult<()>;
}

#[cfg(test)]
mod names {
    use std::path::Path;

    use timber_seams::{ChannelId, ChannelName};

    use super::*;

    fn repository(owner: &str, name: &str) -> RepositoryName {
        RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }
    }

    fn said<T: fmt::Debug>(answer: SeamResult<T>) -> String {
        match answer {
            Err(SeamError::Refused(r)) => r.said.expect("the words"),
            other => panic!("answered {other:?}, not refused"),
        }
    }

    #[test]
    fn a_sign_ins_secret_is_its_name_in_capitals() {
        assert_eq!(
            sign_in_variable("service_account_token"),
            "TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN"
        );
        assert_eq!(sign_in_variable("Token2"), "TIMBER_SIGN_IN_TOKEN2");
    }

    #[test]
    fn a_mark_is_the_component_and_the_installation() {
        let live = InstallationName::new("live");
        assert_eq!(mark(&ComponentName::new("site"), &live), "site/live");
        let none = ChannelId::new(None, ChannelName::new("stable")).component_name();
        assert_eq!(mark(&none, &live), "repository/live");
    }

    #[test]
    fn weirs_store_takes_the_name_of_a_sign_in_and_of_an_address() {
        let shop = repository("Acme", "Shop");
        for (word, name) in [
            ("sign-in-", weir_sign_in(&shop, "site/live", "access_token")),
            ("address-", weir_address(&shop, "site/live")),
        ] {
            let digits = name.strip_prefix(word).expect("the word");
            assert_eq!(digits.len(), 24, "{name}");
            let taken =
                weir_attach::SecretName::of(Path::new("/state/timber"), TOOL, &name).unwrap();
            assert_eq!(taken.name(), name);
        }
        let hash = Sha256::digest(b"acme/shop\0site/live\0access_token");
        let digits: String = hash[..12].iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            weir_sign_in(&shop, "site/live", "access_token"),
            format!("sign-in-{digits}")
        );
        assert_eq!(
            weir_address(&shop, "site/live"),
            weir_address(&repository("acme", "shop"), "site/live")
        );
    }

    #[test]
    fn two_repositories_two_installations_and_two_sign_ins_are_apart() {
        let (shop, blog) = (repository("acme", "shop"), repository("acme", "blog"));
        let names = [
            weir_sign_in(&shop, "site/live", "access_token"),
            weir_sign_in(&shop, "site/live", "client_id"),
            weir_sign_in(&shop, "api/live", "access_token"),
            weir_sign_in(&blog, "site/live", "access_token"),
        ];
        let apart: std::collections::BTreeSet<&String> = names.iter().collect();
        assert_eq!(apart.len(), names.len(), "{names:?}");
        assert_ne!(
            weir_address(&shop, "site/live"),
            weir_address(&blog, "site/live")
        );
    }

    #[test]
    fn a_name_that_no_place_takes_is_refused_by_name() {
        let live = InstallationName::new("live");
        for name in ["cli.v2", "a_b-c", "2nd"] {
            check_names(&ComponentName::new(name), &live).unwrap();
        }
        for name in ["", "-live", ".live", "li ve", "lïve", "a/b"] {
            let refused = said(check_names(&ComponentName::new(name), &live));
            assert!(refused.contains(&format!("component {name}")), "{refused}");
            let refused = said(check_names(
                &ComponentName::new("site"),
                &InstallationName::new(name),
            ));
            assert!(
                refused.contains(&format!("installation {name}")),
                "{refused}"
            );
        }
    }

    #[test]
    fn a_key_with_a_hyphen_is_refused_with_the_form_a_key_takes() {
        let refused = said(check_key(&CredentialName::new("cloudflare-sites")));
        for named in [
            "cloudflare-sites",
            "ASCII letters, digits and _",
            "CLOUDFLARE_SITES",
        ] {
            assert!(refused.contains(named), "{refused} does not name {named}");
        }
        assert!(said(check_key(&CredentialName::new("1PASSWORD"))).contains("_1PASSWORD"));
        for key in ["WORKOS_API_KEY", "_a1"] {
            check_key(&CredentialName::new(key)).unwrap();
        }
    }

    #[test]
    fn timbers_own_key_is_refused_by_name() {
        let refused = said(check_key(&CredentialName::new("TIMBER_FINGERPRINT_KEY")));
        assert!(
            refused.contains("TIMBER_FINGERPRINT_KEY is timber's own"),
            "{refused}"
        );
    }

    #[test]
    fn a_secrets_debug_form_holds_nothing_of_it() {
        let token = Hidden::new(b"the_token".to_vec());
        assert_eq!(format!("{token:?}"), "Hidden(..)");
        assert_eq!(token.secret(), b"the_token");
    }
}
