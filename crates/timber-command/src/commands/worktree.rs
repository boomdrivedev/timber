//! A checkout of one revision for one act: a detached worktree under the
//! repository's common git directory, removed when it is dropped. An apply of
//! every open bolt puts each version out from one, since an adapter can ask for
//! a checkout at the version's revision and the person's is at one alone
//! (each-bolt-moves-an-alpha-channel-of-its-own). It holds what the revision
//! holds and nothing that git does not track, and the checkout it is made of
//! stays as it is.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use tempfile::TempDir;
use timber_seams::{Revision, Seam, SeamError, SeamResult, Source};

use crate::profiles::run::{Tool, GIT_REPOSITORY_ENV};

pub struct Worktree {
    of: PathBuf,
    /// The folder that holds the worktree, no other act's.
    folder: TempDir,
}

impl Worktree {
    /// The worktree of `revision`, of the repository whose checkout is at `of`;
    /// unreadable, with git's words, where git makes none.
    pub fn of(of: &Path, revision: &Revision) -> SeamResult<Worktree> {
        let asked = ["rev-parse", "--path-format=absolute", "--git-common-dir"];
        let common = git(of, &asked.map(OsStr::new))?;
        let kept = Path::new(&common).join("timber").join("previews");
        let folder = std::fs::create_dir_all(&kept)
            .and_then(|()| tempfile::Builder::new().prefix("at-").tempdir_in(&kept))
            .map_err(|e| {
                let what = format!("a folder in {} for {revision}", kept.display());
                SeamError::unreadable(&source(), what, Some(e.to_string()))
            })?;
        let made = Worktree {
            of: of.to_path_buf(),
            folder,
        };
        git(
            of,
            &[
                OsStr::new("worktree"),
                OsStr::new("add"),
                OsStr::new("--quiet"),
                OsStr::new("--detach"),
                made.path().as_os_str(),
                OsStr::new(revision.as_str()),
            ],
        )?;
        Ok(made)
    }

    /// Where the revision's files are.
    pub fn path(&self) -> PathBuf {
        self.folder.path().join("checkout")
    }
}

impl Drop for Worktree {
    /// git forgets the worktree, and its folder goes with it. One that git will
    /// not remove changes no answer of the act that is over: git forgets it at
    /// its next prune, once its folder is gone.
    fn drop(&mut self) {
        let path = self.path();
        let remove = ["worktree", "remove", "--force"].map(OsStr::new);
        let _ = git(&self.of, &[&remove[..], &[path.as_os_str()]].concat());
    }
}

/// git run in the checkout at `at`, what it printed, trimmed.
fn git(at: &Path, args: &[&OsStr]) -> SeamResult<String> {
    let all = [&[OsStr::new("-C"), at.as_os_str()], args].concat();
    let ran = Tool::new("git", source()).output(None, &all, GIT_REPOSITORY_ENV, &[], &[0])?;
    Ok(String::from_utf8_lossy(&ran.stdout).trim().to_string())
}

fn source() -> Source {
    Source::new(Seam::Host, "git")
}
