//! The systems the setup reaches, in memory: one [`World`] that is each of
//! them, holding what a test gives it, and keeping every call it answers
//! in order, a read as `read …` and a write as `write …`. No call holds a
//! secret: a test finds each where the world keeps it.

use std::cell::RefCell;
use std::collections::BTreeMap;

use timber_core::{Credentials, SetupInstallation, SetupInstallations};
use timber_seams::{
    AppliedBy, Branch, ComponentName, CredentialName, InstallationName, RepositoryName, Revision,
    Seam, SeamError, SeamResult, Source, Why,
};
use weir_resident::store::DriveId;
use zeroize::Zeroizing;

use super::{set_up, SetUp, Systems};
use crate::profiles::setup::secretspec::Prompt;
use crate::profiles::setup::{
    Forge, Hidden, Holding, Keys, Local, Pattern, Place, Rule, VaultId, VaultName, Vaults,
    MARK_VARIABLE, TOKEN_VARIABLE,
};

/// The token of every account the world makes, and the value its person
/// gives, neither of which any answer may hold.
pub const TOKEN: &str = "ops_the_token";
pub const VALUE: &str = "sk_the_value";

/// Every system, and the person at the terminal.
#[derive(Default)]
pub struct World {
    pub calls: RefCell<Vec<String>>,
    /// The words each call that begins with a key of it is refused with.
    pub refuses: RefCell<BTreeMap<String, String>>,
    /// Each vault's keys, each with its value, none where its item holds
    /// none.
    pub vaults: RefCell<BTreeMap<String, BTreeMap<String, Option<Vec<u8>>>>>,
    pub places: RefCell<BTreeMap<String, (Place, Holding)>>,
    /// The value of each secret put on GitHub, by its place and its name.
    pub secrets: RefCell<BTreeMap<(String, String), Vec<u8>>>,
    pub variables: RefCell<BTreeMap<String, String>>,
    /// Each token weir's store keeps, by its vault.
    pub tokens: RefCell<BTreeMap<String, Vec<u8>>>,
    /// The vaults SecretSpec's file names.
    pub named: RefCell<Vec<String>>,
    /// Whether SecretSpec's file is a link.
    pub linked: bool,
    /// What the person gives at each ask, in order; none cancels it.
    pub gives: RefCell<Vec<Option<&'static str>>>,
}

impl World {
    pub fn new() -> World {
        World::default()
    }

    fn call(&self, call: String) -> SeamResult<()> {
        let refused = self
            .refuses
            .borrow()
            .iter()
            .find(|(begins, _)| call.starts_with(begins.as_str()))
            .map(|(_, words)| words.clone());
        self.calls.borrow_mut().push(call);
        match refused {
            None => Ok(()),
            Some(words) => Err(SeamError::refused(
                &Source::new(Seam::Host, "the world"),
                Why::Said,
                Some(words),
            )),
        }
    }

    /// Each call that begins with `begins` is refused with `words`.
    pub fn refusing(self, begins: &str, words: &str) -> World {
        self.refuses
            .borrow_mut()
            .insert(begins.into(), words.into());
        self
    }

    /// The vault `name` holds each of `keys`.
    pub fn vault(self, name: &str, keys: &[&str]) -> World {
        let held = keys
            .iter()
            .map(|key| (key.to_string(), Some(b"a value".to_vec())))
            .collect();
        self.vaults.borrow_mut().insert(name.into(), held);
        self
    }

    /// GitHub holds the place `name`, with `variables` and `secrets`,
    /// admitting `main` alone.
    pub fn place(self, name: &str, variables: &[(&str, &str)], secrets: &[&str]) -> World {
        let place = Place {
            name: name.into(),
            variables: variables
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
            rule: Rule {
                by_pattern: true,
                ..Rule::default()
            },
        };
        let holding = Holding {
            patterns: vec![main()],
            secrets: secrets.iter().map(ToString::to_string).collect(),
        };
        self.places
            .borrow_mut()
            .insert(name.into(), (place, holding));
        self
    }

    /// GitHub holds the place `name` as a finished setup leaves it for the
    /// installation `mark`, whose vault is `vault`.
    pub fn ready(self, name: &str, mark: &str, vault: &str) -> World {
        let address = format!("onepassword+token://{vault}");
        self.place(
            name,
            &[(MARK_VARIABLE, mark), ("SECRETSPEC_PROVIDER", &address)],
            &[TOKEN_VARIABLE],
        )
    }

    /// This host holds `vault`'s token and names it.
    pub fn on_host(self, vault: &str) -> World {
        self.tokens
            .borrow_mut()
            .insert(vault.into(), TOKEN.as_bytes().to_vec());
        self.named.borrow_mut().push(vault.into());
        self
    }

    /// The person gives each of `gives`.
    pub fn giving(self, gives: &[Option<&'static str>]) -> World {
        *self.gives.borrow_mut() = gives.iter().rev().copied().collect();
        self
    }

    /// Every call so far, and none kept.
    pub fn take(&self) -> Vec<String> {
        self.calls.take()
    }

    /// Every write so far, in order, and no call kept.
    pub fn writes(&self) -> Vec<String> {
        self.take()
            .iter()
            .filter_map(|call| call.strip_prefix("write "))
            .map(str::to_string)
            .collect()
    }

    /// `installations` of `Acme/Shop` set up over the world with the drive
    /// `drive`, a person there to answer where `attended`.
    pub fn sets_up(
        &self,
        installations: Vec<SetupInstallation>,
        drive: &str,
        attended: bool,
    ) -> SetUp {
        set_up(
            &Systems {
                vaults: self,
                keys: self,
                forge: Ok(self),
                local: Ok(self),
                prompt: attended.then_some(self as &dyn Prompt),
            },
            &Ok(RepositoryName {
                owner: "Acme".into(),
                name: "Shop".into(),
            }),
            &SetupInstallations {
                branch: Branch::new("main"),
                revision: Revision::new("a".repeat(40)),
                secrets: None,
                installations,
            },
            &DriveId::new(drive).unwrap(),
            true,
        )
    }
}

fn main() -> Pattern {
    Pattern {
        id: 1,
        name: "main".into(),
        of_tags: false,
    }
}

/// The installation `component/name`, run by `applied_by`, whose target
/// names `keys`.
pub fn installation(of: &str, applied_by: Option<AppliedBy>, keys: &[&str]) -> SetupInstallation {
    let (component, name) = of.split_once('/').expect("component/name");
    SetupInstallation {
        component: ComponentName::new(component),
        name: InstallationName::new(name),
        joined: format!("{component}-{name}"),
        applied_by,
        address: None,
        credentials: Ok(Credentials {
            keys: keys.iter().map(|key| CredentialName::new(*key)).collect(),
            job_token: vec![],
        }),
    }
}

/// Run by the CI service `service`.
pub fn ci(service: &str) -> Option<AppliedBy> {
    Some(AppliedBy::Ci(service.into()))
}

/// Run by GitHub Actions.
pub fn github() -> Option<AppliedBy> {
    ci("github-actions")
}

/// Run by the kind `timber/apply`.
pub fn kind() -> Option<AppliedBy> {
    Some(AppliedBy::Kind("timber/apply".into()))
}

impl Vaults for World {
    fn find(&self, vault: &VaultName) -> SeamResult<Option<VaultId>> {
        self.call(format!("read vault {vault}"))?;
        let held = self.vaults.borrow().contains_key(vault.as_str());
        Ok(held.then(|| VaultId(vault.to_string())))
    }

    fn make(&self, vault: &VaultName) -> SeamResult<VaultId> {
        self.call(format!("write vault {vault}"))?;
        self.vaults
            .borrow_mut()
            .insert(vault.to_string(), BTreeMap::new());
        Ok(VaultId(vault.to_string()))
    }

    fn holds_item(&self, vault: &VaultId, title: &str) -> SeamResult<bool> {
        self.call(format!("read item {title}"))?;
        let key = title.rsplit('/').next().unwrap();
        Ok(self.vaults.borrow()[&vault.0].contains_key(key))
    }

    fn make_reader(&self, vault: &VaultId, account: &str) -> SeamResult<Hidden> {
        self.call(format!("write account {account} of {}", vault.0))?;
        Ok(Hidden::new(TOKEN.as_bytes().to_vec()))
    }
}

/// The vault at the operator's `address`.
fn vault_at(address: &str) -> &str {
    address.strip_prefix("onepassword://").expect("an address")
}

impl Keys for World {
    fn missing(
        &self,
        address: &str,
        of: &str,
        keys: &[CredentialName],
    ) -> SeamResult<Vec<CredentialName>> {
        self.call(format!("read keys of {of}"))?;
        let vaults = self.vaults.borrow();
        let held = &vaults[vault_at(address)];
        let lacks = |key: &&CredentialName| !matches!(held.get(key.as_str()), Some(Some(_)));
        Ok(keys.iter().filter(lacks).cloned().collect())
    }

    fn store(
        &self,
        address: &str,
        of: &str,
        key: &CredentialName,
        value: &Hidden,
    ) -> SeamResult<()> {
        self.call(format!("write key {key} of {of}"))?;
        self.vaults
            .borrow_mut()
            .get_mut(vault_at(address))
            .unwrap()
            .insert(key.to_string(), Some(value.secret().to_vec()));
        Ok(())
    }
}

impl Prompt for World {
    fn hidden(&self, question: &str, _: &str) -> Result<Option<Zeroizing<String>>, String> {
        self.calls.borrow_mut().push(format!("ask {question}"));
        let given = self.gives.borrow_mut().pop().expect("one ask too many");
        Ok(given.map(|text| Zeroizing::new(text.to_string())))
    }
}

impl Forge for World {
    fn default_branch(&self) -> SeamResult<String> {
        self.call("read default branch".into())?;
        Ok("main".into())
    }

    fn places(&self) -> SeamResult<Vec<Place>> {
        self.call("read places".into())?;
        let places = self.places.borrow();
        Ok(places.values().map(|(place, _)| place.clone()).collect())
    }

    fn holding(&self, place: &Place) -> SeamResult<Holding> {
        self.call(format!("read place {}", place.name))?;
        Ok(self.places.borrow()[&place.name].1.clone())
    }

    fn variable(&self, name: &str) -> SeamResult<Option<String>> {
        self.call(format!("read variable {name}"))?;
        Ok(self.variables.borrow().get(name).cloned())
    }

    fn make(&self, name: &str) -> SeamResult<Place> {
        self.call(format!("write place {name}"))?;
        let place = Place {
            name: name.into(),
            variables: BTreeMap::new(),
            rule: Rule {
                by_pattern: true,
                ..Rule::default()
            },
        };
        self.places
            .borrow_mut()
            .insert(name.into(), (place.clone(), Holding::default()));
        Ok(place)
    }

    fn admit_only(&self, place: &Place, _: &Holding, branch: &str) -> SeamResult<()> {
        self.call(format!("write rule of {}: {branch}", place.name))?;
        let mut places = self.places.borrow_mut();
        let (held, holding) = places.get_mut(&place.name).unwrap();
        held.rule.by_pattern = true;
        holding.patterns = vec![main()];
        Ok(())
    }

    fn set_place_variable(&self, place: &Place, name: &str, value: &str) -> SeamResult<()> {
        self.call(format!("write {name} of {}: {value}", place.name))?;
        self.places
            .borrow_mut()
            .get_mut(&place.name)
            .unwrap()
            .0
            .variables
            .insert(name.into(), value.into());
        Ok(())
    }

    fn make_variable(&self, name: &str, value: &str) -> SeamResult<()> {
        self.call(format!("write variable {name}: {value}"))?;
        self.variables
            .borrow_mut()
            .insert(name.into(), value.into());
        Ok(())
    }

    fn put_secret(&self, place: &Place, name: &str, value: &Hidden) -> SeamResult<()> {
        self.call(format!("write secret {name} of {}", place.name))?;
        self.places
            .borrow_mut()
            .get_mut(&place.name)
            .unwrap()
            .1
            .secrets
            .push(name.into());
        self.secrets
            .borrow_mut()
            .insert((place.name.clone(), name.into()), value.secret().to_vec());
        Ok(())
    }

    fn remove(&self, place: &Place) -> SeamResult<()> {
        self.call(format!("write removal of {}", place.name))?;
        self.places.borrow_mut().remove(&place.name);
        Ok(())
    }
}

impl Local for World {
    fn name(&self) -> SeamResult<String> {
        Ok("deneb".into())
    }

    fn holds_token(&self, vault: &VaultName) -> SeamResult<bool> {
        self.call(format!("read token of {vault}"))?;
        Ok(self.tokens.borrow().contains_key(vault.as_str()))
    }

    fn keep_token(&self, vault: &VaultName, token: &Hidden) -> SeamResult<()> {
        self.call(format!("write token of {vault}"))?;
        self.tokens
            .borrow_mut()
            .insert(vault.to_string(), token.secret().to_vec());
        Ok(())
    }

    fn names_vault(&self, vault: &VaultName) -> SeamResult<bool> {
        self.call(format!("read entry of {vault}"))?;
        Ok(self
            .named
            .borrow()
            .iter()
            .any(|name| name == vault.as_str()))
    }

    fn can_name_vault(&self, vault: &VaultName) -> SeamResult<()> {
        self.call(format!("read whether {vault} can be named"))?;
        if self.linked {
            return Err(SeamError::refused(
                &Source::new(Seam::Host, "the world"),
                Why::Said,
                Some(format!("the file is a link: add {vault}")),
            ));
        }
        Ok(())
    }

    fn name_vault(&self, vault: &VaultName) -> SeamResult<()> {
        self.call(format!("write entry of {vault}"))?;
        self.named.borrow_mut().push(vault.to_string());
        Ok(())
    }
}
