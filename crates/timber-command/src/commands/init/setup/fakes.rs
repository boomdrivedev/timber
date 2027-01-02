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

use super::plan::{By, Makes, Target, Targets};
use super::{set_up, SetUp, Systems};
use crate::profiles::setup::making::session::Begun;
use crate::profiles::setup::making::tests::{coffer, skyline};
use crate::profiles::setup::making::{Cause, Item, Known, Maker, Not, Of};
use crate::profiles::setup::plain_file::PlainFile;
use crate::profiles::setup::secretspec::Prompt;
use crate::profiles::setup::{
    Forge, Hidden, Holding, Keys, Lacks, Local, Pattern, Place, Rule, ADDRESS_VARIABLE,
    MARK_VARIABLE,
};
use crate::profiles::target::adapter::definition::Definition;
use crate::profiles::target::adapter::making::taking;

/// A key's value and a sign-in, as the person at the terminal gives them,
/// and the fingerprint key each place is made: no answer may hold one.
pub const VALUE: &str = "sk_the_value";
pub const SIGN_IN: &str = "s.the_sign_in";
pub const FINGERPRINT: &str = "00ff_the_fingerprint_key";

/// The key and the sign-in that a provider makes.
pub const MADE_KEY: &str = "sk_the_made_key";
pub const MADE_SIGN_IN: &str = "s.the_made_sign_in";

/// The repository that the world's setup is of, and its computer's name.
pub const REPOSITORY: &str = "acme/shop";
pub const COMPUTER: &str = "delta";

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
    /// Every line shown to the person.
    pub shown: RefCell<Vec<String>>,
    /// Whether the person says yes, which of a list they pick, and what they
    /// type unhidden.
    pub yes: Cell<bool>,
    pub picks: Cell<Option<usize>>,
    pub types: Cell<Option<&'static str>>,
    /// The definitions that timber ships, and each installation's target.
    pub shipped: Vec<Definition>,
    pub(super) targets: RefCell<Targets>,
    /// The accounts that the person has, by provider.
    pub accounts: RefCell<BTreeMap<String, Vec<Item>>>,
    /// The accounts that a pasted key reaches.
    pub reaches: RefCell<Vec<Item>>,
    pub strongboxes: RefCell<Vec<Strongbox>>,
    /// How many sign-ins and keys the providers made.
    pub sign_ins_made: Cell<usize>,
    pub keys_made: Cell<usize>,
    /// Each value that a provider does not know.
    pub unknown: RefCell<Vec<&'static str>>,
    /// The providers at which a session is open.
    pub sessions: RefCell<Vec<String>>,
    pub picked_before: RefCell<BTreeMap<String, String>>,
    /// The call at which the run is cut off, by its place among them.
    pub cut: Cell<Option<usize>>,
    /// Whether what that call does is done first, as a signal to timber leaves
    /// a provider's program to finish.
    pub cuts_after: Cell<bool>,
    /// The file of each place that keeps its keys in plain text, by its address.
    pub plain_files: RefCell<BTreeMap<String, PlainFile>>,
    /// The items with no value that each strongbox holds, by their names.
    pub blank: RefCell<Vec<String>>,
    /// The records of what a run began to make.
    pub begun: RefCell<BTreeMap<String, Begun>>,
}

/// A place that the test's provider holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Strongbox {
    pub account: String,
    pub id: String,
    pub name: String,
    pub words: String,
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
            shown: RefCell::default(),
            yes: Cell::default(),
            picks: Cell::default(),
            types: Cell::default(),
            shipped: vec![coffer(), skyline()],
            targets: RefCell::default(),
            accounts: RefCell::default(),
            reaches: RefCell::default(),
            strongboxes: RefCell::default(),
            sign_ins_made: Cell::default(),
            keys_made: Cell::default(),
            unknown: RefCell::default(),
            sessions: RefCell::default(),
            picked_before: RefCell::default(),
            cut: Cell::default(),
            cuts_after: Cell::default(),
            plain_files: RefCell::default(),
            blank: RefCell::default(),
            begun: RefCell::default(),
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
        if !self.cuts_after.get() {
            self.is_cut();
        }
        match refused {
            None => Ok(()),
            Some(words) => Err(SeamError::refused(
                &Source::new(Seam::Host, "the world"),
                Why::Said,
                Some(words),
            )),
        }
    }

    fn is_cut(&self) {
        if self.cut.get() == Some(self.calls.borrow().len()) {
            panic!("the run is cut off here");
        }
    }

    /// The end of a call that did something.
    fn did(&self) {
        if self.cuts_after.get() {
            self.is_cut();
        }
    }

    /// Each call that begins with `begins` is refused with `words`.
    pub fn refusing(self, begins: &str, words: &str) -> World {
        self.refuses
            .borrow_mut()
            .insert(begins.into(), words.into());
        self
    }

    /// The person has `accounts` at `provider`, each an id and a name.
    pub fn with_accounts(self, provider: &str, accounts: &[(&str, &str)]) -> World {
        let accounts = accounts.iter().map(|(id, name)| Item {
            id: id.to_string(),
            name: name.to_string(),
        });
        self.accounts
            .borrow_mut()
            .insert(provider.into(), accounts.collect());
        self
    }

    /// `of` deploys by the definition of [`skyline`]'s form that `by` wrote,
    /// its key `key` in the one variable there.
    pub(super) fn deploying(self, of: &str, key: &str, by: By) -> World {
        let target = Target {
            adapter: "skyline".into(),
            by,
            definition: Some(skyline()),
            variables: BTreeMap::from([(CredentialName::of(key).unwrap(), "SKYLINE_TOKEN".into())]),
        };
        self.targets.borrow_mut().insert(of.into(), target);
        self
    }

    /// The account `account` holds the strongbox `name`, which says `words`
    /// and holds `keys` and a fingerprint key.
    pub fn strongbox(self, account: &str, name: &str, words: &str, keys: &[&str]) -> World {
        let id = format!("box-{}", self.strongboxes.borrow().len());
        self.strongboxes.borrow_mut().push(Strongbox {
            account: account.into(),
            id,
            name: name.into(),
            words: words.into(),
        });
        self.holding(&format!("{account}/{name}"), keys)
    }

    /// A pasted key reaches the accounts `ids`.
    pub fn reaching(self, ids: &[&str]) -> World {
        let items = ids.iter().map(|id| Item {
            id: id.to_string(),
            name: "an account".into(),
        });
        self.reaches.replace(items.collect());
        self
    }

    /// The person says yes.
    pub fn agreeing(self) -> World {
        self.yes.set(true);
        self
    }

    /// Where [`World::held`] files the place at `address`: a strongbox by its
    /// account, the first one where the address names none.
    fn filed(&self, address: &str) -> String {
        let Some((_, place, taken)) = taking(&self.shipped, address) else {
            return address.to_string();
        };
        let accounts = self.accounts.borrow();
        let first = accounts.get(&place.provider).and_then(|it| it.first());
        let account = taken.account.or(first.map(|it| it.id.clone()));
        format!("{}/{}", account.unwrap_or_default(), taken.place)
    }

    /// A call to a provider's program, refused as [`World::call`] refuses one:
    /// words that begin `left:` leave the thing made, and those that begin
    /// `none:` say that no program was had.
    fn provides(&self, call: String) -> Result<(), Not> {
        self.call(format!("provider {call}")).map_err(|not| {
            let SeamError::Refused(refused) = not else {
                unreachable!("the world refuses")
            };
            let said = refused.said.unwrap_or_default();
            let cause = match said.split_once(':') {
                Some(("left", _)) => Cause::Left,
                Some(("none", _)) => Cause::NoProgram,
                _ => Cause::Refused,
            };
            Not { said, cause }
        })
    }

    pub(super) fn makes(&self) -> Makes<'_> {
        // The setup only reads it, and a test sets it before the run.
        let targets = Box::leak(Box::new(self.targets.borrow().clone()));
        Makes {
            maker: self,
            shipped: &self.shipped,
            targets,
            repository: Some(REPOSITORY),
            computer: COMPUTER,
        }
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
                makes: self.makes(),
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
        let Some(held) = places.get(&self.filed(address)) else {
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
            .get_mut(&self.filed(address))
            .unwrap()
            .insert(key.to_string(), value.secret().to_vec());
        self.did();
        Ok(())
    }

    fn plain_file(&self, address: &str, _: &str) -> Option<PlainFile> {
        self.plain_files.borrow().get(address).cloned()
    }

    fn make_fingerprint_key(&self, address: &str, of: &str) -> SeamResult<()> {
        self.call(format!("write fingerprint key of {of}"))?;
        self.made.set(self.made.get() + 1);
        let key = format!("{FINGERPRINT}{}", self.made.get());
        self.held
            .borrow_mut()
            .get_mut(&self.filed(address))
            .unwrap()
            .insert(FINGERPRINT_KEY.into(), key.into_bytes());
        Ok(())
    }
}

impl Prompt for World {
    fn show(&self, words: &str) {
        let mut shown = self.shown.borrow_mut();
        shown.extend(words.lines().map(str::to_string));
    }

    fn yes(&self, question: &str) -> bool {
        self.calls.borrow_mut().push(format!("ask {question}"));
        self.yes.get()
    }

    fn pick(&self, question: &str, _: &[String]) -> Result<Option<usize>, String> {
        self.calls.borrow_mut().push(format!("ask {question}"));
        Ok(self.picks.get())
    }

    fn shown(&self, question: &str) -> Result<Option<String>, String> {
        self.calls.borrow_mut().push(format!("ask {question}"));
        Ok(self.types.get().map(str::to_string))
    }

    fn hidden(&self, question: &str, _: &str) -> Result<Option<Zeroizing<String>>, String> {
        self.calls.borrow_mut().push(format!("ask {question}"));
        let given = self.gives.borrow_mut().pop().expect("one ask too many");
        Ok(given.map(|text| Zeroizing::new(text.to_string())))
    }
}

impl Maker for World {
    fn close_left(&self) -> Vec<String> {
        self.close()
    }

    fn open(&self, of: Of<'_>) -> Result<(), Not> {
        let provider = of.provider().to_string();
        if of.session().is_none() || self.sessions.borrow().contains(&provider) {
            return Ok(());
        }
        self.provides(format!("session at {provider}"))?;
        self.sessions.borrow_mut().push(provider);
        Ok(())
    }

    fn close(&self) -> Vec<String> {
        let open = self.sessions.take();
        let closed = open.into_iter().filter_map(|provider| {
            let not = self
                .provides(format!("session closed at {provider}"))
                .err()?;
            self.sessions.borrow_mut().push(provider.clone());
            Some(format!(
                "the session at {provider} is still open: {}",
                not.said
            ))
        });
        closed.collect()
    }

    fn accounts(&self, of: Of<'_>, _: &Known, key: Option<&Hidden>) -> Result<Vec<Item>, Not> {
        let provider = of.provider();
        if key.is_some() {
            self.provides(format!("accounts of a key at {provider}"))?;
            return Ok(self.reaches.borrow().clone());
        }
        self.provides(format!("accounts at {provider}"))?;
        Ok(self
            .accounts
            .borrow()
            .get(provider)
            .cloned()
            .unwrap_or_default())
    }

    fn list(&self, _: Of<'_>, known: &Known) -> Result<Vec<Item>, Not> {
        self.provides(format!("list of {}", known["account"]))?;
        let boxes = self.strongboxes.borrow();
        let held = boxes.iter().filter(|it| it.account == known["account"]);
        let items = held.map(|it| Item {
            id: it.id.clone(),
            name: it.name.clone(),
        });
        Ok(items.collect())
    }

    fn held(&self, _: Of<'_>, known: &Known) -> Result<Vec<Item>, Not> {
        self.call(format!("read items of {}", known["place"]))
            .map_err(|not| Not::refused(not.to_string()))?;
        let items = self.blank.borrow();
        let item = |name: &String| Item {
            id: name.clone(),
            name: name.clone(),
        };
        Ok(items.iter().map(item).collect())
    }

    fn mark(&self, _: Of<'_>, known: &Known) -> Result<String, Not> {
        self.provides(format!("mark of {}", known["place_id"]))?;
        let boxes = self.strongboxes.borrow();
        let found = boxes.iter().find(|it| it.id == known["place_id"]);
        Ok(found.unwrap().words.clone())
    }

    fn make_place(&self, _: Of<'_>, known: &Known) -> Result<String, Not> {
        let (account, name) = (&known["account"], &known["place"]);
        self.provides(format!("made place {name} in {account}"))?;
        let mut boxes = self.strongboxes.borrow_mut();
        let id = format!("box-{}", boxes.len());
        boxes.push(Strongbox {
            account: account.clone(),
            id: id.clone(),
            name: name.clone(),
            words: known["mark"].clone(),
        });
        let filed = format!("{account}/{name}");
        self.held.borrow_mut().insert(filed, BTreeMap::new());
        self.did();
        Ok(id)
    }

    fn make_sign_in(&self, _: Of<'_>, known: &Known) -> Result<BTreeMap<String, Hidden>, Not> {
        let (name, place) = (&known["sign_in_name"], &known["place"]);
        self.provides(format!("made sign-in {name} to {place}"))?;
        self.sign_ins_made.set(self.sign_ins_made.get() + 1);
        self.did();
        let value = Hidden::new(MADE_SIGN_IN.as_bytes().to_vec());
        Ok(BTreeMap::from([(NAME.to_string(), value)]))
    }

    fn make_key(&self, _: Of<'_>, known: &Known) -> Result<Hidden, Not> {
        let (name, account) = (&known["key_name"], &known["account"]);
        self.provides(format!("made key {name} in {account}"))?;
        self.keys_made.set(self.keys_made.get() + 1);
        self.did();
        Ok(Hidden::new(MADE_KEY.as_bytes().to_vec()))
    }

    fn try_key(&self, _: Of<'_>, known: &Known, key: &Hidden, made: bool) -> Result<(), Not> {
        let which = if made { "a made key" } else { "a pasted key" };
        self.provides(format!("try of {which} on {}", known["account"]))?;
        let unknown = self.unknown.borrow();
        match unknown.iter().any(|value| value.as_bytes() == key.secret()) {
            true => Err(Not::refused("unknown key")),
            false => Ok(()),
        }
    }

    fn begin(&self, begun: &Begun) -> Result<String, Not> {
        let mut records = self.begun.borrow_mut();
        let record = format!("{} at call {}", begun.name, self.calls.borrow().len());
        records.insert(record.clone(), begun.clone());
        Ok(record)
    }

    fn forget(&self, record: &str) {
        self.begun.borrow_mut().remove(record).expect("a record");
    }

    fn left(&self) -> Result<BTreeMap<String, Begun>, String> {
        Ok(self.begun.borrow().clone())
    }

    fn account_of(&self, address: &str) -> Option<String> {
        self.picked_before.borrow().get(address).cloned()
    }

    fn keep_account(&self, address: &str, account: &str) {
        let mut kept = self.picked_before.borrow_mut();
        kept.insert(address.into(), account.into());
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
        self.did();
        Ok(())
    }
}
