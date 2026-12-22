//! The policy seam bound to the policy file: `.config/timber.toml` read
//! with git from the tree of the revision asked, never from a checkout
//! (the-policy-is-read-from-a-landed-revision), and each root file that it
//! names from the same tree. This profile is git's half alone: the reading
//! of the file's text, its words and its answers, is timber-verify's
//! [`policy`](timber_verify::policy), which the check of a followed
//! channel's moves reads the same file through with no checkout
//! (a-follower-counts-a-followed-move-only-where-the-publishers-check-would).
//!
//! Every operation begins by reading the givens' fragment and resolving the
//! revision in the repository, so a fragment or a repository that cannot be
//! read answers unreadable with the parser's or git's words before any
//! absent (absent-refused-and-unreadable-are-three-answers). The first
//! policy is read along the revision's first-parent line, from the
//! revisions git lists as changing the file
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).

use std::ffi::OsStr;
use std::path::PathBuf;

use timber_seams::{
    ActionCommit, Audience, Declarations, DeclaredInstallation, Keeping, Policy, PolicyChannels,
    Required, Revision, SeamError, SeamResult, SignedOver, Source,
};
pub use timber_verify::policy::POLICY_FILE;
use timber_verify::policy::{source, AtRevision, Givens, GIVENS};

use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};

#[cfg(test)]
mod tests;

/// The policy seam bound to the policy file of the repository at a path,
/// with the givens' fragment laid beneath it.
#[derive(Clone, Debug)]
pub struct PolicyFile {
    repository: PathBuf,
    git: Tool,
    givens: SeamResult<Givens>,
}

impl PolicyFile {
    /// The policy file of the repository at `repository`, read with
    /// `git` as found on `PATH`.
    pub fn new(repository: impl Into<PathBuf>) -> PolicyFile {
        PolicyFile::with_givens(repository, GIVENS)
    }

    /// The policy file of the repository at `repository` with the
    /// fragment `givens` laid beneath it in place of the one shipped, so
    /// nothing but a fragment names a given channel.
    pub fn with_givens(repository: impl Into<PathBuf>, givens: &str) -> PolicyFile {
        PolicyFile {
            repository: repository.into(),
            git: Tool::new("git", source()),
            givens: Givens::read(givens),
        }
    }

    /// The policy seam and this profile, as every answer names them.
    pub fn source(&self) -> &Source {
        self.git.source()
    }

    /// git run in the repository with `args`, answering when it exits
    /// with one of `allowed`.
    fn git<S: AsRef<OsStr>>(&self, args: &[S], allowed: &[i32]) -> SeamResult<Ran> {
        let mut all = vec![OsStr::new("-C"), self.repository.as_os_str()];
        all.extend(args.iter().map(AsRef::as_ref));
        self.git
            .output(None, &all, GIT_REPOSITORY_ENV, &[], allowed)
    }

    /// The commit `revision` names, resolved before anything is read at
    /// it (every-act-resolves-a-name-to-a-digest-first); absent when
    /// the repository holds none.
    fn commit(&self, revision: &Revision) -> SeamResult<String> {
        let ran = self.git(
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{revision}^{{commit}}"),
            ],
            &[0, 1],
        )?;
        if ran.code != Some(0) {
            return Err(SeamError::absent(
                self.source(),
                format!("revision {revision}"),
            ));
        }
        Ok(String::from_utf8_lossy(&ran.stdout).trim().to_string())
    }

    /// The file at `path` in `commit`'s tree, `None` where the tree holds
    /// no file there.
    fn blob(&self, commit: &str, path: &str) -> SeamResult<Option<Vec<u8>>> {
        let listed = self.git(&["ls-tree", "-z", commit, "--", path], &[0])?;
        let Some(blob) = String::from_utf8_lossy(&listed.stdout)
            .split('\0')
            .find_map(|entry| {
                let mut fields = entry.split_whitespace();
                (fields.nth(1) == Some("blob"))
                    .then(|| fields.next().map(str::to_string))
                    .flatten()
            })
        else {
            return Ok(None);
        };
        Ok(Some(self.git(&["cat-file", "blob", &blob], &[0])?.stdout))
    }

    /// The fragment, or unreadable naming it with the words it could not
    /// be read with, so a fragment one operation cannot read no other
    /// reads either.
    fn givens(&self) -> SeamResult<&Givens> {
        self.givens.as_ref().map_err(Clone::clone)
    }

    /// The policy file at `revision` with the fragment beneath it: the
    /// fragment read first, then the revision resolved and its tree's
    /// file taken with git, and the text judged apart from git, each root
    /// it names taken with git from the same tree, never from a checkout
    /// (the-policy-is-read-from-a-landed-revision, 143).
    fn at(&self, revision: &Revision) -> SeamResult<AtRevision> {
        let givens = self.givens()?.clone();
        let commit = self.commit(revision)?;
        let text = self.blob(&commit, POLICY_FILE)?;
        AtRevision::new(revision.clone(), givens, text, &|path| {
            self.blob(&commit, path)
        })
    }

    /// The first policy reached from `revision`: the revisions git lists
    /// on its first-parent line that change the policy file, oldest first,
    /// `revision` among them, each read in turn until one lets a member
    /// claim a promotion ([`first_of`]); the fragment read first and the
    /// revision resolved before anything is listed
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        self.givens()?;
        let commit = self.commit(revision)?;
        let listed = self.git(
            &[
                "rev-list",
                "--first-parent",
                "--reverse",
                &commit,
                "--",
                POLICY_FILE,
            ],
            &[0],
        )?;
        let line = String::from_utf8_lossy(&listed.stdout)
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(Revision::new)
            .collect::<Vec<_>>();
        Ok(first_of(&line, &|at| self.at(at)))
    }
}

/// The first of `line`, oldest first, whose policy lets a member claim a
/// promotion, as `at` reads it; none where none does. A revision whose
/// policy cannot be read lets none.
fn first_of(
    line: &[Revision],
    at: &dyn Fn(&Revision) -> SeamResult<AtRevision>,
) -> Option<Revision> {
    line.iter()
        .find(|revision| at(revision).is_ok_and(|read| !read.signed_over().members.is_empty()))
        .cloned()
}

impl Policy for PolicyFile {
    fn policy_for(&self, revision: &Revision, audience: &Audience) -> SeamResult<Required> {
        self.at(revision)?.policy_for(audience)
    }

    fn channels(&self, revision: &Revision) -> SeamResult<PolicyChannels> {
        self.at(revision)?.channels()
    }

    fn installations(&self, revision: &Revision) -> SeamResult<Vec<DeclaredInstallation>> {
        self.at(revision)?.installations()
    }

    fn cache_kept(&self, revision: &Revision) -> SeamResult<Keeping> {
        self.at(revision)?.cache_kept()
    }

    fn declarations(&self, revision: &Revision) -> SeamResult<Declarations> {
        self.at(revision)?.declarations()
    }

    fn signed_over(&self, revision: &Revision) -> SeamResult<SignedOver> {
        Ok(self.at(revision)?.signed_over())
    }

    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        PolicyFile::first_counted(self, revision)
    }

    fn workflow_action(&self, revision: &Revision) -> SeamResult<Option<ActionCommit>> {
        self.at(revision)?.workflow_action()
    }
}
