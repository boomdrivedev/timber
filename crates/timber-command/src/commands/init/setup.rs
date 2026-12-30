//! `timber init`: each installation of the policy at the branch's landed
//! head set up, doing for each only what is missing
//! (timbers-setup-makes-each-installations-github-environment): <!-- boom: allow environment -->
//! the keys that its place lacks, the place's fingerprint key, and the
//! place's sign-in and address where its deploy runs, a place on GitHub or
//! weir's store on this host. Where the keys are, and what opens them, is
//! the policy's `[secrets]`
//! (a-repository-names-once-where-its-deploys-keys-are). The core says
//! what each installation needs, the profiles of
//! [`crate::profiles::setup`] reach each system, and this module orders
//! the work over them and renders it.
//!
//! What an installation lacks and a definition that timber ships can make, its
//! place, a key or a sign-in, is made once a person agrees ([`plan`]), and all
//! else is asked for. Each session that an earlier run left at a provider is
//! closed before anything else, and each that this run opened before it ends.
//!
//! Each place on GitHub that timber marked and no installation needs is in the
//! list that the person agrees to, and is removed after the yes and before all
//! else, so a name that another installation takes over holds no sign-in of
//! the old one. With no yes it stands, and an installation that takes its name
//! is refused. Then, for each installation: its names are
//! checked; where its deploy runs is read and nothing written, so a place
//! that is not timber's refuses here; its keys are read through SecretSpec,
//! which is the check that its place can be read; each missing key is
//! asked for and the fingerprint key made; its place on GitHub is made
//! ready; each sign-in is asked for and put; and last its address is
//! written. The address follows the sign-ins, so a sign-in counts as there
//! only beside the address it was given for, and a run cut short is
//! finished by the next. Each installation's failure is its own, and the
//! setup goes on.
//!
//! No output holds a key's value or a sign-in (timber-keeps-no-credential,
//! no-tool-repeats-a-secret-or-a-private-name).

#[cfg(test)]
mod answer;
#[cfg(test)]
pub(in crate::commands) mod fakes;
#[cfg(test)]
mod making;
#[cfg(test)]
mod order;
mod plan;
#[cfg(test)]
mod repository;
#[cfg(test)]
mod stdin_sign_in;

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::Args;
use serde::Serialize;
use serde_json::{json, Value};
use timber_core::{answer_json, setup, History, SetupAsk, SetupInstallation, SetupInstallations};
use timber_seams::{
    sign_in_variable, AppliedBy, Branch, CredentialName, Installation, RepositoryName, Revision,
    Seam, SeamError, SeamResult, Secrets, Source, Why, FINGERPRINT_KEY,
};
use weir_resident::store::DriveId;

use crate::profiles::drive_store::drive::open::is_local;
use crate::profiles::run::in_terminal;
use crate::profiles::setup::github::{own, unneeded, GitHub};
use crate::profiles::setup::host::{OwnStore, ThisHost};
use crate::profiles::setup::making::programs::Programs;
use crate::profiles::setup::secretspec::{ask_sign_in, Prompt, SecretSpec, Terminal};
use crate::profiles::setup::{
    as_shown, check_names, mark, Forge, Hidden, Holding, Keys, Local, Place, ADDRESS_VARIABLE,
    DRIVE_VARIABLE, MARK_VARIABLE,
};
use crate::profiles::signer::this_computer;
use crate::profiles::target::adapter::table::Table;
use crate::profiles::target::adapter::{definition, REPOSITORY};
use crate::profiles::target::{adapter::definition::Definition, shipped};
use crate::profiles::workflow;
use crate::{bindings, render, Binding};
use plan::{signed_in, By, Made, Makes, Making, Need, Target, Targets};

#[derive(Debug, Args)]
pub struct SetupArgs {
    /// The branch whose landed head holds the policy.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// The drive the repository's workflow names, set as its variable
    /// TIMBER_DRIVE where it holds none; by default the drive
    /// `TIMBER_DRIVE` names here, else the one that keeps this repository,
    /// else this computer's default drive.
    #[arg(long)]
    pub drive: Option<String>,
    /// Ask nothing, and print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
    /// Take the sign-in of this one installation's place from standard
    /// input, one line for each name of the policy's `sign_in`, over one
    /// that stands. It asks nothing and sets up no other installation.
    #[arg(
        long = "sign-in-stdin",
        value_name = "COMPONENT/INSTALLATION",
        conflicts_with_all = ["key", "second_key", "name", "askpass"]
    )]
    pub sign_in_stdin: Option<String>,
}

impl SetupArgs {
    /// Whether the setup asks a person for what is missing: one is at the
    /// terminal, and the answer is not for a program.
    pub(super) fn asks(&self) -> bool {
        !self.json && self.sign_in_stdin.is_none() && in_terminal()
    }
}

/// The systems the setup reaches, each through its trait. GitHub and the
/// host are why not where the repository has no name or the host no
/// folder, which is the answer of an installation that needs them; the
/// prompt is none where no person is there to answer.
struct Systems<'a> {
    keys: &'a dyn Keys,
    forge: SeamResult<&'a dyn Forge>,
    local: SeamResult<&'a dyn Local>,
    prompt: Option<&'a dyn Prompt>,
    makes: Makes<'a>,
}

/// Whether a thing was there or this run made it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    There,
    Made,
}

/// Where an installation's deploy finds its place's sign-in and address.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Runs {
    /// The place of this name on GitHub.
    Github(String),
    /// This host's weir store.
    Host,
}

/// The sign-in of an installation's place, where its deploy runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct SignIn {
    at: Runs,
    /// How many names the policy gives it.
    #[serde(skip)]
    of: usize,
    /// Whether the address the policy gives is kept there.
    #[serde(skip)]
    kept: bool,
    /// The names, as the policy gives them, that are not there for the
    /// address the policy gives.
    missing: Vec<String>,
}

/// An address that the policy changed since the setup kept one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Changed {
    /// The one kept before.
    before: String,
    /// The one the policy gives.
    now: String,
    /// Whether this run kept the new one.
    kept: bool,
}

/// One installation as the setup left it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Installed {
    /// `<component>/<installation>`.
    installation: String,
    applied_by: Option<AppliedBy>,
    /// The address of its place; none where the policy names no store or
    /// its target no key.
    address: Option<String>,
    /// The keys its target names; none where its target did not answer.
    keys: Option<Vec<CredentialName>>,
    /// The keys its place lacks; none where the place was not read.
    missing: Option<Vec<CredentialName>>,
    /// Its place on GitHub, ready; none where it has none or it was not
    /// reached.
    place: Option<(String, State)>,
    /// None where it has no place or was not reached.
    sign_in: Option<SignIn>,
    /// What a person needs to know of each key that is missing, where its
    /// target is known.
    needs: Vec<Need>,
    changed: Option<Changed>,
    /// Each answer that was not one.
    not: Vec<SeamError>,
}

/// A place on GitHub that no installation needs, removed, or why not.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Removed {
    name: String,
    mark: String,
    answer: SeamResult<()>,
}

/// The repository's variable `TIMBER_DRIVE`, as the setup left it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum DriveVariable {
    /// The setup's drive is `local`, which no workflow names.
    NotNamed,
    There,
    Made,
}

/// All the setup did.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SetUp {
    branch: Branch,
    revision: Revision,
    drive: String,
    installations: Vec<Installed>,
    /// Each place that a person agreed to remove, and whether it was; why not
    /// where GitHub's places could not be read.
    removed: SeamResult<Vec<Removed>>,
    /// Each place that no installation needs and nobody agreed to remove.
    standing: Vec<String>,
    /// Why GitHub's places were not read for one to remove, where no
    /// installation runs there, so nothing is left undone.
    unlooked: Option<SeamError>,
    /// None where no installation runs in GitHub Actions.
    drive_variable: Option<SeamResult<DriveVariable>>,
    /// Each thing that this run made by a definition that timber ships.
    made: Vec<Made>,
    /// What an earlier run was cut off at as it made it.
    cut_off: Vec<String>,
    /// Each session of timber's at a provider that is still open.
    unclosed: Vec<SeamError>,
}

fn refused(source: Source, said: String) -> SeamError {
    SeamError::refused(&source, Why::Said, Some(said))
}

/// The policy, as a refusal of what it says or lacks names it.
fn the_policy() -> Source {
    Source::new(Seam::Policy, "setup")
}

fn on_github() -> Source {
    Source::new(Seam::Host, "GitHub")
}

/// Where one installation's deploy runs, as the setup read it before
/// anything is written.
enum Read<'p> {
    GitHub {
        forge: &'p dyn Forge,
        branch: &'p str,
        place: Option<(&'p Place, Holding)>,
    },
    Host {
        local: &'p dyn Local,
        /// The address kept there.
        kept: Option<String>,
        /// The sign-ins kept there, by the policy's names.
        holds: Vec<String>,
    },
    /// Another CI service, whose place for a sign-in is its person's.
    Other(&'p str),
    /// An installation with no key that GitHub Actions does not run.
    Nothing,
}

/// An installation's place: its address, and the names of what opens it.
#[derive(Clone, Copy)]
struct At<'a> {
    address: &'a str,
    sign_in: &'a [String],
}

/// Where a sign-in and an address are put for one installation, and what
/// is there.
struct Puts<'a> {
    /// The address kept there.
    kept: Option<&'a str>,
    /// Whether the sign-in of a name is there.
    holds: &'a dyn Fn(&str) -> bool,
    put: &'a dyn Fn(&str, &Hidden) -> SeamResult<()>,
    keep: &'a dyn Fn(&str) -> SeamResult<()>,
}

/// What a person was asked for: a key or a sign-in, the address of its
/// place, and its name.
type Asked = (&'static str, String, String);

/// The setup of one repository's installations.
struct Setup<'a> {
    systems: &'a Systems<'a>,
    secrets: Option<&'a Secrets>,
    /// GitHub's places, less each that no installation needs.
    places: SeamResult<Vec<Place>>,
    /// Those that no installation needs and that stand once a person was
    /// asked, whose names no installation takes.
    standing: RefCell<Vec<Place>>,
    /// Its default branch, read once, when first needed.
    branch: OnceCell<SeamResult<String>>,
    /// Each answer a person gave in this run, none where they cancelled,
    /// so installations that share a place are asked once. The memory is
    /// wiped as it drops.
    answers: RefCell<BTreeMap<Asked, Option<Hidden>>>,
    /// The sign-in that standard input held, by its names, for the one
    /// installation that is set up then.
    piped: Option<BTreeMap<String, Hidden>>,
    making: Making<'a>,
}

impl<'a> Setup<'a> {
    fn new(
        systems: &'a Systems<'a>,
        secrets: Option<&'a Secrets>,
        places: SeamResult<Vec<Place>>,
    ) -> Setup<'a> {
        Setup {
            systems,
            secrets,
            places,
            standing: RefCell::default(),
            branch: OnceCell::new(),
            answers: RefCell::default(),
            piped: None,
            making: Making::default(),
        }
    }

    fn default_branch(&self) -> SeamResult<&str> {
        let forge = self.systems.forge.clone()?;
        let read = self.branch.get_or_init(|| forge.default_branch());
        read.as_deref().map_err(SeamError::clone)
    }

    /// `installation` set up, its answer whatever came of it.
    fn install(&self, installation: &SetupInstallation) -> Installed {
        let mut made = Installed {
            installation: mark(&installation.component, &installation.name),
            applied_by: installation.applied_by.clone(),
            address: None,
            keys: None,
            missing: None,
            place: None,
            sign_in: None,
            needs: Vec::new(),
            changed: None,
            not: Vec::new(),
        };
        if let Err(not) = self.steps(installation, &mut made) {
            made.not.push(not);
        }
        made.not.extend(self.beside(&made.installation));
        let of = &made.installation;
        let missing = made.missing.iter().flatten();
        made.needs = missing.filter_map(|key| self.need(of, key)).collect();
        made
    }

    /// The place of `installation`, whose target names `keys` and whose mark
    /// is `of`; none where it names none. Refused where the policy says of no
    /// place, or a name is one that no place takes.
    fn at<'p>(
        &'p self,
        installation: &'p SetupInstallation,
        keys: &[CredentialName],
        of: &str,
    ) -> SeamResult<Option<At<'p>>> {
        check_names(&installation.component, &installation.name)?;
        match (keys, &installation.address, self.secrets) {
            ([], _, _) => Ok(None),
            (_, Some(address), Some(secrets)) => Ok(Some(At {
                address,
                sign_in: secrets.sign_in(),
            })),
            _ => Err(refused(
                the_policy(),
                format!(
                    "{of} names a key, and the policy does not say where its keys are: name in [secrets] the store that holds them, as an address of SecretSpec's, and in sign_in what opens it"
                ),
            )),
        }
    }

    /// The steps of one installation in their order, `made` keeping what
    /// each did; the first answer that stops it.
    fn steps(&self, installation: &SetupInstallation, made: &mut Installed) -> SeamResult<()> {
        let keys = installation.credentials.clone()?.keys;
        made.keys = Some(keys.clone());
        let at = self.at(installation, &keys, &made.installation)?;
        made.address = at.map(|at| at.address.to_string());
        let read = self.read(installation, at, &made.installation)?;
        if let Some(at) = at.filter(|_| self.piped.is_none()) {
            if self.is_stopped(&made.installation, at.address) {
                return Ok(());
            }
            if let Err(not) = self.fill(installation, at.address, &keys, made) {
                if made.missing.is_none() && self.takes(at.address) {
                    // A place that a definition can make holds nothing until
                    // it is made.
                    made.missing = Some(keys);
                    made.sign_in = signed_in(&read, at, &installation.joined);
                }
                return Err(not);
            }
        }
        match read {
            Read::GitHub {
                forge,
                branch,
                place,
            } => self.on_github(forge, branch, place, &installation.joined, at, made),
            Read::Host { local, kept, holds } => {
                let Some(at) = at else { return Ok(()) };
                let of = made.installation.clone();
                self.sign_in(
                    at,
                    Runs::Host,
                    &Puts {
                        kept: kept.as_deref(),
                        holds: &|name| holds.iter().any(|held| held == name),
                        put: &|name, value| local.keep_sign_in(&of, name, value),
                        keep: &|address| local.keep_address(&of, address),
                    },
                    made,
                )
            }
            Read::Other(service) if at.is_some() => Err(refused(
                the_policy(),
                format!(
                    "{} runs in {service}, where timber knows no place for its sign-in: give that service a sign-in that reads its place alone, yourself",
                    made.installation
                ),
            )),
            Read::Other(_) | Read::Nothing => Ok(()),
        }
    }

    /// Where the deploy of `installation`, whose mark is `of`, runs, read
    /// and never written.
    fn read<'p>(
        &'p self,
        installation: &'p SetupInstallation,
        at: Option<At<'_>>,
        of: &str,
    ) -> SeamResult<Read<'p>> {
        if in_a_job(installation) {
            let forge = self.systems.forge.clone()?;
            let places = self.places.as_deref().map_err(SeamError::clone)?;
            own(&self.standing.borrow(), &installation.joined, of)?;
            let place = match own(places, &installation.joined, of)? {
                Some(place) => Some((place, forge.holding(place)?)),
                None => None,
            };
            return Ok(Read::GitHub {
                forge,
                branch: self.default_branch()?,
                place,
            });
        }
        if let Some(AppliedBy::Ci(service)) = &installation.applied_by {
            return Ok(Read::Other(service));
        }
        let Some(at) = at else {
            return Ok(Read::Nothing);
        };
        let local = self.systems.local.clone()?;
        let mut holds = Vec::new();
        for name in at.sign_in {
            if local.holds_sign_in(of, name)? {
                holds.push(name.clone());
            }
        }
        Ok(Read::Host {
            local,
            kept: local.address(of)?,
            holds,
        })
    }

    /// What the person gives for `asked`, asked by `ask` once in a run;
    /// none where they cancel it, or no person is there.
    fn given(
        &self,
        asked: Asked,
        ask: impl FnOnce(&dyn Prompt) -> SeamResult<Option<Hidden>>,
    ) -> SeamResult<Option<Hidden>> {
        let Some(prompt) = self.systems.prompt else {
            return Ok(None);
        };
        if let Some(given) = self.answers.borrow().get(&asked) {
            return Ok(given.clone());
        }
        let given = ask(prompt)?;
        self.answers.borrow_mut().insert(asked, given.clone());
        Ok(given)
    }

    /// Which of `named` the place at `address` holds, each other one asked
    /// for where a person is there to answer and stored, and its
    /// fingerprint key made where it has none.
    fn fill(
        &self,
        installation: &SetupInstallation,
        address: &str,
        named: &[CredentialName],
        made: &mut Installed,
    ) -> SeamResult<()> {
        let keys = self.systems.keys;
        let of = &made.installation;
        let lacks = self.lacks_now(address, of, named)?;
        let opened = self.opened(address);
        let missing = made.missing.insert(lacks.keys.clone());
        for key in lacks.keys {
            if self.is_unkept(address, &key) {
                continue;
            }
            if self.systems.prompt.is_some() {
                self.writable(address, key.as_str())?;
            }
            let asked = ("key", address.to_string(), key.to_string());
            let ask = |prompt: &dyn Prompt| self.pasted(prompt, installation, address, of, &key);
            let Some(value) = self.given(asked, ask)? else {
                continue;
            };
            keys.store(&opened, of, &key, &value)?;
            self.written(address);
            missing.retain(|lacks| *lacks != key);
        }
        if lacks.fingerprint_key {
            self.writable(address, FINGERPRINT_KEY)?;
            keys.make_fingerprint_key(&opened, of)?;
            self.written(address);
        }
        Ok(())
    }

    /// The installation's place on GitHub, named `joined`, made ready,
    /// marked and admitting `branch` alone, and the sign-in and the address
    /// of `at` put in it where they are not there.
    fn on_github(
        &self,
        forge: &dyn Forge,
        branch: &str,
        place: Option<(&Place, Holding)>,
        joined: &str,
        at: Option<At<'_>>,
        made: &mut Installed,
    ) -> SeamResult<()> {
        let (place, holding, state) = match place {
            Some((place, holding)) => (place.clone(), holding, State::There),
            None => (forge.make(joined)?, Holding::default(), State::Made),
        };
        if place.mark().is_none() {
            forge.set_place_variable(&place, MARK_VARIABLE, &made.installation)?;
        }
        let admits_the_branch_alone = place.rule.by_pattern
            && matches!(holding.patterns.as_slice(), [one] if !one.of_tags && one.name == branch);
        if !admits_the_branch_alone {
            forge.admit_only(&place, &holding, branch)?;
        }
        made.place = Some((place.name.clone(), state));

        // GitHub answers a secret's name in capitals.
        let holds = |variable: &str| {
            let held = |secret: &String| secret.eq_ignore_ascii_case(variable);
            holding.secrets.iter().any(held)
        };
        let expected: Vec<String> = at
            .map_or(&[][..], |at| at.sign_in)
            .iter()
            .map(|name| sign_in_variable(name))
            .collect();
        let others: Vec<&str> = holding
            .secrets
            .iter()
            .filter(|secret| !expected.iter().any(|e| e.eq_ignore_ascii_case(secret)))
            .map(String::as_str)
            .collect();
        if !others.is_empty() {
            made.not.push(refused(
                on_github(),
                format!(
                    "{} holds {}, and its secrets are the sign-in that the policy names alone: delete each other secret there once nothing reads it",
                    place.name,
                    others.join(", ")
                ),
            ));
        }
        let Some(at) = at else { return Ok(()) };
        self.sign_in(
            at,
            Runs::Github(place.name.clone()),
            &Puts {
                kept: place.address(),
                holds: &|name| holds(&sign_in_variable(name)),
                put: &|name, value| forge.put_secret(&place, &sign_in_variable(name), value),
                keep: &|address| forge.set_place_variable(&place, ADDRESS_VARIABLE, address),
            },
            made,
        )
    }

    /// The sign-in of `at` put where its deploy runs, and then its address.
    /// Where another address is kept there, or none, no sign-in counts as
    /// there: each is asked for again, and none is put until all are given,
    /// so an ask cancelled leaves what stands there as it was.
    fn sign_in(
        &self,
        at: At<'_>,
        runs: Runs,
        puts: &Puts<'_>,
        made: &mut Installed,
    ) -> SeamResult<()> {
        let kept = puts.kept == Some(at.address);
        let lacks: Vec<&String> = at
            .sign_in
            .iter()
            .filter(|name| !kept || self.piped.is_some() || !(puts.holds)(name))
            .collect();
        let of = made.installation.clone();
        let there = made.sign_in.insert(SignIn {
            at: runs.clone(),
            of: at.sign_in.len(),
            kept,
            missing: lacks.iter().map(ToString::to_string).collect(),
        });
        if let Some(before) = puts.kept.filter(|_| !kept) {
            made.changed = Some(Changed {
                before: before.to_string(),
                now: at.address.to_string(),
                kept: false,
            });
        }
        let made_now = match lacks.is_empty() {
            true => None,
            false => self.made_sign_in(&of, at.address, &runs),
        };
        let mut given = Vec::new();
        let ready = self.piped.as_ref().or(made_now.as_ref());
        if ready.is_none() && !lacks.is_empty() {
            self.say_why_no_sign_in(at.address);
        }
        for name in &lacks {
            if let Some(ready) = ready {
                given.extend(ready.get(*name).map(|value| (*name, value.clone())));
                continue;
            }
            let asked = ("sign-in", at.address.to_string(), name.to_string());
            let answer = self.given(asked, |prompt| ask_sign_in(prompt, name, at.address))?;
            given.extend(answer.map(|value| (*name, value)));
        }
        if !kept && given.len() < lacks.len() {
            return Ok(());
        }
        let mut put = || -> SeamResult<()> {
            for (name, value) in &given {
                (puts.put)(name, value)?;
                if kept {
                    there.missing.retain(|lacks| lacks != *name);
                }
            }
            match kept {
                true => Ok(()),
                false => (puts.keep)(at.address),
            }
        };
        let put = put();
        if made_now.is_some() {
            self.put_sign_in(&of, at.address, &runs, put.as_ref().err());
        }
        put?;
        if kept {
            return Ok(());
        }
        there.missing.clear();
        there.kept = true;
        if let Some(changed) = &mut made.changed {
            changed.kept = true;
        }
        Ok(())
    }

    /// The repository's `TIMBER_DRIVE` set to `drive` where it holds none;
    /// refused naming both where it names another.
    fn name_drive(&self, drive: &DriveId) -> SeamResult<DriveVariable> {
        if is_local(drive) {
            return Ok(DriveVariable::NotNamed);
        }
        let forge = self.systems.forge.clone()?;
        match forge.variable(DRIVE_VARIABLE)? {
            None => {
                forge.make_variable(DRIVE_VARIABLE, drive.as_str())?;
                Ok(DriveVariable::Made)
            }
            Some(held) if held == drive.as_str() => Ok(DriveVariable::There),
            Some(held) => Err(refused(
                on_github(),
                format!(
                    "the repository's {DRIVE_VARIABLE} names the drive {held}, and this setup's drive is {}: name the repository's with --drive {held}, or change the variable",
                    drive.as_str()
                ),
            )),
        }
    }
}

/// Whether a job of GitHub Actions runs `installation`'s deploy.
fn in_a_job(installation: &SetupInstallation) -> bool {
    workflow::github::runs(installation.applied_by.as_ref())
}

/// `places` as those that stay, and each marked one that no installation of
/// `installations` needs.
fn split(places: Vec<Place>, installations: &[SetupInstallation]) -> (Vec<Place>, Vec<Place>) {
    let needed: Vec<(String, String)> = installations
        .iter()
        .filter(|i| in_a_job(i))
        .map(|i| (mark(&i.component, &i.name), i.joined.clone()))
        .collect();
    let gone = unneeded(&places, &needed).into_iter();
    let gone: Vec<String> = gone.map(|place| place.name.clone()).collect();
    places
        .into_iter()
        .partition(|place| !gone.contains(&place.name))
}

/// What a person agrees to made and removed, then each installation of
/// `asked` set up over `systems`, then the repository's drive named.
/// `on_github` is whether the repository is GitHub's, whose
/// places are read for one to remove though no installation runs there.
fn set_up(
    systems: &Systems<'_>,
    asked: &SetupInstallations,
    drive: &DriveId,
    on_github: bool,
) -> SetUp {
    let runs_there = asked.installations.iter().any(in_a_job);
    let left = systems.makes.maker.close_left();
    let mut places = Ok(Vec::new());
    let mut unneeded = Vec::new();
    let mut unlooked = None;
    if runs_there || on_github {
        let read = systems.forge.clone().and_then(|forge| forge.places());
        places = read.map(|read| {
            let (stay, gone) = split(read, &asked.installations);
            unneeded = gone;
            stay
        });
        if !runs_there {
            unlooked = places.as_ref().err().cloned();
        }
    }
    let unread = places.as_ref().err().cloned().filter(|_| runs_there);
    let setup = Setup::new(systems, asked.secrets.as_ref(), places);
    setup.not_closed(left);
    let cut_off = setup.cut_off();
    let removed = setup.make(&asked.installations, unneeded);
    let mut installations: Vec<Installed> = asked
        .installations
        .iter()
        .map(|installation| setup.install(installation))
        .collect();
    setup.say_left_sign_ins();
    for made in &mut installations {
        made.not.extend(setup.beside(&made.installation));
    }
    setup.close();
    setup.forget_what_is_told();
    let tried = |place: &&Place| removed.iter().any(|it| it.name == place.name);
    let standing = setup.standing.borrow();
    let standing = standing.iter().filter(|place| !tried(place));
    let standing = standing.map(standing_words).collect();
    SetUp {
        branch: asked.branch.clone(),
        revision: asked.revision.clone(),
        drive: drive.as_str().to_string(),
        installations,
        removed: unread.map_or(Ok(removed), Err),
        standing,
        unlooked,
        drive_variable: runs_there.then(|| setup.name_drive(drive)),
        made: setup.making.made.take(),
        cut_off,
        unclosed: setup.making.unclosed.take(),
    }
}

/// The sign-in that `input`, timber's standard input, holds put where the
/// deploy of the one installation `of` runs, and the address of its place
/// with it, and nothing else set up. Refused, with nothing of what `input`
/// held, where that is no sign-in of the policy's names.
fn put_piped(
    systems: &Systems<'_>,
    asked: &SetupInstallations,
    drive: &DriveId,
    of: &str,
    input: &mut dyn io::Read,
) -> SeamResult<SetUp> {
    let no = |said: String| Err(refused(Source::new(Seam::Host, "standard input"), said));
    if in_terminal() {
        return no(format!(
            "it is a terminal: pipe the sign-in to timber init --sign-in-stdin {of}"
        ));
    }
    let marks = |it: &SetupInstallation| mark(&it.component, &it.name);
    let Some(installation) = asked.installations.iter().find(|it| marks(it) == of) else {
        let declared: Vec<String> = asked.installations.iter().map(marks).collect();
        let declared = match declared.as_slice() {
            [] => "none".to_string(),
            declared => declared.join(", "),
        };
        return Err(refused(
            the_policy(),
            format!("the policy declares no installation {of}: it declares {declared}"),
        ));
    };
    let names = asked.secrets.as_ref().map_or(&[][..], Secrets::sign_in);
    if names.is_empty() {
        return Err(refused(
            the_policy(),
            "its [secrets] names no sign_in, so no place needs one".into(),
        ));
    }
    if installation.credentials.clone()?.keys.is_empty() {
        return Err(refused(
            the_policy(),
            format!("{of} names no key, so it has no place to sign in to"),
        ));
    }
    let values = piped_lines(input, names)?;
    let places = match in_a_job(installation) {
        true => systems.forge.clone().and_then(|forge| forge.places()),
        false => Ok(Vec::new()),
    };
    let setup = Setup {
        piped: Some(values),
        ..Setup::new(systems, asked.secrets.as_ref(), places)
    };
    Ok(SetUp {
        branch: asked.branch.clone(),
        revision: asked.revision.clone(),
        drive: drive.as_str().to_string(),
        installations: vec![setup.install(installation)],
        removed: Ok(Vec::new()),
        standing: Vec::new(),
        unlooked: None,
        drive_variable: None,
        made: Vec::new(),
        cut_off: Vec::new(),
        unclosed: Vec::new(),
    })
}

/// The value of each of `names`, one line of `input` each, in their order.
fn piped_lines(input: &mut dyn io::Read, names: &[String]) -> SeamResult<BTreeMap<String, Hidden>> {
    let source = Source::new(Seam::Host, "standard input");
    let mut held = zeroize::Zeroizing::new(Vec::with_capacity(64 * 1024));
    input
        .read_to_end(&mut held)
        .map_err(|e| SeamError::unreadable(&source, "the sign-in", Some(e.to_string())))?;
    let whole = held.strip_suffix(b"\n").unwrap_or(&held);
    let lines: Vec<&[u8]> = match whole {
        [] => Vec::new(),
        whole => whole.split(|byte| *byte == b'\n').collect(),
    };
    if lines.len() != names.len() {
        return Err(refused(
            source,
            format!(
                "one line is needed for each of {}, {} in all, and {} given",
                names.join(", "),
                names.len(),
                match lines.len() {
                    1 => "1 was".to_string(),
                    given => format!("{given} were"),
                }
            ),
        ));
    }
    let mut values = BTreeMap::new();
    for (name, line) in names.iter().zip(lines) {
        let line = line.trim_ascii();
        if line.is_empty() {
            return Err(refused(source, format!("the line of {name} is empty")));
        }
        values.insert(name.clone(), Hidden::new(line.to_vec()));
    }
    Ok(values)
}

/// `timber init` over `binding` in the repository at `at`: exit 0 where
/// nothing is missing at its end, and otherwise the worst of its parts,
/// unreadable over refused, a key or a sign-in missing among them, over absent.
pub fn run(args: &SetupArgs, binding: &SeamResult<Binding>, at: &Path, out: &mut dyn Write) -> i32 {
    let done = ask(args, binding, at);
    let _ = if args.json {
        render::document(out, &document(&done))
    } else {
        text(out, &done)
    };
    code(&done)
}

fn ask(args: &SetupArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<SetUp> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let branch = Branch::new(&args.branch);
    let asked = setup(
        &binding.seams,
        &history,
        &SetupAsk {
            branch: branch.clone(),
        },
    )?;
    let remote = remote(&history, &branch)?;
    let on_github = remote.as_deref().is_some_and(is_on_github);
    let repository = remote
        .as_deref()
        .and_then(RepositoryName::from_remote)
        .ok_or_else(|| {
            refused(
                Source::history("local"),
                format!("the address of {branch}'s remote names no owner and name of the repository, by which its installations' sign-ins are kept"),
            )
        });
    let github = repository.as_ref().map(GitHub::of);
    let host = repository.clone().and_then(this_host);
    let ships = shipped()?;
    let targets = targets(binding, &asked, &ships)?;
    let maker = Programs::new(at, ships.clone(), state_folder().as_deref());
    let named = repository.as_ref().ok().map(ToString::to_string);
    let computer = this_computer();
    let systems = Systems {
        keys: &SecretSpec,
        forge: github
            .as_ref()
            .map(|github| github as &dyn Forge)
            .map_err(|not| (*not).clone()),
        local: host
            .as_ref()
            .map(|host| host as &dyn Local)
            .map_err(SeamError::clone),
        prompt: args.asks().then_some(&Terminal as &dyn Prompt),
        makes: Makes {
            maker: &maker,
            shipped: &ships,
            targets: &targets,
            repository: named.as_deref(),
            computer: computer
                .as_ref()
                .map_or("this computer", |name| name.as_str()),
        },
    };
    match &args.sign_in_stdin {
        Some(of) => put_piped(&systems, &asked, &binding.drive, of, &mut io::stdin()),
        None => Ok(set_up(&systems, &asked, &binding.drive, on_github)),
    }
}

/// What each installation of `asked` deploys by: the repository's definition
/// over the host's, over timber's own, as an apply picks one. A definition
/// that does not read is left out, since the installation's own answer says
/// why.
fn targets(
    binding: &Binding,
    asked: &SetupInstallations,
    ships: &[Definition],
) -> SeamResult<Targets> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let config = std::env::var_os("XDG_CONFIG_HOME");
    let host = match bindings::path(config.as_deref(), home.as_deref()) {
        Some(file) => bindings::read(&file, home.as_deref())?.adapters,
        None => Vec::new(),
    };
    let mut targets = Targets::new();
    for declared in binding.seams.policy.installations(&asked.revision)? {
        let Some(table) = declared.target else {
            continue;
        };
        let adapter = table.profile.as_str().to_string();
        let named =
            |definitions: &[Definition]| definitions.iter().find(|it| it.name == adapter).cloned();
        let (by, definition) = match &table.definition {
            Some(written) => {
                let written = serde_json::from_value::<toml::Table>(written.clone()).ok();
                let read = |it| definition::read(&it, &adapter, REPOSITORY).ok();
                (By::Repository, written.and_then(read))
            }
            None => match named(&host) {
                Some(definition) => (By::Host, Some(definition)),
                None => (By::Timber, named(ships)),
            },
        };
        let component = declared.channel.component_name();
        let of = mark(&component, &declared.name);
        let installation = Installation {
            name: declared.name,
            channel: declared.channel,
            waits: declared.waits,
            settings: table.settings,
        };
        let source = Source::new(Seam::Target, adapter.as_str());
        let read = definition
            .as_ref()
            .map(|it| Table::read(it, &installation, &source));
        let credentials = read.and_then(Result::ok).map(|table| table.credentials);
        let variables = credentials.into_iter().flatten();
        targets.insert(
            of,
            Target {
                adapter,
                by,
                definition,
                variables: variables.map(|(variable, key)| (key, variable)).collect(),
            },
        );
    }
    Ok(targets)
}

/// The address of the remote that `branch` lands in, as git's
/// configuration writes it, by which a publish names its repository too.
fn remote(history: &History, branch: &Branch) -> SeamResult<Option<String>> {
    match history.remote(branch)? {
        Some(remote) => history.remote_url(&remote),
        None => Ok(None),
    }
}

/// Whether the remote at `url` is on github.com.
fn is_on_github(url: &str) -> bool {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = rest.split(['/', ':']).next().unwrap_or_default();
    let host = host.rsplit('@').next().unwrap_or_default();
    host.eq_ignore_ascii_case("github.com")
}

/// timber's state folder, by `XDG_STATE_HOME` and `HOME`; none where neither
/// places one.
fn state_folder() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from);
    crate::commands::serve::host::state(
        std::env::var_os("XDG_STATE_HOME").as_deref(),
        home.as_deref(),
    )
}

/// The host this process runs on, for the installations of `repository`,
/// by its `XDG_STATE_HOME` and `HOME`; absent naming them where neither
/// places a folder.
fn this_host(repository: RepositoryName) -> SeamResult<ThisHost> {
    state_folder()
        .map(|state| ThisHost::of(Box::new(OwnStore), state, repository))
        .ok_or_else(|| {
            SeamError::absent(
                &Source::new(Seam::Host, "this host"),
                "state folder: neither XDG_STATE_HOME nor HOME is set",
            )
        })
}

/// The exit code of `done`: the worst of its parts.
fn code(done: &SeamResult<SetUp>) -> i32 {
    let made = match done {
        Ok(made) => made,
        Err(not) => return render::code(not),
    };
    let installed = made.installations.iter().flat_map(|i| {
        let lacks_a_key = i.missing.as_ref().is_some_and(|m| !m.is_empty());
        let lacks_a_sign_in = i.sign_in.as_ref().is_some_and(|s| !s.missing.is_empty());
        i.not
            .iter()
            .map(render::code)
            .chain((lacks_a_key || lacks_a_sign_in).then_some(render::REFUSED))
    });
    let removed = match &made.removed {
        Ok(removed) => removed.iter().map(|r| render::exit(&r.answer)).collect(),
        Err(not) => vec![render::code(not)],
    };
    let drive = made.drive_variable.as_ref().map(render::exit);
    let unclosed = made.unclosed.iter().map(render::code);
    render::worst(installed.chain(removed).chain(drive).chain(unclosed))
}

/// Where `applied_by` has a deploy run, as a person reads it.
fn runs(applied_by: Option<&AppliedBy>) -> String {
    match applied_by {
        Some(AppliedBy::Ci(service)) => format!("runs in {service}"),
        Some(AppliedBy::Kind(kind)) => format!("is run by the kind {kind}"),
        Some(AppliedBy::Schedule(schedule)) => format!("is run by the schedule {schedule}"),
        Some(AppliedBy::Preview(program)) => format!("is run as a preview by {program}"),
        None => "names nothing that runs it".to_string(),
    }
}

/// Where a deploy runs, as a person reads it.
fn runs_words(runs: &Runs) -> String {
    match runs {
        Runs::Github(name) => format!("the GitHub environment {name}"), // boom: allow environment
        Runs::Host => "this host's weir store".to_string(),
    }
}

/// One installation on one line: where its deploy runs, how many of its
/// keys its place holds, and where its sign-in is.
fn installed_words(made: &Installed) -> String {
    let of = made.keys.as_ref().map(Vec::len);
    let word = if of == Some(1) { "key" } else { "keys" };
    let keys = match (of, &made.missing) {
        (None, _) => "which keys it needs was not read".to_string(),
        (Some(0), _) => "its target names no key".to_string(),
        (Some(of), Some(missing)) => {
            format!("its place holds {} of {of} {word}", of - missing.len())
        }
        (Some(of), None) => format!("which of its {of} {word} its place holds was not read"),
    };
    let sign_in = match (&made.sign_in, &made.place) {
        (Some(sign_in), _) => {
            let at = runs_words(&sign_in.at);
            if sign_in.of == 0 {
                let is = if sign_in.kept { "is" } else { "is not" };
                format!(", it needs no sign-in, and its address {is} in {at}")
            } else if sign_in.missing.is_empty() {
                format!(", and its sign-in is in {at}")
            } else {
                format!(", and its sign-in is not all in {at}")
            }
        }
        (None, Some((name, state))) => {
            let state = match state {
                State::There => "is there",
                State::Made => "is made",
            };
            format!(", and {} {state}", runs_words(&Runs::Github(name.clone())))
        }
        (None, None) => String::new(),
    };
    format!(
        "{} {}: {keys}{sign_in}",
        made.installation,
        runs(made.applied_by.as_ref())
    )
}

/// What the setup did, as a person reads it: a line for each
/// installation; then each key and each sign-in missing, each thing made, each address that
/// changed, each answer that was not one with its source's words, each
/// place removed, and the repository's drive.
fn text(out: &mut dyn Write, done: &SeamResult<SetUp>) -> io::Result<()> {
    let made = match done {
        Ok(made) => made,
        Err(not) => return render::not(out, "", not),
    };
    writeln!(
        out,
        "from the policy at {}'s landed head, {}",
        made.branch, made.revision
    )?;
    if made.installations.is_empty() {
        writeln!(out, "the policy declares no installation")?;
    }
    for installed in &made.installations {
        writeln!(out, "{}", installed_words(installed))?;
    }
    for installed in &made.installations {
        let of = &installed.installation;
        for key in installed.missing.iter().flatten() {
            match installed.needs.iter().find(|need| need.key == *key) {
                Some(need) => writeln!(out, "{key} for {of} is missing: {}", need.words())?,
                None => writeln!(out, "{key} for {of} is missing")?,
            }
        }
        for name in installed.sign_in.iter().flat_map(|s| &s.missing) {
            writeln!(out, "the sign-in {name} for {of} is missing")?;
        }
    }
    for made in &made.made {
        writeln!(out, "{}", made.line())?;
    }
    for installed in &made.installations {
        let Some(Changed { before, now, kept }) = &installed.changed else {
            continue;
        };
        let of = &installed.installation;
        if *kept {
            writeln!(
                out,
                "the address kept for {of} is now {now}, and was {before}"
            )?;
        } else {
            writeln!(
                out,
                "the address kept for {of} is still {before}, and the policy gives {now}"
            )?;
        }
    }
    for installed in &made.installations {
        for not in &installed.not {
            writeln!(out, "{}:", installed.installation)?;
            render::not(out, "  ", not)?;
        }
    }
    match &made.removed {
        Ok(removed) => {
            for Removed { name, mark, answer } in removed {
                let place = runs_words(&Runs::Github(name.clone()));
                match answer {
                    Ok(()) => writeln!(
                        out,
                        "{place}, made for {mark}, is removed: no installation needs it"
                    )?,
                    Err(not) => {
                        writeln!(out, "{place}, which no installation needs, is not removed:")?;
                        render::not(out, "  ", not)?;
                    }
                }
            }
        }
        Err(not) => render::not(out, "", not)?,
    }
    for words in &made.standing {
        writeln!(out, "{words}")?;
    }
    if let Some(not) = &made.unlooked {
        writeln!(out, "{}", unlooked_words(not))?;
    }
    for words in &made.cut_off {
        writeln!(out, "{words}")?;
    }
    for not in &made.unclosed {
        render::not(out, "", not)?;
    }
    match &made.drive_variable {
        None => Ok(()),
        Some(Ok(DriveVariable::NotNamed)) => writeln!(
            out,
            "no drive is named, so the repository's {DRIVE_VARIABLE} is as it was: name one with --drive"
        ),
        Some(Ok(DriveVariable::There)) => {
            writeln!(out, "the repository's {DRIVE_VARIABLE} is {}", made.drive)
        }
        Some(Ok(DriveVariable::Made)) => writeln!(
            out,
            "the repository's {DRIVE_VARIABLE} is set to {}",
            made.drive
        ),
        Some(Err(not)) => render::not(out, "", not),
    }
}

/// The place on GitHub `place` and the installation that it was made for, as a
/// person is shown them.
fn made_for(place: &Place) -> String {
    let name = runs_words(&Runs::Github(as_shown(&place.name)));
    let mark = as_shown(place.mark().unwrap_or_default());
    format!("{name}, made for {mark}")
}

/// That `place`, which no installation needs, was left.
fn standing_words(place: &Place) -> String {
    format!(
        "{}, stands, and no installation needs it: timber init removes it once a person agrees at a terminal",
        made_for(place)
    )
}

/// That GitHub was not read, and why, on one line.
fn unlooked_words(not: &SeamError) -> String {
    let not = crate::profiles::sent::one_line(&not.to_string());
    format!("GitHub was not read for a place to remove, which no installation needs: {not}")
}

/// `nots` in the core's one form of an answer that is not one.
fn nots(nots: &[SeamError]) -> Vec<Value> {
    nots.iter()
        .map(|not| answer_json::<()>(&Err(not.clone())))
        .collect()
}

/// What the setup did as one JSON document, in the core's one form, its
/// value holding no value of a key or a sign-in.
fn document(done: &SeamResult<SetUp>) -> Value {
    let made = match done {
        Ok(made) => made,
        Err(not) => return answer_json::<()>(&Err(not.clone())),
    };
    let installations: Vec<Value> = made
        .installations
        .iter()
        .map(|i| {
            json!({
                "installation": i.installation,
                "runs": i.applied_by,
                "address": i.address,
                "keys": i.keys,
                "missing": i.missing,
                "needs": i.needs,
                "sign_in": i.sign_in,
                "changed": i.changed,
                "not": nots(&i.not),
            })
        })
        .collect();
    let (removed, unread) = match &made.removed {
        Ok(removed) => (removed.as_slice(), None),
        Err(not) => (&[][..], Some(not.clone())),
    };
    let mut not: Vec<SeamError> = unread.into_iter().collect();
    not.extend(
        removed
            .iter()
            .filter_map(|r| r.answer.as_ref().err().cloned()),
    );
    let drive_variable = match &made.drive_variable {
        None => Value::Null,
        Some(Ok(DriveVariable::NotNamed)) => json!("not_named"),
        Some(Ok(DriveVariable::There)) => json!("there"),
        Some(Ok(DriveVariable::Made)) => json!("made"),
        Some(Err(_)) => json!("not"),
    };
    if let Some(Err(why)) = &made.drive_variable {
        not.push(why.clone());
    }
    not.extend(made.unclosed.iter().cloned());
    let warnings: Vec<String> = {
        let unlooked = made.unlooked.iter().map(unlooked_words);
        let standing = made.standing.iter().cloned();
        let cut_off = made.cut_off.iter().cloned();
        standing.chain(unlooked).chain(cut_off).collect()
    };
    let removed: Vec<Value> = removed
        .iter()
        .filter(|r| r.answer.is_ok())
        .map(|r| json!({ "name": r.name, "installation": r.mark }))
        .collect();
    answer_json(&Ok(json!({
        "branch": made.branch,
        "revision": made.revision,
        "drive": made.drive,
        "installations": installations,
        "made": made.made,
        "removed": removed,
        "drive_variable": drive_variable,
        "warnings": warnings,
        "not": nots(&not),
    })))
}
