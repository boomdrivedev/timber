//! The landing seam bound to a plain git branch, for a repository that
//! runs no landing gate: a revision is landed when the branch's history
//! holds it, and no landing records verdicts. It names no judging
//! revision, whatever trailers a commit carries: on a plain branch a
//! commit's author writes its message, so a landed revision is judged
//! under its own policy (the-policy-is-read-from-a-landed-revision). For the
//! same reason no landing here says anything of signed results, whatever a
//! message carries. It runs no check when asked, so it refuses every ask
//! with nothing read.
//!
//! Where a remote is bound, every read begins by reading the
//! remote's branches, and each branch fetched from it is kept in the
//! host's copy, remade at the fetch so it says when
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). Where
//! the remote does not answer, landed answers from the copy of the
//! branch, a yes from git's own copy of the remote's branch too, and
//! verdicts-of from the repository, each saying when the
//! remote was last fetched and carrying git's words; a branch the copy
//! does not hold is unreadable with those words, never not landed
//! (absent-refused-and-unreadable-are-three-answers). Newest answers
//! each branch at its head, since its history holds every revision it
//! landed; where the remote does not answer, each branch the copy holds,
//! as last fetched. No landing here is a recent one that names a result, and
//! a clone that is not whole is refused that question as sluice's landing
//! refuses it ([`whole`]). With no remote
//! bound, the repository's own branches are the landing, and a
//! repository that cannot be read answers every read unreadable
//! with git's words.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::PathBuf;

use timber_seams::{
    AsksAnswered, Branch, Check, IsLanded, LandedResults, Landing, LastRead, Newest, NewestLanding,
    NoAsk, ProvenAt, Read, RecentLanding, Revision, Runs, Seam, SeamError, SeamResult,
    SignedResult, Source, Verdicts, Why,
};

use super::copy::{Refs, HEADS};
use super::remote::{self, Remote};
use super::whole;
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

    /// Landed as `branch` was last read from `remote`, for `failed`, the
    /// remote's answer: by the copy, and a yes by git's own copy too, which a
    /// pull moves and timber's does not follow, at the date of `revision`.
    /// `failed` itself where neither says.
    fn landed_as_fetched(
        &self,
        (remote, branch): (&str, &Branch),
        revision: &Revision,
        failed: SeamError,
    ) -> SeamResult<IsLanded> {
        let Some(said) = Self::said(&failed) else {
            return Err(failed);
        };
        let name = format!("{HEADS}{branch}");
        let copy = self.copy();
        let answer = |landed, read| IsLanded {
            landed,
            judging: None,
            read,
        };
        let held = copy.head(&name)?;
        if let Some((head, at)) = &held {
            if self.holds(head, revision)? {
                return Ok(answer(true, Read::Kept { at: *at, said }));
            }
        }
        if let Some(head) = copy.gits_own(remote, branch)? {
            if self.holds(&head, revision)? {
                let at = copy.dated(revision.as_str())?;
                return Ok(answer(true, Read::Merged { at, said }));
            }
        }
        held.map(|(_, at)| answer(false, Read::Kept { at, said }))
            .ok_or(failed)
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

    /// Each branch the copy holds at the head it was last fetched at,
    /// for `failed`, the remote's answer, at the oldest of the copy's
    /// times, by which every branch answered was fetched; `failed` itself
    /// where the copy holds no branch.
    fn newest_as_fetched(&self, failed: SeamError) -> SeamResult<Newest> {
        let Some(said) = Self::said(&failed) else {
            return Err(failed);
        };
        let copy = self.copy();
        let held = copy.held(HEADS)?;
        let mut oldest: Option<u64> = None;
        for name in held.keys() {
            if let Some(at) = copy.when(name)? {
                oldest = Some(oldest.map_or(at, |o| o.min(at)));
            }
        }
        let Some(at) = oldest else {
            return Err(failed);
        };
        Ok(Newest {
            landings: heads(held),
            read: Read::Kept { at, said },
        })
    }

    /// No landing records verdicts on a plain branch, so every revision
    /// the repository holds has an empty set, neither absent nor
    /// unreadable; one it does not hold is absent.
    fn no_verdicts(&self, revision: &Revision, read: Read) -> SeamResult<Verdicts> {
        match self.commit(revision.as_str())? {
            Some(_) => Ok(Verdicts {
                verdicts: vec![],
                unread: vec![],
                lacking: None,
                read,
            }),
            None => Err(SeamError::absent(
                self.source(),
                format!("revision {revision}"),
            )),
        }
    }
}

/// Each branch of `listed`, a listing of refs under [`HEADS`] by the
/// commit each names, at that commit, by name.
fn heads(listed: BTreeMap<String, String>) -> Vec<NewestLanding> {
    listed
        .into_iter()
        .filter_map(|(name, commit)| {
            Some(NewestLanding {
                branch: Branch::new(name.strip_prefix(HEADS)?),
                revision: Revision::new(commit),
            })
        })
        .collect()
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
                read: Read::Source,
            });
        };
        let name = format!("{HEADS}{branch}");
        let brought = self
            .remote(remote)
            .brought(&[ALL_HEADS], |listed| listed == name);
        let listed = match brought {
            Ok(listed) => listed,
            Err(failed) => return self.landed_as_fetched((remote, branch), revision, failed),
        };
        let source = |landed| IsLanded {
            landed,
            judging: None,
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

    /// Each branch at its head, by name: the remote's listing where one is
    /// bound, nothing fetched, and the copy as last fetched where it does
    /// not answer; the repository's own branches otherwise.
    fn newest(&self) -> SeamResult<Newest> {
        let listed = match &self.remote {
            None => {
                let ran = self.git(
                    &["for-each-ref", "--format=%(objectname) %(refname)", HEADS],
                    &[0],
                )?;
                String::from_utf8_lossy(&ran.stdout)
                    .lines()
                    .filter_map(|line| line.split_once(' '))
                    .map(|(object, name)| (name.to_string(), object.to_string()))
                    .collect()
            }
            Some(remote) => match self.remote(remote).listed(&[ALL_HEADS]) {
                Ok(listed) => listed,
                Err(failed) => return self.newest_as_fetched(failed),
            },
        };
        Ok(Newest {
            landings: heads(listed),
            read: Read::Source,
        })
    }

    /// The newer of the copy's head of the branch and git's own; absent with
    /// no remote bound, since nothing is then read from one.
    fn last_read(&self, branch: &Branch) -> SeamResult<LastRead> {
        let Some(remote) = &self.remote else {
            let what = format!("a remote that {branch} is read from");
            return Err(SeamError::absent(self.source(), what));
        };
        let copy = self.copy();
        let mut read = Vec::new();
        if let Some((head, at)) = copy.head(&format!("{HEADS}{branch}"))? {
            read.push(LastRead {
                revision: Revision::new(head),
                when: ProvenAt::Read(at),
            });
        }
        if let Some(head) = copy.gits_own(remote, branch)? {
            read.push(LastRead {
                when: ProvenAt::Merged(copy.dated(&head)?),
                revision: Revision::new(head),
            });
        }
        copy.newest_read((remote, branch), read)
    }

    fn default_branch(&self) -> SeamResult<Branch> {
        remote::default_branch(&self.git, &self.repository, self.remote.as_deref())
    }

    /// None, whatever lines a message carries, from a clone that holds every
    /// branch and tag of its remote whole.
    fn naming_since(&self, _: &Branch, _: u64) -> SeamResult<Vec<RecentLanding>> {
        whole::every_ref(&self.git, &self.repository, self.remote.as_deref())?;
        Ok(Vec::new())
    }

    /// That no landing of the branch says anything of signed results,
    /// whatever the commit's message carries; absent for a revision the
    /// repository does not hold.
    fn results_of(
        &self,
        revision: &Revision,
        _: Option<&BTreeSet<Check>>,
    ) -> SeamResult<LandedResults> {
        match self.commit(revision.as_str())? {
            Some(_) => Ok(LandedResults::Before),
            None => Err(SeamError::absent(
                self.source(),
                format!("revision {revision}"),
            )),
        }
    }

    /// Absent: a plain branch has no signed result.
    fn read_result(&self, _: &[u8]) -> SeamResult<SignedResult> {
        Err(SeamError::absent(self.source(), "form of a signed result"))
    }

    /// Absent: nothing here makes a signed result.
    fn again(&self, _: &Branch, _: &Revision, _: &Check) -> SeamResult<String> {
        Err(SeamError::absent(
            self.source(),
            "command that makes a signed result again",
        ))
    }

    /// An empty set, answered as [`Landing::verdicts_of`] answers: a plain
    /// branch records no result at a revision.
    fn checks_at(&self, revision: &Revision) -> SeamResult<Verdicts> {
        self.verdicts_of(revision)
    }

    /// Absent: a plain branch has no policy that names a check.
    fn runs(&self, _: &Branch, _: &Revision, _: &Revision, _: &Check) -> SeamResult<Runs> {
        Err(SeamError::absent(self.source(), "policy of checks"))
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
    use crate::profiles::run::stand_in::StandIn;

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

    /// The remote is away and no copy is held: git's command and git's words
    /// name the address that `[landing]` gives, and no token of it.
    #[test]
    fn a_remote_that_does_not_answer_is_named_with_no_secret() {
        let address = "https://t0ken@forge.example/o/r.git";
        let _git = StandIn::new("git", move |call| {
            let away = call.args.iter().any(|arg| arg == "ls-remote");
            Ok(Ran {
                code: Some(if away { 128 } else { 0 }),
                status: String::new(),
                stdout: Vec::new(),
                stderr: format!("fatal: could not read Password for '{address}'").into(),
                facts: Default::default(),
            })
        });
        let landing = PlainBranch::new("/shop", Some(address.into()));
        let main = Branch::new("main");
        let asked = landing.landed(&main, &Revision::new("4f1c9ae"));
        for not in [asked.unwrap_err(), landing.newest().unwrap_err()] {
            for printed in [not.to_string(), serde_json::to_string(&not).unwrap()] {
                assert!(!printed.contains("t0ken"), "{printed}");
                let shown = printed.matches("https://forge.example/o/r.git");
                assert_eq!(shown.count(), 2, "{printed}");
            }
        }
    }
}
