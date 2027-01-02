//! A tool told by the program that the repository's definition names, run as
//! written, with no shell and no terminal, in a folder of its own that holds the
//! files of the version's commit, wherever the checkout is, so what is handed the
//! tool's key is what the version was judged with. The deploy comes
//! in variables: an apply's own, [`PROOF`] among them, and [`DRIVE`] to
//! [`ISSUES`], each unset where it has no value, and none of them the host's. Of the host's
//! it sees the few that every program of an adapter sees and those that the
//! integration's own table names in `pass_env`, less, for a version that a bolt
//! wrote, each credential that the policy names. A definition passes nothing.
//! At `inactive` those of the version are the ones of the version before, with
//! no file and no proof.

use std::cell::OnceCell;
use std::ffi::{OsStr, OsString};
use std::io::ErrorKind;
use std::time::Duration;

use serde::Deserialize;
use tempfile::TempDir;
use timber_seams::{
    utc, Deploy, DeployState, Digest, Given, IndexMeta, IntegrationName, IssueKey, Seam, SeamError,
    SeamResult, Source, Store, ToolTold, Version, Why,
};

use super::{exited, key_of, said, Bound, Folder, Told};
use crate::profiles::run::{last_line, Ran, Tool};
use crate::profiles::target::adapter::definition::Handed;
use crate::profiles::target::adapter::held_back;
use crate::profiles::target::adapter::proof::{Written, PROOF};
use crate::profiles::target::adapter::runs::{now, Held, DROPPED};
use crate::profiles::target::file_artifact::{index, written, Words};

const DRIVE: &str = "TIMBER_DRIVE";
const INSTALLATION: &str = "TIMBER_INSTALLATION";
const CHANNEL: &str = "TIMBER_CHANNEL";
const STATE: &str = "TIMBER_STATE";
const ADDRESS: &str = "TIMBER_ADDRESS";
const RUN: &str = "TIMBER_RUN";
const WHY: &str = "TIMBER_WHY";
const ISSUES: &str = "TIMBER_ISSUES";
const FILES: &str = "TIMBER_FILES";

/// What is said after the last words of a program that found no file or no package:
/// what it looked for may be in the checkout alone, and the last line of such a
/// program seldom says so.
const FOLDER: &str = "; it ran in a folder of the version's commit, which holds what git tracks \
                      alone, so no installed package is there and no file that git ignores";

/// The words by which the system, and the runtimes that a program is written for, say
/// that a file or a package is not there.
const MISSING: [&str; 7] = [
    "No such file",
    "ENOENT",
    "Cannot find module",
    "Cannot find package",
    "Module not found",
    "ModuleNotFoundError",
    "cannot load such file",
];

/// Whether `ran`, which failed, said that a file or a package was not there, in what
/// its last words are of. A program that `env` finds on no `PATH` is missing from no
/// folder.
fn misses_a_file(ran: &Ran) -> bool {
    let misses = |said: &str| {
        let mut lines = said.lines().filter(|line| !line.starts_with("env: "));
        lines.any(|line| MISSING.iter().any(|words| line.contains(words)))
    };
    match last_line(&ran.stderr) {
        Some(_) => ran.facts.say(misses),
        None => misses(&String::from_utf8_lossy(&ran.stdout)),
    }
}

const WORDS: Words = Words {
    file: "file",
    carries: "file",
};

/// `[adapters.<name>.tells.deployment]`, as the policy's reader held it to
/// its form.
#[derive(Deserialize)]
struct Tell {
    program: Vec<String>,
    #[serde(default)]
    credentials: Option<How>,
    #[serde(default)]
    credential: Option<String>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum How {
    Path,
    Value,
}

/// What the program sees of the version that a state is of.
struct Of<'a> {
    version: &'a Version,
    index: &'a Digest,
    tag: &'a str,
    /// None where they are not known, which the run says.
    issues: Option<&'a [IssueKey]>,
}

/// The program of one tool, for one deploy.
pub(super) struct Program<'a> {
    bound: &'a Bound,
    integration: IntegrationName,
    deploy: Deploy,
    tool: Tool,
    /// Whether the program is named by a path, and so one of its folder's own.
    is_a_path: bool,
    args: Vec<String>,
    /// The variable that the key is handed in, and the key.
    key: Option<(String, Held)>,
    /// The variables that the program does not see, whoever names them: timber's own,
    /// the key's own name and, for a bolt's version, each credential of the policy.
    dropped: Vec<String>,
    source: Source,
    /// Those of the integration's `pass_env` that the version may see.
    pass_env: Vec<String>,
    /// The version's folder, which the program runs in, made before its first run.
    folder: Option<Folder>,
    /// The version's index, once it was read.
    index: OnceCell<IndexMeta>,
    /// The version's files, written before the program is first run.
    files: Option<TempDir>,
    /// The version's proof, written before the program is first run, none
    /// where the version carries none that was read.
    proof: Option<Written>,
    at: OnceCell<String>,
}

impl<'a> Program<'a> {
    /// The program that `tell` names, by which `told` is told of `deploy`
    /// with `given`; or why it cannot be run.
    pub fn of(
        bound: &'a Bound,
        told: &ToolTold,
        tell: &serde_json::Value,
        deploy: &Deploy,
        given: Given,
    ) -> Result<Program<'a>, String> {
        let tell: Tell = serde_json::from_value(tell.clone()).map_err(|e| e.to_string())?;
        let mut run = tell.program.into_iter();
        let program = run.next().ok_or("its definition names no program")?;
        let source = Source::new(Seam::Target, program.clone());
        let mut dropped = vec![DROPPED.to_string()];
        dropped.extend(
            given
                .withheld()
                .into_iter()
                .flatten()
                .map(ToString::to_string),
        );
        let pass_env = held_back::passed(&told.pass_env, &given);
        let pass_env: Vec<String> = pass_env.into_iter().map(str::to_string).collect();
        let mut key = None;
        if let (Some(how), Some(variable)) = (tell.credentials, tell.credential) {
            let (name, _) = key_of(&given).ok_or("its program takes a key, and it has none")?;
            let how = match how {
                How::Path => Handed::Path,
                How::Value => Handed::Value,
            };
            let held = Held::of(how, &given, name, &deploy.installation, &source);
            key = Some((variable, held.map_err(|not| said(&not))?));
            dropped.push(name.to_string());
        }
        Ok(Program {
            bound,
            integration: told.integration.clone(),
            deploy: deploy.clone(),
            is_a_path: program.contains('/'),
            tool: Tool::new(program, source.clone()).seeing(&pass_env),
            pass_env,
            folder: None,
            index: OnceCell::new(),
            args: run.collect(),
            key,
            dropped,
            source,
            files: None,
            proof: None,
            at: OnceCell::new(),
        })
    }

    /// The version's files in a folder of their own, read by digest from a
    /// store whose every read is over in `limit`.
    fn written(&self, limit: Duration) -> SeamResult<TempDir> {
        let version = &self.deploy.version;
        let unmade = |e: std::io::Error| {
            let what = format!("the files of version {}", version.version());
            SeamError::unreadable(&self.source, what, Some(e.to_string()))
        };
        let folder = tempfile::Builder::new()
            .prefix("timber-files-")
            .tempdir()
            .map_err(unmade)?;
        let store = (self.bound.stores)(limit).open(version.store())?;
        let index = self.index_in(store.as_ref())?;
        written(store.as_ref(), index, folder.path(), WORDS, &self.source)?;
        Ok(folder)
    }

    /// The version's index, read from `store` where it was not yet.
    fn index_in(&self, store: &dyn Store) -> SeamResult<&IndexMeta> {
        if self.index.get().is_none() {
            let read = index(store, &self.deploy.version, &self.source)?;
            let _ = self.index.set(read);
        }
        Ok(self.index.get().expect("the index was read"))
    }

    /// The folder of the version deployed, at the revision that its index names.
    fn placed(&self, limit: Duration) -> SeamResult<Folder> {
        let version = &self.deploy.version;
        let index = match self.index.get() {
            Some(index) => index,
            None => {
                let store = (self.bound.stores)(limit).open(version.store())?;
                self.index_in(store.as_ref())?
            }
        };
        let revision = index.revision().ok_or_else(|| {
            let said = format!(
                "the index {} of version {} names no revision, and a tell's program runs in the \
                 files of the version's",
                version.index(),
                version.version()
            );
            SeamError::refused(&self.source, Why::Said, Some(said))
        })?;
        (self.bound.folders)(revision, &self.pass_env)
    }

    /// Has the version's folder made, where no state before had it.
    fn place(&mut self, left: &dyn Fn() -> Duration) -> Result<(), String> {
        if self.folder.is_none() {
            let folder = self.placed(left()).map_err(|not| {
                format!(
                    "it was told nothing of this state, since the version's folder was not made: {}",
                    said(&not)
                )
            })?;
            self.folder = Some(folder);
        }
        Ok(())
    }

    /// The version that `state` is of: the one before at `inactive`, and the
    /// deploy's at any other.
    fn version_of<'s>(&'s self, state: &'s DeployState) -> Of<'s> {
        if let DeployState::Inactive { before } = state {
            return Of {
                version: &before.version,
                index: &before.index,
                tag: &before.tag,
                issues: before.issues.as_deref().ok(),
            };
        }
        let version = &self.deploy.version;
        Of {
            version: version.version(),
            index: version.index(),
            tag: version.tag(),
            issues: version.issues().ok(),
        }
    }

    /// Each variable that the program is given, beside the host's.
    fn variables(&self, state: &DeployState, files: Option<&OsStr>) -> Vec<(String, OsString)> {
        let deploy = &self.deploy;
        let of = self.version_of(state);
        let why = match state {
            DeployState::Failed { why } => Some(why.to_string()),
            DeployState::Started | DeployState::Succeeded | DeployState::Inactive { .. } => None,
        };
        let issues = of.issues.filter(|issues| !issues.is_empty());
        let issues = issues.map(|issues| {
            let issues: Vec<String> = issues.iter().map(ToString::to_string).collect();
            issues.join(" ")
        });
        let at = self.at.get_or_init(|| utc(now()));
        let mut set: Vec<(String, OsString)> = [
            ("TIMBER_INDEX", Some(of.index.to_string())),
            ("TIMBER_VERSION", Some(of.version.to_string())),
            ("TIMBER_TAG", Some(of.tag.to_string())),
            ("TIMBER_AT", Some(at.clone())),
            (DRIVE, Some(self.bound.drive.clone())),
            (INSTALLATION, Some(deploy.installation.to_string())),
            (CHANNEL, Some(deploy.channel.to_string())),
            (STATE, Some(state.as_str().to_string())),
            (ADDRESS, deploy.address.as_ref().map(ToString::to_string)),
            (RUN, self.bound.run.clone()),
            (WHY, why),
            (ISSUES, issues),
        ]
        .into_iter()
        .filter_map(|(name, value)| Some((name.to_string(), value?.into())))
        .collect();
        set.extend(files.map(|files| (FILES.to_string(), files.to_os_string())));
        if !matches!(state, DeployState::Inactive { .. }) {
            let proof = self.proof.as_ref().map(|proof| proof.file().into());
            set.extend(proof.map(|file| (PROOF.to_string(), file)));
        }
        if let Some((variable, held)) = &self.key {
            set.push((variable.clone(), held.as_os_str().to_os_string()));
        }
        set
    }
}

impl Told for Program<'_> {
    /// The proof that the version carries and its files written, once for the
    /// telling: a later state writes either again only where no state before
    /// it had it. The store is asked nothing for the proof. `inactive` needs
    /// neither, since a store may no longer hold those of the version before;
    /// the run says here, once, where that version's issues are not known. Each
    /// state is told from the folder of the version deployed, made once.
    fn ready(&mut self, state: &DeployState, left: &dyn Fn() -> Duration) -> Result<(), String> {
        if let DeployState::Inactive { before } = state {
            if let Err(not) = &before.issues {
                let (bound, version) = (self.bound, &before.version);
                bound.say_no_issues(&self.integration, version, not);
            }
            return self.place(left);
        }
        let version = &self.deploy.version;
        if let (None, Some(Ok(proof))) = (&self.proof, version.proof()) {
            let written = Written::of(proof, version, &self.source);
            self.proof = Some(written.map_err(|not| {
                let not = said(&not);
                format!("it was told nothing of this state, since the version's proof was not written: {not}")
            })?);
        }
        if self.files.is_some() {
            return self.place(left);
        }
        const UNTOLD: &str =
            "it was told nothing of this state, since the version's files were not read";
        match self.written(left()) {
            Ok(files) => {
                self.files = Some(files);
                self.place(left)
            }
            Err(_) if left().is_zero() => Err(format!("{UNTOLD} in a minute")),
            Err(not) => Err(format!("{UNTOLD}: {}", said(&not))),
        }
    }

    fn told(&mut self, state: &DeployState, left: &dyn Fn() -> Duration) -> Result<(), String> {
        let files = match state {
            DeployState::Inactive { .. } => None,
            _ => {
                let files = self.files.as_ref();
                Some(files.ok_or("the version's files are not written")?.path())
            }
        };
        let folder = self.folder.as_ref();
        let folder = folder.ok_or("the version's folder is not made")?;
        let set = self.variables(state, files.map(|files| files.as_os_str()));
        let set: Vec<(&str, &OsStr)> = set
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_os_str()))
            .collect();
        let drop: Vec<&str> = self.dropped.iter().map(String::as_str).collect();
        let ran = self
            .tool
            .limited(left(), &folder.at, &self.args, &drop, &set);
        let ran = ran.map_err(|e| {
            // One that no PATH has is missing from no folder of the version's.
            let of_the_folder = e.kind() == ErrorKind::NotFound && self.is_a_path;
            let folder = if of_the_folder { FOLDER } else { "" };
            format!("{e}{folder}")
        })?;
        let folder = if misses_a_file(&ran) { FOLDER } else { "" };
        exited(ran)
            .map(|_| ())
            .map_err(|last| format!("{last}{folder}"))
    }
}
