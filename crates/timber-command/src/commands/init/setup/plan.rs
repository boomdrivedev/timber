//! What the setup makes by a definition that timber ships: what each
//! installation lacks, one list, one question, and the making
//! (timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->
//!
//! Before any installation is set up, each whose place or key such a
//! definition can make is looked at, and nothing is written. Then all that is
//! missing and can be made is listed, and the person is asked once. A yes
//! makes each place, then each key of one provider in one session; a sign-in
//! is made as its installation's turn comes, since it is put where the deploy
//! runs. Whatever is not made is asked for as at any other provider, with the
//! reason beside the ask.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use timber_core::SetupInstallation;
use timber_seams::{CredentialName, Seam, SeamError, SeamResult, Source, Why};
use timber_verify::policy::is_shown;

use super::{in_a_job, made_for, mark, Prompt, Read, Removed, Runs, Setup};
use crate::profiles::setup::github::own;
use crate::profiles::setup::making::session::Begun;
use crate::profiles::setup::making::{needs_account, Cause, Item, Known, Maker, Not, Of};
use crate::profiles::setup::secretspec::ask_key;
use crate::profiles::setup::{as_shown, item, Hidden, Lacks, Place as OnGitHub};
use crate::profiles::target::adapter::definition::Definition;
use crate::profiles::target::adapter::making::{
    encoded_in, scheme, taking, Consent, Key, Place, Taken, ACCOUNT, PLACE,
};

/// Who wrote the definition of a target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum By {
    Timber,
    Host,
    Repository,
}

/// What an installation deploys by, and the variable that each of its keys is
/// handed in.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Target {
    pub adapter: String,
    pub by: By,
    /// None for a target in timber's code.
    pub definition: Option<Definition>,
    pub variables: BTreeMap<CredentialName, String>,
}

impl Target {
    /// What the definition says of `key`, by the variable that it goes in.
    fn key(&self, key: &CredentialName) -> Option<Of<'_>> {
        let definition = self.definition.as_ref()?;
        let variable = self.variables.get(key)?;
        let (variable, key) = definition.making.keys.get_key_value(variable)?;
        Some(Of::Key(definition, variable, key))
    }
}

/// Each installation's target, by the installation's mark.
pub(super) type Targets = BTreeMap<String, Target>;

/// What makes a thing, and what it is made for.
#[derive(Clone, Copy)]
pub(super) struct Makes<'a> {
    pub maker: &'a dyn Maker,
    /// The definitions that timber ships.
    pub shipped: &'a [Definition],
    pub targets: &'a Targets,
    /// `<owner>/<name>`; none where the remote names none, so no mark can be
    /// written and nothing is made.
    pub repository: Option<&'a str>,
    pub computer: &'a str,
}

/// Where a sign-in is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Where {
    Host,
    GitHub,
}

impl Where {
    fn of(runs: &Runs) -> Where {
        match runs {
            Runs::Host => Where::Host,
            Runs::Github(_) => Where::GitHub,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Where::Host => "this computer",
            Where::GitHub => "GitHub",
        }
    }
}

/// One thing that this run made. It holds no value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct Made {
    /// `place`, `key` or `sign_in`.
    pub what: &'static str,
    pub name: String,
    /// What a person reads it as, such as `the vault acme`.
    #[serde(skip)]
    pub words: String,
    pub provider: String,
    pub account: Option<String>,
    pub installation: String,
}

impl Made {
    pub fn line(&self) -> String {
        let at = at_provider(&self.provider, self.account.as_deref());
        format!("made {} for {}, {at}", self.words, self.installation)
    }
}

fn at_provider(provider: &str, account: Option<&str>) -> String {
    match account {
        Some(account) => format!("in {provider}, account {account}"),
        None => format!("in {provider}"),
    }
}

/// What a person needs to know of a key that is missing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct Need {
    pub key: CredentialName,
    /// The adapter that the installation deploys by.
    pub target: String,
    pub provider: Option<String>,
    pub rights: Option<String>,
    pub page: Option<String>,
    /// The page's host.
    pub host: Option<String>,
    /// Whose words these are, where they are not timber's: `host` or
    /// `repository`, whose definition of the adapter gives them.
    pub named_by: Option<&'static str>,
}

impl Need {
    /// The need in one sentence.
    pub fn words(&self) -> String {
        let (Some(provider), Some(rights)) = (&self.provider, &self.rights) else {
            return format!("the target {} needs it", plain(&self.target));
        };
        let whose = match self.named_by {
            None => String::new(),
            Some(by) => {
                let whose = if by == "host" {
                    "this host's"
                } else {
                    "the repository's"
                };
                format!("{whose} definition of {} says: ", plain(&self.target))
            }
        };
        let mut words = format!("{whose}a key of {provider}'s, which must be allowed: {rights}");
        if let (Some(page), Some(host)) = (&self.page, &self.host) {
            words.push_str(&format!("; make one on {host}: {page}"));
        }
        words
    }
}

/// The name of an adapter, which its definition's writer chose, quoted and its
/// characters escaped where it is no plain word.
fn plain(name: &str) -> String {
    let is_plain = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    match !name.is_empty() && name.chars().all(is_plain) {
        true => name.to_string(),
        false => format!("{name:?}"),
    }
}

/// Whether the account holds the place.
enum Stands {
    No,
    /// It does, and whose it is by its mark.
    Yes(Whose),
    /// It holds several of the name.
    Several,
    /// It was not read, for this reason.
    Unread(String),
}

/// Who made a place that stands.
#[derive(Debug, PartialEq, Eq)]
enum Whose {
    /// timber, for this repository.
    Ours,
    /// timber, for the repository of this name.
    Anothers(String),
    /// None that says it is timber.
    NotTimbers,
}

impl Whose {
    /// Why timber makes no sign-in to the `noun` `name`; none where it does.
    fn why_no_sign_in(&self, noun: &str, name: &str) -> Option<String> {
        match self {
            Whose::Ours => None,
            Whose::Anothers(other) => Some(format!(
                "timber made the {noun} {name} for {other}, so it makes no sign-in to it here"
            )),
            Whose::NotTimbers => Some(format!(
                "timber did not make the {noun} {name}, so it makes no sign-in to it"
            )),
        }
    }

    /// What the list says of a place that a key goes into.
    fn beside_a_key(&self) -> String {
        match self {
            Whose::Ours => String::new(),
            Whose::Anothers(other) => format!(", which timber made for {other}"),
            Whose::NotTimbers => ", which timber did not make".into(),
        }
    }
}

/// What is known of the place at one address.
struct PlaceOf<'a> {
    of: Of<'a>,
    place: &'a Place,
    taken: Taken,
    account: Option<Item>,
    known: Known,
    stands: Stands,
}

/// What one installation lacks that can be made.
struct Lacking {
    of: String,
    known: Known,
    address: String,
    place: bool,
    keys: Vec<CredentialName>,
    sign_in: Option<Where>,
}

/// A sign-in that this run made, which each installation that shares its place
/// is given.
struct SignInMade {
    /// What its provider lists it by, which holds the installation that it was
    /// made for.
    name: String,
    values: BTreeMap<String, Hidden>,
    /// The record that its making began.
    record: String,
    /// Whether an installation of the run keeps it.
    is_kept: bool,
    /// The first installation that could not keep it, and why.
    unput: Option<(String, String)>,
}

/// The state of the making over one run.
#[derive(Default)]
pub(super) struct Making<'a> {
    places: RefCell<BTreeMap<String, PlaceOf<'a>>>,
    /// The person's own address of a place whose account was picked, by the
    /// policy's address.
    opened: RefCell<BTreeMap<String, String>>,
    /// The account at each provider's definition, or why there is none.
    accounts: RefCell<BTreeMap<String, Result<Option<Item>, Not>>>,
    /// Whether the person said yes.
    agreed: Cell<bool>,
    /// What each installation's place lacked as it was looked at, until
    /// anything is written there.
    read: RefCell<BTreeMap<(String, String), Lacks>>,
    /// The sign-ins that the person agreed to, by their place's address.
    agreed_sign_ins: RefCell<BTreeSet<(String, Where)>>,
    /// Each sign-in made, by its place's address and where it is kept; none
    /// where making it failed, so no other is made.
    sign_ins: RefCell<BTreeMap<(String, Where), Option<SignInMade>>>,
    /// Why a key or a sign-in was not made, said before it is asked for, by its
    /// place's address and its name.
    why: RefCell<BTreeMap<(String, String), String>>,
    /// Each key that was made and not stored, which this run makes no other of.
    unkept: RefCell<BTreeSet<(String, CredentialName)>>,
    /// What an installation's answer says beside its own.
    beside: RefCell<BTreeMap<String, Vec<SeamError>>>,
    /// The records of what earlier runs and this one began to make, which this
    /// run's answer names as left at its provider.
    told: RefCell<Vec<String>>,
    pub made: RefCell<Vec<Made>>,
    pub unclosed: RefCell<Vec<SeamError>>,
}

/// The name of a reason that is a sign-in's.
const SIGN_IN: &str = "the sign-in";

fn refused(provider: &str, said: String) -> SeamError {
    let source = Source::new(Seam::Host, provider);
    SeamError::refused(&source, Why::Said, Some(said))
}

/// `not` with `why` after its source's words.
fn beside(not: SeamError, why: &str) -> SeamError {
    match not {
        SeamError::Unreadable(mut unread) => {
            let said = unread.said.take();
            unread.said = Some(said.map_or(why.to_string(), |said| format!("{said}; {why}")));
            SeamError::Unreadable(unread)
        }
        not => not,
    }
}

impl<'a> Setup<'a> {
    fn says(&self, words: &str) {
        if let Some(prompt) = self.systems.prompt {
            prompt.show(words);
        }
    }

    /// What `installation`'s runs are filled with, before any account is known.
    fn known(&self, installation: &SetupInstallation) -> Known {
        let mut known = Known::from([
            ("component".to_string(), installation.component.to_string()),
            ("installation".to_string(), installation.name.to_string()),
        ]);
        if let Some(repository) = self.systems.makes.repository {
            known.insert("repository".into(), repository.into());
        }
        known
    }

    /// What a provider lists `of`'s `thing` by.
    fn listed_as(&self, of: &str, thing: &str) -> String {
        match self.systems.makes.repository {
            Some(repository) => format!("timber {repository} {of} {thing}"),
            None => format!("timber {of} {thing}"),
        }
    }

    /// What is known of `key`, which `of` lacks; none where the target is not.
    pub(super) fn need(&self, of: &str, key: &CredentialName) -> Option<Need> {
        let target = self.systems.makes.targets.get(of)?;
        let words = target.key(key).and_then(|of| match of {
            Of::Key(_, _, key) => Some(&key.words),
            Of::Place(..) | Of::Held(..) => None,
        });
        let known = Known::from([("key_name".to_string(), self.listed_as(of, key.as_str()))]);
        let page = words.and_then(|words| words.page.as_deref());
        let page = page.map(|page| encoded_in(page, &known));
        let read = page.as_deref().and_then(|page| url::Url::parse(page).ok());
        Some(Need {
            key: key.clone(),
            target: target.adapter.clone(),
            provider: words.map(|words| words.provider.clone()),
            rights: words.map(|words| words.rights.clone()),
            host: read.and_then(|page| page.host_str().map(str::to_string)),
            named_by: words.and(match target.by {
                By::Timber => None,
                By::Host => Some("host"),
                By::Repository => Some("repository"),
            }),
            page,
        })
    }

    /// The address by which the person's own session reads and writes the
    /// place at `address`: the policy's, but where the account was picked, now
    /// or by an earlier run.
    pub(super) fn opened(&self, address: &str) -> String {
        if let Some(opened) = self.making.opened.borrow().get(address) {
            return opened.clone();
        }
        let makes = &self.systems.makes;
        let kept = || {
            let (_, place, taken) = taking(makes.shipped, address)?;
            let account = makes.maker.account_of(address)?;
            Some(place.opened(&account, &taken.place))
        };
        kept().unwrap_or_else(|| address.to_string())
    }

    /// What the place at `address` lacks of `keys`, read for `of`; with what
    /// timber knows of a place that cannot be read.
    pub(super) fn lacks(
        &self,
        address: &str,
        of: &str,
        keys: &[CredentialName],
    ) -> SeamResult<Lacks> {
        let opened = self.opened(address);
        let mut read = self.systems.keys.lacks(&opened, of, keys);
        if read.is_err() && opened != address && !self.making.opened.borrow().contains_key(address)
        {
            // The account that an earlier run kept may hold it no more.
            read = self.systems.keys.lacks(address, of, keys);
        }
        read.map_err(|not| {
            let why = self.making.why.borrow();
            let why = why.get(&(address.to_string(), PLACE.to_string()));
            match (why, taking(self.systems.makes.shipped, address)) {
                (Some(why), _) => beside(not, why),
                (None, Some((_, place, taken))) if self.systems.prompt.is_none() => beside(
                    not,
                    &format!(
                        "where the {} {} does not stand yet, timber init makes it at a terminal",
                        place.noun, taken.place
                    ),
                ),
                _ => not,
            }
        })
    }

    /// [`Setup::lacks`], or what it answered as the making looked at the place.
    pub(super) fn lacks_now(
        &self,
        address: &str,
        of: &str,
        keys: &[CredentialName],
    ) -> SeamResult<Lacks> {
        let thing = (address.to_string(), of.to_string());
        let read = self.making.read.borrow_mut().remove(&thing);
        read.map_or_else(|| self.lacks(address, of, keys), Ok)
    }

    /// The place at `address` was written to, so what was read of it is old.
    pub(super) fn written(&self, address: &str) {
        let mut read = self.making.read.borrow_mut();
        read.retain(|(of, _), _| of != address);
    }

    /// Whether a definition of timber's takes `address`.
    pub(super) fn takes(&self, address: &str) -> bool {
        taking(self.systems.makes.shipped, address).is_some()
    }

    /// `key` as timber's own definition makes it for `of`.
    fn makes_key(&self, of: &str, key: &CredentialName) -> Option<(Of<'a>, &'a Key)> {
        let target = self.systems.makes.targets.get(of)?;
        match target.key(key) {
            Some(it @ Of::Key(_, _, key)) if target.by == By::Timber && key.makes.is_some() => {
                Some((it, key))
            }
            _ => None,
        }
    }

    /// The account of `of`: the one `named`, the one there is, or the one that
    /// the person picks, once in a run for each provider's definition.
    fn account(&self, of: Of<'_>, known: &Known, named: Option<&str>) -> Result<Option<Item>, Not> {
        if let Some(named) = named {
            return Ok(Some(Item {
                id: named.into(),
                name: named.into(),
            }));
        }
        if of.accounts().is_none() {
            return Ok(None);
        }
        let of_definition = account_of(of);
        if let Some(account) = self.making.accounts.borrow().get(&of_definition) {
            return account.clone();
        }
        let account = self.picked(of, known);
        let mut accounts = self.making.accounts.borrow_mut();
        accounts.insert(of_definition, account.clone());
        account
    }

    fn picked(&self, of: Of<'_>, known: &Known) -> Result<Option<Item>, Not> {
        let provider = of.provider();
        let accounts = self.systems.makes.maker.accounts(of, known, None)?;
        if accounts.is_empty() {
            return Err(Not::refused(format!(
                "{provider} names no account of yours on this computer"
            )));
        }
        if let [one] = accounts.as_slice() {
            return Ok(Some(one.clone()));
        }
        // Two of one name are told apart by their ids.
        let same = |name: &str| accounts.iter().filter(|a| a.name == name).count() > 1;
        let names: Vec<String> = accounts
            .iter()
            .map(|account| match same(&account.name) {
                true => format!("{} ({})", account.name, account.id),
                false => account.name.clone(),
            })
            .collect();
        let picked = self
            .systems
            .prompt
            .map(|prompt| prompt.pick(&format!("which account of {provider}'s:"), &names));
        let picked = picked.transpose().map_err(Not::refused)?.flatten();
        picked
            .and_then(|at| accounts.get(at).cloned())
            .map(Some)
            .ok_or_else(|| Not::refused(format!("no account of {provider}'s was picked")))
    }

    /// A session of `of` opened, the person told where their yes is asked.
    fn open(&self, of: Of<'_>) -> Result<(), Not> {
        if of.session().is_some() && of.consent() == Some(Consent::Browser) {
            self.says(&format!(
                "your browser opens {}: allow it there",
                of.provider()
            ));
        }
        self.systems.makes.maker.open(of)
    }

    /// Every session that this run opened, closed.
    pub(super) fn close(&self) {
        let not = self.systems.makes.maker.close();
        self.not_closed(not);
    }

    pub(super) fn not_closed(&self, not: Vec<String>) {
        let not = not
            .into_iter()
            .map(|said| refused("timber's sessions", said));
        self.making.unclosed.borrow_mut().extend(not);
    }

    /// What an earlier run was cut off at as it made it, a line for each.
    /// Whether it was made, and kept, is known to no run.
    pub(super) fn cut_off(&self) -> Vec<String> {
        let left = match self.systems.makes.maker.left() {
            Ok(left) => left,
            Err(not) => return vec![not],
        };
        let lines = left.values().map(|begun| {
            let Begun { what, name, provider, account } = begun;
            let at = at_provider(provider, account.as_deref());
            format!("an earlier timber init was cut off as it made the {what} {name:?} {at}: where two bear that name there, delete the older, and where one does, delete it if nothing uses it")
        });
        let lines = lines.collect();
        self.making.told.borrow_mut().extend(left.into_keys());
        lines
    }

    /// The record of each thing that the run's answer names dropped, where a
    /// person is there to read it.
    pub(super) fn forget_what_is_told(&self) {
        if self.systems.prompt.is_none() {
            return;
        }
        for record in self.making.told.take() {
            self.systems.makes.maker.forget(&record);
        }
    }

    fn begin(
        &self,
        of: Of<'_>,
        what: &str,
        name: &str,
        account: Option<&str>,
    ) -> Result<String, Not> {
        self.systems.makes.maker.begin(&Begun {
            what: what.into(),
            name: name.into(),
            provider: of.provider().into(),
            account: account.map(str::to_string),
        })
    }

    /// The place at `address`, which `taken` names, as its provider's account
    /// holds it.
    fn look(&self, address: &str, installation: &SetupInstallation) {
        if self.making.places.borrow().contains_key(address) {
            return;
        }
        let Some((definition, place, taken)) = taking(self.systems.makes.shipped, address) else {
            return;
        };
        let of = Of::Place(definition, place);
        let mut known = self.known(installation);
        known.insert(PLACE.into(), taken.place.clone());
        if let Some(repository) = self.systems.makes.repository {
            known.insert("mark".into(), mark_of(repository));
        }
        let mut account = None;
        let stands = self
            .open(of)
            .and_then(|()| self.account(of, &known, taken.account.as_deref()))
            .and_then(|found| {
                if let Some(found) = &found {
                    known.insert(ACCOUNT.into(), found.id.clone());
                }
                account = found;
                self.stands(of, &taken, &mut known)
            })
            .unwrap_or_else(|not| Stands::Unread(not.said));
        let found = PlaceOf {
            of,
            place,
            taken,
            account,
            known,
            stands,
        };
        if matches!(found.stands, Stands::Yes(_)) {
            self.reaches(address, &found);
        }
        self.making
            .places
            .borrow_mut()
            .insert(address.into(), found);
    }

    /// The keys of the place at `address` read and written in the account
    /// that it was found or made in, now and in the runs after this one.
    fn reaches(&self, address: &str, place: &PlaceOf<'_>) {
        let (Some(account), None) = (&place.account, &place.taken.account) else {
            return;
        };
        let opened = place.place.opened(&account.id, &place.taken.place);
        self.making
            .opened
            .borrow_mut()
            .insert(address.into(), opened);
        self.systems.makes.maker.keep_account(address, &account.id);
    }

    fn stands(&self, of: Of<'_>, taken: &Taken, known: &mut Known) -> Result<Stands, Not> {
        let maker = self.systems.makes.maker;
        let listed = maker.list(of, known)?;
        let named = |item: &&Item| item.name == taken.place || item.id == taken.place;
        let found: Vec<&Item> = listed.iter().filter(named).collect();
        let [one] = found.as_slice() else {
            return Ok(match found.is_empty() {
                true => Stands::No,
                false => Stands::Several,
            });
        };
        known.insert("place_id".into(), one.id.clone());
        let said = maker.mark(of, known)?;
        let ours = known.get("mark").map(|mark| mark.to_lowercase());
        let said = said.trim();
        Ok(Stands::Yes(
            if ours.as_ref() == Some(&said.to_lowercase()) {
                Whose::Ours
            } else if let Some(other) = said.strip_prefix(MARK).filter(|it| is_shown(it)) {
                Whose::Anothers(other.to_string())
            } else {
                Whose::NotTimbers
            },
        ))
    }

    /// Each thing that `installations` lack and a definition of timber's can
    /// make, and each GitHub place of `unneeded`, listed and asked for once;
    /// after a yes those places are removed and then the things made, but a
    /// sign-in, which is made later ([`Setup::made_sign_in`]). Each place that
    /// was removed, or that GitHub kept.
    pub(super) fn make(
        &self,
        installations: &[SetupInstallation],
        unneeded: Vec<OnGitHub>,
    ) -> Vec<Removed> {
        let mut held = BTreeSet::new();
        let makes = self.systems.prompt.is_some() && self.systems.makes.repository.is_some();
        let looked = installations
            .iter()
            .filter(|_| makes)
            .filter_map(|it| self.survey(it, &mut held));
        let mut lacking: Vec<Lacking> = looked.collect();
        let mut lines: Vec<String> = lacking.iter().flat_map(|it| self.listed(it)).collect();
        let question = match (lines.is_empty(), unneeded.is_empty()) {
            (true, true) => return Vec::new(),
            (false, true) => "make them?",
            (true, false) => "remove what is named?",
            (false, false) => "make them, and remove what is named to be removed?",
        };
        lines.extend(unneeded.iter().map(|place| {
            format!(
                "{}, is to be removed with what it holds: no installation needs it",
                made_for(place)
            )
        }));
        let agreed = self.systems.prompt.is_some_and(|prompt| {
            prompt.show(&lines.join("\n"));
            prompt.yes(question)
        });
        if !agreed {
            self.standing.replace(unneeded);
            return Vec::new();
        }
        let removed = self.remove(unneeded);
        // One whose name a place still has is refused, so nothing is made for it.
        lacking.retain(|it| {
            let mut of = installations.iter().filter(|i| in_a_job(i));
            let of = of.find(|i| mark(&i.component, &i.name) == it.of);
            of.is_none_or(|i| own(&self.standing.borrow(), &i.joined, &it.of).is_ok())
        });
        self.making.agreed.set(true);
        self.making.read.borrow_mut().clear();
        for it in &lacking {
            if let Some(at) = it.sign_in {
                let mut agreed = self.making.agreed_sign_ins.borrow_mut();
                agreed.insert((it.address.clone(), at));
            }
            if it.place {
                self.make_place(it);
            }
        }
        self.make_keys(&lacking);
        removed
    }

    /// Each of `unneeded` removed from GitHub, and nothing at a provider; one
    /// that GitHub keeps stands.
    fn remove(&self, unneeded: Vec<OnGitHub>) -> Vec<Removed> {
        let mut removed = Vec::new();
        for place in unneeded {
            let forge = self.systems.forge.clone();
            let answer = forge.and_then(|forge| forge.remove(&place));
            removed.push(Removed {
                name: place.name.clone(),
                mark: place.mark().unwrap_or_default().to_string(),
                answer: answer.clone(),
            });
            if answer.is_err() {
                self.standing.borrow_mut().push(place);
            }
        }
        removed
    }

    /// What `installation` lacks that can be made, `held` being what an
    /// installation before it is to have made; none where nothing is, or where
    /// something stops its setup, which says so itself.
    fn survey(
        &self,
        installation: &SetupInstallation,
        held: &mut BTreeSet<(String, String)>,
    ) -> Option<Lacking> {
        let keys = installation.credentials.as_ref().ok()?.keys.clone();
        let of = mark(&installation.component, &installation.name);
        let at = self.at(installation, &keys, &of).ok()??;
        // A key that timber makes goes to no other place: an address that the
        // repository chose may be a file, or another's.
        if !self.takes(at.address) {
            return None;
        }
        let read = self.read(installation, Some(at), &of).ok()?;
        let signed = signed_in(&read, at, &installation.joined);
        let mut lacks = self.lacks(at.address, &of, &keys);
        let lacks_sign_in = signed.as_ref().is_some_and(|it| !it.missing.is_empty());
        let lacks_a_key = lacks.as_ref().is_ok_and(|lacks| {
            let mut keys = lacks.keys.iter();
            keys.any(|key| self.makes_key(&of, key).is_some())
        });
        if lacks.is_err() || lacks_sign_in || lacks_a_key {
            self.look(at.address, installation);
            if lacks.is_err() || self.making.opened.borrow().contains_key(at.address) {
                lacks = self.lacks(at.address, &of, &keys);
            }
        }
        let address = at.address.to_string();
        if let Ok(lacks) = &lacks {
            let mut read = self.making.read.borrow_mut();
            read.insert((address.clone(), of.clone()), lacks.clone());
        }
        let places = self.making.places.borrow();
        let place = places.get(at.address);
        let mut makes_place = false;
        if let Some(PlaceOf {
            place,
            taken,
            account,
            stands,
            ..
        }) = place
        {
            let account = account.as_ref().map(|account| account.name.as_str());
            let at = at_provider(&place.provider, account);
            let (noun, name) = (&place.noun, &taken.place);
            match stands {
                Stands::Several => {
                    let said = format!(
                        "{name} is the name of two or more {noun}s {at}: name one of them otherwise, or delete it"
                    );
                    let mut beside = self.making.beside.borrow_mut();
                    beside
                        .entry(of)
                        .or_default()
                        .push(refused(&place.provider, said));
                    return None;
                }
                Stands::No if lacks.is_err() => {
                    makes_place = true;
                    // Until it is made, this is why it cannot be read.
                    let why = format!("no {noun} {name} stands {at}, and none was made");
                    self.because(&address, PLACE, why);
                }
                Stands::No => {
                    let why = format!("the {noun} {name} is not among those {at}");
                    self.nothing_is_made_for(&address, &of, &keys, why);
                }
                Stands::Unread(why) => {
                    self.because(&address, PLACE, why.clone());
                    self.nothing_is_made_for(&address, &of, &keys, why.clone());
                }
                Stands::Yes(whose) => {
                    if let Some(why) = whose.why_no_sign_in(noun, name) {
                        self.because(&address, SIGN_IN, why);
                    }
                }
            }
        }
        let stands = |whose: fn(&Whose) -> bool| {
            let is = |place: &PlaceOf<'_>| matches!(&place.stands, Stands::Yes(it) if whose(it));
            makes_place || place.is_some_and(is)
        };
        let ours = stands(|whose| *whose == Whose::Ours);
        let holds_keys = stands(|_| true);
        let gives = |name: &String| {
            place.is_some_and(|place| place.place.sign_in.values.contains_key(name))
        };
        let sign_in = signed.filter(|it| {
            // One is made only where none is kept beside the address.
            ours && !at.sign_in.is_empty()
                && it.missing.len() == at.sign_in.len()
                && at.sign_in.iter().all(gives)
        });
        let missing = match &lacks {
            Ok(lacks) if holds_keys => lacks.keys.clone(),
            Err(_) if makes_place => keys,
            _ => Vec::new(),
        };
        let mut first = |thing: String| held.insert((address.clone(), thing));
        let lacking = Lacking {
            known: self.known(installation),
            place: makes_place && first(PLACE.into()),
            keys: missing
                .into_iter()
                .filter(|key| self.makes_key(&of, key).is_some())
                // One that cannot be stored is refused as its installation is set up.
                .filter(|key| makes_place || self.writable(&address, key.as_str()).is_ok())
                .filter(|key| first(format!("key {key}")))
                .collect(),
            sign_in: sign_in
                .map(|it| Where::of(&it.at))
                .filter(|at| first(format!("sign-in {}", at.words()))),
            of,
            address: address.clone(),
        };
        Some(lacking)
    }

    /// Why neither a sign-in nor any of `keys` that timber could make for `of`
    /// is made for the place at `address`.
    fn nothing_is_made_for(&self, address: &str, of: &str, keys: &[CredentialName], why: String) {
        for key in keys {
            if self.makes_key(of, key).is_some() {
                self.because(address, key.as_str(), why.clone());
            }
        }
        self.because(address, SIGN_IN, why);
    }

    fn because(&self, address: &str, thing: &str, why: String) {
        let thing = (address.to_string(), thing.to_string());
        self.making.why.borrow_mut().insert(thing, why);
    }

    /// The lines of what is about to be made for one installation.
    fn listed(&self, it: &Lacking) -> Vec<String> {
        let places = self.making.places.borrow();
        let mut lines = Vec::new();
        let mut into = String::new();
        if let Some(PlaceOf {
            place,
            taken,
            account,
            stands,
            ..
        }) = places.get(&it.address)
        {
            let account = account.as_ref().map(|account| account.name.as_str());
            let at = at_provider(&place.provider, account);
            let (noun, name) = (&place.noun, &taken.place);
            into = match stands {
                Stands::Yes(whose) => {
                    format!("into the {noun} {name}, {at}{}", whose.beside_a_key())
                }
                _ => format!("into the {noun} {name}"),
            };
            if it.place {
                lines.push(format!("  the {noun} {name}, {at}"));
            }
            if let Some(kept) = it.sign_in {
                let kept = kept.words();
                lines.push(match it.place {
                    true => format!("  a sign-in for {kept}, which reads that {noun} alone"),
                    false => {
                        format!("  a sign-in for {kept}, which reads the {noun} {name} alone, {at}")
                    }
                });
            }
        }
        for key in &it.keys {
            if let Some((_, made)) = self.makes_key(&it.of, key) {
                let (provider, rights) = (&made.words.provider, &made.words.rights);
                let before = lines.len() - usize::from(it.sign_in.is_some());
                lines.insert(
                    before,
                    format!("  {key}, a key of {provider}'s, {into}: {rights}"),
                );
            }
        }
        if !lines.is_empty() {
            lines.insert(0, format!("{} lacks:", it.of));
        }
        lines
    }

    /// The place of `it` made, and then read as its keys are, since a key is
    /// made only for a place that can take it.
    fn make_place(&self, it: &Lacking) {
        let mut places = self.making.places.borrow_mut();
        let Some(found) = places.get_mut(&it.address) else {
            return;
        };
        let noun = &found.place.noun;
        let why = match self.systems.makes.maker.make_place(found.of, &found.known) {
            Ok(id) => {
                found.known.insert("place_id".into(), id);
                found.stands = Stands::Yes(Whose::Ours);
                self.reaches(&it.address, found);
                self.making.made.borrow_mut().push(Made {
                    what: PLACE,
                    name: found.taken.place.clone(),
                    words: format!("the {noun} {}", found.taken.place),
                    provider: found.place.provider.clone(),
                    account: found.account.as_ref().map(|account| account.name.clone()),
                    installation: it.of.clone(),
                });
                let read = self
                    .systems
                    .keys
                    .lacks(&self.opened(&it.address), &it.of, &[]);
                read.err().map(|_| format!("timber just made the {noun}"))
            }
            Err(Not {
                said,
                cause: Cause::Left,
            }) => Some(format!(
                "the {noun} may be made, and its provider's answer was not read: {said}"
            )),
            Err(not) => Some(format!("the {noun} was not made: {}", not.said)),
        };
        let place = (it.address.clone(), PLACE.to_string());
        match why {
            None => {
                self.making.why.borrow_mut().remove(&place);
            }
            Some(why) => {
                // No key and no sign-in is made for a place that is not there.
                found.stands = Stands::Unread(why.clone());
                self.because(&it.address, PLACE, why);
            }
        }
    }

    /// Each key of `lacking` made, those of one definition in one session.
    fn make_keys(&self, lacking: &[Lacking]) {
        let mut groups: Vec<(Of<'a>, Vec<(&Lacking, &CredentialName)>)> = Vec::new();
        for it in lacking {
            let places = self.making.places.borrow();
            let unread = |place: &PlaceOf<'_>| matches!(place.stands, Stands::Unread(_));
            let reads = self.making.why.borrow();
            let no_place = reads.contains_key(&(it.address.clone(), PLACE.to_string()));
            if no_place && places.get(&it.address).is_some_and(unread) {
                continue;
            }
            for key in &it.keys {
                let Some((of, _)) = self.makes_key(&it.of, key) else {
                    continue;
                };
                let same = |group: &&mut (Of<'a>, _)| account_of(group.0) == account_of(of);
                match groups.iter_mut().find(same) {
                    Some((_, keys)) => keys.push((it, key)),
                    None => groups.push((of, vec![(it, key)])),
                }
            }
        }
        for (of, keys) in groups {
            let opened = self.open(of);
            let account = opened.and_then(|()| self.account(of, &keys[0].0.known, None));
            for (it, key) in keys {
                let made = account
                    .clone()
                    .and_then(|account| self.make_key(of, it, key, account));
                if let Err(not) = made {
                    let why = format!("{} made no key: {}", of.provider(), not.said);
                    self.because(&it.address, key.as_str(), why);
                }
            }
            self.close();
        }
    }

    /// `key` of `it` made in `account`, tried and stored.
    fn make_key(
        &self,
        of: Of<'_>,
        it: &Lacking,
        key: &CredentialName,
        account: Option<Item>,
    ) -> Result<(), Not> {
        let maker = self.systems.makes.maker;
        let name = self.listed_as(&it.of, key.as_str());
        let mut known = it.known.clone();
        known.insert("key_name".into(), name.clone());
        if let Some(account) = &account {
            known.insert(ACCOUNT.into(), account.id.clone());
        }
        let account = account.map(|account| account.name);
        let left = |said: String| {
            let at = at_provider(of.provider(), account.as_deref());
            refused(
                of.provider(),
                format!("the key {name:?} {at} is not kept, so delete it there: {said}"),
            )
        };
        let beside = |not: SeamError| {
            let mut beside = self.making.beside.borrow_mut();
            beside.entry(it.of.clone()).or_default().push(not);
        };
        let record = self.begin(of, "key", &name, account.as_deref())?;
        let told = || self.making.told.borrow_mut().push(record.clone());
        let made = match maker.make_key(of, &known) {
            Ok(made) => made,
            Err(not) => {
                if not.cause == Cause::Left {
                    beside(left(not.said.clone()));
                    told();
                } else {
                    maker.forget(&record);
                }
                return Err(not);
            }
        };
        if let Err(not) = maker.try_key(of, &known, &made, true) {
            beside(left(not.said.clone()));
            told();
            return Err(not);
        }
        let opened = self.opened(&it.address);
        if let Err(not) = self.systems.keys.store(&opened, &it.of, key, &made) {
            beside(left(not.to_string()));
            told();
            let unkept = (it.address.clone(), key.clone());
            self.making.unkept.borrow_mut().insert(unkept);
            return Ok(());
        }
        maker.forget(&record);
        self.making.made.borrow_mut().push(Made {
            what: "key",
            name: key.to_string(),
            words: key.to_string(),
            provider: of.provider().to_string(),
            account,
            installation: it.of.clone(),
        });
        Ok(())
    }

    /// Whether `key` was made for the place at `address` and could not be
    /// stored there, so this run neither makes nor asks for another.
    pub(super) fn is_unkept(&self, address: &str, key: &CredentialName) -> bool {
        let unkept = (address.to_string(), key.clone());
        self.making.unkept.borrow().contains(&unkept)
    }

    /// What the making says of `of` beside its setup's own answer.
    pub(super) fn beside(&self, of: &str) -> Vec<SeamError> {
        let mut beside = self.making.beside.borrow_mut();
        beside.remove(of).unwrap_or_default()
    }

    /// Whether the making's answer for `of` stops its setup.
    pub(super) fn is_stopped(&self, of: &str, address: &str) -> bool {
        let places = self.making.places.borrow();
        let several = places
            .get(address)
            .is_some_and(|place| matches!(place.stands, Stands::Several));
        several && self.making.beside.borrow().contains_key(of)
    }

    /// That a value under `key` can be written to the place at `address`;
    /// refused, with the reason, before it is made or asked for.
    pub(super) fn writable(&self, address: &str, key: &str) -> SeamResult<()> {
        let file = self.systems.keys.plain_file(address, key);
        let Some((path, why)) = file.and_then(|file| Some((file.path, file.refused?))) else {
            return self.no_item_stands(address, key);
        };
        Err(refused(
            "git",
            format!("{key} is not written to {path}, where it would stand in plain text: {why}. Name in [secrets] a store that is no file, or a file that git ignores"),
        ))
    }

    /// That the place at `address` holds no item of `key`'s name. SecretSpec
    /// changes one that stands by a run that is given the value as an argument,
    /// and `key` is missing, so one that stands holds no value.
    fn no_item_stands(&self, address: &str, key: &str) -> SeamResult<()> {
        let shipped = self.systems.makes.shipped;
        let opened = self.opened(address);
        let Some((definition, place, taken)) = taking(shipped, &opened) else {
            let of_scheme = |place: &&Place| {
                let mut stores = place.stores.iter();
                stores.any(|store| scheme(store) == scheme(address))
            };
            let places = shipped.iter().filter_map(|it| it.making.place.as_ref());
            let Some(place) = places.into_iter().find(of_scheme) else {
                return Ok(());
            };
            return Err(refused(
                &place.provider,
                format!(
                    "{key} is not stored in {}: timber takes no such address of {}'s, so it cannot see what stands there. It takes {}",
                    as_shown(address),
                    place.provider,
                    place.stores.join(", ")
                ),
            ));
        };
        let mut known = Known::from([(PLACE.to_string(), taken.place.clone())]);
        known.extend(taken.account.map(|account| (ACCOUNT.to_string(), account)));
        let (noun, name, provider) = (&place.noun, &taken.place, &place.provider);
        let item = item(key);
        let held = self
            .systems
            .makes
            .maker
            .held(Of::Held(definition, place), &known);
        let why = match held {
            Ok(items) if items.iter().all(|it| it.name != item) => return Ok(()),
            Ok(_) => format!("an item {item:?} stands there with no value"),
            Err(not) => format!(
                "whether an item {item:?} stands there was not read, {}",
                not.said
            ),
        };
        Err(refused(
            provider,
            format!("{key} is not stored in the {noun} {name}: {why}, and SecretSpec would give the value to {provider}'s program as an argument, which other programs on this computer can see. Delete that item, and run timber init again"),
        ))
    }

    /// The key that the person pastes for `key` of `of`, whose place is at
    /// `address`, once its provider took a first use of it; none where they
    /// cancel an ask.
    pub(super) fn pasted(
        &self,
        prompt: &dyn Prompt,
        installation: &SetupInstallation,
        address: &str,
        of: &str,
        key: &CredentialName,
    ) -> SeamResult<Option<Hidden>> {
        let mut into = format!("{key} for {of} goes into {}", as_shown(address));
        if let Some(file) = self.systems.keys.plain_file(address, key.as_str()) {
            into.push_str(&format!(". It will stand in plain text in {}", file.path));
        }
        prompt.show(&into);
        let why = self.making.why.borrow();
        if let Some(why) = why.get(&(address.to_string(), key.to_string())) {
            prompt.show(why);
        }
        if let Some(need) = self.need(of, key) {
            prompt.show(&format!("{key} for {of}: {}", need.words()));
        }
        let target = self.systems.makes.targets.get(of);
        let tried = target.and_then(|target| target.key(key));
        loop {
            let Some(value) = ask_key(prompt, key, of)? else {
                return Ok(None);
            };
            let Some(it @ Of::Key(_, _, definition)) = tried else {
                return Ok(Some(value));
            };
            let mut known = self.known(installation);
            let mut answer = Ok(());
            if needs_account(definition) {
                match self.reached(prompt, it, &known, &value) {
                    Ok(None) => return Ok(None),
                    Ok(Some(account)) => {
                        known.insert(ACCOUNT.into(), account);
                    }
                    Err(not) => answer = Err(not),
                }
            }
            let maker = self.systems.makes.maker;
            let answer = answer.and_then(|()| maker.try_key(it, &known, &value, false));
            match answer {
                Ok(()) => return Ok(Some(value)),
                Err(not) if not.cause == Cause::NoProgram => {
                    prompt.show(&format!("{key} is stored untried: {}", not.said));
                    return Ok(Some(value));
                }
                Err(not) => prompt.show(&format!(
                    "{key} is not stored, since {} refused it: {}",
                    it.provider(),
                    not.said
                )),
            }
        }
    }

    /// The id of the account that the pasted `value` is tried on: the one that
    /// timber's session used, the one that the key reaches, or the one that the
    /// person gives; none where they give none.
    fn reached(
        &self,
        prompt: &dyn Prompt,
        of: Of<'_>,
        known: &Known,
        value: &Hidden,
    ) -> Result<Option<String>, Not> {
        if let Some(Ok(Some(used))) = self.making.accounts.borrow().get(&account_of(of)) {
            return Ok(Some(used.id.clone()));
        }
        match self.systems.makes.maker.accounts(of, known, Some(value)) {
            Err(not) if not.cause == Cause::NoProgram => return Err(not),
            Ok(accounts) if accounts.len() == 1 => {
                return Ok(accounts.into_iter().next().map(|account| account.id))
            }
            // A key may do its work and not name its accounts.
            _ => {}
        }
        let question = format!("the id of the account at {} that it is for:", of.provider());
        loop {
            let given = prompt.shown(&question).map_err(Not::refused)?;
            let Some(given) = given else { return Ok(None) };
            let id = given.trim();
            let plain = |c: char| c.is_ascii_alphanumeric() || "-_".contains(c);
            if !id.is_empty() && !id.starts_with('-') && id.chars().all(plain) {
                return Ok(Some(id.to_string()));
            }
            prompt.show("an id holds letters, digits, - and _ alone");
        }
    }

    /// The sign-in made for the place at `address`, to be kept where `runs`
    /// says, where the person agreed to one: one for this computer and one for
    /// GitHub, whatever number of installations share the place.
    pub(super) fn made_sign_in(
        &self,
        of: &str,
        address: &str,
        runs: &Runs,
    ) -> Option<BTreeMap<String, Hidden>> {
        let kept = Where::of(runs);
        let thing = (address.to_string(), kept);
        if !self.making.agreed.get() || !self.making.agreed_sign_ins.borrow().contains(&thing) {
            return None;
        }
        if let Some(made) = self.making.sign_ins.borrow().get(&thing) {
            return made.as_ref().map(|made| made.values.clone());
        }
        let made = self.make_sign_in(of, address, kept);
        let values = made.as_ref().map(|made| made.values.clone());
        self.making.sign_ins.borrow_mut().insert(thing, made);
        values
    }

    fn sign_in_name(&self, of: &str, kept: Where) -> String {
        self.listed_as(
            of,
            &match kept {
                Where::Host => format!("on {}", self.systems.makes.computer),
                Where::GitHub => "on GitHub".to_string(),
            },
        )
    }

    fn make_sign_in(&self, of: &str, address: &str, kept: Where) -> Option<SignInMade> {
        let places = self.making.places.borrow();
        let found = places.get(address)?;
        if !matches!(found.stands, Stands::Yes(Whose::Ours)) {
            return None;
        }
        let mut known = found.known.clone();
        let name = self.sign_in_name(of, kept);
        known.insert("sign_in_name".into(), name.clone());
        let maker = self.systems.makes.maker;
        let account = found.account.as_ref().map(|account| account.name.as_str());
        let begun = self
            .open(found.of)
            .and_then(|()| self.begin(found.of, "sign-in", &name, account));
        let made = begun.and_then(|record| match maker.make_sign_in(found.of, &known) {
            Ok(values) => Ok((record, values)),
            Err(not) => {
                match not.cause {
                    Cause::Left => self.making.told.borrow_mut().push(record),
                    _ => maker.forget(&record),
                }
                Err(not)
            }
        });
        match made {
            Ok((record, values)) => Some(SignInMade {
                name,
                values,
                record,
                is_kept: false,
                unput: None,
            }),
            Err(not) => {
                let provider = found.of.provider();
                if not.cause == Cause::Left {
                    drop(places);
                    self.sign_in_left(of, address, &name, &not.said);
                }
                let why = format!("{provider} made no sign-in: {}", not.said);
                self.because(address, SIGN_IN, why);
                None
            }
        }
    }

    /// That the sign-in made for the place at `address` was put where `runs`
    /// says for `of`, or `not`, why it was not. Another installation may yet
    /// keep it, so what no installation kept is said once each had its turn
    /// ([`Setup::say_left_sign_ins`]).
    pub(super) fn put_sign_in(
        &self,
        of: &str,
        address: &str,
        runs: &Runs,
        not: Option<&SeamError>,
    ) {
        let kept = Where::of(runs);
        let mut sign_ins = self.making.sign_ins.borrow_mut();
        let Some(Some(sign_in)) = sign_ins.get_mut(&(address.to_string(), kept)) else {
            return;
        };
        if let Some(not) = not {
            let unput = || (of.to_string(), not.to_string());
            sign_in.unput.get_or_insert_with(unput);
            return;
        }
        // An installation that shares it was given the one made before.
        if std::mem::replace(&mut sign_in.is_kept, true) {
            return;
        }
        self.systems.makes.maker.forget(&sign_in.record);
        let places = self.making.places.borrow();
        let Some(found) = places.get(address) else {
            return;
        };
        self.making.made.borrow_mut().push(Made {
            what: "sign_in",
            name: sign_in.name.clone(),
            words: format!("a sign-in for {} to {}", kept.words(), found.taken.place),
            provider: found.place.provider.clone(),
            account: found.account.as_ref().map(|account| account.name.clone()),
            installation: of.to_string(),
        });
    }

    /// Each sign-in that was made and that no installation of the run kept,
    /// said beside the first one that could not keep it.
    pub(super) fn say_left_sign_ins(&self) {
        for ((address, _), sign_in) in self.making.sign_ins.borrow().iter() {
            let Some(sign_in) = sign_in.as_ref().filter(|it| !it.is_kept) else {
                continue;
            };
            if let Some((of, said)) = &sign_in.unput {
                self.sign_in_left(of, address, &sign_in.name, said);
                self.making.told.borrow_mut().push(sign_in.record.clone());
            }
        }
    }

    /// That the sign-in that its provider lists as `name` is kept nowhere.
    fn sign_in_left(&self, of: &str, address: &str, name: &str, said: &str) {
        let places = self.making.places.borrow();
        let Some(found) = places.get(address) else {
            return;
        };
        let provider = found.of.provider();
        let account = found.account.as_ref().map(|account| account.name.as_str());
        let at = at_provider(provider, account);
        let said = format!("the sign-in {name:?} {at} is not kept, so delete it there: {said}");
        let mut beside = self.making.beside.borrow_mut();
        beside
            .entry(of.to_string())
            .or_default()
            .push(refused(provider, said));
    }

    /// Why timber made no sign-in to the place at `address`, said before the
    /// person is asked for one.
    pub(super) fn say_why_no_sign_in(&self, address: &str) {
        let why = self.making.why.borrow();
        if let Some(why) = why.get(&(address.to_string(), SIGN_IN.to_string())) {
            self.says(why);
        }
    }
}

/// What a place says that timber made for `repository`.
fn mark_of(repository: &str) -> String {
    format!("{MARK}{repository}")
}

const MARK: &str = "made by timber init for ";

/// What the account of `of` is remembered by: its definition, and its
/// variable where it is a key's.
fn account_of(of: Of<'_>) -> String {
    let variable = of.variable().unwrap_or_default();
    format!("{} {variable}", of.definition().name)
}

/// The sign-in of `at` where `read` says that the deploy runs, as it is there
/// before anything is written; none where timber keeps none.
pub(super) fn signed_in(read: &Read<'_>, at: super::At<'_>, joined: &str) -> Option<super::SignIn> {
    let (runs, kept, holds): (Runs, Option<&str>, Box<dyn Fn(&str) -> bool>) = match read {
        Read::GitHub { place, .. } => {
            let name = place.as_ref().map_or(joined, |(place, _)| &place.name);
            let kept = place.as_ref().and_then(|(place, _)| place.address());
            let holds = move |name: &str| {
                let variable = timber_seams::sign_in_variable(name);
                let held = |secret: &String| secret.eq_ignore_ascii_case(&variable);
                place
                    .as_ref()
                    .is_some_and(|(_, holding)| holding.secrets.iter().any(held))
            };
            (Runs::Github(name.to_string()), kept, Box::new(holds))
        }
        Read::Host { kept, holds, .. } => {
            let holds = move |name: &str| holds.iter().any(|held| held == name);
            (Runs::Host, kept.as_deref(), Box::new(holds))
        }
        Read::Other(_) | Read::Nothing => return None,
    };
    let kept = kept == Some(at.address);
    let lacks = at.sign_in.iter().filter(|name| !kept || !holds(name));
    Some(super::SignIn {
        at: runs,
        of: at.sign_in.len(),
        kept,
        missing: lacks.cloned().collect(),
    })
}
