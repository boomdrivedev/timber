//! A definition's runs, run through [`Tool`], the one way the profiles
//! run a program: each run a program found on `PATH` and its arguments,
//! each placeholder filled inside one argument and no run passed through
//! a shell, in the checkout or in `folder` inside it.
//!
//! An operation begins by making `{{scratch}}`, an empty folder of its
//! own, removed once the operation ends whatever it answers, and by
//! taking the credentials the installation names from those the core
//! read: by `path`, each in a file in memory of the operation's own
//! ([`file`]); by `value`, each one's text less the whitespace it ends
//! with; handed to the operation's runs alone and written to no disk
//! (timber-keeps-no-credential). A file that cannot be made stops the
//! operation before any program runs.
//!
//! Every run is given the checkout's repository as the binding read it
//! from its remote, `{{repository}}`, and its owner and name; the adapter
//! stops an operation of a definition that names one before it begins
//! where the repository is unread.
//!
//! Each run sees, of the host's variables, the few that every program of an
//! adapter sees ([`SEEN`](crate::profiles::run::SEEN)) and those that the
//! installation's own table names in `pass_env`, less those named as a
//! credential of the installation, which a job's own variables may hold, and, for a
//! version that a bolt wrote, less each credential that the policy names
//! ([`held_back::passed`]). What the definition names, timber says that it held back
//! (an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version@bebb593f4dac);
//! then `env`, then the credentials, then,
//! for an apply, `TIMBER_INDEX`, `TIMBER_VERSION`, `TIMBER_TAG`,
//! `TIMBER_FILES` and `TIMBER_AT`, the verified version's
//! (a-reconciler-verifies-before-every-apply), and `TIMBER_PROOF`, the file
//! that holds what was signed for it, which no placeholder names. `{{at}}`, and `TIMBER_AT`
//! with it, is the moment the apply's first run starts, read once from the
//! host's clock, so every run of one apply sees the same.
//!
//! Where the command says that a person is at the terminal and gave no yes
//! ([`Applying::asks`]), each run of an apply has that terminal, so the
//! person there sees what it shows and answers what it asks, and `{{asking}}` stands for the definition's `asking.terminal`;
//! in every other apply, as in a job, each run's stdin is `/dev/null`
//! and its output is kept, and `{{asking}}` stands for `asking.job`. A
//! read, and a role its code runs, never has the terminal, since timber
//! reads what it prints.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

use tempfile::TempDir;
use timber_seams::{
    utc, CredentialName, Given, Installation, RepositoryName, SeamError, SeamResult, Secret,
    Source, Tried, Verified,
};

use super::code;
use super::definition::{
    filled, pieces, Definition, Handed, Piece, Run, ASKING, CHANNEL, CHANNEL_SLUG,
};
use super::held_back::{self, HeldBack};
use super::packages::normal;
use super::proof::PROOF;
use super::table::{Named, Table, TIMBER};
use super::REPOSITORY;
use crate::credentials::file::{self, File};
use crate::credentials::sign_in::trimmed;
use crate::profiles::run::{Facts, Ran, Tool};
use crate::profiles::worktree;

/// The part of the reference that says where a run runs.
const RUNS_IN: &str = "https://timber.dev/guides/integrations/targets/#where-a-run-runs";

/// The variables of the host's an adapter's run never sees, whoever names
/// them: timber's own, which only an apply sets.
pub(crate) const DROPPED: &str = "TIMBER_*";

/// The moment now, by the host's clock, in seconds since the Unix epoch.
pub(crate) fn now() -> u64 {
    crate::clock::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// What an operation of an adapter runs over: the definition, the
/// installation's table read against it, the installation, the checkout
/// timber runs in and its repository as the binding read it, the
/// credentials the core read, and the source its answers name.
pub struct Runs<'a> {
    pub definition: &'a Definition,
    pub table: &'a Table,
    pub installation: &'a Installation,
    pub checkout: PathBuf,
    pub repository: &'a SeamResult<RepositoryName>,
    pub given: &'a Given,
    pub source: &'a Source,
}

/// Where a definition's program keeps its state on a disk, each a folder by its
/// path in the checkout.
pub(super) struct StateAt {
    /// That of what the installation deploys.
    pub own: PathBuf,
    /// The one that holds it, up to what a placeholder first names, and so also
    /// the state that a program keeps under another name than the settings say.
    pub any: PathBuf,
}

/// What an apply hands its runs beside the operation's own: the verified
/// version, the folder that holds its files, the file that holds its
/// notes, where the definition names them, the file that holds its
/// proof, and whether its runs may ask the person at timber's terminal,
/// which the command says and no run finds out for itself.
pub struct Applying<'a> {
    pub version: &'a Verified,
    pub files: &'a Path,
    pub notes: Option<&'a Path>,
    pub proof: &'a Path,
    pub asks: bool,
}

/// One credential as an operation hands it to its runs.
pub(crate) enum Held {
    Path(File),
    Value(Secret),
}

impl Held {
    /// The credential `name` of `of` among those `given`, held as `how`
    /// says: its text without the whitespace it ends with, or a file in
    /// memory; unreadable naming it, as `source`, where the host cannot
    /// hold its file.
    pub fn of(
        how: Handed,
        given: &Given,
        name: &CredentialName,
        of: &dyn std::fmt::Display,
        source: &Source,
    ) -> SeamResult<Held> {
        Ok(match how {
            Handed::Value => {
                let secret = file::secret(given, name, of, source)?;
                Held::Value(trimmed(secret.as_bytes()))
            }
            Handed::Path => Held::Path(file::holding(given, name, of, source)?),
        })
    }

    pub fn as_os_str(&self) -> &OsStr {
        match self {
            Held::Path(file) => file.path().as_os_str(),
            Held::Value(secret) => OsStr::from_bytes(secret.as_bytes()),
        }
    }
}

/// An operation begun: its `{{scratch}}`, removed when it is dropped, its
/// credentials, each in the variable the installation names, and, once a
/// run of an apply starts, the moment it started, which every run of the
/// apply is given.
pub struct Operation<'a> {
    pub(super) runs: &'a Runs<'a>,
    scratch: TempDir,
    credentials: Vec<(String, Held)>,
    at: OnceCell<String>,
    /// What the newest run of [`run`](Operation::run) said.
    facts: RefCell<Facts>,
}

/// What a code fills in a placeholder of its role's run: one text, inside
/// any argument, or a list, one argument for each item, standing as a
/// whole argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fill {
    One(String),
    Each(Vec<String>),
}

/// What one run of a role answered, whatever it exited with: how it
/// exited and what it printed, and its command, as an answer names it.
pub(crate) struct Answer {
    pub ran: Ran,
    tool: Tool,
    args: Vec<String>,
    tried: Tried,
    /// What its folder holds, where a failure is answered with that.
    folder: Option<String>,
}

impl Answer {
    /// Unreadable naming the command run, carrying its standard error,
    /// trimmed, or its exit where it printed nothing, and what its folder holds
    /// where that is said.
    pub fn failed(&self) -> SeamError {
        let not = self.tool.failed(&self.args, &self.ran);
        beside(self.folder.clone(), not.tried(self.tried))
    }

    /// Unreadable naming `what` of the run, for `said`, as the operation's
    /// answers name their source.
    pub fn unreadable(&self, what: impl Into<String>, said: String) -> SeamError {
        SeamError::unreadable(self.tool.source(), what, Some(said))
    }
}

/// `not`, of a program that failed, with `folder`, what its folder holds, on a line
/// after the program's own words.
fn beside(folder: Option<String>, mut not: SeamError) -> SeamError {
    if let (Some(folder), SeamError::Unreadable(u)) = (folder, &mut not) {
        let words = u.said.take().map_or_else(String::new, |said| said + "\n");
        u.said = Some(words + &folder);
    }
    not
}

impl<'a> Runs<'a> {
    /// What the runs do not see though the definition names it, and where to name
    /// it. What `env` or a credential sets is timber's to give.
    pub(super) fn held_back(&self) -> HeldBack<'a> {
        let (definition, table) = (self.definition, self.table);
        let is_set =
            |name: &str| definition.env.contains_key(name) || table.credentials.contains_key(name);
        HeldBack::none(self.installation, &definition.name).of(
            definition.named(),
            &table.pass_env,
            self.given,
            is_set,
        )
    }

    /// The operation begun: its `{{scratch}}` made, empty, and each
    /// credential the installation names held as the definition hands it;
    /// unreadable naming the credential, with no program run, where the
    /// host cannot hold its file in memory.
    pub fn begin(&'a self) -> SeamResult<Operation<'a>> {
        self.with_none_held()?.holding()
    }

    /// The operation begun as [`Runs::begin`] begins it, the program's packages
    /// installed before any credential is held for its runs.
    pub fn begin_installed(&'a self) -> SeamResult<Operation<'a>> {
        let operation = self.with_none_held()?;
        operation.install()?;
        operation.holding()
    }

    /// The folder that the runs run in; unreadable where it leaves the checkout.
    pub(super) fn folder(&self) -> SeamResult<PathBuf> {
        let operation = self.with_none_held()?;
        operation.folder(&operation.values(None))
    }

    /// Where the program keeps its state on a disk, as the definition says;
    /// unreadable naming `folder` or `state` where either leaves the checkout.
    pub(super) fn state(&self) -> SeamResult<Option<StateAt>> {
        let Some(state) = &self.definition.state else {
            return Ok(None);
        };
        let operation = self.with_none_held()?;
        let values = operation.values(None);
        let folder = operation.folder(&values)?;
        let folder = folder.strip_prefix(&self.checkout).unwrap_or(&folder);
        let own = filled(state, &values).expect("a state names nothing of the version");
        operation.inside("state", &own)?;
        let fixed = state.split("{{").next().unwrap_or_default();
        let any = match fixed.rsplit_once('/') {
            Some((any, _)) if fixed.len() < state.len() => any,
            _ => own.as_str(),
        };
        Ok(Some(StateAt {
            any: normal(&folder.join(any)),
            own: normal(&folder.join(own)),
        }))
    }

    /// The operation with its `{{scratch}}` alone.
    fn with_none_held(&'a self) -> SeamResult<Operation<'a>> {
        let scratch = tempfile::Builder::new()
            .prefix("timber-scratch-")
            .tempdir()
            .map_err(|e| {
                SeamError::unreadable(
                    self.source,
                    format!("the scratch folder of {}", Named(self.installation)),
                    Some(e.to_string()),
                )
            })?;
        Ok(Operation {
            runs: self,
            scratch,
            credentials: Vec::new(),
            at: OnceCell::new(),
            facts: RefCell::default(),
        })
    }
}

impl Operation<'_> {
    /// It with each credential that the installation names held for its runs.
    fn holding(mut self) -> SeamResult<Self> {
        let runs = self.runs;
        for (variable, name) in &runs.table.credentials {
            let named = Named(runs.installation);
            let how = runs.definition.credentials.unwrap_or(Handed::Path);
            let held = Held::of(how, runs.given, name, &named, runs.source)?;
            self.credentials.push((variable.clone(), held));
        }
        Ok(self)
    }

    /// The operation's own empty folder, `{{scratch}}`.
    pub fn scratch(&self) -> &Path {
        self.scratch.path()
    }

    /// The source the operation's answers name: the target seam and the
    /// adapter.
    pub fn source(&self) -> &Source {
        self.runs.source
    }

    /// The credential the operation hands its runs in `variable`, where
    /// it hands one there.
    pub fn handed(&self, variable: &str) -> Option<&OsStr> {
        self.credentials
            .iter()
            .find(|(name, _)| name == variable)
            .map(|(_, held)| held.as_os_str())
    }

    /// The moment the apply's first run started, read once from the
    /// host's clock, so every run of one apply sees the same.
    fn at(&self) -> &str {
        self.at.get_or_init(|| utc(now()))
    }

    /// The value of each placeholder: the string settings, what timber
    /// gives every run, the checkout's repository among it where it was
    /// read, and, for an apply, the version's.
    pub(super) fn values(
        &self,
        applying: Option<(&Applying<'_>, &str)>,
    ) -> BTreeMap<String, String> {
        let runs = self.runs;
        let mut values = runs.table.strings();
        let installation = runs.installation;
        values.insert(
            "component".into(),
            installation.channel.component_name().to_string(),
        );
        values.insert("installation".into(), installation.name.to_string());
        values
            .entry(CHANNEL.into())
            .or_insert_with(|| installation.channel.name.to_string());
        values
            .entry(CHANNEL_SLUG.into())
            .or_insert_with(|| installation.channel.name.slug());
        values.insert(
            "scratch".into(),
            self.scratch().to_string_lossy().into_owned(),
        );
        if let Ok(repository) = runs.repository {
            values.insert("repository".into(), repository.to_string());
            values.insert("repository_owner".into(), repository.owner.clone());
            values.insert("repository_name".into(), repository.name.clone());
        }
        if let Some((applying, at)) = applying {
            let version = applying.version;
            values.insert("index".into(), version.index().to_string());
            values.insert("version".into(), version.version().to_string());
            values.insert("tag".into(), version.tag().to_string());
            values.insert(
                "files".into(),
                applying.files.to_string_lossy().into_owned(),
            );
            if let Some(notes) = applying.notes {
                values.insert("notes".into(), notes.to_string_lossy().into_owned());
            }
            values.insert("at".into(), at.to_string());
        }
        values
    }

    /// The folder every run runs in: the checkout, or `folder` filled
    /// inside it; unreadable naming `folder` where it is absolute or
    /// leaves the checkout.
    pub(super) fn folder(&self, values: &BTreeMap<String, String>) -> SeamResult<PathBuf> {
        let runs = self.runs;
        let Some(folder) = &runs.definition.folder else {
            return Ok(runs.checkout.clone());
        };
        let folder = filled(folder, values).expect("a folder names nothing of the version");
        self.inside("folder", &folder)?;
        Ok(runs.checkout.join(folder))
    }

    /// That `text`, which the definition's `key` fills to, is a path inside the
    /// checkout; unreadable naming `key` where it is absolute or leaves it.
    fn inside(&self, key: &str, text: &str) -> SeamResult<()> {
        let runs = self.runs;
        let refused = |said: String| {
            SeamError::unreadable(
                runs.source,
                format!("the {key} of {}", Named(runs.installation)),
                Some(format!(
                    "{key} is {text}, which {said}; {key} is a path inside the checkout {}",
                    runs.checkout.display()
                )),
            )
        };
        let mut depth = 0usize;
        for part in Path::new(text).components() {
            match part {
                Component::Normal(_) => depth += 1,
                Component::CurDir => {}
                Component::ParentDir => {
                    depth = depth
                        .checked_sub(1)
                        .ok_or_else(|| refused("leaves the checkout".into()))?;
                }
                Component::RootDir | Component::Prefix(_) => {
                    return Err(refused("is absolute".into()))
                }
            }
        }
        Ok(())
    }

    /// What the folder of the runs holds, where they are a definition's of the
    /// repository's own in the version's folder; none elsewhere. A file that git
    /// ignores, or a package installed beside the program, is not there, and a program
    /// that reads one seldom says so.
    fn holds(&self) -> Option<String> {
        let runs = self.runs;
        if runs.definition.origin != REPOSITORY || !worktree::is_one(&runs.checkout) {
            return None;
        }
        let packages = match runs.definition.packages {
            Some(_) => "",
            None => ", and name packages = \"bun\" in the definition where it needs packages",
        };
        Some(format!(
            "the program ran in a folder of the version's commit, which holds what git tracks \
             alone, and so no file that git ignores: have it read none, hand it a secret as a \
             credential{packages}: {RUNS_IN}"
        ))
    }

    /// `not`, why a run of `program` did not end well, with what its folder holds
    /// where it ran and failed, or is a script there that cannot start.
    fn beside_its_folder(&self, program: &str, not: SeamError) -> SeamError {
        let ran = matches!(&not, SeamError::Unreadable(u) if u.ended.is_some());
        match ran || program.contains('/') {
            true => beside(self.holds(), not),
            false => not,
        }
    }

    /// `program`, whose runs see of the host's variables the few that every
    /// program sees and those named for it.
    pub(super) fn tool(&self, program: impl Into<PathBuf>) -> Tool {
        let runs = self.runs;
        let named = held_back::passed(&runs.table.pass_env, runs.given);
        Tool::new(program, runs.source.clone()).seeing(named)
    }

    /// The variables of the host's a run does not see though they are named
    /// for it, each credential's own name among them, and those it is set: `env`'s, filled from `values`, the credentials, the
    /// installation's channel in `TIMBER_CHANNEL` and `TIMBER_CHANNEL_SLUG`, and, for an
    /// apply of `applying`, the version's in `TIMBER_*`.
    pub(super) fn environment(
        &self,
        values: &BTreeMap<String, String>,
        applying: Option<&Applying<'_>>,
    ) -> (Vec<&str>, Vec<(String, OsString)>) {
        let definition = self.runs.definition;
        let mut drop: Vec<&str> = vec![DROPPED];
        let of_the_policy = self.runs.given.withheld().into_iter().flatten();
        drop.extend(of_the_policy.map(CredentialName::as_str));
        drop.extend(
            self.runs
                .table
                .credentials
                .values()
                .map(|name| name.as_str()),
        );
        let mut set: Vec<(String, OsString)> = Vec::new();
        for (variable, text) in &definition.env {
            // A read knows no version: a variable naming it is not set.
            if let Some(value) = filled(text, values) {
                set.push((variable.clone(), value.into()));
            }
        }
        for (variable, held) in &self.credentials {
            set.push((variable.clone(), held.as_os_str().to_os_string()));
        }
        let channel = &self.runs.installation.channel.name;
        set.push((format!("{TIMBER}CHANNEL"), channel.as_str().into()));
        let slug = format!("{TIMBER}{}", CHANNEL_SLUG.to_ascii_uppercase());
        set.push((slug, channel.slug().into()));
        if let Some(applying) = applying {
            for (variable, placeholder) in [
                ("INDEX", "index"),
                ("VERSION", "version"),
                ("TAG", "tag"),
                ("FILES", "files"),
                ("AT", "at"),
            ] {
                set.push((
                    format!("{TIMBER}{variable}"),
                    values[placeholder].clone().into(),
                ));
            }
            set.push((PROOF.into(), applying.proof.into()));
        }
        (drop, set)
    }

    /// Each of `runs` run in order, in the operation's folder, and what
    /// the last one printed on its standard output; for an apply,
    /// `applying` handed to each, with one moment for all, and, where it
    /// says that a person is asked, timber's terminal, so what it printed there
    /// is the person's and none is answered. The first run that exits
    /// other than zero, or cannot start, answers unreadable naming its
    /// command, whether it was to read or to deploy, and carrying its words, and no later run is run.
    pub fn run(&self, runs: &[Run], applying: Option<&Applying<'_>>) -> SeamResult<Vec<u8>> {
        let at = applying.map(|_| self.at());
        let values = self.values(applying.zip(at));
        let dir = self.folder(&values)?;
        let (drop, set) = self.environment(&values, applying);
        let set: Vec<(&str, &OsStr)> = set
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_os_str()))
            .collect();
        let terminal = applying.is_some_and(|applying| applying.asks);
        let asking = &self.runs.definition.asking;
        let asking = if terminal {
            &asking.terminal
        } else {
            &asking.job
        };
        let fill = |text: &String| {
            filled(text, &values).expect("a definition read names only what a run is given")
        };
        let tried = match applying {
            Some(_) => Tried::Deploy,
            None => Tried::Read,
        };
        let mut last = None;
        for run in runs {
            let mut filled_run = Vec::new();
            for text in run {
                match pieces(text).as_deref() {
                    Some([Piece::Placeholder(ASKING)]) => {
                        filled_run.extend(asking.iter().map(fill))
                    }
                    _ => filled_run.push(fill(text)),
                }
            }
            let mut filled_run = filled_run.into_iter();
            let program = filled_run
                .next()
                .expect("a definition read has no empty run");
            let args: Vec<String> = filled_run.collect();
            let tool = self.tool(&program);
            self.facts.take();
            let ran = match terminal {
                true => tool.attended(Some(&dir), &args, &drop, &set, &[0]),
                false => tool
                    .ran(Some(&dir), &args, &drop, &set)
                    .and_then(|ran| match ran.code {
                        Some(0) => Ok(ran),
                        _ => {
                            self.facts.replace(ran.facts.clone());
                            Err(tool.failed(&args, &ran))
                        }
                    }),
            };
            let ran = ran.map_err(|not| self.beside_its_folder(&program, not.tried(tried)))?;
            last = Some(ran.stdout);
        }
        Ok(last.expect("a definition read has no empty list of runs"))
    }

    /// Whether the newest run of [`run`](Operation::run), which had no terminal,
    /// failed and said `words`, as the program wrote them.
    pub fn failed_saying(&self, words: &str) -> bool {
        self.facts.borrow().say(|said| said.contains(words))
    }

    /// The definition's run of the role `role`, run once in the
    /// operation's folder as every run is, its placeholders filled from
    /// the operation's values, for an apply `applying`'s with them, and
    /// from `fills`, the code's: a list filling one argument for each of
    /// its items. It answers how the run exited and what it printed,
    /// whatever it exits with; unreadable only where it cannot start, or
    /// where it names a placeholder that neither the operation nor the
    /// code fills.
    pub(crate) fn role(
        &self,
        role: &str,
        fills: &[(&str, Fill)],
        applying: Option<&Applying<'_>>,
    ) -> SeamResult<Answer> {
        let source = self.runs.source;
        let definition = self.runs.definition;
        let unfilled = |said: String| {
            SeamError::unreadable(
                source,
                format!(
                    "runs.{role} of {} in {}",
                    definition.name, definition.origin
                ),
                Some(said),
            )
        };
        let run = definition.runs.get(role).ok_or_else(|| {
            unfilled(format!(
                "the {} code asks for {role}, and the definition names no run of it",
                definition.code.as_deref().unwrap_or(&definition.name)
            ))
        })?;
        let at = applying.map(|_| self.at());
        let values = self.values(applying.zip(at));
        let dir = self.folder(&values)?;
        let (drop, set) = self.environment(&values, applying);
        let set: Vec<(&str, &OsStr)> = set
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_os_str()))
            .collect();
        let mut given = values.clone();
        let mut lists: BTreeMap<&str, &[String]> = BTreeMap::new();
        for (name, fill) in fills {
            match fill {
                Fill::One(text) => {
                    given.insert((*name).to_string(), text.clone());
                }
                Fill::Each(items) => {
                    lists.insert(name, items);
                }
            }
        }
        let mut filled_run: Vec<String> = Vec::new();
        for text in run {
            let list = match pieces(text).as_deref() {
                Some([Piece::Placeholder(name)]) => lists.get(name).copied(),
                _ => None,
            };
            match list {
                Some(items) => filled_run.extend(items.iter().cloned()),
                None => filled_run.push(filled(text, &given).ok_or_else(|| {
                    unfilled(format!(
                        "{text:?} names a placeholder this run of {role} is given no value of"
                    ))
                })?),
            }
        }
        let mut filled_run = filled_run.into_iter();
        let program = filled_run
            .next()
            .ok_or_else(|| unfilled(format!("the run of {role} filled to no program")))?;
        let args: Vec<String> = filled_run.collect();
        let tool = self.tool(&program);
        // A code asks some roles in an apply only to see what is there.
        let declared = definition.code.as_deref().and_then(code::declared);
        let tried = match declared.and_then(|code| code.role(role)) {
            Some(role) if role.writes => Tried::Deploy,
            _ => Tried::Read,
        };
        let ran = tool.ran(Some(&dir), &args, &drop, &set);
        let ran = ran.map_err(|not| self.beside_its_folder(&program, not.tried(tried)))?;
        Ok(Answer {
            ran,
            tool,
            args,
            tried,
            folder: self.holds(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;
    use std::rc::Rc;

    use serde_json::json;
    use timber_seams::{
        ChannelId, ChannelName, ComponentName, Digest, InstallationName, Seam, Version,
    };

    use super::super::definition;
    use super::*;
    use crate::credentials::file::stand_in::{given, held, refusing};
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::under_env;

    const TOKEN: &str = "cf-token-9a8b7c";

    fn read(text: &str) -> Definition {
        definition::read(
            &toml::from_str(text).unwrap(),
            "tool",
            "the repository's .config/timber.toml",
        )
        .unwrap()
    }

    fn production(settings: serde_json::Value) -> Installation {
        Installation {
            name: InstallationName::new("production"),
            channel: ChannelId::new(
                Some(ComponentName::new("control-plane")),
                ChannelName::new("stable"),
            ),
            waits: false,
            settings,
        }
    }

    fn source() -> Source {
        Source::new(Seam::Target, "tool")
    }

    /// What `f` answers over the operation of `definition` for
    /// `production` with `settings`, in `checkout`, handed `given`.
    fn operating<T>(
        definition: &Definition,
        settings: serde_json::Value,
        given: &Given,
        f: impl FnOnce(&Runs<'_>) -> T,
    ) -> T {
        operating_on(definition, &production(settings), given, f)
    }

    /// [`operating`], for `installation`.
    fn operating_on<T>(
        definition: &Definition,
        installation: &Installation,
        given: &Given,
        f: impl FnOnce(&Runs<'_>) -> T,
    ) -> T {
        let table = Table::read(definition, installation, &source()).unwrap();
        let runs = Runs {
            definition,
            table: &table,
            installation,
            checkout: "/work/checkout".into(),
            repository: &Ok(RepositoryName {
                owner: "acme".into(),
                name: "web".into(),
            }),
            given,
            source: &source(),
        };
        f(&runs)
    }

    fn version() -> Verified {
        Verified::new(
            Digest::of(b"i2"),
            Version::new("1.2.0"),
            "web-v1.2.0",
            timber_seams::Source::new(timber_seams::Seam::Store, "fake"),
        )
    }

    fn unreadable<T: std::fmt::Debug>(answer: SeamResult<T>) -> (String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => (u.what, u.said.unwrap_or_default()),
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    #[test]
    fn an_argument_holding_a_space_is_one_argument() {
        let tool = StandIn::quiet("tool");
        let definition =
            read("apply = [[\"tool\", \"--note\", \"{{note}}\"]]\n[settings]\nnote = {}\n");
        operating(
            &definition,
            json!({ "note": "two words" }),
            &Given::none(),
            |runs| runs.begin().unwrap().run(&definition.apply, None).unwrap(),
        );
        let call = tool.calls().remove(0);
        assert_eq!(call.args_text(), ["--note", "two words"]);
        assert_eq!(call.dir.as_deref(), Some(Path::new("/work/checkout")));
    }

    #[test]
    fn an_apply_that_asks_has_the_terminal_and_asking_stands_for_each_case() {
        let tool = StandIn::quiet("tool");
        let definition = read(
            "apply = [[\"tool\", \"plan\"], [\"tool\", \"deploy\", \"{{asking}}\", \"{{stage}}\"]]\n\
             asking = { terminal = [\"--ask\", \"--on={{stage}}\"], job = [\"--yes\"] }\n\
             [settings]\nstage = {}\n\
             [read]\nrun = [[\"tool\", \"status\"]]\nindex = \"/index\"\nat = \"/at\"\n",
        );
        let version = version();
        let operated = |asks: bool, runs: &Runs<'_>| {
            let applying = Applying {
                version: &version,
                files: Path::new("/tmp/the-files"),
                notes: None,
                proof: Path::new("/tmp/the-proof/proof.json"),
                asks,
            };
            let operation = runs.begin().unwrap();
            operation.run(&definition.apply, Some(&applying)).unwrap();
            operation
                .run(&definition.read.as_ref().unwrap().run, None)
                .unwrap();
        };
        let settings = json!({ "stage": "production" });
        for asks in [true, false] {
            let none = Given::none();
            operating(&definition, settings.clone(), &none, |runs| {
                operated(asks, runs)
            });
        }
        let ran: Vec<(Vec<String>, bool)> = tool
            .calls()
            .iter()
            .map(|call| (call.args_text(), call.terminal))
            .collect();
        let run =
            |args: &[&str], terminal| (args.iter().map(|a| a.to_string()).collect(), terminal);
        assert_eq!(
            ran,
            [
                run(&["plan"], true),
                run(&["deploy", "--ask", "--on=production", "production"], true),
                run(&["status"], false),
                run(&["plan"], false),
                run(&["deploy", "--yes", "production"], false),
                run(&["status"], false),
            ]
        );
        assert!(tool.calls().iter().all(|call| call.input.is_none()));
    }

    // Requirement: A run sees the few, and what is named for it

    #[test]
    fn a_variable_is_seen_by_the_word_of_the_installations_table_alone() {
        let tool = StandIn::quiet("tool");
        let definition = read(
            "pass_env = [\"CLOUDFLARE_API_TOKEN\"]\n\
             env = { ALCHEMY_HOME = \"{{scratch}}\" }\n\
             apply = [[\"tool\"]]\n",
        );
        let host = [
            ("ALCHEMY_PROFILE", "the host's"),
            ("ALCHEMY_HOME", "/home/a/.alchemy"),
            ("CLOUDFLARE_API_TOKEN", "the host's token"),
            ("CLOUDFLARE_ACCOUNT_ID", "the host's account"),
            ("SITE_REGION", "west"),
            ("SSL_CERT_FILE", "/etc/ssl/cert.pem"),
            ("https_proxy", "http://proxy.example:3128"),
            ("LC_ALL", "C"),
            ("TIMBER_INDEX", "a host's own"),
        ];
        let named = json!({ "pass_env": ["SITE_REGION", "CLOUDFLARE_ACCOUNT_ID", "ALCHEMY_HOME"] });
        let scratch = under_env(&host, || {
            operating(&definition, named, &Given::none(), |runs| {
                let operation = runs.begin().unwrap();
                operation.run(&definition.apply, None).unwrap();
                operation.scratch().to_path_buf()
            })
        });
        let call = tool.calls().remove(0);
        assert_eq!(call.var("ALCHEMY_PROFILE"), None);
        assert_eq!(call.var("CLOUDFLARE_API_TOKEN"), None);
        assert_eq!(call.var("TIMBER_INDEX"), None);
        assert_eq!(call.var("ALCHEMY_HOME"), Some(scratch.as_os_str()));
        for seen in [
            "PATH",
            "CLOUDFLARE_ACCOUNT_ID",
            "SITE_REGION",
            "SSL_CERT_FILE",
            "https_proxy",
            "LC_ALL",
        ] {
            assert!(call.var(seen).is_some(), "{seen}");
        }
        let unnamed = under_env(&host, || {
            operating(&definition, json!({}), &Given::none(), |runs| {
                runs.begin().unwrap().run(&definition.apply, None).unwrap()
            });
            tool.calls().pop().unwrap()
        });
        assert_eq!(unnamed.var("SITE_REGION"), None);
    }

    // Requirement: Placeholders name the settings and what timber gives

    /// The channel stands in a run, in a setting of the installation's table and
    /// in each run's `TIMBER_CHANNEL`, so a preview's address can hold it.
    #[test]
    fn a_run_is_named_the_channel_that_the_installation_follows() {
        let tool = StandIn::quiet("tool");
        let definition = read(
            "apply = [[\"tool\", \"{{channel}}\", \"{{address}}\"]]\n[settings]\naddress = {}\n",
        );
        let settings = json!({ "address": "previews/{{channel}}" });
        operating(&definition, settings, &Given::none(), |runs| {
            let operation = runs.begin().unwrap();
            operation.run(&definition.apply, None).unwrap();
        });
        let call = tool.calls().remove(0);
        assert_eq!(call.args_text(), ["stable", "previews/stable"]);
        assert_eq!(call.var("TIMBER_CHANNEL"), Some(OsStr::new("stable")));
    }

    /// A tool that takes no `/` in a name is given the channel's other form, in a
    /// run, in a setting and in each run's `TIMBER_CHANNEL_SLUG`.
    #[test]
    fn a_run_is_named_the_channel_in_a_form_that_holds_no_slash() {
        let tool = StandIn::quiet("tool");
        let definition = read(
            "apply = [[\"tool\", \"{{channel_slug}}\", \"{{stage}}\"]]\n[settings]\nstage = {}\n",
        );
        for (channel, slug) in [
            ("beta", "beta"),
            ("alpha/reads-its-store", "alpha-reads-its-store"),
        ] {
            let mut followed = production(json!({ "stage": "site-{{channel_slug}}" }));
            followed.channel.name = timber_seams::ChannelName::new(channel);
            operating_on(&definition, &followed, &Given::none(), |runs| {
                let operation = runs.begin().unwrap();
                operation.run(&definition.apply, None).unwrap();
            });
            let call = tool.calls().pop().unwrap();
            assert_eq!(call.args_text(), [slug.to_string(), format!("site-{slug}")]);
            assert_eq!(call.var("TIMBER_CHANNEL"), Some(OsStr::new(channel)));
            assert_eq!(call.var("TIMBER_CHANNEL_SLUG"), Some(OsStr::new(slug)));
        }
    }

    /// A definition that has a setting named `channel` of its own keeps it.
    #[test]
    fn a_definitions_own_channel_setting_wins_over_the_placeholder() {
        let tool = StandIn::quiet("tool");
        let definition = read("apply = [[\"tool\", \"{{channel}}\"]]\n[settings]\nchannel = {}\n");
        let settings = json!({ "channel": "releases" });
        operating(&definition, settings, &Given::none(), |runs| {
            let operation = runs.begin().unwrap();
            operation.run(&definition.apply, None).unwrap();
        });
        assert_eq!(tool.calls().remove(0).args_text(), ["releases"]);
    }

    // Requirement: The definition says how its credentials are handed

    #[test]
    fn a_credential_by_its_path_is_a_file_in_memory_that_ends_with_the_operation() {
        let bytes = "[default]\naws_secret_access_key = staging\n";
        let seen: Rc<RefCell<Vec<(PathBuf, Option<Vec<u8>>)>>> = Rc::default();
        let kept = seen.clone();
        let _tool = StandIn::new("tool", move |call| {
            let path = PathBuf::from(call.var("AWS_SHARED_CREDENTIALS_FILE").unwrap());
            kept.borrow_mut().push((path.clone(), held(&path)));
            Ok(Ran::exited(0, "", ""))
        });
        let definition = read(
            "credentials = \"path\"\napply = [[\"tool\", \"plan\"], [\"tool\", \"deploy\"]]\n",
        );
        operating(
            &definition,
            json!({ "credentials": { "AWS_SHARED_CREDENTIALS_FILE": "NETWORK_STAGING" } }),
            &given(&[("NETWORK_STAGING", bytes)]),
            |runs| runs.begin().unwrap().run(&definition.apply, None).unwrap(),
        );
        let seen = seen.borrow();
        assert_eq!(seen.len(), 2);
        for (path, held_then) in seen.iter() {
            assert_eq!(held_then.as_deref(), Some(bytes.as_bytes()));
            assert_eq!(held(path), None, "a file was left at {}", path.display());
        }
    }

    #[test]
    fn a_credential_by_its_value_is_trimmed_and_in_no_argument() {
        let tool = StandIn::quiet("tool");
        let definition = read("credentials = \"value\"\napply = [[\"tool\", \"deploy\"]]\n");
        operating(
            &definition,
            json!({ "credentials": { "CLOUDFLARE_API_TOKEN": "CF_PRODUCTION" } }),
            &given(&[("CF_PRODUCTION", &format!("{TOKEN}\n"))]),
            |runs| runs.begin().unwrap().run(&definition.apply, None).unwrap(),
        );
        let call = tool.calls().remove(0);
        assert_eq!(call.var("CLOUDFLARE_API_TOKEN"), Some(OsStr::new(TOKEN)));
        assert_eq!(call.args_text(), ["deploy"]);
    }

    // Requirement: A run sees the few, and what is named for it

    #[test]
    fn a_credential_of_the_jobs_own_variables_is_seen_in_the_tools_variable_alone() {
        let tool = StandIn::quiet("tool");
        let definition = read("credentials = \"value\"\napply = [[\"tool\"]]\n");
        let run = |variable: &str| {
            under_env(&[("CF_PRODUCTION", TOKEN)], || {
                operating(
                    &definition,
                    json!({ "credentials": { variable: "CF_PRODUCTION" } }),
                    &given(&[("CF_PRODUCTION", TOKEN)]),
                    |runs| runs.begin().unwrap().run(&definition.apply, None).unwrap(),
                )
            });
        };
        run("CLOUDFLARE_API_TOKEN");
        run("CF_PRODUCTION");
        let calls = tool.calls();
        assert_eq!(
            calls[0].var("CLOUDFLARE_API_TOKEN"),
            Some(OsStr::new(TOKEN))
        );
        assert_eq!(calls[0].var("CF_PRODUCTION"), None);
        assert_eq!(calls[1].var("CF_PRODUCTION"), Some(OsStr::new(TOKEN)));
    }

    // Requirement: A file in memory that cannot be made stops the operation

    #[test]
    fn a_host_with_no_memory_for_the_file_runs_no_program() {
        let tool = StandIn::quiet("tool");
        let definition = read("credentials = \"path\"\napply = [[\"tool\"]]\n");
        let (what, said) = operating(
            &definition,
            json!({ "credentials": { "CLOUDFLARE_API_TOKEN": "CF_PRODUCTION" } }),
            &given(&[("CF_PRODUCTION", TOKEN)]),
            |runs| refusing("out of memory", || unreadable(runs.begin().map(|_| ()))),
        );
        assert_eq!(
            what,
            "credential CF_PRODUCTION of installation production of control-plane"
        );
        assert_eq!(
            said,
            "this host cannot hold it in a file in memory: out of memory"
        );
        assert!(tool.calls().is_empty(), "a program was run");
    }

    #[test]
    fn an_apply_sees_the_version_and_a_read_does_not() {
        let tool = StandIn::quiet("tool");
        let definition = read(
            "apply = [[\"tool\", \"deploy\", \"{{version}}\"], [\"tool\", \"done\", \"{{tag}}\"]]\n\
             [read]\nrun = [[\"tool\", \"status\"]]\nindex = \"/index\"\nat = \"/at\"\n",
        );
        let files = Path::new("/tmp/the-files");
        let version = version();
        operating(&definition, json!({}), &Given::none(), |runs| {
            let operation = runs.begin().unwrap();
            let applying = Applying {
                version: &version,
                files,
                notes: None,
                proof: Path::new("/tmp/the-proof/proof.json"),
                asks: false,
            };
            operation.run(&definition.apply, Some(&applying)).unwrap();
            operation
                .run(&definition.read.as_ref().unwrap().run, None)
                .unwrap();
        });
        let calls = tool.calls();
        assert_eq!(calls[0].args_text(), ["deploy", "1.2.0"]);
        assert_eq!(calls[1].args_text(), ["done", "web-v1.2.0"]);
        let at = utc(now());
        for call in &calls[..2] {
            let seen = |name| call.var(name).map(|v| v.to_string_lossy().into_owned());
            assert_eq!(seen("TIMBER_INDEX"), Some(Digest::of(b"i2").to_string()));
            assert_eq!(seen("TIMBER_VERSION").as_deref(), Some("1.2.0"));
            assert_eq!(seen("TIMBER_TAG").as_deref(), Some("web-v1.2.0"));
            assert_eq!(seen("TIMBER_FILES").as_deref(), Some("/tmp/the-files"));
            assert_eq!(
                seen("TIMBER_AT"),
                Some(at.clone()),
                "one moment for each run"
            );
        }
        assert_eq!(at, "2026-12-03T12:34:56Z");
        for variable in [
            "TIMBER_INDEX",
            "TIMBER_VERSION",
            "TIMBER_TAG",
            "TIMBER_FILES",
            "TIMBER_AT",
        ] {
            assert_eq!(calls[2].var(variable), None, "the read saw {variable}");
        }
    }

    // Requirement: An apply hands its runs the version's proof

    /// Each run of an apply, one of a role too, sees the one file; the read,
    /// a role outside an apply and the installer see none, nor the host's.
    #[test]
    fn proof_is_seen_by_each_run_of_an_apply_and_by_no_other() {
        let (tool, bun) = (StandIn::quiet("tool"), StandIn::quiet("bun"));
        let definition = read(
            "packages = \"bun\"\n\
             apply = [[\"tool\", \"plan\"], [\"tool\", \"deploy\"]]\n\
             [read]\nrun = [[\"tool\", \"status\"]]\nindex = \"/index\"\nat = \"/at\"\n",
        );
        let version = version();
        let file = Path::new("/tmp/the-proof/proof.json");
        let checkout = super::super::tests::locked(".");
        let installation = production(json!({}));
        let table = Table::read(&definition, &installation, &source()).unwrap();
        let runs = Runs {
            definition: &definition,
            table: &table,
            installation: &installation,
            checkout: checkout.path().to_path_buf(),
            repository: &Ok(RepositoryName {
                owner: "acme".into(),
                name: "web".into(),
            }),
            given: &Given::none(),
            source: &source(),
        };
        under_env(&[("TIMBER_PROOF", "/the/hosts")], || {
            let operation = runs.begin().unwrap();
            let applying = Applying {
                version: &version,
                files: Path::new("/tmp/the-files"),
                notes: None,
                proof: file,
                asks: false,
            };
            operation.install().unwrap();
            operation.run(&definition.apply, Some(&applying)).unwrap();
            let read = &definition.read.as_ref().unwrap().run;
            operation.run(read, None).unwrap();
        });
        let seen: Vec<Option<PathBuf>> = tool
            .calls()
            .iter()
            .map(|call| call.var("TIMBER_PROOF").map(PathBuf::from))
            .collect();
        assert_eq!(seen, [Some(file.into()), Some(file.into()), None]);
        let installs = bun.calls();
        assert_eq!(installs.len(), 1);
        assert_eq!(installs[0].var("TIMBER_PROOF"), None);
    }

    #[test]
    fn the_runs_run_in_the_folder_a_setting_fills_and_never_outside_the_checkout() {
        let tool = StandIn::quiet("tool");
        let definition = read(
            "folder = \"{{folder}}\"\napply = [[\"tool\"]]\n\
             [settings]\nfolder = { default = \".\" }\n",
        );
        let host = Given::none();
        operating(
            &definition,
            json!({ "folder": "workers/control-plane" }),
            &host,
            |runs| runs.begin().unwrap().run(&definition.apply, None).unwrap(),
        );
        assert_eq!(
            tool.calls()[0].dir.as_deref(),
            Some(Path::new("/work/checkout/workers/control-plane"))
        );
        for (folder, said) in [
            ("../elsewhere", "leaves the checkout"),
            ("/etc", "is absolute"),
        ] {
            let (what, words) =
                operating(&definition, json!({ "folder": folder }), &host, |runs| {
                    unreadable(runs.begin().unwrap().run(&definition.apply, None))
                });
            assert_eq!(
                what,
                "the folder of installation production of control-plane"
            );
            assert!(
                words.starts_with(&format!("folder is {folder}, which {said}")),
                "{words}"
            );
        }
        assert_eq!(tool.calls().len(), 1, "a program ran outside the checkout");
    }

    #[test]
    fn scratch_is_empty_at_the_first_run_and_gone_after_a_run_that_fails() {
        let seen = Rc::new(RefCell::new(None));
        let kept = seen.clone();
        let tool = StandIn::new("tool", move |call| {
            let scratch = PathBuf::from(&call.args_text()[0]);
            let empty = fs::read_dir(&scratch).map(|mut d| d.next().is_none());
            *kept.borrow_mut() = Some((scratch, empty.ok()));
            Ok(Ran::exited(1, "", "no such stage\n"))
        });
        let definition = read("apply = [[\"tool\", \"{{scratch}}\"], [\"tool\", \"never\"]]\n");
        let (what, said) = operating(&definition, json!({}), &Given::none(), |runs| {
            unreadable(runs.begin().unwrap().run(&definition.apply, None))
        });
        let (scratch, empty) = seen.borrow().clone().expect("the first run ran");
        assert_eq!(empty, Some(true), "the scratch folder was not empty");
        assert!(
            !scratch.exists(),
            "the scratch folder outlived its operation"
        );
        assert_eq!(what, format!("tool {}", scratch.display()));
        assert_eq!(said, "no such stage");
        assert_eq!(tool.calls().len(), 1, "a run after the one that failed ran");
    }
}
