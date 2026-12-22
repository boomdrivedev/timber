//! What `timber init` reaches to set an installation up, each system in a
//! module of its own behind a trait of the setup's own, which is no seam:
//! no other command asks for a vault (the-core-names-no-outside-system).
//!
//! | module | trait | reaches |
//! |---|---|---|
//! | [`one_password`] | [`Vaults`] | 1Password's `op`: find and make a vault, make its reader |
//! | [`secretspec`] | [`Keys`] | SecretSpec's library: which keys are there, store one |
//! | [`github`] | [`Forge`] | GitHub's `gh`: the repository's places, variables and secrets |
//! | [`host`] | [`Local`] | weir's store on this host, and SecretSpec's own file |
//!
//! This module makes every name that the setup writes and an apply reads,
//! so neither writes one twice: the vault's name and its address, the
//! token's variable, SecretSpec's project and profile, the name in weir's
//! store, and the mark of a place on GitHub
//! (timbers-setup-changes-only-the-github-environments-it-marked). <!-- boom: allow environment -->

pub mod github;
pub mod host;
pub mod one_password;
pub mod secretspec;

use std::collections::BTreeMap;
use std::fmt;

use sha2::{Digest, Sha256};
use timber_seams::{
    ComponentName, CredentialName, InstallationName, RepositoryName, Seam, SeamError, SeamResult,
    Source, Why,
};
use zeroize::Zeroizing;

/// The variable that gives 1Password's `op`, and SecretSpec, the token of
/// a service account: the name of the one secret of a place on GitHub.
pub const TOKEN_VARIABLE: &str = "OP_SERVICE_ACCOUNT_TOKEN";

/// The variable that gives SecretSpec the vault's address, in a place on
/// GitHub.
pub const ADDRESS_VARIABLE: &str = "SECRETSPEC_PROVIDER";

/// The variable that marks a place on GitHub as the setup's own, whose
/// value is [`mark`].
pub const MARK_VARIABLE: &str = "TIMBER_INSTALLATION";

/// The repository's variable that names its drive to the workflow.
pub const DRIVE_VARIABLE: &str = "TIMBER_DRIVE";

/// SecretSpec's project and profile, under which it files each key.
pub const PROJECT: &str = "timber";
pub const PROFILE: &str = "default";

/// The tool whose secret a vault's token is in weir's store.
pub const TOOL: &str = "timber";

/// What a vault's name holds for the component of an installation of none.
/// No component's name begins with it, so it is no component's.
const NO_COMPONENT: &str = "_";

/// How many hex digits of the hash of a vault's name weir's name holds:
/// the 32 characters weir takes, less `vault-`.
const WEIR_DIGITS: usize = 26;

/// The source of a name the setup refuses.
fn names_source() -> Source {
    Source::new(Seam::Policy, "setup")
}

fn refused(source: &Source, said: String) -> SeamError {
    SeamError::refused(source, Why::Said, Some(said))
}

/// The installation as its mark on GitHub, an answer of the setup's and
/// the reason given to SecretSpec name it: `<component>/<installation>`,
/// or the installation's name where it is of no component.
pub fn mark(component: Option<&ComponentName>, name: &InstallationName) -> String {
    match component {
        Some(component) => format!("{component}/{name}"),
        None => name.to_string(),
    }
}

/// The name of an installation's vault,
/// `<owner>.<name>.<component>.<installation>`. The owner, the component
/// and the installation hold no dot, so no two installations make one name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultName(String);

impl VaultName {
    /// The vault of `component`'s installation `name` in `repository`, the
    /// repository's owner and name in lowercase, as GitHub compares them;
    /// refused naming the component or the installation whose name the
    /// vault's cannot hold, and the form it takes.
    pub fn of(
        repository: &RepositoryName,
        component: Option<&ComponentName>,
        name: &InstallationName,
    ) -> SeamResult<VaultName> {
        part("repository's owner", &repository.owner)?;
        if !repository
            .name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return Err(refused(
                &names_source(),
                format!(
                    "the repository's name {} cannot be part of a vault's name, which holds ASCII letters, digits, -, _ and .",
                    repository.name
                ),
            ));
        }
        if let Some(component) = component {
            part("component", component.as_str())?;
        }
        part("installation", name.as_str())?;
        Ok(VaultName(format!(
            "{}.{}.{}.{name}",
            repository.owner.to_lowercase(),
            repository.name.to_lowercase(),
            component.map_or(NO_COMPONENT, |c| c.as_str()),
        )))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The vault's address for a deploy, which SecretSpec reads by a
    /// service account's token.
    pub fn deploy_address(&self) -> String {
        format!("onepassword+token://{}", self.0)
    }

    /// The vault's address for the operator, which SecretSpec reads and
    /// writes by their own sign-in.
    pub fn operator_address(&self) -> String {
        format!("onepassword://{}", self.0)
    }

    /// The name under which weir's store keeps the vault's token: `vault-`
    /// and the first 26 hex digits of the hash of the vault's name, which
    /// is longer than a name weir takes and holds dots.
    pub fn weir_name(&self) -> String {
        let hash = Sha256::digest(self.0.as_bytes());
        let hex: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
        format!("vault-{}", &hex[..WEIR_DIGITS])
    }

    /// The service account that reads the vault from `place`, `github` or
    /// a host's name, by which a person finds one to delete.
    pub fn account(&self, place: &str) -> String {
        format!("{} {place}", self.0)
    }
}

impl fmt::Display for VaultName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Refused where `name`, the `what` of a vault's name, is not ASCII
/// letters, digits, `-` and `_`, beginning with a letter or a digit.
fn part(what: &str, name: &str) -> SeamResult<()> {
    let holds = name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
    if holds {
        return Ok(());
    }
    Err(refused(
        &names_source(),
        format!(
            "the {what} {name} cannot be part of its vault's name: name it in ASCII letters, digits, - and _, beginning with a letter or a digit"
        ),
    ))
}

/// Refused naming `key` where it is not a key's name, ASCII letters,
/// digits and `_`, not beginning with a digit: SecretSpec hands a key in a
/// variable of its name.
pub fn check_key(key: &CredentialName) -> SeamResult<()> {
    let name = key.as_str();
    let holds = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if holds {
        return Ok(());
    }
    Err(refused(
        &names_source(),
        format!(
            "the credential {name} cannot be a key of a vault: name it in ASCII letters, digits and _, not beginning with a digit, as {}",
            suggested(name)
        ),
    ))
}

/// The title of the item that SecretSpec keeps `key` in, in a vault of
/// 1Password.
pub fn item_title(key: &CredentialName) -> String {
    format!("secretspec/{PROJECT}/{PROFILE}/{key}")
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

/// A vault's token or a key's value, in memory that is wiped when it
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

/// A vault as its store names it: the id that every run after its finding
/// takes, so a vault renamed or doubled meanwhile is never another's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultId(pub String);

/// The store that holds the vaults, reached by the operator's own sign-in.
pub trait Vaults {
    /// The vault named `vault` exactly; none where the store holds none,
    /// and refused where it holds two.
    fn find(&self, vault: &VaultName) -> SeamResult<Option<VaultId>>;

    /// A new vault named `vault`.
    fn make(&self, vault: &VaultName) -> SeamResult<VaultId>;

    /// Whether `vault` holds an item titled `title`, whatever it holds.
    fn holds_item(&self, vault: &VaultId, title: &str) -> SeamResult<bool>;

    /// A new service account named `account` that reads the items of
    /// `vault`, writes none and reaches no other vault; its token, which
    /// the store shows once.
    fn make_reader(&self, vault: &VaultId, account: &str) -> SeamResult<Hidden>;
}

/// A vault's keys, read and written through SecretSpec alone
/// (a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec).
pub trait Keys {
    /// Which of `keys` the vault at `address` lacks, in their order, read
    /// for the installation `of`.
    fn missing(
        &self,
        address: &str,
        of: &str,
        keys: &[CredentialName],
    ) -> SeamResult<Vec<CredentialName>>;

    /// `value` stored under `key` in the vault at `address`, for the
    /// installation `of`.
    fn store(
        &self,
        address: &str,
        of: &str,
        key: &CredentialName,
        value: &Hidden,
    ) -> SeamResult<()>;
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

    /// The vault's address it holds.
    pub fn address(&self) -> Option<&str> {
        self.variables.get(ADDRESS_VARIABLE).map(String::as_str)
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

/// The host `timber init` runs on: weir's store, and SecretSpec's own file.
pub trait Local {
    /// The host's name, which its accounts' names end in.
    fn name(&self) -> SeamResult<String>;

    /// Whether weir's store holds a token of `vault`.
    fn holds_token(&self, vault: &VaultName) -> SeamResult<bool>;

    /// `token` kept in weir's store as `vault`'s, and read back.
    fn keep_token(&self, vault: &VaultName, token: &Hidden) -> SeamResult<()>;

    /// Whether SecretSpec's file names `vault` at its address.
    fn names_vault(&self, vault: &VaultName) -> SeamResult<bool>;

    /// Refused naming the file and the line to add where SecretSpec's file
    /// cannot be written; nothing is written.
    fn can_name_vault(&self, vault: &VaultName) -> SeamResult<()>;

    /// `vault`'s entry written in SecretSpec's file, every other line kept.
    fn name_vault(&self, vault: &VaultName) -> SeamResult<()>;
}

#[cfg(test)]
mod names {
    use std::path::Path;

    use super::*;

    fn repository(owner: &str, name: &str) -> RepositoryName {
        RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }
    }

    fn vault(owner: &str, name: &str, component: Option<&str>, installation: &str) -> VaultName {
        VaultName::of(
            &repository(owner, name),
            component.map(ComponentName::new).as_ref(),
            &InstallationName::new(installation),
        )
        .unwrap()
    }

    fn said<T: fmt::Debug>(answer: SeamResult<T>) -> String {
        match answer {
            Err(SeamError::Refused(r)) => r.said.expect("the words"),
            other => panic!("answered {other:?}, not refused"),
        }
    }

    #[test]
    fn a_vault_is_named_for_its_repository_its_component_and_its_installation() {
        let live = vault("Acme", "Shop", Some("site"), "live");
        assert_eq!(live.as_str(), "acme.shop.site.live");
        assert_eq!(
            live.deploy_address(),
            "onepassword+token://acme.shop.site.live"
        );
        assert_eq!(live.operator_address(), "onepassword://acme.shop.site.live");
        assert_eq!(live.account("github"), "acme.shop.site.live github");
    }

    #[test]
    fn an_installation_of_no_component_has_an_underscore_for_it() {
        assert_eq!(
            vault("acme", "shop", None, "live").as_str(),
            "acme.shop._.live"
        );
        let live = InstallationName::new("live");
        assert_eq!(mark(None, &live), "live");
        assert_eq!(mark(Some(&ComponentName::new("site")), &live), "site/live");
    }

    #[test]
    fn two_repositories_have_two_vaults() {
        let shop = vault("acme", "shop", Some("site"), "live");
        let blog = vault("acme", "blog", Some("site"), "live");
        assert_eq!(blog.as_str(), "acme.blog.site.live");
        assert_ne!(shop.weir_name(), blog.weir_name());
    }

    #[test]
    fn a_component_with_a_dot_is_refused_by_name() {
        let refused = said(VaultName::of(
            &repository("acme", "shop"),
            Some(&ComponentName::new("cli.v2")),
            &InstallationName::new("live"),
        ));
        assert!(refused.contains("component cli.v2"), "{refused}");
        for name in ["", "-live", "li ve", "lïve", "a/b"] {
            let refused = said(VaultName::of(
                &repository("acme", "shop"),
                None,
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
    fn weirs_store_takes_the_name_of_a_vaults_token() {
        let name = vault("acme", "shop", Some("site"), "live").weir_name();
        let digits = name.strip_prefix("vault-").expect("the prefix");
        assert_eq!(digits.len(), 26);
        assert!(
            digits
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "{name}"
        );
        let taken = weir_attach::SecretName::of(Path::new("/state/timber"), TOOL, &name).unwrap();
        assert_eq!(taken.name(), name);
    }

    #[test]
    fn a_secrets_debug_form_holds_nothing_of_it() {
        let token = Hidden::new(b"ops_eyJ".to_vec());
        assert_eq!(format!("{token:?}"), "Hidden(..)");
        assert_eq!(token.secret(), b"ops_eyJ");
    }
}
