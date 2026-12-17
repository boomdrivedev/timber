//! A version's revision as a tree on this host: a detached worktree of
//! the checkout at the revision that the version's index names, under the
//! checkout's common git directory, `<common>/timber/<folder>/<commit>`,
//! made once and used again.
//!
//! The clan push target and the Nix cache target both make a version's
//! revision through this module, the clan push target under `fleet` and
//! the Nix cache target under `cache`, so neither calls the other
//! (each-seam-is-reached-through-one-interface,
//! a-nix-push-runs-only-the-closures-root-and-builds-nothing). git runs
//! in the checkout with every variable that points it at another
//! repository removed.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use timber_seams::{Revision, SeamError, SeamResult, Source};

use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};

/// The checkout at `checkout` at `revision`: a detached worktree under
/// the checkout's common git directory, `<common>/timber/<folder>/<commit>`,
/// made by `git worktree add --detach` the first time and used again
/// after; absent, naming the revision and the checkout, where the
/// checkout holds no such commit. Each answer names `source`.
pub(crate) fn at(
    git: &Tool,
    checkout: &Path,
    revision: &Revision,
    folder: &str,
    source: &Source,
) -> SeamResult<PathBuf> {
    let common = run(
        git,
        checkout,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        &[0],
    )?;
    let common = PathBuf::from(String::from_utf8_lossy(&common.stdout).trim_end_matches('\n'));
    let commit = run(
        git,
        checkout,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{revision}^{{commit}}"),
        ],
        &[0, 1],
    )?;
    if commit.code != Some(0) {
        return Err(SeamError::absent(
            source,
            format!(
                "revision {revision} in the checkout at {}",
                checkout.display()
            ),
        ));
    }
    let commit = String::from_utf8_lossy(&commit.stdout).trim().to_string();
    let worktree = common.join("timber").join(folder).join(&commit);
    if !worktree.join(".git").is_file() {
        run(
            git,
            checkout,
            &[
                OsStr::new("worktree"),
                OsStr::new("add"),
                OsStr::new("--quiet"),
                OsStr::new("--detach"),
                OsStr::new("--force"),
                worktree.as_os_str(),
                OsStr::new(&commit),
            ],
            &[0],
        )?;
    }
    Ok(worktree)
}

/// git run in the checkout at `checkout` with `args`, answering when it
/// exits with one of `allowed`.
fn run<S: AsRef<OsStr>>(
    git: &Tool,
    checkout: &Path,
    args: &[S],
    allowed: &[i32],
) -> SeamResult<Ran> {
    let mut all = vec![OsStr::new("-C"), checkout.as_os_str()];
    all.extend(args.iter().map(AsRef::as_ref));
    git.output(None, &all, GIT_REPOSITORY_ENV, &[], allowed)
}
