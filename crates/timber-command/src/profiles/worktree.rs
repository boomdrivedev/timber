//! A checkout of one revision for one act: a detached worktree under the
//! repository's common git directory, removed when it is dropped, or by the next act
//! where timber was killed first. An adapter whose definition asks for the
//! version's revision deploys from one, since the person's checkout can be at any
//! other, and an apply of every open bolt puts each version out from one
//! (each-bolt-moves-an-alpha-channel-of-its-own). It holds what the revision
//! holds and nothing that git does not track, and the checkout it is made of
//! stays as it is.

use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd as _;
use std::path::{Path, PathBuf};

use tempfile::TempDir;
use timber_seams::{Revision, Seam, SeamError, SeamResult, Seams, Source};

use crate::profiles::run::{Tool, GIT_REPOSITORY_ENV};
use crate::profiles::tree::git_with_no_hook;

pub struct Worktree {
    of: PathBuf,
    revision: Revision,
    /// The folder that holds the worktree, no other act's.
    folder: TempDir,
    /// The lock of the folder, held as long as this act goes on, and as long as a
    /// program that it started does. The system lets it go where timber is killed
    /// and its deploy is over, and the next act then sweeps the folder.
    _held: File,
}

/// The lock, in the folder of every act's, under which one act makes its own
/// folder and sweeps those that a killed one left.
const MAKING: &str = "lock";

/// The start of the name of each act's folder, and the lock in it.
const EACH: &str = "at-";
const HELD: &str = "held";

/// The worktree in it.
const CHECKOUT: &str = "checkout";

impl Worktree {
    /// The worktree of `revision`, of the repository whose checkout is at `of`;
    /// unreadable, with git's words, where git makes none, and saying how to get
    /// the commit where the repository lacks it. git, and so each filter that the
    /// tree's attributes pick, sees no variable that `withheld` names.
    pub fn of(of: &Path, revision: &Revision, withheld: &[&str]) -> SeamResult<Worktree> {
        held(of, revision)?;
        let asked = ["rev-parse", "--path-format=absolute", "--git-common-dir"];
        let common = git(of, &asked.map(OsStr::new))?;
        let kept = Path::new(&common).join("timber").join("previews");
        let (folder, held) = std::fs::create_dir_all(&kept)
            .and_then(|()| {
                let _making = locked(&kept.join(MAKING))?;
                sweep(of, &kept);
                let folder = tempfile::Builder::new().prefix(EACH).tempdir_in(&kept)?;
                let held = locked(&folder.path().join(HELD))?;
                held_by_programs(&held)?;
                Ok((folder, held))
            })
            .map_err(|e| {
                let what = format!("a folder in {} for {revision}", kept.display());
                SeamError::unreadable(&source(), what, Some(e.to_string()))
            })?;
        let made = Worktree {
            of: of.to_path_buf(),
            revision: revision.clone(),
            folder,
            _held: held,
        };
        git_with_no_hook(
            &tool(),
            of,
            &[
                OsStr::new("worktree"),
                OsStr::new("add"),
                OsStr::new("--quiet"),
                OsStr::new("--detach"),
                made.path().as_os_str(),
                OsStr::new(revision.as_str()),
            ],
            withheld,
        )?;
        Ok(made)
    }

    /// The runs of `seams`' targets made here until the answer is dropped, and
    /// then where they were bound.
    pub fn runs_of<'a>(&self, seams: &'a Seams) -> RunsHere<'a> {
        run_in(seams, Some(&self.path()));
        RunsHere(seams)
    }

    /// The revision that it was made at.
    pub fn revision(&self) -> &Revision {
        &self.revision
    }

    /// Where the revision's files are.
    pub fn path(&self) -> PathBuf {
        self.folder.path().join(CHECKOUT)
    }
}

/// The runs of the targets of these seams made in a worktree.
pub struct RunsHere<'a>(&'a Seams);

impl Drop for RunsHere<'_> {
    fn drop(&mut self) {
        run_in(self.0, None);
    }
}

fn run_in(seams: &Seams, checkout: Option<&Path>) {
    seams.adapters.run_in(checkout);
    for target in seams.targets.values() {
        target.run_in(checkout);
    }
}

impl Drop for Worktree {
    /// git forgets the worktree, and its folder goes with it. One that git will
    /// not remove changes no answer of the act that is over: git forgets it at
    /// its next prune, once its folder is gone.
    fn drop(&mut self) {
        forget(&self.of, &self.path());
    }
}

/// That the repository of the checkout at `of` holds the commit `revision`;
/// unreadable otherwise, in one line that says how to get it.
fn held(of: &Path, revision: &Revision) -> SeamResult<()> {
    let commit = format!("{revision}^{{commit}}");
    let asked = ["-C".as_ref(), of.as_os_str(), "cat-file".as_ref()];
    let asked = [&asked[..], &["-e", &commit].map(OsStr::new)].concat();
    let ran = tool().output(None, &asked, GIT_REPOSITORY_ENV, &[], &[0, 1, 128])?;
    if ran.code == Some(0) {
        return Ok(());
    }
    let remotes = git(of, &[OsStr::new("remote")])?;
    let origin = remotes.lines().find(|name| *name == "origin");
    let remote = origin.or(remotes.lines().next()).unwrap_or("<remote>");
    let said = format!(
        "this clone does not have it: run git fetch {remote} {revision}, then the same command again"
    );
    let what = format!("the commit {revision}");
    Err(SeamError::unreadable(&source(), what, Some(said)))
}

/// Has git forget the worktree at `path`, one that it was still making too.
fn forget(of: &Path, path: &Path) {
    let remove = ["worktree", "remove", "--force", "--force"].map(OsStr::new);
    let _ = git(of, &[&remove[..], &[path.as_os_str()]].concat());
}

/// The file at `path`, made where it is not there, locked once no other act
/// holds it.
fn locked(path: &Path) -> io::Result<File> {
    let mut options = File::options();
    let file = options
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    file.lock()?;
    Ok(file)
}

/// `held` kept open in each program that timber starts from here on, since a
/// deploy goes on in its tree where timber alone is killed.
fn held_by_programs(held: &File) -> io::Result<()> {
    // SAFETY: the descriptor is `held`'s, open for the whole call, which only
    // clears its flag to be closed at an exec.
    match unsafe { libc::fcntl(held.as_raw_fd(), libc::F_SETFD, 0) } {
        -1 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

/// Whether an act, or a program that it started, holds `folder`, or may: a lock
/// that cannot be read, as another person's, says nothing of who holds it. One
/// that is not there is held by nobody.
fn may_be_held(folder: &Path) -> bool {
    match File::open(folder.join(HELD)) {
        Ok(held) => held.try_lock().is_err(),
        Err(e) => e.kind() != io::ErrorKind::NotFound,
    }
}

/// Each folder in `kept` that no act holds removed, and its worktree forgotten,
/// as an act that was killed leaves one. Only under [`MAKING`], since a folder has
/// no lock for a moment as it is made. One that stays changes no answer.
fn sweep(of: &Path, kept: &Path) {
    let Ok(entries) = std::fs::read_dir(kept) else {
        return;
    };
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with(EACH) {
            continue;
        }
        let folder = entry.path();
        if !may_be_held(&folder) {
            forget(of, &folder.join(CHECKOUT));
            let _ = std::fs::remove_dir_all(&folder);
        }
    }
}

/// git run in the checkout at `at`, what it printed, trimmed.
fn git(at: &Path, args: &[&OsStr]) -> SeamResult<String> {
    let all = [&[OsStr::new("-C"), at.as_os_str()], args].concat();
    let ran = tool().output(None, &all, GIT_REPOSITORY_ENV, &[], &[0])?;
    Ok(String::from_utf8_lossy(&ran.stdout).trim().to_string())
}

fn tool() -> Tool {
    Tool::new("git", source())
}

fn source() -> Source {
    Source::new(Seam::Host, "git")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::Ran;

    /// A lock that cannot be read says nothing of who holds it, as another person's
    /// does, so its folder stays.
    #[test]
    fn a_folder_whose_lock_cannot_be_read_stays() {
        let git = StandIn::quiet("git");
        let kept = tempfile::tempdir().unwrap();
        let folder = kept.path().join("at-unread");
        std::fs::create_dir_all(folder.join(CHECKOUT)).unwrap();
        // One that names itself is there and opens for nobody, root among them.
        std::os::unix::fs::symlink(HELD, folder.join(HELD)).unwrap();
        sweep(Path::new("."), kept.path());
        assert!(folder.join(CHECKOUT).is_dir());
        assert!(git.calls().is_empty(), "git forgot its worktree");
    }

    #[test]
    fn a_commit_that_the_clone_lacks_is_unreadable_and_says_how_to_get_it() {
        let git = StandIn::new("git", |call| {
            Ok(match call.args_text()[2].as_str() {
                "cat-file" => Ran::exited(128, "", "fatal: Not a valid object name\n"),
                "remote" => Ran::exited(0, "fork\norigin\n", ""),
                other => panic!("git was asked {other}"),
            })
        });
        let not = Worktree::of(Path::new("/work"), &Revision::new("r2"), &[]).err();
        let Some(SeamError::Unreadable(not)) = not else {
            panic!("answered {not:?}")
        };
        assert_eq!(not.what, "the commit r2");
        assert_eq!(
            not.said.as_deref(),
            Some(
                "this clone does not have it: run git fetch origin r2, then the same command again"
            )
        );
        assert_eq!(git.calls().len(), 2);
    }

    /// The folder of an act that goes on stays, and so does what is none of
    /// timber's; one that a killed act left is removed, though the act was
    /// killed before its folder had a lock.
    #[test]
    fn a_folder_that_no_act_holds_is_swept_and_one_that_an_act_holds_stays() {
        let _git = StandIn::quiet("git");
        let kept = tempfile::tempdir().unwrap();
        for name in ["at-held", "at-left", "at-unlocked", "other"] {
            std::fs::create_dir_all(kept.path().join(name).join(CHECKOUT)).unwrap();
        }
        let held = locked(&kept.path().join("at-held").join(HELD)).unwrap();
        drop(locked(&kept.path().join("at-left").join(HELD)).unwrap());
        let left = || {
            sweep(Path::new("."), kept.path());
            let entries = std::fs::read_dir(kept.path()).unwrap();
            let names = entries.map(|e| e.unwrap().file_name().into_string().unwrap());
            let mut names: Vec<String> = names.collect();
            names.sort();
            names
        };
        assert_eq!(left(), ["at-held", "other"]);
        drop(held);
        assert_eq!(left(), ["other"]);
    }
}
