//! The binding's way to tell a tool of a deploy
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys):
//! the program that the repository's definition names, run by [`program`], or
//! timber's own code for [`github`] and [`jira`] where the repository defines
//! none.
//! Each state is tried for a minute by [`tries`], once what the tool is told
//! with is there, which has a minute of its own, and what a tool never took
//! is one line on standard error, so standard output stays the command's
//! answer (a-forges-entry-of-a-deploy-decides-nothing).
//!
//! A tool's key reaches its telling alone, in a variable or a file in
//! memory, and is taken out of every word that is shown
//! (timber-keeps-no-credential).

mod github;
mod jira;
pub(crate) mod program;
pub(crate) mod tries;

#[cfg(test)]
pub(crate) mod tests;

use std::path::{Path, PathBuf};
use std::time::Duration;

use timber_seams::{
    is_too_short_to_hide, without_keys, AppliedBy, CredentialName, Deploy, DeployState, Given,
    IntegrationName, RepositoryName, Revision, SeamError, SeamResult, Secret, Stores, Telling,
    ToolTold, Tools, Untold, Version,
};
use timber_verify::policy::{self, POLICY_FILE};

use crate::credentials::sign_in::trimmed;
use crate::profiles::jira::Client;
use crate::profiles::run::{last_line, Ran};
use crate::profiles::sent::one_line;
use crate::profiles::store::{recorded::Recorded, End};
use crate::profiles::worktree::{self, Worktree};
use github::Github;
pub use github::DEFINITION as GITHUB;
use jira::Jira;
use program::Program;
use tries::{tries, Clock, Limits};

/// What a maker of tellings is bound with, beside each deploy.
pub struct Bound {
    /// The drive that the deploy's records are in.
    pub drive: String,
    /// The checkout that `gh` runs in, whose files it reads none of.
    pub checkout: PathBuf,
    /// The maker of the folder that a program of the repository's own runs in.
    pub folders: Folders,
    /// The checkout's repository, as the binding read it.
    pub repository: SeamResult<RepositoryName>,
    /// How GitHub is told: the runs of `gh`, as [`GITHUB`] writes them.
    pub github: String,
    /// The connection that Jira is told through.
    pub jira: Client,
    /// The opener of the store that a version's files are read from.
    pub stores: Within,
    /// The address of the run that makes the deploy, where it has one.
    pub run: Option<String>,
    /// How long one state is tried, on which clock.
    pub limits: Limits,
    pub clock: Box<dyn Clock>,
    /// Shows one line in the run's output.
    pub says: Box<dyn Fn(&str)>,
}

/// The opener of stores whose every read is over in the time given.
pub type Within = Box<dyn Fn(Duration) -> Box<dyn Stores>>;

/// The maker of the version's folder: the files of the revision given, written by a
/// git that sees of the host's variables the few and those given.
pub type Folders = Box<dyn Fn(&Revision, &[String]) -> SeamResult<Folder>>;

/// The version's folder, which goes away with this where timber made it.
pub struct Folder {
    pub at: PathBuf,
    pub made: Option<Worktree>,
}

/// The maker of tellings that `timber apply` is bound to.
pub struct Tellers(Bound);

impl Tellers {
    pub fn new(bound: Bound) -> Tellers {
        Tellers(bound)
    }
}

/// The name of the credential that `runs`, what runs a deploy, gives to tell
/// `tool` of it, as every binding of the tools answers: of timber's own, each
/// says it in its profile; a program of the repository's own is told with its
/// table's key. One that neither defines is refused in the words that the
/// policy is refused with. It needs nothing bound.
pub fn run_gives_credential(
    tool: &ToolTold,
    runs: Option<&AppliedBy>,
) -> SeamResult<Option<CredentialName>> {
    match tool.adapter.as_str() {
        _ if tool.told_by_a_program() => Ok(None),
        github::NAME => Ok(github::run_gives(runs)),
        jira::NAME => Ok(None),
        adapter => {
            let table = format!("[integrations.{}]", tool.integration);
            let said = policy::no_such_adapter(&table, adapter);
            let source = policy::source();
            Err(SeamError::unreadable(&source, POLICY_FILE, Some(said)))
        }
    }
}

/// How one tool is told one state, once: what a try answers is the tool's
/// last words. Each try ends within `left`, the time that it has.
pub(crate) trait Told {
    /// Has what the tool is told `state` with at hand, or answers that the
    /// tool is told nothing of it, and why. It comes before each state and
    /// ends within `left`, a time of its own, so none of the tool's is spent
    /// on it.
    fn ready(&mut self, _: &DeployState, _: &dyn Fn() -> Duration) -> Result<(), String> {
        Ok(())
    }

    fn told(&mut self, state: &DeployState, left: &dyn Fn() -> Duration) -> Result<(), String>;

    /// Whether the tool shows how the deploy ended, though not all that it
    /// was told of that came through.
    fn shows_the_end(&self) -> bool {
        false
    }
}

/// One tool of one apply, told each state for as long as [`Limits`] says,
/// once it is [ready](Told::ready) within as long.
struct Tried<'a> {
    bound: &'a Bound,
    told: Box<dyn Told + 'a>,
    key: Option<Secret>,
    /// Whether the tool took that the deploy started.
    started: bool,
}

impl Telling for Tried<'_> {
    fn tell(&mut self, state: &DeployState) -> Result<(), String> {
        let (clock, limits) = (self.bound.clock.as_ref(), &self.bound.limits);
        let told = tries(limits, clock, |left| self.told.ready(state, left))
            .and_then(|()| tries(limits, clock, |left| self.told.told(state, left)));
        if *state == DeployState::Started {
            self.started = told.is_ok();
            return told.map_err(|why| without(self.key.as_ref(), &why));
        }
        // No later state says how this deploy ended, so what the tool shows
        // of it stays. `inactive` is of the version before.
        let ends = !matches!(state, DeployState::Inactive { .. });
        told.map_err(|why| {
            let why = without(self.key.as_ref(), &why);
            match ends && self.started && !self.told.shows_the_end() {
                true => format!("{why}; it still shows the deploy as started"),
                false => why,
            }
        })
    }
}

impl Tools for Tellers {
    fn run_gives_credential(
        &self,
        tool: &ToolTold,
        runs: Option<&AppliedBy>,
    ) -> SeamResult<Option<CredentialName>> {
        run_gives_credential(tool, runs)
    }

    fn open(
        &self,
        tool: &ToolTold,
        deploy: &Deploy,
        key: &dyn Fn() -> Result<Given, String>,
    ) -> Result<Box<dyn Telling + '_>, String> {
        let bound = &self.0;
        let text = |key: &Given| key_of(key).map(|(_, secret)| trimmed(secret.as_bytes()));
        let (told, secret): (Box<dyn Told>, _) = match &tool.definition {
            Some(tell) => {
                let key = key()?;
                let secret = text(&key);
                let program = Program::of(bound, tool, tell, deploy, key)?;
                let version = &deploy.version;
                if let Err(not) = version.issues() {
                    bound.say_no_issues(&tool.integration, version.version(), &not);
                }
                if let Some(Err(not)) = version.proof() {
                    bound.say_no_proof(&tool.integration, version.version(), &not);
                }
                (Box::new(program), secret)
            }
            None if tool.adapter.as_str() == github::NAME => {
                // Asked first, so no key is read for a deploy not shown.
                let address = github::shown(deploy)?;
                let key = key()?;
                let github = Github::of(bound, deploy, address, &key)?;
                (Box::new(github), text(&key))
            }
            None if tool.adapter.as_str() == jira::NAME => {
                // Asked first, as GitHub's address is.
                let shown = jira::shown(deploy)?;
                let key = key()?;
                let jira = Jira::of(bound, tool, deploy, shown, &key)?;
                (Box::new(jira), text(&key))
            }
            None => return Err(format!("timber tells no {} of a deploy", tool.adapter)),
        };
        Ok(Box::new(Tried {
            bound,
            told,
            key: secret,
            started: false,
        }))
    }

    fn untold(&self, untold: &Untold) {
        self.0.say_untold(untold);
    }

    fn before_unread(&self, untold: &Untold) {
        self.0.say(&format!(
            "{} was not told which version {} replaced on {}: {}",
            untold.integration, untold.version, untold.installation, untold.why
        ));
    }
}

impl Bound {
    /// `what` on one line of the run's output.
    fn say(&self, what: &str) {
        (self.says)(&one_line(&format!("timber apply: {what}")));
    }

    /// That `integration` was told no issues of `version`, since `not`.
    fn say_no_issues(&self, integration: &IntegrationName, version: &Version, not: &SeamError) {
        self.say(&format!(
            "{integration} was told no issues of {version}: {not}"
        ));
    }

    /// That `integration` was given no proof of `version`, since `not`.
    fn say_no_proof(&self, integration: &IntegrationName, version: &Version, not: &SeamError) {
        self.say(&format!(
            "{integration} was given no proof of {version}: {not}"
        ));
    }

    /// What a tool was not told of a deploy, in the run's output.
    fn say_untold(&self, untold: &Untold) {
        let Untold {
            integration,
            installation,
            version,
            state,
            why,
        } = untold;
        let what = match state {
            Some(DeployState::Inactive { before }) => format!(
                "{integration} was not told that {} is inactive on {installation}",
                before.version
            ),
            Some(state) => format!(
                "{integration} was not told that the deploy of {version} to {installation} {}",
                state.as_str()
            ),
            None => format!(
                "{integration} was told nothing of the deploy of {version} to {installation}"
            ),
        };
        self.say(&format!("{what}: {why}"));
    }
}

/// The one key that a tool is handed, with its name, where it is handed one.
pub(crate) fn key_of(given: &Given) -> Option<(&CredentialName, &Secret)> {
    let name = given.names().next()?;
    Some((name, given.secret(name)?))
}

/// How many characters a line of a key has at the least to be taken out by
/// itself. A line of seven characters or fewer can hold the end of a key, and
/// it stays: a text so short is found in common words, which would go with it,
/// and what it shows of the key is too little to use.
const LINE: usize = 8;

/// `words` with the text of `key` taken out wherever a tool said it, the
/// whole and each of its lines of [`LINE`] characters or more; a whole key of fewer
/// than four characters stays ([`is_too_short_to_hide`])
/// (no-tool-repeats-a-secret-or-a-private-name).
fn without(key: Option<&Secret>, words: &str) -> String {
    let Some(key) = key else {
        return words.to_string();
    };
    let key = String::from_utf8_lossy(key.as_bytes());
    let lines = key.lines().map(str::trim);
    let lines = lines.filter(|line| line.chars().count() >= LINE);
    let mut parts: Vec<&str> = std::iter::once(key.as_ref()).chain(lines).collect();
    parts.retain(|part| !is_too_short_to_hide(part.as_bytes()));
    // The longest first, so no part of one is left by another within it.
    parts.sort_by_key(|part| std::cmp::Reverse(part.len()));
    parts.iter().fold(words.to_string(), |words, part| {
        words.replace(part, "(its key)")
    })
}

/// What `not` says, on one line.
pub(crate) fn said(not: &SeamError) -> String {
    one_line(&not.to_string())
}

/// A run that exited 0, or the last words of one that did not: the last
/// line of its standard error, of its standard output where it has none,
/// and otherwise its exit.
pub(crate) fn exited(ran: Ran) -> Result<Ran, String> {
    if ran.code == Some(0) {
        return Ok(ran);
    }
    let last = last_line(&ran.stderr).or_else(|| last_line(&ran.stdout));
    Err(last.map_or(ran.status, without_keys))
}

/// The address of the GitHub Actions run whose settings `setting` answers;
/// none outside one.
pub fn run_address(setting: impl Fn(&str) -> Option<String>) -> Option<String> {
    let set = |name: &str| setting(name).filter(|value| !value.is_empty());
    if set("GITHUB_ACTIONS")? != "true" {
        return None;
    }
    let (server, repository) = (set("GITHUB_SERVER_URL")?, set("GITHUB_REPOSITORY")?);
    let run = set("GITHUB_RUN_ID")?;
    Some(format!("{server}/{repository}/actions/runs/{run}"))
}

impl Bound {
    /// What an apply on this machine is bound with: a minute for each state
    /// on the system's clock, and each line on standard error.
    pub fn here(
        drive: String,
        checkout: &Path,
        repository: SeamResult<RepositoryName>,
        stores: Recorded,
    ) -> Bound {
        let of = checkout.to_path_buf();
        Bound {
            drive,
            checkout: checkout.to_path_buf(),
            folders: Box::new(move |revision, named| {
                let made = Worktree::of(&of, revision, &worktree::tool().seeing(named))?;
                Ok(Folder {
                    at: made.path(),
                    made: Some(made),
                })
            }),
            repository,
            github: GITHUB.to_string(),
            jira: Client::new(),
            stores: Box::new(move |limit| Box::new(stores.clone().ending(End::after(limit)))),
            run: run_address(|name| std::env::var(name).ok()),
            limits: Limits::default(),
            clock: Box::new(tries::System::default()),
            says: Box::new(|line| {
                // A closed standard error takes no deploy down.
                let _ = std::io::Write::write_fmt(
                    &mut std::io::stderr().lock(),
                    format_args!("{line}\n"),
                );
            }),
        }
    }
}
