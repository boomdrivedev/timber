//! The binding's way to tell a tool of a deploy
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys):
//! the program that the repository's definition names, run by [`program`], or
//! timber's own code for [`github`] where the repository defines none.
//! Each state is tried for a minute by [`tries`], once what the tool is told
//! with is there, which has a minute of its own, and what a tool never took
//! is one line on standard error, so standard output stays the command's
//! answer (a-forges-entry-of-a-deploy-decides-nothing).
//!
//! A tool's key reaches its telling alone, in a variable or a file in
//! memory, and is taken out of every word that is shown
//! (timber-keeps-no-credential).

mod github;
pub(crate) mod program;
pub(crate) mod tries;

#[cfg(test)]
pub(crate) mod tests;

use std::path::{Path, PathBuf};
use std::time::Duration;

use timber_seams::{
    CredentialName, Deploy, DeployState, Given, RepositoryName, SeamError, SeamResult, Secret,
    Stores, Telling, ToolTold, Tools, Untold,
};

use crate::credentials::sign_in::trimmed;
use crate::profiles::run::{last_line, Ran};
use github::Github;
pub use github::DEFINITION as GITHUB;
use program::Program;
use tries::{tries, Clock, Limits};

/// What a maker of tellings is bound with, beside each deploy.
pub struct Bound {
    /// The drive that the deploy's records are in.
    pub drive: String,
    /// The checkout that each program runs in.
    pub checkout: PathBuf,
    /// The checkout's repository, as the binding read it.
    pub repository: SeamResult<RepositoryName>,
    /// How GitHub is told: the runs of `gh`, as [`GITHUB`] writes them.
    pub github: String,
    /// The opener of the store that a version's files are read from.
    pub stores: Apart,
    /// The address of the run that makes the deploy, where it has one.
    pub run: Option<String>,
    /// How long one state is tried, on which clock.
    pub limits: Limits,
    pub clock: Box<dyn Clock>,
    /// Shows one line in the run's output.
    pub says: Box<dyn Fn(&str)>,
}

/// Makes what another thread opens a store with, so a read that does not
/// end holds no more than its own thread.
pub type Apart = Box<dyn Fn() -> Box<dyn FnOnce() -> Box<dyn Stores> + Send>>;

/// The maker of tellings that `timber apply` is bound to.
pub struct Tellers(Bound);

impl Tellers {
    pub fn new(bound: Bound) -> Tellers {
        Tellers(bound)
    }
}

/// How one tool is told one state, once: what a try answers is the tool's
/// last words. Each try ends within `left`, the time that it has.
pub(crate) trait Told {
    /// Has what the tool is told with at hand, or answers what lacks. It
    /// comes before each state and out of a time of its own, so none of the
    /// tool's is spent on it.
    fn ready(&mut self, _: &dyn Fn() -> Duration) -> Result<(), String> {
        Ok(())
    }

    fn told(&mut self, state: &DeployState, left: &dyn Fn() -> Duration) -> Result<(), String>;
}

/// One tool of one apply, told each state for as long as [`Limits`] says,
/// once it is [ready](Told::ready) within as long.
struct Tried<'a> {
    bound: &'a Bound,
    told: Box<dyn Told + 'a>,
    key: Option<Secret>,
}

impl Telling for Tried<'_> {
    fn tell(&mut self, state: &DeployState) -> Result<(), String> {
        let (clock, limits) = (self.bound.clock.as_ref(), &self.bound.limits);
        let told = tries(limits, clock, |left| self.told.ready(left))
            .and_then(|()| tries(limits, clock, |left| self.told.told(state, left)));
        told.map_err(|why| without(self.key.as_ref(), &why))
    }
}

impl Tools for Tellers {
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
                (Box::new(Program::of(bound, tell, deploy, key)?), secret)
            }
            None if tool.adapter.as_str() == github::NAME => {
                // Asked first, so no key is read for a deploy not shown.
                let address = github::shown(deploy)?;
                let key = key()?;
                let github = Github::of(bound, deploy, address, &key)?;
                (Box::new(github), text(&key))
            }
            None => return Err(format!("timber tells no {} of a deploy", tool.adapter)),
        };
        Ok(Box::new(Tried {
            bound,
            told,
            key: secret,
        }))
    }

    fn untold(&self, untold: &Untold) {
        let Untold {
            integration,
            installation,
            version,
            state,
            why,
        } = untold;
        let what = match state {
            Some(state) => format!(
                "{integration} was not told that the deploy of {version} to {installation} {}",
                state.as_str()
            ),
            None => format!(
                "{integration} was told nothing of the deploy of {version} to {installation}"
            ),
        };
        (self.0.says)(&one_line(&format!("timber apply: {what}: {why}")));
    }
}

/// The one key that a tool is handed, with its name, where it is handed one.
pub(crate) fn key_of(given: &Given) -> Option<(&CredentialName, &Secret)> {
    let name = given.names().next()?;
    Some((name, given.secret(name)?))
}

/// `words` with the text of `key` taken out wherever a tool said it.
fn without(key: Option<&Secret>, words: &str) -> String {
    match key.and_then(|key| std::str::from_utf8(key.as_bytes()).ok()) {
        Some(key) if !key.is_empty() => words.replace(key, "(its key)"),
        _ => words.to_string(),
    }
}

/// `text` on one line, each run of whitespace and control characters one
/// space, so a tool's words neither break a line nor move a terminal.
fn one_line(text: &str) -> String {
    let words = text.split(|c: char| c.is_whitespace() || c.is_control());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    words.join(" ")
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
    Err(last.unwrap_or(ran.status))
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
        stores: impl Stores + Clone + Send + 'static,
    ) -> Bound {
        Bound {
            drive,
            checkout: checkout.to_path_buf(),
            repository,
            github: GITHUB.to_string(),
            stores: Box::new(move || {
                let stores = stores.clone();
                Box::new(move || Box::new(stores))
            }),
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
