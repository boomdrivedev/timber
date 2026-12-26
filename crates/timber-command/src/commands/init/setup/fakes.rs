//! The systems the setup reaches, in memory: one [`World`] that is each of
//! them, holding what a test gives it, and keeping every call it answers
//! in order, a read as `read …`, a write as `write …` and an ask as
//! `ask …`. No call holds a secret: a test finds each where the world
//! keeps it.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use timber_core::{Credentials, SetupInstallation, SetupInstallations};
use timber_seams::{
    sign_in_variable, AppliedBy, Branch, ComponentName, CredentialName, InstallationName, Revision,
    Seam, SeamError, SeamResult, Secrets, Source, Why, FINGERPRINT_KEY, INSTALLATION_IN_STORE,
};
use weir_resident::store::DriveId;
use zeroize::Zeroizing;

use super::{set_up, SetUp, Systems};
use crate::profiles::setup::secretspec::Prompt;
use crate::profiles::setup::{
    Forge, Hidden, Holding, Keys, Lacks, Local, Pattern, Place, Rule, ADDRESS_VARIABLE,
    MARK_VARIABLE,
};

/// A key's value and a sign-in, as the person at the terminal gives them,
/// and the fingerprint key each place is made: no answer may hold one.
pub const VALUE: &str = "sk_the_value";
pub const SIGN_IN: &str = "s.the_sign_in";
pub const FINGERPRINT: &str = "00ff_the_fingerprint_key";

/// The store the policy names unless a test names another, and the name of
/// its one sign-in.
pub const STORE: &str = "vault://kv/{installation}";
pub const NAME: &str = "access_token";

/// The address of the place of `joined` in [`STORE`].
pub fn address(joined: &str) -> String {
    STORE.replace(INSTALLATION_IN_STORE, joined)
}

/// Every system, and the person at the terminal.
pub struct World {
    pub calls: RefCell<Vec<String>>,
    /// The words each call that begins with a key of it is refused with.
    pub refuses: RefCell<BTreeMap<String, String>>,
    /// What the policy says of where the keys are.
    pub secrets: RefCell<Option<Secrets>>,
    /// What each place at a provider holds, by its address: each key's
    /// value.
    pub held: RefCell<BTreeMap<String, BTreeMap<String, Vec<u8>>>>,
    /// How many fingerprint keys were made.
    pub made: Cell<usize>,
    pub places: RefCell<BTreeMap<String, (Place, Holding)>>,
    /// The value of each secret put on GitHub, by its place and its name.
    pub put: RefCell<BTreeMap<(String, String), Vec<u8>>>,
    pub variables: RefCell<BTreeMap<String, String>>,
    /// What weir's store keeps: each sign-in by its installation and its
    /// name, and each address by its installation.
    pub sign_ins: RefCell<BTreeMap<(String, String), Vec<u8>>>,
    pub addresses: RefCell<BTreeMap<String, String>>,
    /// What the person gives at each ask, in order; none cancels it.
    pub gives: RefCell<Vec<Option<&'static str>>>,
}

impl World {
    /// The policy names [`STORE`], opened by [`NAME`], and nothing else is
    /// anywhere.
    pub fn new() -> World {
        World {
            calls: RefCell::default(),
            refuses: RefCell::default(),
            secrets: RefCell::default(),
            held: RefCell::default(),
            made: Cell::default(),
            places: RefCell::default(),
            put: RefCell::default(),
            variables: RefCell::default(),
            sign_ins: RefCell::default(),
            addresses: RefCell::default(),
            gives: RefCell::default(),
        }
        .naming(STORE, &[NAME])
    }

    /// The policy names `store`, opened by `sign_in`.
    pub fn naming(self, store: &str, sign_in: &[&str]) -> World {
        let names = sign_in.iter().map(ToString::to_string).collect();
        self.secrets
            .replace(Some(Secrets::new(store, names).unwrap()));
        self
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

    /// A place stands at `address`, with each of `keys` and a fingerprint
    /// key.
    pub fn holding(self, address: &str, keys: &[&str]) -> World {
        let held = keys
            .iter()
            .chain([&FINGERPRINT_KEY])
            .map(|key| (key.to_string(), b"a value".to_vec()))
            .collect();
        self.held.borrow_mut().insert(address.into(), held);
        self
    }

    /// A place with nothing in it stands at `address`.
    pub fn empty(self, address: &str) -> World {
        self.held
            .borrow_mut()
            .insert(address.into(), BTreeMap::new());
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
    /// installation `mark`, whose place is at `address`.
    pub fn ready(self, name: &str, mark: &str, address: &str) -> World {
        self.place(
            name,
            &[(MARK_VARIABLE, mark), (ADDRESS_VARIABLE, address)],
            &[&sign_in_variable(NAME)],
        )
    }

    /// This host keeps the sign-in of the installation `of` and `address`.
    pub fn on_host(self, of: &str, address: &str) -> World {
        self.sign_ins
            .borrow_mut()
            .insert((of.into(), NAME.into()), SIGN_IN.as_bytes().to_vec());
        self.addresses
            .borrow_mut()
            .insert(of.into(), address.into());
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

    /// Every ask so far, in order, and no call kept.
    pub fn asks(&self) -> Vec<String> {
        self.take()
            .iter()
            .filter_map(|call| call.strip_prefix("ask "))
            .map(str::to_string)
            .collect()
    }

    /// Each thing that a person is asked for as `installations` are set up.
    pub fn asks_of(&self, installations: Vec<SetupInstallation>) -> Vec<String> {
        self.sets_up(installations, "local", true);
        self.asks()
    }

    /// `installations` set up over the world with the drive `drive`, a
    /// person there to answer where `attended`.
    pub(super) fn sets_up(
        &self,
        mut installations: Vec<SetupInstallation>,
        drive: &str,
        attended: bool,
    ) -> SetUp {
        let secrets = self.secrets.borrow().clone();
        for installation in &mut installations {
            installation.address = secrets.as_ref().map(|secrets| {
                secrets
                    .store()
                    .replace(INSTALLATION_IN_STORE, &installation.joined)
            });
        }
        set_up(
            &Systems {
                keys: self,
                forge: Ok(self),
                local: Ok(self),
                prompt: attended.then_some(self as &dyn Prompt),
            },
            &SetupInstallations {
                branch: Branch::new("main"),
                revision: Revision::new("a".repeat(40)),
                secrets,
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
            keys: keys
                .iter()
                .map(|key| CredentialName::of(*key).unwrap())
                .collect(),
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

impl Keys for World {
    fn lacks(&self, address: &str, of: &str, keys: &[CredentialName]) -> SeamResult<Lacks> {
        self.call(format!("read keys of {of} at {address}"))?;
        let places = self.held.borrow();
        let Some(held) = places.get(address) else {
            return Err(SeamError::unreadable(
                &Source::new(Seam::Host, "SecretSpec"),
                format!("the keys of {of} in {address}"),
                Some("no such vault".into()),
            ));
        };
        Ok(Lacks {
            keys: keys
                .iter()
                .filter(|key| !held.contains_key(key.as_str()))
                .cloned()
                .collect(),
            fingerprint_key: !held.contains_key(FINGERPRINT_KEY),
        })
    }

    fn store(
        &self,
        address: &str,
        of: &str,
        key: &CredentialName,
        value: &Hidden,
    ) -> SeamResult<()> {
        self.call(format!("write key {key} of {of}"))?;
        self.held
            .borrow_mut()
            .get_mut(address)
            .unwrap()
            .insert(key.to_string(), value.secret().to_vec());
        Ok(())
    }

    fn make_fingerprint_key(&self, address: &str, of: &str) -> SeamResult<()> {
        self.call(format!("write fingerprint key of {of}"))?;
        self.made.set(self.made.get() + 1);
        let key = format!("{FINGERPRINT}{}", self.made.get());
        self.held
            .borrow_mut()
            .get_mut(address)
            .unwrap()
            .insert(FINGERPRINT_KEY.into(), key.into_bytes());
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
        let mut places = self.places.borrow_mut();
        let secrets = &mut places.get_mut(&place.name).unwrap().1.secrets;
        secrets.retain(|held| held != name);
        secrets.push(name.into());
        self.put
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
    fn address(&self, installation: &str) -> SeamResult<Option<String>> {
        self.call(format!("read address of {installation}"))?;
        Ok(self.addresses.borrow().get(installation).cloned())
    }

    fn keep_address(&self, installation: &str, address: &str) -> SeamResult<()> {
        self.call(format!("write address of {installation}: {address}"))?;
        self.addresses
            .borrow_mut()
            .insert(installation.into(), address.into());
        Ok(())
    }

    fn holds_sign_in(&self, installation: &str, name: &str) -> SeamResult<bool> {
        self.call(format!("read sign-in {name} of {installation}"))?;
        let of = (installation.to_string(), name.to_string());
        Ok(self.sign_ins.borrow().contains_key(&of))
    }

    fn sign_in(&self, installation: &str, name: &str) -> SeamResult<Option<Hidden>> {
        panic!("the setup read the value of the sign-in {name} of {installation}")
    }

    fn keep_sign_in(&self, installation: &str, name: &str, value: &Hidden) -> SeamResult<()> {
        self.call(format!("write sign-in {name} of {installation}"))?;
        self.sign_ins
            .borrow_mut()
            .insert((installation.into(), name.into()), value.secret().to_vec());
        Ok(())
    }
}
