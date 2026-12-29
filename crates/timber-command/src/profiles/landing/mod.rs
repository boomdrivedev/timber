//! The landing seam's profiles, and the binding of the one the host's
//! `[landing]` names.

pub mod branch;
#[cfg(test)]
pub(crate) mod checkout;
mod copy;
mod remote;
pub mod sluice;
mod whole;

use std::path::Path;

use serde::Deserialize;
use timber_seams::{Landing, Seam, SeamError, SeamResult, Source};

use crate::bindings::Table;
use crate::profiles::run::{Tool, GIT_REPOSITORY_ENV};
use branch::PlainBranch;
use sluice::Sluice;

/// The file a repository set up for sluice holds in its tree.
pub const SLUICE_FILE: &str = ".config/sluice.toml";

/// What `[landing]`'s profile is given: the remote that holds the
/// landing's records, or the branches, where one is bound.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Options {
    remote: Option<String>,
}

/// The landing `[landing]` names (the-host-binds-its-seams-in-one-file)
/// over the repository at `repository`: `sluice` or `branch`, each with
/// its optional remote; unreadable naming any other key, or an option
/// neither reads.
pub fn bind(table: &Table, repository: &Path) -> SeamResult<Box<dyn Landing>> {
    match table.key() {
        "sluice" => {
            let options: Options = table.options()?;
            Ok(Box::new(Sluice::new(repository, options.remote)))
        }
        "branch" => {
            let options: Options = table.options()?;
            Ok(Box::new(PlainBranch::new(repository, options.remote)))
        }
        _ => Err(table.unknown(&["sluice", "branch"])),
    }
}

/// The remote a checkout is cloned from, by git's own default name.
pub const ORIGIN: &str = "origin";

/// The landing a host binds where its file at `file` names no `[landing]`
/// (the-host-binds-its-seams-in-one-file), over the repository at
/// `repository`: sluice where the repository is set up for it, its `HEAD`
/// commit holding [`SLUICE_FILE`], read with git from that commit and
/// never from the working tree
/// (the-policy-is-read-from-a-landed-revision); the plain branch
/// otherwise, a `HEAD` naming no commit yet among them; either over
/// [`given_remote`]'s remote, which it answers beside the landing, so the
/// drive store keeps the records of the repository the landing reads.
/// Unreadable with git's
/// words where git cannot open the repository
/// (absent-refused-and-unreadable-are-three-answers), and as
/// [`given_remote`] answers.
pub fn given(file: &Path, repository: &Path) -> SeamResult<(Box<dyn Landing>, Option<String>)> {
    let sluice = set_up_for_sluice(repository)?;
    let remote = remote_of(file, repository, &source(sluice))?;
    let landing: Box<dyn Landing> = if sluice {
        Box::new(Sluice::new(repository, remote.clone()))
    } else {
        Box::new(PlainBranch::new(repository, remote.clone()))
    };
    Ok((landing, remote))
}

/// The remote of the landing a host binds where its file at `file` names
/// no `[landing]`, in the checkout at `repository`
/// (the-host-binds-its-seams-in-one-file): [`ORIGIN`] where the checkout
/// has it, its one remote where it has one of another name, and none
/// where it has none, the repository's own refs then read. Unreadable
/// naming the checkout, every remote in git's order and `[landing]` in
/// the file where it has several and none is [`ORIGIN`]
/// (absent-refused-and-unreadable-are-three-answers), and with git's
/// words where git cannot list them.
pub fn given_remote(file: &Path, repository: &Path) -> SeamResult<Option<String>> {
    remote_of(file, repository, &source(set_up_for_sluice(repository)?))
}

/// Whether the repository at `repository` is set up for sluice: its
/// `HEAD` commit holds [`SLUICE_FILE`].
fn set_up_for_sluice(repository: &Path) -> SeamResult<bool> {
    let git = Tool::new("git", source(true));
    let object = format!("HEAD:{SLUICE_FILE}");
    let held = git.output(
        None,
        &[
            "-C",
            &repository.display().to_string(),
            "rev-parse",
            "--verify",
            "--quiet",
            &object,
        ],
        GIT_REPOSITORY_ENV,
        &[],
        &[0, 1],
    )?;
    Ok(held.code == Some(0))
}

/// The source of the given landing's answers: sluice's where `sluice`,
/// the plain branch's otherwise.
fn source(sluice: bool) -> Source {
    Source::new(Seam::Landing, if sluice { "sluice" } else { "branch" })
}

/// [`given_remote`]'s answer, as the landing of `source` answers it.
fn remote_of(file: &Path, repository: &Path, source: &Source) -> SeamResult<Option<String>> {
    let git = Tool::new("git", source.clone());
    let listed = git.output(
        None,
        &["-C", &repository.display().to_string(), "remote"],
        GIT_REPOSITORY_ENV,
        &[],
        &[0],
    )?;
    let remotes: Vec<String> = String::from_utf8_lossy(&listed.stdout)
        .lines()
        .map(str::trim)
        .filter(|remote| !remote.is_empty())
        .map(str::to_string)
        .collect();
    if remotes.iter().any(|remote| remote == ORIGIN) {
        return Ok(Some(ORIGIN.to_string()));
    }
    match remotes.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(one.clone())),
        several => Err(SeamError::unreadable(
            source,
            format!(
                "the landing remote of the checkout at {}",
                repository.display()
            ),
            Some(format!(
                "the checkout has the remotes {}, none of them {ORIGIN}; name one in \
                 [landing] remote of {}",
                several.join(", "),
                file.display()
            )),
        )),
    }
}

/// The remote `[landing]`'s profile is given, none where it names none;
/// unreadable as [`bind`] answers it.
pub fn remote(table: &Table) -> SeamResult<Option<String>> {
    match table.key() {
        "sluice" | "branch" => Ok(table.options::<Options>()?.remote),
        _ => Err(table.unknown(&["sluice", "branch"])),
    }
}
