//! Adapters: an installation's target reached through a definition in
//! TOML of the programs its apply runs, its settings, its credentials and
//! how it reads what runs, timber's own, the host's or the repository's
//! (timber-meets-each-system-through-an-adapter). [`definition`] is the
//! one reader of a definition, [`table`] reads an installation's table
//! against it, and [`runs`] runs its runs. [`Adapter`] is the target over
//! a definition.
//!
//! A definition that names `packages` has its program's packages installed
//! before the runs of its read and of its apply ([`packages`]).
//!
//! A definition that names `code` hands current, report and apply to
//! timber's code of that name ([`code`]), which reaches its system only
//! through the definition's runs by role.
//!
//! An adapter is pushed to: its desired is the head the core hands it.
//! Its current and its report run the definition's read and take the
//! index and the time from the last run's answer, the last JSON document that it
//! printed ([`answer`]), at the pointers the definition names; a definition with no read holds no
//! marker of what it applied. Its apply runs the definition's runs in
//! order, in the checkout, or in a worktree at the version's revision where
//! the definition says so or is the repository's own, which the reads before and after are made in too and
//! which goes away with the apply ([`Worktree`]), with the version's files in a
//! folder of its own and its proof in another ([`proof`]), and the first run that fails is the answer in its own words
//! (absent-refused-and-unreadable-are-three-answers).
//!
//! [`Made`] is the binding's maker of targets from the repository's
//! definitions: it reads a definition the policy carries through the same
//! reader as timber's own and the host's, and answers an [`Adapter`].

pub mod alchemy;
mod answer;
pub mod cloudflare_workers;
pub mod code;
pub mod definition;
pub mod github_release;
pub(crate) mod held_back;
pub mod making;
pub mod nix_cache;
pub mod onepassword;
pub mod packages;
pub(crate) mod proof;
pub mod runs;
pub mod table;
mod wrangler;

#[cfg(test)]
mod tests;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde_json::Value;
use tempfile::TempDir;
use timber_seams::moment::in_utc;
use timber_seams::{
    without_keys, Adapters, AppliedBy, CredentialName, Digest, Given, Head, IndexMeta,
    Installation, InstallationName, OutputSetting, RepositoryName, Revision, Running, Seam,
    SeamError, SeamResult, Source, Store, Target, TargetPlace, TargetProfile, Verified, Why,
};

use crate::profiles::run::{Tool, GIT_REPOSITORY_ENV};
use crate::profiles::target::file_artifact::{self, Words};
use crate::profiles::target::{nothing_live, Reaching};
use crate::profiles::tree::git_with_no_hook;
use crate::profiles::workflow::github;
use crate::profiles::worktree::{self, holds_a_file, state_of_another, Worktree};
use code::{Applied, Code, Handed, Roles};
use definition::Definition;
use runs::{Applying, Operation, Runs, StateAt};
use table::{Named, Table};

/// What an adapter calls the version's files, as an answer names one.
const WORDS: Words = Words {
    file: "file",
    carries: "file",
};

/// What an adapter calls the version's notes, as an answer names them.
const NOTES: Words = Words {
    file: "notes",
    carries: "notes",
};

/// The place where a definition of timber's own puts the installation, whose
/// table it is handed read; none where no version overwrites another's
/// ([`Target::place`]).
pub type PlaceOf = fn(&Installation, &Table) -> Option<TargetPlace>;

/// Whether the read of a definition that timber ships, which printed or
/// failed as it is given, says that nothing was ever put there. Any other
/// failure is no such answer.
pub type NothingOf = fn(&Operation<'_>, &SeamResult<Vec<u8>>) -> bool;

/// What git's own runs of an operation are for: the installation's table, and what
/// the operation is handed, which says whose version it is.
#[derive(Clone, Copy)]
struct Of<'a> {
    table: &'a Table,
    given: &'a Given,
}

impl Of<'_> {
    /// `git`, seeing what the runs see where a bolt wrote the version
    /// ([`held_back::git`]).
    fn git(&self, git: &Tool) -> Tool {
        held_back::git(git, &self.table.pass_env, self.given)
    }
}

/// The checkout that runs are made in: the one bound, or another in its place for
/// as long as an act says ([`Target::run_in`]). Its clones share that other one, since
/// a target of a repository's definition is made before the folder that a run makes.
#[derive(Clone)]
struct Checkout {
    bound: PathBuf,
    instead: Rc<RefCell<Option<PathBuf>>>,
}

impl Checkout {
    fn of(bound: &Path) -> Checkout {
        Checkout {
            bound: bound.to_path_buf(),
            instead: Rc::default(),
        }
    }

    fn now(&self) -> PathBuf {
        let instead = self.instead.borrow().clone();
        instead.unwrap_or_else(|| self.bound.clone())
    }

    fn run_in(&self, checkout: Option<&Path>) {
        *self.instead.borrow_mut() = checkout.map(Path::to_path_buf);
    }
}

/// The target over a definition: the definition, the checkout every run
/// runs in and its repository as the binding read it from its remote,
/// what it reads a version through, its own: the opener of the store each
/// version's record names, through which an apply reads the version's
/// index and files by digest, and the drive store and the bound store its
/// code finds a version by its tag through
/// (a-published-version-stays-where-it-was-published). It keeps no
/// credential: each operation is handed those the core read
/// (timber-keeps-no-credential).
pub struct Adapter {
    definition: Definition,
    code: Option<Box<dyn Code>>,
    checkout: Checkout,
    /// Whether an apply's runs may ask the person at timber's terminal, as the
    /// command says ([`Target::asks`]).
    asks: Rc<Cell<bool>>,
    /// The worktree at the version's revision that the apply made, for its runs
    /// and the reads before and after them, until it ended.
    own: RefCell<Option<Worktree>>,
    repository: SeamResult<RepositoryName>,
    reaching: Reaching,
    source: Source,
    git: Tool,
    /// Whether the definition is the repository's own, which reads its own
    /// settings, so its table is handed as written.
    repositorys: bool,
    /// Where a definition of timber's own puts an installation; none for a
    /// host's or a repository's, whose runs timber cannot judge.
    place: Option<PlaceOf>,
    nothing: Option<NothingOf>,
    /// What the last apply of each installation did not do, by the version
    /// that it applied, which that version's report holds.
    undone: RefCell<BTreeMap<InstallationName, (Digest, String)>>,
}

impl Adapter {
    pub fn new(
        definition: Definition,
        checkout: &Path,
        repository: SeamResult<RepositoryName>,
        reaching: Reaching,
    ) -> Adapter {
        let source = Source::new(Seam::Target, definition.name.clone());
        Adapter {
            git: Tool::new("git", source.clone()),
            code: definition.code.as_deref().and_then(code::made),
            definition,
            checkout: Checkout::of(checkout),
            asks: Rc::default(),
            own: RefCell::default(),
            repository,
            reaching,
            source,
            repositorys: false,
            place: None,
            nothing: None,
            undone: RefCell::default(),
        }
    }

    /// The adapter as [`Adapter::new`] makes it, `code` answering its
    /// current, report and apply in place of timber's own code its
    /// definition names, as a test hands it a system of its own.
    pub fn with_code(mut self, code: Box<dyn Code>) -> Adapter {
        self.code = Some(code);
        self
    }

    /// The adapter over a definition that timber ships, `place` telling where it
    /// puts an installation and `nothing` that its read found nothing there.
    pub fn shipped(self, place: PlaceOf, nothing: Option<NothingOf>) -> Adapter {
        Adapter {
            place: Some(place),
            nothing,
            ..self
        }
    }

    /// The definition this adapter runs.
    pub fn definition(&self) -> &Definition {
        &self.definition
    }

    /// The installation's table read, the checkout's repository read, and
    /// the operation begun over them and `given`, for `f` to answer
    /// through the definition's code, with `applying` for an apply.
    fn coded<T>(
        &self,
        code: &dyn Code,
        installation: &Installation,
        given: &Given,
        f: impl FnOnce(&dyn Code, &Handed<'_>) -> SeamResult<T>,
    ) -> SeamResult<T> {
        let table = Table::read(&self.definition, installation, &self.source)?;
        let repository = self.repository.as_ref().map_err(Clone::clone)?;
        let runs = self.runs(&table, installation, given);
        let operation = runs.begin()?;
        let handed = Handed {
            table: &table,
            installation,
            reach: self.reaching.reach(),
            repository,
            source: &self.source,
            roles: Roles::new(&operation, None),
        };
        f(code, &handed).map_err(|not| runs.held_back().beside_a_read(not))
    }

    /// The operation of `installation`, its table read, handed `given`.
    fn runs<'a>(
        &'a self,
        table: &'a Table,
        installation: &'a Installation,
        given: &'a Given,
    ) -> Runs<'a> {
        Runs {
            definition: &self.definition,
            table,
            installation,
            checkout: self.runs_in(),
            repository: &self.repository,
            given,
            source: &self.source,
        }
    }

    /// Where the runs are made now: the apply's own worktree where it made one,
    /// and the checkout otherwise.
    fn runs_in(&self) -> PathBuf {
        let own = self.own.borrow().as_ref().map(Worktree::path);
        own.unwrap_or_else(|| self.checkout.now())
    }

    /// The reason the checkout's repository is unread, where the
    /// definition names it or a code, which is handed it, and it is, so no
    /// operation begins.
    fn repository_read(&self) -> SeamResult<()> {
        if self.code.is_some() || self.definition.names(&definition::REPOSITORY) {
            self.repository.clone()?;
        }
        Ok(())
    }

    /// What the last run of the definition's read answers for `installation`,
    /// with the read; absent where the program of a definition that timber
    /// ships says that nothing is there yet; unreadable with the reason, and the
    /// program's words where it gave some, for one that timber ships on one line
    /// with what to do.
    fn answered(
        &self,
        installation: &Installation,
        given: &Given,
    ) -> SeamResult<(&definition::Read, Value)> {
        let table = Table::read(&self.definition, installation, &self.source)?;
        self.repository_read()?;
        let unread = |said: String| self.unread(installation, said);
        let Some(read) = &self.definition.read else {
            return Err(unread(format!(
                "the {} adapter reads nothing of what runs, so it holds no marker of what it \
                 applied",
                self.definition.name
            )));
        };
        let runs = self.runs(&table, installation, given);
        let operation = runs.begin_installed()?;
        let printed = operation.run(&read.run, None);
        if let Some(nothing) = self.nothing {
            if nothing(&operation, &printed) {
                return Err(nothing_live(&self.source, installation));
            }
        }
        let printed = printed.map_err(|not| {
            let not = match (self.nothing, not) {
                (Some(_), SeamError::Unreadable(u)) if u.ended.is_some() => {
                    let said = self.advised(u.said.as_deref().unwrap_or_default());
                    self.unread(installation, said).ended(u.ended)
                }
                (_, not) => not,
            };
            runs.held_back().beside_a_read(not)
        })?;
        let answer = answer::answer(&printed).map_err(|e| {
            unread(format!(
                "the read's last run printed no JSON document ({e}): {}",
                answer::shown(&String::from_utf8_lossy(&printed))
            ))
        })?;
        Ok((read, answer))
    }

    /// `said`, the words of a read of timber's own that failed, on one line:
    /// what the definition's own script says, and else what matters of its
    /// program's words, with what to do.
    fn advised(&self, said: &str) -> String {
        let words = matters(said);
        if words.starts_with(&format!("{}: ", self.definition.name)) {
            return words;
        }
        format!(
            "{} (check the installation's key, its account and the network, then apply again)",
            words.trim_end_matches('.')
        )
    }

    /// The version of `applying`, whose index is `index`, applied through `runs`: by
    /// the definition's runs, its program's packages installed first, or by its
    /// code, which answers what it did not do.
    fn applied(
        &self,
        runs: &Runs<'_>,
        applying: &Applying<'_>,
        index: &IndexMeta,
    ) -> SeamResult<Option<String>> {
        let Some(code) = &self.code else {
            let operation = runs.begin_installed()?;
            operation.run(&self.definition.apply, Some(applying))?;
            return Ok(None);
        };
        let operation = runs.begin()?;
        let handed = Handed {
            table: runs.table,
            installation: runs.installation,
            reach: self.reaching.reach(),
            repository: self.repository.as_ref().map_err(Clone::clone)?,
            source: &self.source,
            roles: Roles::new(&operation, Some(applying)),
        };
        let applied = Applied {
            version: applying.version,
            index,
            files: applying.files,
        };
        code.apply(&handed, &applied)
    }

    /// `undone`, one line of what the apply did not do for `version`, none where
    /// it did all, kept in place of an earlier one for the report that follows.
    fn kept(&self, installation: &Installation, version: &Verified, undone: Option<String>) {
        let mut kept = self.undone.borrow_mut();
        kept.remove(&installation.name);
        if let Some(said) = undone {
            let of = (version.index().clone(), said);
            kept.insert(installation.name.clone(), of);
        }
    }

    fn unread(&self, installation: &Installation, said: String) -> SeamError {
        let what = format!("what {} runs", Named(installation));
        SeamError::unreadable(&self.source, what, Some(said))
    }

    /// What `installation` runs, by the definition's read: the digest at
    /// its `index` pointer and the text at its `at`, read from the last
    /// run's answer; unreadable with the reason, never a guess.
    fn running(&self, installation: &Installation, given: &Given) -> SeamResult<Running> {
        let (read, answer) = self.answered(installation, given)?;
        let unread = |said: String| self.unread(installation, said);
        let at = |pointer: &str| {
            answer.pointer(pointer).ok_or_else(|| {
                unread(format!(
                    "the read's answer holds nothing at {pointer}: {}",
                    answer::shown(&answer.to_string())
                ))
            })
        };
        let digest = match at(&read.index)? {
            Value::String(text) => Digest::parse(text).ok(),
            _ => None,
        }
        .ok_or_else(|| {
            unread(format!(
                "the read's answer holds {} at {}, which is no digest",
                answer::shown(&answer.pointer(&read.index).unwrap().to_string()),
                read.index
            ))
        })?;
        let converged_at = match at(&read.at)? {
            // A time is a fact, whatever key stands in it. Other text can be a key.
            Value::String(text) if in_utc(text).is_some() => text.clone(),
            Value::String(text) => without_keys(text.clone()),
            other => {
                return Err(unread(format!(
                    "the read's answer holds {} at {}, which is no time as text",
                    answer::shown(&other.to_string()),
                    read.at
                )))
            }
        };
        Ok(Running {
            digest,
            converged_at,
            note: None,
        })
    }

    /// That `state`, where the program keeps the state of `installation`, holds none
    /// where timber finds it: in the version's own commit, in `runs`' worktree at
    /// it; in the checkout; or in a worktree that an earlier deploy left. Refused
    /// naming the place otherwise, since a deploy in a worktree of its own would not
    /// find that state, and would lose what it writes.
    fn holds_no_state(&self, runs: &Runs<'_>, state: &StateAt) -> SeamResult<()> {
        let committed = holds_a_file(&runs.checkout.join(&state.own));
        let committed =
            committed.then(|| format!("{} of the version's commit", state.own.display()));
        let checkout = || Some(self.checkout.bound.join(&state.own)).filter(|at| holds_a_file(at));
        let found = committed.or_else(|| {
            let found = checkout().or_else(|| state_of_another(&runs.checkout, &state.own));
            found.map(|at| at.display().to_string())
        });
        let Some(found) = found else {
            return Ok(());
        };
        Err(self.refused(format!(
            "the state of {} is in {found}, and the {} adapter deploys in a checkout of the \
             version's commit made for that deploy alone, which would not carry it on, so \
             everything would be made anew: have the program keep its state in a store that it \
             reaches from anywhere, move this state there, and publish a version of that commit; \
             where the program does so already, remove that folder",
            Named(runs.installation),
            self.definition.name
        )))
    }

    /// That the settings by which timber's own `cloudflare_workers` deploys name no
    /// build command; refused in words otherwise, with no credential held for a run
    /// yet. What a host's or a repository's definition of that name runs is its own.
    fn builds_nothing(&self, runs: &Runs<'_>) -> SeamResult<()> {
        if self.definition.origin != cloudflare_workers::ORIGIN {
            return Ok(());
        }
        let folder = runs.folder()?;
        wrangler::builds_nothing(&runs.checkout, &folder).map_err(|said| self.refused(said))
    }

    fn refused(&self, said: String) -> SeamError {
        SeamError::refused(&self.source, Why::Said, Some(said))
    }

    /// git run in the checkout, what it printed, trimmed.
    fn git(&self, args: &[&str]) -> SeamResult<String> {
        let checkout = self.checkout.now();
        let mut all = vec![OsStr::new("-C"), checkout.as_os_str()];
        all.extend(args.iter().map(OsStr::new));
        let ran = self.git.output(None, &all, GIT_REPOSITORY_ENV, &[], &[0])?;
        Ok(String::from_utf8_lossy(&ran.stdout).trim().to_string())
    }

    /// The revision that `index`, the version's, names; refused where it names
    /// none.
    fn revision_of<'a>(
        &self,
        index: &'a IndexMeta,
        version: &Verified,
    ) -> SeamResult<&'a Revision> {
        index.revision().ok_or_else(|| {
            self.refused(format!(
                "the index {} of version {} names no revision, and the {} adapter applies a \
                 version only in a checkout at its revision",
                version.index(),
                version.version(),
                self.definition.name
            ))
        })
    }

    /// The commit that the checkout is at.
    fn head(&self) -> SeamResult<String> {
        self.git(&["rev-parse", "HEAD"])
    }

    /// Whether the checkout is at `revision` with files of its own, as a bare
    /// repository has none: both by one run of git.
    fn has_the_files_of(&self, revision: &Revision) -> SeamResult<bool> {
        let printed = self.git(&["rev-parse", "--is-inside-work-tree", "HEAD"])?;
        Ok(printed.lines().eq(["true", revision.as_str()]))
    }

    /// Whether a tracked file of the checkout holds a change.
    fn changed(&self, git: &Tool) -> SeamResult<bool> {
        // With no lock, git writes no index, and a commit that the person makes
        // meanwhile goes on.
        let status = [
            "--no-optional-locks",
            "status",
            "--porcelain",
            "--untracked-files=no",
        ];
        let changed = git_with_no_hook(git, &self.checkout.now(), &status)?;
        Ok(!changed.stdout.trim_ascii().is_empty())
    }

    /// The runs from here on made in a worktree of the apply's own at `revision`,
    /// the one that it has where it is there already.
    fn in_own(&self, revision: &Revision, of: Of<'_>) -> SeamResult<()> {
        let has = |own: &Worktree| own.revision() == revision;
        if !self.own.borrow().as_ref().is_some_and(has) {
            let own = Worktree::of(&self.checkout.bound, revision, &of.git(&worktree::tool()))?;
            *self.own.borrow_mut() = Some(own);
        }
        Ok(())
    }

    /// The runs from here on made at the revision that `index` names: in a
    /// worktree of the apply's own, so that nothing of the person's checkout goes
    /// into the deploy, or in the checkout that was given in place of the bound
    /// one ([`Target::run_in`]), refused where that is at another revision or a
    /// tracked file of it holds a change. An index that names none is refused.
    /// git sees what the runs would see ([`held_back::git`]).
    fn at_revision(&self, index: &IndexMeta, version: &Verified, of: Of<'_>) -> SeamResult<()> {
        let name = &self.definition.name;
        let revision = self.revision_of(index, version)?;
        if self.checkout.instead.borrow().is_none() {
            return self.in_own(revision, of);
        }
        let head = self.head()?;
        if head != revision.as_str() {
            return Err(self.refused(format!(
                "the checkout {} is at {head}, and version {} is of {revision}: the {name} \
                 adapter applies a version only in a checkout at its revision",
                self.checkout.now().display(),
                version.version()
            )));
        }
        if self.changed(&of.git(&self.git))? {
            return Err(self.refused(format!(
                "the checkout {} holds a change to a tracked file, and the {name} adapter applies \
                 a version only from its revision as it landed",
                self.checkout.now().display()
            )));
        }
        Ok(())
    }

    /// A folder of the apply's own, `prefix` beginning its name, removed
    /// when it is dropped; unreadable naming `what` of `version` where it
    /// cannot be made.
    fn folder(&self, prefix: &str, what: &str, version: &Verified) -> SeamResult<TempDir> {
        tempfile::Builder::new()
            .prefix(prefix)
            .tempdir()
            .map_err(|e| {
                SeamError::unreadable(
                    &self.source,
                    format!("the {what} of version {}", version.version()),
                    Some(e.to_string()),
                )
            })
    }

    /// The version's notes, which `index` names, read through `store`, the
    /// version's, by digest and written to `notes.md` in `folder`, and
    /// that file; refused naming the version and its notes where the index
    /// names none or they are not UTF-8
    /// (a-versions-notes-are-rendered-by-the-version-rules-tool).
    fn notes(
        &self,
        store: &dyn Store,
        index: &IndexMeta,
        version: &Verified,
        folder: &Path,
    ) -> SeamResult<PathBuf> {
        let artifact = file_artifact::notes_of(index, NOTES, &self.source)?;
        let bytes = file_artifact::bytes(store, artifact, NOTES, &self.source)?;
        if let Err(e) = std::str::from_utf8(&bytes) {
            return Err(self.refused(format!(
                "the notes of version {} are not UTF-8, and the runs are handed them as text: {e}",
                version.version()
            )));
        }
        let file = folder.join("notes.md");
        fs::write(&file, bytes).map_err(|e| {
            SeamError::unreadable(
                &self.source,
                format!("{}", file_artifact::Named(artifact, NOTES)),
                Some(e.to_string()),
            )
        })?;
        Ok(file)
    }

    /// That `index` holds a file artifact of each output an output or an
    /// outputs setting of `table` names; refused naming the output and the
    /// version otherwise.
    fn holds_outputs(&self, table: &Table, index: &IndexMeta) -> SeamResult<()> {
        for value in table.settings.values() {
            for output in value.outputs() {
                file_artifact::artifact_of(index, output, WORDS, &self.source)?;
            }
        }
        Ok(())
    }
}

impl Target for Adapter {
    fn run_in(&self, checkout: Option<&Path>) {
        self.checkout.run_in(checkout);
    }

    fn asks(&self, person: bool) {
        self.asks.set(person);
    }

    /// The head the core handed, once the installation's table is read;
    /// no program is run.
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest> {
        Table::read(&self.definition, installation, &self.source)?;
        head()
    }

    /// The name of each credential the installation's `credentials` maps a variable to, each once, in order by name,
    /// read by the definition's reader, so a table naming credentials for
    /// an adapter that takes none is refused as desired refuses it. No
    /// credential is opened.
    fn credentials(&self, installation: &Installation) -> SeamResult<Vec<CredentialName>> {
        let table = Table::read(&self.definition, installation, &self.source)?;
        let names: BTreeSet<CredentialName> = table.credentials.into_values().collect();
        Ok(names.into_iter().collect())
    }

    /// As written; and for [`github_release::NAME`], timber's own or a
    /// host's, that GitHub Actions runs, with the job's own token for a
    /// credential that the table does not name
    /// (a-github-release-target-runs-gh-with-a-token-read-at-use). A
    /// repository's own definition reads its own settings.
    fn settings_handed(&self, written: &Value, runs: Option<&AppliedBy>) -> SeamResult<Value> {
        let mut settings = written.clone();
        let fills =
            !self.repositorys && self.definition.name == github_release::NAME && github::runs(runs);
        if let (true, Some(table)) = (fills, settings.as_object_mut()) {
            if !table.contains_key("credential") && !table.contains_key("credentials") {
                table.insert("credential".into(), github::JOB_TOKEN.into());
            }
        }
        Ok(settings)
    }

    /// Yes for an adapter named [`github_release::NAME`], whoever defines
    /// it, that GitHub Actions runs: the job's own token is its credential
    /// (a-github-release-target-runs-gh-with-a-token-read-at-use). No
    /// otherwise.
    fn run_gives_credentials(&self, runs: &AppliedBy) -> SeamResult<bool> {
        Ok(self.definition.name == github_release::NAME && github::runs(Some(runs)))
    }

    /// Each setting of the type `output` or `outputs`, by the
    /// definition's types alone, required where the definition gives it
    /// no default.
    fn outputs(&self, installation: &Installation) -> SeamResult<Vec<OutputSetting>> {
        let table = Table::read(&self.definition, installation, &self.source)?;
        Ok(self
            .definition
            .settings
            .iter()
            .filter(|(_, setting)| setting.kind.names_outputs())
            .map(|(key, setting)| OutputSetting {
                key: key.clone(),
                required: setting.default.is_none(),
                names: table.settings[key].outputs().to_vec(),
            })
            .collect())
    }

    /// As timber's own definition says, once the table is read; none for a
    /// host's or a repository's, whose own runs say where a version goes.
    fn place(&self, installation: &Installation) -> SeamResult<Option<TargetPlace>> {
        let table = Table::read(&self.definition, installation, &self.source)?;
        Ok(self.place.and_then(|place| place(installation, &table)))
    }

    /// Where the definition asks for the version's revision and reads what runs,
    /// the reads are made there: in the checkout where it is at that revision, has
    /// files of its own and no tracked file of it holds a change, and otherwise in the worktree that the
    /// apply then runs in. Another revision's program may name another place, and
    /// that place's answer is none of this installation's. A definition of the
    /// repository's own has each read made in the worktree, and a checkout given in
    /// place of the bound one is held to the revision here.
    fn starts(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()> {
        self.own.take();
        let reads = self.definition.read.is_some() || self.code.is_some();
        if !self.definition.at_revision || !reads {
            return Ok(());
        }
        let store = self.reaching.stores.open(version.store())?;
        let index = file_artifact::index(store.as_ref(), version, &self.source)?;
        let table = Table::read(&self.definition, installation, &self.source)?;
        let of = Of {
            table: &table,
            given,
        };
        let placed = self.checkout.instead.borrow().is_some();
        // A file that git does not track is none of the version's.
        if !placed && !self.repositorys {
            let revision = self.revision_of(&index, version)?;
            if self.has_the_files_of(revision)? && !self.changed(&of.git(&self.git))? {
                return self.builds_nothing(&self.runs(&table, installation, given));
            }
        }
        self.at_revision(&index, version, of)?;
        self.builds_nothing(&self.runs(&table, installation, given))
    }

    /// The apply's worktree goes away.
    fn ended(&self) {
        self.own.take();
    }

    /// The index the definition's read finds, or its code answers.
    fn current(&self, installation: &Installation, given: &Given) -> SeamResult<Digest> {
        if let Some(code) = &self.code {
            return self.coded(code.as_ref(), installation, given, |code, handed| {
                code.current(handed)
            });
        }
        self.running(installation, given)
            .map(|running| running.digest)
    }

    /// The digest that the read's answer holds at `move`, where the definition
    /// names that; none where the answer holds nothing or null there, as a
    /// tool answers that took no move. Unreadable where it holds anything else.
    fn last_taken(&self, installation: &Installation, given: &Given) -> SeamResult<Option<Digest>> {
        let named = |read: &definition::Read| read.last_move.is_some();
        if !self.definition.read.as_ref().is_some_and(named) {
            return Ok(None);
        }
        let (read, answer) = self.answered(installation, given)?;
        let pointer = read.last_move.as_deref().unwrap_or_default();
        let held = match answer.pointer(pointer) {
            None | Some(Value::Null) => return Ok(None),
            Some(held) => held,
        };
        let digest = held.as_str().and_then(|text| Digest::parse(text).ok());
        digest.map(Some).ok_or_else(|| {
            let held = answer::shown(&held.to_string());
            let said = format!("the read's answer holds {held} at {pointer}, which is no digest");
            self.unread(installation, said)
        })
    }

    /// The definition's runs, in order: the table read, the version's proof
    /// written, unreadable naming it where the version carries none that was
    /// read, the version's files written, its notes where
    /// the definition names them, and each output a setting
    /// names found among its files, each before any program runs; then a worktree
    /// made at the version's revision where the definition says so and the read
    /// before made none, refused where the program's `state` is in a folder, its
    /// program's packages installed there where it names `packages`, and the
    /// credentials held. The files, the notes and the proof are removed once the apply ends,
    /// and the worktree by [`ended`](Target::ended), but one in which the program
    /// left state, which the answer names. Its code,
    /// where it names one, applies the version through its runs by role.
    fn apply(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()> {
        let table = Table::read(&self.definition, installation, &self.source)?;
        self.repository_read()?;
        let proof = proof::Written::carried(version, &self.source)?;
        let store = self.reaching.stores.open(version.store())?;
        let index = file_artifact::index(store.as_ref(), version, &self.source)?;
        let files = self.folder("timber-files-", "files", version)?;
        file_artifact::written(store.as_ref(), &index, files.path(), WORDS, &self.source)?;
        let notes = match self.definition.names(&["notes"]) {
            true => {
                let folder = self.folder("timber-notes-", "notes", version)?;
                let file = self.notes(store.as_ref(), &index, version, folder.path())?;
                Some((folder, file))
            }
            false => None,
        };
        self.holds_outputs(&table, &index)?;
        if self.definition.at_revision {
            let of = Of {
                table: &table,
                given,
            };
            self.at_revision(&index, version, of)?;
        }
        let runs = self.runs(&table, installation, given);
        self.builds_nothing(&runs)?;
        if let Some(state) = runs.state()? {
            self.holds_no_state(&runs, &state)?;
            // The commit can hold the state of something else, which stays in git.
            let holds = holds_a_file(&runs.checkout.join(&state.any));
            let kept = if holds { &state.own } else { &state.any };
            worktree::keep_for(&runs.checkout, kept)?;
        }
        let applying = Applying {
            version,
            files: files.path(),
            notes: notes.as_ref().map(|(_, file)| file.as_path()),
            proof: proof.file(),
            asks: self.asks.get(),
        };
        let held_back = runs.held_back();
        let applied = self.applied(&runs, &applying, &index);
        let applied = applied.map_err(|not| held_back.beside(not));
        let left = worktree::state_left(&runs.checkout).map(|at| {
            format!(
                "the state that this deploy wrote is in {} alone, which timber keeps: move it to a \
                 store that the program reaches from anywhere before the next deploy",
                at.display()
            )
        });
        match applied {
            Ok(undone) => {
                held_back.say();
                let said: Vec<String> = undone.into_iter().chain(left).collect();
                let said = (!said.is_empty()).then(|| said.join("; "));
                self.kept(installation, version, said);
                Ok(())
            }
            Err(not) => Err(match left {
                Some(left) => saying(not, &left),
                None => not,
            }),
        }
    }

    /// Where its code keeps them for the installation's table.
    fn keeps_moves(&self, installation: &Installation) -> SeamResult<bool> {
        let Some(code) = &self.code else {
            return Ok(false);
        };
        let table = Table::read(&self.definition, installation, &self.source)?;
        Ok(code.keeps(&table))
    }

    /// By its code, once the version's proof is written and its index read, as
    /// for an apply; none of the version's files is.
    fn keep_moves(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()> {
        let Some(code) = &self.code else {
            return Ok(());
        };
        let table = Table::read(&self.definition, installation, &self.source)?;
        let repository = self.repository.as_ref().map_err(Clone::clone)?;
        let proof = proof::Written::carried(version, &self.source)?;
        let runs = self.runs(&table, installation, given);
        let operation = runs.begin()?;
        let store = self.reaching.stores.open(version.store())?;
        let index = file_artifact::index(store.as_ref(), version, &self.source)?;
        let files = self.folder("timber-files-", "files", version)?;
        let applying = Applying {
            version,
            files: files.path(),
            notes: None,
            proof: proof.file(),
            asks: false,
        };
        let handed = Handed {
            table: &table,
            installation,
            reach: self.reaching.reach(),
            repository,
            source: &self.source,
            roles: Roles::new(&operation, Some(&applying)),
        };
        let applied = Applied {
            version,
            index: &index,
            files: files.path(),
        };
        let undone = code.keep(&handed, &applied)?;
        self.kept(installation, version, undone);
        Ok(())
    }

    /// The index and the moment the definition's read finds, or its code
    /// answers, with what the apply before it did not do for that index.
    fn report(&self, installation: &Installation, given: &Given) -> SeamResult<Running> {
        let running = match &self.code {
            Some(code) => self.coded(code.as_ref(), installation, given, |code, handed| {
                code.report(handed)
            }),
            None => self.running(installation, given),
        }?;
        let undone = self.undone.borrow();
        let undone = undone.get(&installation.name);
        let undone = undone.filter(|(of, _)| *of == running.digest);
        let note = running
            .note
            .or_else(|| undone.map(|(_, said)| said.clone()));
        Ok(Running { note, ..running })
    }
}

/// `not` with `said` on a line of its own after the words that it gave.
fn saying(mut not: SeamError, said: &str) -> SeamError {
    let words = match &mut not {
        SeamError::Absent(_) => return not,
        SeamError::Refused(r) => &mut r.said,
        SeamError::Unreadable(u) => &mut u.said,
    };
    *words = Some(match words.take() {
        Some(gave) => format!("{}\n{said}", gave.trim_end()),
        None => said.to_string(),
    });
    not
}

/// What matters of what a program said, on one line: the line that gives its
/// service's error code, where one does, and else its first line; with no
/// colour, and without the mark that wrangler begins an error by.
fn matters(said: &str) -> String {
    let mut plain = String::new();
    let mut chars = said.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.next_if_eq(&'[').is_some() {
            // The sequence ends with its first letter.
            chars.by_ref().find(char::is_ascii_alphabetic);
        } else {
            plain.push(c);
        }
    }
    let mut lines = plain.lines().map(str::trim).filter(|line| !line.is_empty());
    let first = lines.clone().next().unwrap_or_default();
    let line = lines.find(|line| line.contains("[code: ")).unwrap_or(first);
    let line = line.trim_start_matches("\u{2718} ");
    line.trim_start_matches("[ERROR] ").to_string()
}

/// Where a definition the repository writes is written, as an answer names
/// it.
pub const REPOSITORY: &str = "the repository's .config/timber.toml";

/// A binding of what a target reads a version through, opened for each
/// target made, since a store is not shared.
pub type Binder = Box<dyn Fn() -> SeamResult<Reaching>>;

/// The maker of targets from the repository's definitions, bound for
/// apply: each definition the policy carries read through the one reader,
/// and the [`Adapter`] over it, in the checkout and its repository,
/// reading each version through what `reaching` binds for it (timber-meets-each-system-through-an-adapter,
/// a-published-version-stays-where-it-was-published).
pub struct Made {
    reaching: Binder,
    checkout: Checkout,
    asks: Rc<Cell<bool>>,
    repository: SeamResult<RepositoryName>,
}

impl Made {
    pub fn new(reaching: Binder, checkout: &Path, repository: SeamResult<RepositoryName>) -> Made {
        Made {
            reaching,
            checkout: Checkout::of(checkout),
            asks: Rc::default(),
            repository,
        }
    }
}

impl Adapters for Made {
    fn run_in(&self, checkout: Option<&Path>) {
        self.checkout.run_in(checkout);
    }

    fn asks(&self, person: bool) {
        self.asks.set(person);
    }

    /// The adapter over `definition`, or unreadable naming
    /// `[adapters.<name>]` with the reader's words, before any store is
    /// opened or program run.
    fn defined(&self, name: &TargetProfile, definition: &Value) -> SeamResult<Box<dyn Target>> {
        let source = Source::new(Seam::Target, name.as_str());
        let table = format!("[adapters.{name}]");
        let unreadable = |said: String| SeamError::unreadable(&source, table.clone(), Some(said));
        let written: toml::Table = serde_json::from_value(definition.clone()).map_err(|e| {
            unreadable(format!(
                "{table} in {REPOSITORY} is no table of a definition: {e}"
            ))
        })?;
        let mut definition =
            definition::read(&written, name.as_str(), REPOSITORY).map_err(unreadable)?;
        // The version's checks and its approval speak of the version's files alone,
        // so no other file of the repository is run.
        definition.at_revision = true;
        let adapter = Adapter::new(
            definition,
            &self.checkout.bound,
            self.repository.clone(),
            (self.reaching)()?,
        );
        Ok(Box::new(Adapter {
            checkout: self.checkout.clone(),
            asks: self.asks.clone(),
            repositorys: true,
            ..adapter
        }))
    }
}
