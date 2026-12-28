//! The landing seam bound to a plain git branch, for a repository that
//! runs no landing gate: a revision is landed when the branch's history
//! holds it, and no landing records verdicts. It names no judging
//! revision, whatever trailers a commit carries: on a plain branch a
//! commit's author writes its message, so a landed revision is judged
//! under its own policy (the-policy-is-read-from-a-landed-revision). It
//! runs no check when asked, so it refuses every ask with nothing read.
//!
//! Where a remote is bound, every read begins by reading the
//! remote's branches, and each branch fetched from it is kept in the
//! host's copy, remade at the fetch so it says when
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). Where
//! the remote does not answer, landed answers from the copy of the
//! branch and verdicts-of from the repository, each saying when the
//! remote was last fetched and carrying git's words; a branch the copy
//! does not hold is unreadable with those words, never not landed
//! (absent-refused-and-unreadable-are-three-answers). With no remote
//! bound, the repository's own branches are the landing, and a
//! repository that cannot be read answers every read unreadable
//! with git's words.

use std::ffi::OsStr;
use std::path::PathBuf;

use timber_seams::{
    AsksAnswered, Branch, Check, IsLanded, Landing, NoAsk, Read, Revision, Seam, SeamError,
    SeamResult, Source, Verdicts, Why,
};

use super::copy::{Refs, HEADS};
use super::remote::Remote;
use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};

/// Every branch of the remote, as its listing is asked for.
const ALL_HEADS: &str = "refs/heads/*";

/// The landing seam bound to a plain branch of the repository at a path,
/// read from the remote where one is bound.
#[derive(Clone, Debug)]
pub struct PlainBranch {
    repository: PathBuf,
    remote: Option<String>,
    git: Tool,
}

fn source() -> Source {
    Source::new(Seam::Landing, "branch")
}

impl PlainBranch {
    /// The branches of the repository at `repository`, as `remote` holds
    /// them where one is bound and as the repository does otherwise, read
    /// with `git` as found on `PATH`.
    pub fn new(repository: impl Into<PathBuf>, remote: Option<String>) -> PlainBranch {
        PlainBranch {
            repository: repository.into(),
            remote,
            git: Tool::new("git", source()),
        }
    }

    /// git run as `program`.
    pub fn git_program(mut self, program: impl Into<PathBuf>) -> PlainBranch {
        self.git = Tool::new(program, source());
        self
    }

    /// The landing seam and this profile, as every answer names them.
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

    /// The host's copy of what is fetched from the remote.
    fn copy(&self) -> Refs<'_> {
        Refs {
            git: &self.git,
            repository: &self.repository,
        }
    }

    /// The remote at `address`, as every operation reads it.
    fn remote<'a>(&'a self, address: &'a str) -> Remote<'a> {
        Remote {
            git: &self.git,
            repository: &self.repository,
            address,
        }
    }

    /// The commit `name` names in the repository, `None` when it names
    /// none.
    fn commit(&self, name: &str) -> SeamResult<Option<String>> {
        let ran = self.git(
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{name}^{{commit}}"),
            ],
            &[0, 1],
        )?;
        Ok((ran.code == Some(0)).then(|| String::from_utf8_lossy(&ran.stdout).trim().to_string()))
    }

    /// Whether `head` holds `revision`, as its head or one of its
    /// ancestors; a revision the repository does not hold is not
    /// landed.
    fn holds(&self, head: &str, revision: &Revision) -> SeamResult<bool> {
        let Some(commit) = self.commit(revision.as_str())? else {
            return Ok(false);
        };
        let ran = self.git(&["merge-base", "--is-ancestor", &commit, head], &[0, 1])?;
        Ok(ran.code == Some(0))
    }

    /// The remote not answering, for `failed`: `failed`'s own words, and
    /// `failed` itself where it is not unreadable, which is no remote not
    /// answering.
    fn said(failed: &SeamError) -> Option<String> {
        match failed {
            SeamError::Unreadable(u) => Some(u.said.clone().unwrap_or_default()),
            _ => None,
        }
    }

    /// Landed as the copy of `branch` was last fetched, for `failed`, the
    /// remote's answer; `failed` itself where the copy holds no such
    /// branch.
    fn landed_as_fetched(
        &self,
        branch: &Branch,
        revision: &Revision,
        failed: SeamError,
    ) -> SeamResult<IsLanded> {
        let Some(said) = Self::said(&failed) else {
            return Err(failed);
        };
        let name = format!("{HEADS}{branch}");
        let Some((head, at)) = self.copy().head(&name)? else {
            return Err(failed);
        };
        Ok(IsLanded {
            landed: self.holds(&head, revision)?,
            judging: None,
            results: Vec::new(),
            read: Read::Kept { at, said },
        })
    }

    /// The empty set of a revision the repository holds, as the remote
    /// was last fetched, the newest of the copy's times, for `failed`;
    /// `failed` itself where the copy holds no branch.
    fn verdicts_as_fetched(&self, revision: &Revision, failed: SeamError) -> SeamResult<Verdicts> {
        let Some(said) = Self::said(&failed) else {
            return Err(failed);
        };
        let copy = self.copy();
        let mut newest = None;
        for name in copy.held(HEADS)?.keys() {
            newest = newest.max(copy.when(name)?);
        }
        let Some(at) = newest else {
            return Err(failed);
        };
        self.no_verdicts(revision, Read::Kept { at, said })
    }

    /// No landing records verdicts on a plain branch, so every revision
    /// the repository holds has an empty set, neither absent nor
    /// unreadable; one it does not hold is absent.
    fn no_verdicts(&self, revision: &Revision, read: Read) -> SeamResult<Verdicts> {
        match self.commit(revision.as_str())? {
            Some(_) => Ok(Verdicts {
                verdicts: vec![],
                unread: vec![],
                read,
            }),
            None => Err(SeamError::absent(
                self.source(),
                format!("revision {revision}"),
            )),
        }
    }
}

impl Landing for PlainBranch {
    /// Landed when the revision is the branch's head or one of its
    /// ancestors; a branch that does not exist, or a revision the
    /// repository does not hold, has landed nothing. With a remote
    /// bound, the branch is the remote's, fetched into the copy, and as
    /// the copy last fetched it where the remote does not answer.
    fn landed(&self, branch: &Branch, revision: &Revision) -> SeamResult<IsLanded> {
        let Some(remote) = &self.remote else {
            self.git(&["rev-parse", "--git-common-dir"], &[0])?;
            let landed = match self.commit(&format!("{HEADS}{branch}"))? {
                Some(head) => self.holds(&head, revision)?,
                None => false,
            };
            return Ok(IsLanded {
                landed,
                judging: None,
                results: Vec::new(),
                read: Read::Source,
            });
        };
        let name = format!("{HEADS}{branch}");
        let brought = self
            .remote(remote)
            .brought(&[ALL_HEADS], |listed| listed == name);
        let listed = match brought {
            Ok(listed) => listed,
            Err(failed) => return self.landed_as_fetched(branch, revision, failed),
        };
        let source = |landed| IsLanded {
            landed,
            judging: None,
            results: Vec::new(),
            read: Read::Source,
        };
        // A branch the remote does not list leaves the copy, so the copy
        // never holds a branch the remote no longer did.
        self.copy().remake(&name, &listed)?;
        Ok(source(match listed.get(&name) {
            Some(head) => self.holds(head, revision)?,
            None => false,
        }))
    }

    /// An empty set for every revision the repository holds, and absent
    /// for one it does not, read once the remote's listing answers;
    /// where it does not, as the copy was last fetched.
    fn verdicts_of(&self, revision: &Revision) -> SeamResult<Verdicts> {
        match &self.remote {
            None => {
                self.git(&["rev-parse", "--git-common-dir"], &[0])?;
            }
            Some(remote) => {
                if let Err(failed) = self.remote(remote).listed(&[ALL_HEADS]) {
                    return self.verdicts_as_fetched(revision, failed);
                }
            }
        }
        self.no_verdicts(revision, Read::Source)
    }

    /// An empty set, answered as [`Landing::verdicts_of`] answers: a plain
    /// branch records no result at a revision.
    fn checks_at(&self, revision: &Revision) -> SeamResult<Verdicts> {
        self.verdicts_of(revision)
    }

    /// Refused, naming each check, and nothing read: a plain branch has
    /// nothing that runs one.
    fn ask_checks(
        &self,
        _: &Branch,
        revision: &Revision,
        checks: &[Check],
    ) -> SeamResult<AsksAnswered> {
        let why = Why::NotAsked {
            revision: revision.clone(),
            checks: checks.to_vec(),
            because: NoAsk::NoAct,
        };
        Err(SeamError::refused(self.source(), why, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An ask is refused naming the landing, the revision and each check,
    /// with a remote bound and with none, and git is not run: no stand-in
    /// answers it here, so a run of it would panic.
    #[test]
    fn a_plain_branch_refuses_an_ask_naming_each_check() {
        let revision = Revision::new("4f1c9ae");
        let checks = [
            Check::new("shop:load-test"),
            Check::new("shop:accessibility"),
        ];
        for remote in [None, Some("https://git.example/shop.git".to_string())] {
            let landing = PlainBranch::new("/shop", remote);
            let refused = landing.ask_checks(&Branch::new("main"), &revision, &checks);
            let why = Why::NotAsked {
                revision: revision.clone(),
                checks: checks.to_vec(),
                because: NoAsk::NoAct,
            };
            let expected = SeamError::refused(&Source::new(Seam::Landing, "branch"), why, None);
            assert_eq!(refused, Err(expected));
        }
    }
}
