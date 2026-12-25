//! A tool told by the program that the repository's definition names, run as
//! written in the checkout, with no shell and no terminal. The deploy comes
//! in variables: an apply's own, and [`DRIVE`] to [`WHY`], each unset where
//! it has no value, and none of them the host's.

use std::cell::OnceCell;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use serde::Deserialize;
use tempfile::TempDir;
use timber_seams::{utc, Deploy, DeployState, Given, Seam, SeamResult, Source, Stores, Verified};

use super::{exited, key_of, said, Bound, Told};
use crate::profiles::run::Tool;
use crate::profiles::target::adapter::definition::Handed;
use crate::profiles::target::adapter::runs::{now, Held, DROPPED};
use crate::profiles::target::file_artifact::{index, written, Words};

const DRIVE: &str = "TIMBER_DRIVE";
const INSTALLATION: &str = "TIMBER_INSTALLATION";
const CHANNEL: &str = "TIMBER_CHANNEL";
const STATE: &str = "TIMBER_STATE";
const ADDRESS: &str = "TIMBER_ADDRESS";
const RUN: &str = "TIMBER_RUN";
const WHY: &str = "TIMBER_WHY";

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

/// The program of one tool, for one deploy.
pub(super) struct Program<'a> {
    bound: &'a Bound,
    deploy: Deploy,
    tool: Tool,
    args: Vec<String>,
    /// The variable that the key is handed in, and the key.
    key: Option<(String, Held)>,
    /// The key's own name, a variable that the program does not see.
    named: Option<String>,
    source: Source,
    /// The version's files, written before the program is first run.
    files: Option<TempDir>,
    /// The read of them that goes on, where the last wait for it ended
    /// first.
    reading: Option<Reading>,
    at: OnceCell<String>,
}

/// A read of a version's files on a thread of its own: the folder that it
/// writes them in, and its answer. A read cannot be ended from outside, so
/// one that hangs holds its own thread alone, which ends with the process;
/// and one whose folder is gone ends at its next file.
struct Reading {
    folder: TempDir,
    answer: Receiver<SeamResult<()>>,
}

/// The files of `version` written in `folder`, read by digest through
/// `stores`.
fn write(
    stores: &dyn Stores,
    version: &Verified,
    folder: &Path,
    source: &Source,
) -> SeamResult<()> {
    let store = stores.open(version.store())?;
    let index = index(store.as_ref(), version, source)?;
    written(store.as_ref(), &index, folder, WORDS, source)
}

impl<'a> Program<'a> {
    /// The program that `tell` names, told of `deploy` with `given`; or why
    /// it cannot be run.
    pub fn of(
        bound: &'a Bound,
        tell: &serde_json::Value,
        deploy: &Deploy,
        given: Given,
    ) -> Result<Program<'a>, String> {
        let tell: Tell = serde_json::from_value(tell.clone()).map_err(|e| e.to_string())?;
        let mut run = tell.program.into_iter();
        let program = run.next().ok_or("its definition names no program")?;
        let source = Source::new(Seam::Target, program.clone());
        let mut named = None;
        let mut key = None;
        if let (Some(how), Some(variable)) = (tell.credentials, tell.credential) {
            let (name, _) = key_of(&given).ok_or("its program takes a key, and it has none")?;
            let how = match how {
                How::Path => Handed::Path,
                How::Value => Handed::Value,
            };
            let held = Held::of(how, &given, name, &deploy.installation, &source);
            key = Some((variable, held.map_err(|not| said(&not))?));
            named = Some(name.to_string());
        }
        Ok(Program {
            bound,
            deploy: deploy.clone(),
            tool: Tool::new(program, source.clone()),
            args: run.collect(),
            key,
            named,
            source,
            files: None,
            reading: None,
            at: OnceCell::new(),
        })
    }

    /// A read of the version's files, begun, into a folder of their own.
    fn begun(&self) -> std::io::Result<Reading> {
        let folder = tempfile::Builder::new().prefix("timber-files-").tempdir()?;
        let (tells, answer) = mpsc::channel();
        let stores = (self.bound.stores)();
        let (version, source) = (self.deploy.version.clone(), self.source.clone());
        let at = folder.path().to_path_buf();
        std::thread::Builder::new()
            .name("timber-files".into())
            .spawn(move || {
                // No one waits for the answer once the telling is over.
                let _ = tells.send(write(stores().as_ref(), &version, &at, &source));
            })?;
        Ok(Reading { folder, answer })
    }

    /// Each variable that the program is given, beside the host's.
    fn variables(&self, state: &DeployState, files: &OsStr) -> Vec<(String, OsString)> {
        let deploy = &self.deploy;
        let version = &deploy.version;
        let why = match state {
            DeployState::Failed { why } => Some(why.to_string()),
            DeployState::Started | DeployState::Succeeded => None,
        };
        let at = self.at.get_or_init(|| utc(now()));
        let mut set: Vec<(String, OsString)> = [
            ("TIMBER_INDEX", Some(version.index().to_string())),
            ("TIMBER_VERSION", Some(version.version().to_string())),
            ("TIMBER_TAG", Some(version.tag().to_string())),
            ("TIMBER_AT", Some(at.clone())),
            (DRIVE, Some(self.bound.drive.clone())),
            (INSTALLATION, Some(deploy.installation.to_string())),
            (CHANNEL, Some(deploy.channel.to_string())),
            (STATE, Some(state.as_str().to_string())),
            (ADDRESS, deploy.address.as_ref().map(ToString::to_string)),
            (RUN, self.bound.run.clone()),
            (WHY, why),
        ]
        .into_iter()
        .filter_map(|(name, value)| Some((name.to_string(), value?.into())))
        .collect();
        set.push(("TIMBER_FILES".into(), files.to_os_string()));
        if let Some((variable, held)) = &self.key {
            set.push((variable.clone(), held.as_os_str().to_os_string()));
        }
        set
    }
}

impl Told for Program<'_> {
    /// The version's files written, once for the telling. A read that is not
    /// done within `left` goes on, and the next state waits for that one.
    fn ready(&mut self, left: &dyn Fn() -> Duration) -> Result<(), String> {
        if self.files.is_some() {
            return Ok(());
        }
        let files = format!("the files of version {}", self.deploy.version.version());
        let reading = match self.reading.take() {
            Some(reading) => reading,
            None => self.begun().map_err(|e| format!("{files}: {e}"))?,
        };
        match reading.answer.recv_timeout(left()) {
            Ok(Ok(())) => {
                self.files = Some(reading.folder);
                Ok(())
            }
            Ok(Err(not)) => Err(said(&not)),
            Err(RecvTimeoutError::Timeout) => {
                self.reading = Some(reading);
                Err(format!("{files} were not read in time"))
            }
            Err(RecvTimeoutError::Disconnected) => {
                Err(format!("the read of {files} ended with no answer"))
            }
        }
    }

    fn told(&mut self, state: &DeployState, left: &dyn Fn() -> Duration) -> Result<(), String> {
        let files = self.files.as_ref();
        let files = files.ok_or("the version's files are not written")?;
        let set = self.variables(state, files.path().as_os_str());
        let set: Vec<(&str, &OsStr)> = set
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_os_str()))
            .collect();
        let mut drop = vec![DROPPED];
        drop.extend(self.named.as_deref());
        let ran = self
            .tool
            .within(left(), &self.bound.checkout, &self.args, &drop, &set)?;
        exited(ran).map(|_| ())
    }
}
