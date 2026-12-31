//! A checkout of one revision for one act: a detached worktree in timber's own state
//! folder, removed when it is dropped, or by the next act where timber was killed
//! first. It stands outside the checkout, since a program looks for its packages and
//! its settings in each folder above its own, and those of the checkout are another
//! commit's. An adapter whose definition asks for the
//! version's revision deploys from one, since the person's checkout can be at any
//! other, and an apply of every open bolt puts each version out from one
//! (each-bolt-moves-an-alpha-channel-of-its-own). It holds all that the revision
//! holds and nothing that git does not track, and the checkout it is made of
//! stays as it is. One in which a program left state of its own, in the folder
//! that [`keep_for`] was told of, is never removed, since nothing else holds that.

use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd as _;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use tempfile::TempDir;
use timber_seams::{Digest, Revision, Seam, SeamError, SeamResult, Seams, Source, Why};

use crate::commands::serve::host;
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

/// The folder in timber's own that holds the acts' folders of each repository.
const WORKTREES: &str = "worktrees";

/// The empty folder beside the worktree. bun gets a package from its registry where
/// neither a program's folder nor one above it has such a folder, so one is there.
const PACKAGES: &str = "node_modules";

/// The file beside the worktree that names the folder of it in which its
/// program keeps state, where [`keep_for`] was told of one.
const STATE: &str = "state";

/// The setting by which git writes every file of the tree. It would otherwise
/// leave out what the person's sparse checkout does, whose patterns it copies.
pub(crate) const WHOLE: &str = "core.sparseCheckout=false";

/// The mode of a submodule in a tree of git's.
const SUBMODULE: &str = "160000 ";

impl Worktree {
    /// The worktree of `revision`, of the repository whose checkout is at `of`;
    /// unreadable, with git's words, where git makes none, and saying how to get
    /// the commit where the repository lacks it; refused where the revision holds a
    /// submodule. `writer` is the git that writes the tree, and each filter that
    /// the tree's attributes pick sees of the host's variables what it does.
    pub(crate) fn of(of: &Path, revision: &Revision, writer: &Tool) -> SeamResult<Worktree> {
        held(of, revision)?;
        with_no_submodule(of, revision)?;
        let asked = ["rev-parse", "--path-format=absolute", "--git-common-dir"];
        let common = git(of, &asked.map(OsStr::new))?;
        let kept = kept_of(of, Path::new(&common))?;
        let (folder, held) = std::fs::create_dir_all(&kept)
            .and_then(|()| {
                let _making = locked(&kept.join(MAKING))?;
                sweep(of, &kept);
                let folder = tempfile::Builder::new().prefix(EACH).tempdir_in(&kept)?;
                let held = locked(&folder.path().join(HELD))?;
                held_by_programs(&held)?;
                std::fs::create_dir(folder.path().join(PACKAGES))?;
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
            writer,
            of,
            &[
                OsStr::new("-c"),
                OsStr::new(WHOLE),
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

    /// The worktree of `revision`, which a bolt wrote, as [`of`](Worktree::of) makes
    /// it: git sees the few variables that every program of an adapter sees, and no
    /// other, since no installation's table is read yet.
    pub fn of_a_bolt(of: &Path, revision: &Revision) -> SeamResult<Worktree> {
        Worktree::of(of, revision, &tool().seeing(std::iter::empty::<&str>()))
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
    /// git forgets the worktree, and its folder goes with it. One that cannot be
    /// removed is said and changes no answer of the act that is over. One that
    /// holds state stays.
    fn drop(&mut self) {
        match kept_for(self.folder.path()) {
            Some(_) => self.folder.disable_cleanup(true),
            None => removed(&self.of, self.folder.path()),
        }
    }
}

/// The folder that holds the acts' folders of the repository whose common git
/// directory is `common`, in timber's state folder: one for each repository, since an
/// act sweeps what a killed one left there, which its own git forgets. Refused where
/// timber's is inside the checkout at `of`, with nothing made in it.
fn kept_of(of: &Path, common: &Path) -> SeamResult<PathBuf> {
    let common = std::fs::canonicalize(common).unwrap_or_else(|_| common.to_path_buf());
    let repository = Digest::of(common.as_os_str().as_bytes());
    let state = state().ok_or_else(|| {
        let said = "neither XDG_STATE_HOME nor HOME is set, one of which places timber's state \
                    folder, where a version's files are written for its deploy";
        SeamError::unreadable(&source(), "a folder for a worktree", Some(said.into()))
    })?;
    outside(&state, of, &common)?;
    host::private(&state)?;
    Ok(state.join(WORKTREES).join(&repository.hex()[..16]))
}

/// That `state`, timber's state folder, lies neither in the checkout at `of` nor in the
/// main one, whose git folder is `common`: a worktree in it would have that checkout's
/// packages and settings above it again.
fn outside(state: &Path, of: &Path, common: &Path) -> SeamResult<()> {
    let main = common.parent().filter(|_| common.ends_with(".git"));
    let at = real(state);
    let around = [Some(of), main].into_iter().flatten();
    let Some(checkout) = around.map(real).find(|checkout| at.starts_with(checkout)) else {
        return Ok(());
    };
    let said = format!(
        "timber's state folder {} is inside the checkout {}, and a version's files written there \
         would be deployed with the checkout's packages and settings: set XDG_STATE_HOME to a \
         folder outside the checkout",
        state.display(),
        checkout.display()
    );
    Err(SeamError::refused(&source(), Why::Said, Some(said)))
}

/// `path` with each link of the part of it that is there followed.
fn real(path: &Path) -> PathBuf {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let is_there = |at: &Path| Some((std::fs::canonicalize(at).ok()?, path.strip_prefix(at).ok()?));
    match path.ancestors().find_map(is_there) {
        Some((there, rest)) => there.join(rest),
        None => path,
    }
}

/// Where timber's state folder is; none where nothing places it.
#[cfg(not(test))]
fn state() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    host::state(
        std::env::var_os("XDG_STATE_HOME").as_deref(),
        home.as_deref(),
    )
}

#[cfg(test)]
thread_local! {
    static HOSTS: TempDir = TempDir::new().expect("a temporary folder");
    static PLACED: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// A folder of the test's own thread, since a unit test writes nothing in the state
/// folder of the host; or the one of [`placing_state`].
#[cfg(test)]
fn state() -> Option<PathBuf> {
    let placed = PLACED.with(|placed| placed.borrow().clone());
    let state = placed.unwrap_or_else(|| HOSTS.with(|state| state.path().to_path_buf()));
    host::state(Some(state.as_os_str()), None)
}

/// What `f` answers on this thread with `XDG_STATE_HOME` as `at`.
#[cfg(test)]
fn placing_state<T>(at: &Path, f: impl FnOnce() -> T) -> T {
    PLACED.with(|placed| placed.replace(Some(at.to_path_buf())));
    let answer = f();
    PLACED.with(|placed| placed.replace(None));
    answer
}

/// Has the worktree that `checkout` is stay for as long as `state`, a folder in it,
/// holds a file, also where timber is killed first. Does nothing where `checkout` is
/// no worktree of timber's.
pub fn keep_for(checkout: &Path, state: &Path) -> SeamResult<()> {
    let Some(folder) = folder_of(checkout) else {
        return Ok(());
    };
    std::fs::write(folder.join(STATE), state.as_os_str().as_bytes()).map_err(|e| {
        let what = format!("a file in {} that names its state", folder.display());
        SeamError::unreadable(&source(), what, Some(e.to_string()))
    })
}

/// The folder of state for which the worktree that `checkout` is stays, where it
/// does.
pub fn state_left(checkout: &Path) -> Option<PathBuf> {
    kept_for(folder_of(checkout)?)
}

/// The folder `state` of another act's worktree than the one that `checkout` is,
/// where one holds a file.
pub fn state_of_another(checkout: &Path, state: &Path) -> Option<PathBuf> {
    let own = folder_of(checkout)?;
    let entries = std::fs::read_dir(own.parent()?).ok()?.flatten();
    entries
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(EACH))
        .map(|entry| entry.path())
        .filter(|folder| folder != own)
        .map(|folder| folder.join(CHECKOUT).join(state))
        .find(|state| holds_a_file(state))
}

/// Whether `folder` holds a file, at any depth. One that is there and cannot be
/// read may.
pub fn holds_a_file(folder: &Path) -> bool {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) => {
            let none = [io::ErrorKind::NotFound, io::ErrorKind::NotADirectory];
            return !none.contains(&e.kind());
        }
    };
    entries.into_iter().any(|entry| {
        entry.map_or(true, |entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => holds_a_file(&entry.path()),
            _ => true,
        })
    })
}

/// Whether `checkout` is a worktree of timber's, which holds a version's files alone.
pub fn is_one(checkout: &Path) -> bool {
    folder_of(checkout).is_some()
}

/// The act's folder whose worktree `checkout` is, where it is one of timber's.
fn folder_of(checkout: &Path) -> Option<&Path> {
    checkout.parent().filter(|at| at.join(HELD).is_file())
}

/// The state for which `folder`, an act's, stays, where it does: what its file
/// names, where that holds a file, and the whole worktree where that file cannot
/// be read.
fn kept_for(folder: &Path) -> Option<PathBuf> {
    let checkout = folder.join(CHECKOUT);
    match std::fs::read(folder.join(STATE)) {
        Ok(state) => {
            Some(checkout.join(OsStr::from_bytes(&state))).filter(|state| holds_a_file(state))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(_) => Some(checkout),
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

/// That the commit `revision` holds no submodule, whose folder git leaves empty in
/// a worktree; refused naming the first otherwise.
fn with_no_submodule(of: &Path, revision: &Revision) -> SeamResult<()> {
    let asked = ["ls-tree", "-r", "-z", "--full-tree", revision.as_str()];
    let listed = git(of, &asked.map(OsStr::new))?;
    let mut entries = listed.split('\0');
    let Some(submodule) = entries.find(|entry| entry.starts_with(SUBMODULE)) else {
        return Ok(());
    };
    let at = submodule.split_once('\t').map_or(submodule, |(_, at)| at);
    let said = format!(
        "the commit {revision} holds the submodule {at}, whose files timber does not fetch, so a \
         deploy would go out without them: put the files themselves in the repository, or in an \
         output of the build, and publish a version of that commit"
    );
    Err(SeamError::refused(&source(), Why::Said, Some(said)))
}

/// The folder of an act that is over removed, and its worktree forgotten; said in
/// one line where it cannot be, since the next act tries again and no answer turns
/// on it.
fn removed(of: &Path, folder: &Path) {
    forget(of, &folder.join(CHECKOUT));
    match std::fs::remove_dir_all(folder) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => eprintln!(
            "timber: {}, which a deploy ran in, could not be removed: {e}",
            folder.display()
        ),
        _ => {}
    }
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
/// as an act that was killed leaves one, but one that holds state. Only under
/// [`MAKING`], since a folder has no lock for a moment as it is made.
fn sweep(of: &Path, kept: &Path) {
    let Ok(entries) = std::fs::read_dir(kept) else {
        return;
    };
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with(EACH) {
            continue;
        }
        let folder = entry.path();
        if !may_be_held(&folder) && kept_for(&folder).is_none() {
            removed(of, &folder);
        }
    }
}

/// git run in the checkout at `at`, what it printed, trimmed.
fn git(at: &Path, args: &[&OsStr]) -> SeamResult<String> {
    let all = [&[OsStr::new("-C"), at.as_os_str()], args].concat();
    let ran = tool().output(None, &all, GIT_REPOSITORY_ENV, &[], &[0])?;
    Ok(String::from_utf8_lossy(&ran.stdout).trim().to_string())
}

pub(crate) fn tool() -> Tool {
    Tool::new("git", source())
}

fn source() -> Source {
    Source::new(Seam::Host, "git")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Ran};

    // Requirement: No hook runs where timber has git write a tree

    /// A bolt wrote the tree, whose attributes pick the filters that git runs, and
    /// no installation's table is read yet.
    #[test]
    fn git_writes_a_bolts_tree_seeing_no_variable_beside_the_few() {
        let common = tempfile::tempdir().unwrap();
        let printed = common.path().display().to_string();
        let git = StandIn::new("git", move |_| Ok(Ran::exited(0, printed.clone(), "")));
        let host = [
            ("AWS_PROFILE", "theirs"),
            ("ACME_MADE_UP", "theirs"),
            ("LANG", "C"),
        ];
        under_env(&host, || {
            Worktree::of_a_bolt(Path::new("/work"), &Revision::new("r2")).unwrap();
        });
        let calls = git.calls();
        let adds =
            |call: &&crate::profiles::run::Call| call.args_text().iter().any(|arg| arg == "add");
        let add = calls.iter().find(adds).unwrap();
        let seen = host.map(|(name, _)| add.var(name).is_some());
        assert_eq!(seen, [false, false, true]);
    }

    // Requirement: The worktree of an apply stands outside the checkout

    /// A program looks for a package in each folder above its own, so none of the
    /// checkout's is above it. bun gets one by itself where no folder above is named
    /// for packages, so an empty one is.
    #[test]
    fn a_worktree_stands_outside_the_checkout_beside_an_empty_folder_of_packages() {
        let made = |checkout: &Path| {
            let printed = checkout.join(".git").display().to_string();
            // git is asked to forget the worktree too.
            let git = StandIn::new("git", move |_| Ok(Ran::exited(0, printed.clone(), "")));
            let made = Worktree::of(checkout, &Revision::new("r2"), &tool()).unwrap();
            (git, made)
        };
        let (one, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let ((_one, of_one), (_other, of_other)) = (made(one.path()), made(other.path()));
        let act = |made: &Worktree| made.path().parent().unwrap().to_path_buf();
        assert!(!of_one.path().starts_with(one.path()));
        let packages = std::fs::read_dir(act(&of_one).join("node_modules"));
        assert_eq!(packages.expect("a folder of packages").count(), 0);
        // Each repository's are in a folder of its own, which one act sweeps.
        assert_ne!(act(&of_one).parent(), act(&of_other).parent());
    }

    /// Where `XDG_STATE_HOME` names a folder in the checkout, or in the main one of a
    /// linked worktree, the version's program would find that checkout's packages and
    /// settings again. So no tree is written, and no folder made there.
    #[test]
    fn a_state_folder_inside_the_checkout_is_refused_and_nothing_is_made_there() {
        let (around, linked) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let git_folder = around.path().join(".git");
        std::fs::create_dir(&git_folder).unwrap();
        let printed = git_folder.display().to_string();
        let git = StandIn::new("git", move |_| Ok(Ran::exited(0, printed.clone(), "")));
        let inside = around.path().join("not/there/yet");
        for checkout in [around.path(), linked.path()] {
            let made = placing_state(&inside, || {
                Worktree::of(checkout, &Revision::new("r2"), &tool())
            });
            let Err(SeamError::Refused(not)) = made else {
                panic!("a worktree was made in the checkout")
            };
            let said = not.said.unwrap();
            for words in ["XDG_STATE_HOME", &inside.display().to_string()] {
                assert!(said.contains(words), "{words}: {said}");
            }
        }
        assert!(!around.path().join("not").exists());
        let added = |call: &crate::profiles::run::Call| call.args_text().iter().any(|a| a == "add");
        assert!(!git.calls().iter().any(added));
    }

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
        let not = Worktree::of(Path::new("/work"), &Revision::new("r2"), &tool()).err();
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

    /// A killed act's folder whose program left state stays until that state is
    /// moved away. One that was to be kept for state, and holds none, goes.
    #[test]
    fn a_folder_that_holds_state_is_not_swept_until_it_is_moved_away() {
        let _git = StandIn::quiet("git");
        let kept = tempfile::tempdir().unwrap();
        let checkout = |name: &str| {
            let folder = kept.path().join(name);
            let checkout = folder.join(CHECKOUT);
            std::fs::create_dir_all(checkout.join("app/state/live")).unwrap();
            drop(locked(&folder.join(HELD)).unwrap());
            keep_for(&checkout, Path::new("app/state")).unwrap();
            checkout
        };
        let (holds, empty) = (checkout("at-holds"), checkout("at-empty"));
        let state = holds.join("app/state/live/one.json");
        std::fs::write(&state, "{}").unwrap();
        sweep(Path::new("."), kept.path());
        assert!(state.is_file() && !empty.exists());
        assert_eq!(state_left(&holds), Some(holds.join("app/state")));

        std::fs::remove_file(&state).unwrap();
        sweep(Path::new("."), kept.path());
        assert!(!holds.exists());
    }
}
