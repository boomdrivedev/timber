//! `timber init`: each installation of the policy at the branch's landed
//! head set up, doing for each only what is missing
//! (timbers-setup-makes-each-installations-github-environment): <!-- boom: allow environment -->
//! its vault, the keys the vault lacks, an account that reads that vault
//! alone, and the account's token where its deploy runs, a place on GitHub
//! or weir's store on this host. The core says what each installation
//! needs, the profiles of [`crate::profiles::setup`] reach each system,
//! and this module orders the work over them and renders it.
//!
//! The order of one installation is: its names are checked; its place is
//! read and nothing is written, so one that is not timber's refuses here;
//! its vault is found or made; its missing keys are asked for; its place is
//! made ready; and last, where its token does not count as there, the
//! account is made, the token put and then the vault's address. The
//! account comes last since its token is shown once and no command deletes
//! it, and the address follows the token, so an address never stands
//! beside a token of another vault. A run cut short is finished by the
//! next. Each installation's failure is its own, and the setup goes on.
//!
//! No output holds a key's value or a token (timber-keeps-no-credential,
//! no-tool-repeats-a-secret-or-a-private-name).

#[cfg(test)]
mod answer;
#[cfg(test)]
mod fakes;
#[cfg(test)]
mod order;
#[cfg(test)]
mod repository;

use std::cell::OnceCell;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::Args;
use serde::Serialize;
use serde_json::{json, Value};
use timber_core::{answer_json, setup, History, SetupAsk, SetupInstallation, SetupInstallations};
use timber_seams::{
    AppliedBy, Branch, CredentialName, InstallationName, RepositoryName, Revision, Seam, SeamError,
    SeamResult, Source, Why,
};
use weir_resident::store::DriveId;

use crate::profiles::drive_store::drive::open::is_local;
use crate::profiles::run::in_terminal;
use crate::profiles::setup::github::{own, unneeded, GitHub};
use crate::profiles::setup::host::{file, OwnStore, ThisHost};
use crate::profiles::setup::one_password::OnePassword;
use crate::profiles::setup::secretspec::{ask_key, Prompt, SecretSpec, Terminal};
use crate::profiles::setup::{
    check_key, item_title, mark, Forge, Hidden, Holding, Keys, Local, Place, VaultId, VaultName,
    Vaults, ADDRESS_VARIABLE, DRIVE_VARIABLE, MARK_VARIABLE, TOKEN_VARIABLE,
};
use crate::{render, Binding};

#[derive(Debug, Args)]
pub struct SetupArgs {
    /// The branch whose landed head holds the policy.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// The drive the repository's workflow names, set as its variable
    /// TIMBER_DRIVE where it holds none; by default the drive
    /// `TIMBER_DRIVE` names here, else `local`.
    #[arg(long)]
    pub drive: Option<String>,
    /// Ask nothing, and print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

/// The systems the setup reaches, each through its trait. GitHub and the
/// host are why not where the repository has no name or the host no
/// folder, which is the answer of an installation that needs them; the
/// prompt is none where no person is there to answer.
struct Systems<'a> {
    vaults: &'a dyn Vaults,
    keys: &'a dyn Keys,
    forge: SeamResult<&'a dyn Forge>,
    local: SeamResult<&'a dyn Local>,
    prompt: Option<&'a dyn Prompt>,
}

/// Whether a thing was there or this run made it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum State {
    There,
    Made,
}

/// An installation's vault: its name, and whether it was there or made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Vault {
    name: String,
    state: State,
}

/// Where an installation's deploy reads its vault's token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Reads {
    /// The place of this name on GitHub.
    Github(String),
    /// This host's weir store.
    Host,
}

/// An installation's token: its place, and whether it was there or put.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Token {
    place: Reads,
    state: State,
}

/// A service account this run made that no complete place reads by: its
/// name, and whether its token was put before the run failed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Stranded {
    account: String,
    token_put: bool,
}

/// One installation as the setup left it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Installed {
    /// `<component>/<installation>`, or its name where it is of none.
    installation: String,
    applied_by: Option<AppliedBy>,
    /// Its vault; none where it needs none, or none was reached.
    vault: Option<Vault>,
    /// The keys its target names; none where its target did not answer.
    keys: Option<Vec<CredentialName>>,
    /// The keys its vault lacks; none where the vault was not read.
    missing: Option<Vec<CredentialName>>,
    /// Its place on GitHub, ready; none where it has none or it was not
    /// reached.
    place: Option<(String, State)>,
    token: Option<Token>,
    stranded: Option<Stranded>,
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
    /// Each place removed; why not where GitHub's places could not be read.
    removed: SeamResult<Vec<Removed>>,
    /// None where no installation runs in GitHub Actions.
    drive_variable: Option<SeamResult<DriveVariable>>,
}

fn refused(source: Source, said: String) -> SeamError {
    SeamError::refused(&source, Why::Said, Some(said))
}

/// The place of one installation as the setup read it, before anything is
/// written.
enum Read<'p> {
    GitHub {
        forge: &'p dyn Forge,
        branch: &'p str,
        place: Option<(&'p Place, Holding)>,
    },
    Host {
        local: &'p dyn Local,
        /// What its accounts' names end in.
        host: String,
        holds_token: bool,
        names_vault: bool,
    },
    /// Another CI service, whose place for a token is its person's.
    Other(&'p str),
    /// An installation with no key that GitHub Actions does not run.
    Nothing,
}

/// The setup of one repository's installations.
struct Setup<'a> {
    systems: &'a Systems<'a>,
    repository: &'a SeamResult<RepositoryName>,
    /// GitHub's places and its default branch, each read once, when first
    /// needed.
    places: OnceCell<SeamResult<Vec<Place>>>,
    branch: OnceCell<SeamResult<String>>,
}

impl Setup<'_> {
    fn places(&self) -> SeamResult<&[Place]> {
        let forge = self.systems.forge.clone()?;
        let read = self.places.get_or_init(|| forge.places());
        read.as_deref().map_err(SeamError::clone)
    }

    fn default_branch(&self) -> SeamResult<&str> {
        let forge = self.systems.forge.clone()?;
        let read = self.branch.get_or_init(|| forge.default_branch());
        read.as_deref().map_err(SeamError::clone)
    }

    /// `installation` set up, its answer whatever came of it.
    fn install(&self, installation: &SetupInstallation) -> Installed {
        let mut made = Installed {
            installation: mark(installation.component.as_ref(), &installation.name),
            applied_by: installation.applied_by.clone(),
            vault: None,
            keys: None,
            missing: None,
            place: None,
            token: None,
            stranded: None,
            not: Vec::new(),
        };
        if let Err(not) = self.steps(installation, &mut made) {
            made.not.push(not);
        }
        made
    }

    /// The steps of one installation in their order, `made` keeping what
    /// each did; the first answer that stops it.
    fn steps(&self, installation: &SetupInstallation, made: &mut Installed) -> SeamResult<()> {
        let keys = installation.credentials.clone()?.keys;
        made.keys = Some(keys.clone());
        let vault = match keys.as_slice() {
            [] => None,
            keys => {
                keys.iter().try_for_each(check_key)?;
                Some(VaultName::of(
                    self.repository.as_ref().map_err(SeamError::clone)?,
                    installation.component.as_ref(),
                    &installation.name,
                )?)
            }
        };
        let read = self.read_place(installation, vault.as_ref())?;
        let vault = match vault {
            Some(vault) => {
                let id = self.fill(&vault, &keys, made)?;
                Some((vault, id))
            }
            None => None,
        };
        match read {
            Read::GitHub {
                forge,
                branch,
                place,
            } => self.on_github(forge, branch, place, &installation.name, vault, made),
            Read::Host {
                local,
                host,
                holds_token,
                names_vault,
            } => match vault {
                Some(vault) => self.on_host(local, &host, holds_token, names_vault, vault, made),
                None => Ok(()),
            },
            Read::Other(service) => {
                if vault.is_some() {
                    return Err(refused(
                        Source::new(Seam::Policy, "setup"),
                        format!(
                            "{} runs in {service}, where timber knows no place for its vault's token: make an account that reads the vault alone, and put its token there yourself",
                            made.installation
                        ),
                    ));
                }
                Ok(())
            }
            Read::Nothing => Ok(()),
        }
    }

    /// The place of `installation`'s deploy, read and never written.
    fn read_place<'p>(
        &'p self,
        installation: &'p SetupInstallation,
        vault: Option<&VaultName>,
    ) -> SeamResult<Read<'p>> {
        if installation.in_github_actions() {
            let forge = self.systems.forge.clone()?;
            let place = match own(self.places()?, &installation.name)? {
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
        let Some(vault) = vault else {
            return Ok(Read::Nothing);
        };
        let local = self.systems.local.clone()?;
        Ok(Read::Host {
            local,
            host: local.name()?,
            holds_token: local.holds_token(vault)?,
            names_vault: local.names_vault(vault)?,
        })
    }

    /// `vault` found or made, each item it holds with no value named to be
    /// deleted, and each other key it lacks asked for where a person is
    /// there to answer.
    fn fill(
        &self,
        vault: &VaultName,
        named: &[CredentialName],
        made: &mut Installed,
    ) -> SeamResult<VaultId> {
        let Systems {
            vaults,
            keys,
            prompt,
            ..
        } = self.systems;
        let (id, state) = match vaults.find(vault)? {
            Some(id) => (id, State::There),
            None => (vaults.make(vault)?, State::Made),
        };
        made.vault = Some(Vault {
            name: vault.to_string(),
            state,
        });
        let address = vault.operator_address();
        let of = &made.installation;
        let missing = keys.missing(&address, of, named)?;
        made.missing = Some(missing.clone());
        for key in missing {
            // Over an item with no value, SecretSpec hands `op` the new
            // value in an argument, which any process of the host reads.
            let title = item_title(&key);
            if vaults.holds_item(&id, &title)? {
                made.not.push(refused(
                    Source::new(Seam::Host, "1Password"),
                    format!(
                        "the vault {vault} holds the item {title} with no value, over which {key} cannot be stored without an argument that holds it: delete the item, and run timber init again"
                    ),
                ));
                continue;
            }
            let Some(prompt) = prompt else {
                continue;
            };
            let Some(value) = ask_key(*prompt, &key, of)? else {
                continue;
            };
            keys.store(&address, of, &key, &value)?;
            if let Some(missing) = &mut made.missing {
                missing.retain(|lacks| *lacks != key);
            }
        }
        Ok(id)
    }

    /// The installation `name`'s place on GitHub made ready, marked and
    /// admitting `branch` alone, and `vault`'s token and address put in it
    /// where they do not both stand there.
    fn on_github(
        &self,
        forge: &dyn Forge,
        branch: &str,
        place: Option<(&Place, Holding)>,
        name: &InstallationName,
        vault: Option<(VaultName, VaultId)>,
        made: &mut Installed,
    ) -> SeamResult<()> {
        let (place, holding, state) = match place {
            Some((place, holding)) => (place.clone(), holding, State::There),
            None => (forge.make(name.as_str())?, Holding::default(), State::Made),
        };
        if place.mark() != Some(made.installation.as_str()) {
            forge.set_place_variable(&place, MARK_VARIABLE, &made.installation)?;
        }
        let admits_the_branch_alone = place.rule.by_pattern
            && matches!(holding.patterns.as_slice(), [one] if !one.of_tags && one.name == branch);
        if !admits_the_branch_alone {
            forge.admit_only(&place, &holding, branch)?;
        }
        made.place = Some((place.name.clone(), state));

        let others: Vec<&str> = holding
            .secrets
            .iter()
            .map(String::as_str)
            .filter(|secret| vault.is_none() || *secret != TOKEN_VARIABLE)
            .collect();
        if !others.is_empty() {
            made.not.push(refused(
                Source::new(Seam::Host, "GitHub"),
                format!(
                    "{} holds {}, and its one secret is its vault's token: delete each other secret there once nothing reads it",
                    place.name,
                    others.join(", ")
                ),
            ));
        }
        let Some((vault, id)) = vault else {
            return Ok(());
        };
        let address = vault.deploy_address();
        let there = place.address() == Some(address.as_str())
            && holding.secrets.iter().any(|s| s == TOKEN_VARIABLE);
        let state = if there {
            State::There
        } else {
            self.put(
                &id,
                vault.account("github"),
                made,
                |token| forge.put_secret(&place, TOKEN_VARIABLE, token),
                || match place.address() {
                    Some(held) if held == address => Ok(()),
                    _ => forge.set_place_variable(&place, ADDRESS_VARIABLE, &address),
                },
            )?;
            State::Made
        };
        made.token = Some(Token {
            place: Reads::Github(place.name),
            state,
        });
        Ok(())
    }

    /// `vault`'s token kept in this host's weir store and its entry
    /// written in SecretSpec's file, where they do not both stand there.
    fn on_host(
        &self,
        local: &dyn Local,
        host: &str,
        holds_token: bool,
        names_vault: bool,
        (vault, id): (VaultName, VaultId),
        made: &mut Installed,
    ) -> SeamResult<()> {
        if !names_vault {
            local.can_name_vault(&vault)?;
        }
        let state = if holds_token && names_vault {
            State::There
        } else {
            self.put(
                &id,
                vault.account(host),
                made,
                |token| local.keep_token(&vault, token),
                || match names_vault {
                    true => Ok(()),
                    false => local.name_vault(&vault),
                },
            )?;
            State::Made
        };
        made.token = Some(Token {
            place: Reads::Host,
            state,
        });
        Ok(())
    }

    /// A new account, `account`, that reads `vault` alone, its token put
    /// by `token` and then the vault's address by `address`. Where either
    /// fails, `made` names the account, which a person deletes.
    fn put(
        &self,
        vault: &VaultId,
        account: String,
        made: &mut Installed,
        token: impl FnOnce(&Hidden) -> SeamResult<()>,
        address: impl FnOnce() -> SeamResult<()>,
    ) -> SeamResult<()> {
        let hidden = self.systems.vaults.make_reader(vault, &account)?;
        let mut strand = |token_put| {
            made.stranded = Some(Stranded {
                account: account.clone(),
                token_put,
            })
        };
        token(&hidden).inspect_err(|_| strand(false))?;
        address().inspect_err(|_| strand(true))
    }

    /// Each marked place that no installation of `installations` needs
    /// removed; no vault is.
    fn remove(&self, installations: &[SetupInstallation]) -> SeamResult<Vec<Removed>> {
        let needed: Vec<(String, InstallationName)> = installations
            .iter()
            .filter(|i| i.in_github_actions())
            .map(|i| (mark(i.component.as_ref(), &i.name), i.name.clone()))
            .collect();
        let forge = self.systems.forge.clone()?;
        Ok(unneeded(self.places()?, &needed)
            .into_iter()
            .map(|place| Removed {
                name: place.name.clone(),
                mark: place.mark().unwrap_or_default().to_string(),
                answer: forge.remove(place),
            })
            .collect())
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
                Source::new(Seam::Host, "GitHub"),
                format!(
                    "the repository's {DRIVE_VARIABLE} names the drive {held}, and this setup's drive is {}: name the repository's with --drive {held}, or change the variable",
                    drive.as_str()
                ),
            )),
        }
    }
}

/// Every installation of `asked` set up over `systems`, then each marked
/// place that none needs removed, then the repository's drive named.
/// `on_github` is whether the repository is GitHub's, whose places are
/// read for one to remove though no installation runs there.
fn set_up(
    systems: &Systems<'_>,
    repository: &SeamResult<RepositoryName>,
    asked: &SetupInstallations,
    drive: &DriveId,
    on_github: bool,
) -> SetUp {
    let setup = Setup {
        systems,
        repository,
        places: OnceCell::new(),
        branch: OnceCell::new(),
    };
    let installations = asked
        .installations
        .iter()
        .map(|installation| setup.install(installation))
        .collect();
    let runs_there = asked
        .installations
        .iter()
        .any(SetupInstallation::in_github_actions);
    SetUp {
        branch: asked.branch.clone(),
        revision: asked.revision.clone(),
        drive: drive.as_str().to_string(),
        installations,
        removed: if runs_there || on_github {
            setup.remove(&asked.installations)
        } else {
            Ok(Vec::new())
        },
        drive_variable: runs_there.then(|| setup.name_drive(drive)),
    }
}

/// `timber init` over `binding` in the repository at `at`: exit 0 where
/// nothing is missing at its end, and otherwise the worst of its parts,
/// unreadable over refused, a key missing among them, over absent.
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
    if asked.installations.is_empty() && !on_github {
        return Ok(SetUp {
            branch,
            revision: asked.revision,
            drive: binding.drive.as_str().to_string(),
            installations: Vec::new(),
            removed: Ok(Vec::new()),
            drive_variable: None,
        });
    }
    let repository = remote
        .as_deref()
        .and_then(RepositoryName::from_remote)
        .ok_or_else(|| {
            SeamError::absent(
                &Source::history("local"),
                format!("owner and name of the repository in the address of {branch}'s remote"),
            )
        });
    let vaults = OnePassword::of(|name| std::env::var_os(name))?;
    let github = repository.as_ref().map(GitHub::of);
    let host = this_host();
    Ok(set_up(
        &Systems {
            vaults: &vaults,
            keys: &SecretSpec,
            forge: github
                .as_ref()
                .map(|github| github as &dyn Forge)
                .map_err(|not| (*not).clone()),
            local: host
                .as_ref()
                .map(|host| host as &dyn Local)
                .map_err(SeamError::clone),
            prompt: (!args.json && in_terminal()).then_some(&Terminal as &dyn Prompt),
        },
        &repository,
        &asked,
        &binding.drive,
        on_github,
    ))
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

/// The host this process runs on, by its `XDG_STATE_HOME`,
/// `XDG_CONFIG_HOME` and `HOME`; absent naming them where neither places a
/// folder.
fn this_host() -> SeamResult<ThisHost> {
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from);
    let state = crate::commands::serve::host::state(
        std::env::var_os("XDG_STATE_HOME").as_deref(),
        home.as_deref(),
    );
    let config = file(
        std::env::var_os("XDG_CONFIG_HOME").as_deref(),
        home.as_deref(),
    );
    match (state, config) {
        (Some(state), Some(config)) => Ok(ThisHost::of(Box::new(OwnStore), state, config)),
        _ => Err(SeamError::absent(
            &Source::new(Seam::Host, "this host"),
            "state or configuration folder: neither its XDG variable nor HOME is set",
        )),
    }
}

/// The exit code of `done`: the worst of its parts.
fn code(done: &SeamResult<SetUp>) -> i32 {
    let made = match done {
        Ok(made) => made,
        Err(not) => return render::code(not),
    };
    let installed = made.installations.iter().flat_map(|i| {
        let missing = i.missing.as_ref().is_some_and(|m| !m.is_empty());
        i.not
            .iter()
            .map(render::code)
            .chain(missing.then_some(render::REFUSED))
    });
    let removed = match &made.removed {
        Ok(removed) => removed.iter().map(|r| render::exit(&r.answer)).collect(),
        Err(not) => vec![render::code(not)],
    };
    let drive = made.drive_variable.as_ref().map(render::exit);
    render::worst(installed.chain(removed).chain(drive))
}

/// Where `applied_by` has a deploy run, as a person reads it.
fn runs(applied_by: Option<&AppliedBy>) -> String {
    match applied_by {
        Some(AppliedBy::Ci(service)) => format!("runs in {service}"),
        Some(AppliedBy::Kind(kind)) => format!("is run by the kind {kind}"),
        Some(AppliedBy::Schedule(schedule)) => format!("is run by the schedule {schedule}"),
        None => "names nothing that runs it".to_string(),
    }
}

/// A place of a token as a person reads it.
fn place_words(place: &Reads) -> String {
    match place {
        Reads::Github(name) => format!("the GitHub environment {name}"), // boom: allow environment
        Reads::Host => "this host's weir store".to_string(),
    }
}

/// One installation on one line: where its deploy runs, its vault, how
/// many of its keys the vault holds, and where its token is.
fn installed_words(made: &Installed) -> String {
    let keys = made.keys.as_deref();
    let no_key = keys.is_some_and(<[CredentialName]>::is_empty);
    let vault = match &made.vault {
        Some(vault) => {
            let state = match vault.state {
                State::There => "there",
                State::Made => "made",
            };
            let of = keys.map_or(0, <[CredentialName]>::len);
            let keys = if of == 1 { "key" } else { "keys" };
            let holds = match &made.missing {
                Some(missing) => format!("holds {} of {of} {keys}", of - missing.len()),
                None => format!("which of its {of} {keys} it holds was not read"),
            };
            format!("its vault {} is {state} and {holds}", vault.name)
        }
        None if no_key => "its target names no key, so it has no vault".to_string(),
        None => "no vault was reached".to_string(),
    };
    let token = match (&made.token, &made.place) {
        (Some(token), _) => {
            let state = match token.state {
                State::There => "is there, in",
                State::Made => "was put in",
            };
            format!(", its token {state} {}", place_words(&token.place))
        }
        (None, Some((name, state))) => {
            let state = match state {
                State::There => "is there",
                State::Made => "is made",
            };
            let place = place_words(&Reads::Github(name.clone()));
            if no_key {
                format!(", {place} {state}")
            } else {
                format!(", {place} {state} and holds no token of it")
            }
        }
        (None, None) if made.vault.is_some() => ", its token is in no place".to_string(),
        (None, None) => String::new(),
    };
    format!(
        "{} {}: {vault}{token}",
        made.installation,
        runs(made.applied_by.as_ref())
    )
}

fn stranded_words(stranded: &Stranded) -> String {
    let Stranded { account, token_put } = stranded;
    if *token_put {
        format!(
            "the token of the service account {account} was put without its vault's address, so the next run makes another: delete the account in 1Password"
        )
    } else {
        format!(
            "the token of the service account {account} is in no place: delete the account in 1Password"
        )
    }
}

/// What the setup did, as a person reads it: a line for each
/// installation; then each key missing, each answer that was not one with
/// its source's words, each place removed, and the repository's drive.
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
        for key in installed.missing.iter().flatten() {
            writeln!(out, "{key} for {} is missing", installed.installation)?;
        }
    }
    for installed in &made.installations {
        for not in &installed.not {
            writeln!(out, "{}:", installed.installation)?;
            render::not(out, "  ", not)?;
        }
        if let Some(stranded) = &installed.stranded {
            writeln!(out, "  {}", stranded_words(stranded))?;
        }
    }
    match &made.removed {
        Ok(removed) => {
            for Removed { name, mark, answer } in removed {
                let place = place_words(&Reads::Github(name.clone()));
                match answer {
                    Ok(()) => writeln!(
                        out,
                        "{place} is removed: no installation {mark} runs in GitHub Actions"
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

/// `nots` in the core's one form of an answer that is not one.
fn nots(nots: &[SeamError]) -> Vec<Value> {
    nots.iter()
        .map(|not| answer_json::<()>(&Err(not.clone())))
        .collect()
}

/// What the setup did as one JSON document, in the core's one form, its
/// value holding no value of a key or a token.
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
                "vault": i.vault,
                "keys": i.keys,
                "missing": i.missing,
                "token": i.token,
                "stranded": i.stranded,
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
        "removed": removed,
        "drive_variable": drive_variable,
        "not": nots(&not),
    })))
}
