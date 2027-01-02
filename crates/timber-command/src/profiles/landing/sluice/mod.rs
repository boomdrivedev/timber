//! The landing seam bound to sluice's landings: landed, the revision whose
//! gate judged it and the signed results that it names, from the landing commit that sluice writes on the
//! branch, verdicts-of from the signed run records of the combination that
//! landed the revision, and checks-at from those of the revision itself,
//! which sluice writes of a check it runs once a revision has landed, each
//! envelope carried whole as sluice wrote it
//! (timber-reads-each-landing-from-its-landing-commit-alone,
//! timber-reads-sluice-and-moon-and-neither-knows-timber). No record that
//! sluice keeps of the branch is read, neither on the remote nor in the
//! host's files. The landing verifies no signature and signs nothing
//! (a-claim-counts-only-through-a-signer-the-policy-names,
//! timber-signs-only-what-its-own-party-observed).
//!
//! It asks sluice to do one thing, to run a check at a landed revision, by
//! `sluice check` ([`asks`]), and only where a remote is bound, since
//! sluice signs no result without one and only a signed result counts
//! (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
//!
//! With a remote bound, every read opens with the remote's listing
//! of each signer's run records, and for landed of the branch's head,
//! fetches the objects it names in one fetch, and remakes the host's copy
//! of each whole, so a copy is the listing as of one fetch and says when
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). The
//! fetch writes the copy and nothing else. Where the remote does not
//! answer, landed reads the copy of the branch's head, and verdicts-of and
//! checks-at the copy of the records, nothing is fetched, and each answers
//! over it as over the remote, saying when it was fetched and carrying
//! git's words; where the copy holds nothing an operation needs, the
//! remote's failure is its answer
//! (absent-refused-and-unreadable-are-three-answers). With no remote
//! bound, the repository's own branch is the landing. Newest reads every
//! branch's line in the same way, and answers each branch at its newest
//! landing commit.
//!
//! The signed results that a landing names are in its landing commit, so
//! they are read from the repository's commits alone: no remote and no ref
//! of sluice's is asked for them, and the result's bytes are the store's to
//! give ([`records::result`] reads them). The recent landings that name
//! results are read from every branch and tag, by every parent, since a landed
//! bolt's own landings are on the second; so they are answered from a whole
//! clone alone, as [`whole`] says.

mod asks;
mod commit;
mod newest;
pub(crate) mod own_key;
mod policy;
mod records;

#[cfg(test)]
mod computer;
#[cfg(test)]
mod counted;

#[cfg(test)]
mod followed;

#[cfg(test)]
mod published;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::PathBuf;

use timber_seams::{
    AsksAnswered, Branch, Check, IsLanded, LandedResults, Landing, LastRead, Newest, NoAsk, Read,
    RecentLanding, Revision, Runs, Seam, SeamError, SeamResult, SignedResult, Source, UnreadRecord,
    Verdict, Verdicts, Why,
};

use super::copy::{self, Refs, HEADS};
use super::remote::{self, Remote};
use super::whole;
use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};
use commit::{Commit, Named};

/// Where sluice keeps its refs, and the copy keeps them.
const SLUICE: &str = "refs/sluice/";

/// The refs of sluice's that the landing reads: each signer's run
/// records. The copy holds no other, so the remake of it deletes one an
/// earlier timber kept, such as a branch's state.
fn read_by_the_landing(name: &str) -> bool {
    name.starts_with(records::RUNS)
}

/// The opening read of an operation: each signer's run records, by its
/// ref's name and the object it names, and for landed the branch's head,
/// none where there is no such branch; and how they were read.
struct Opened {
    listed: BTreeMap<String, String>,
    head: Option<String>,
    read: Read,
}

/// The landing seam bound to sluice over the repository at a path, and
/// the remote that holds its branches and sluice's run records, where one
/// is bound.
#[derive(Clone, Debug)]
pub struct Sluice {
    repository: PathBuf,
    remote: Option<String>,
    git: Tool,
    sluice: Tool,
    /// Each run record read, by the signer whose ref holds it and its
    /// blob, kept for the life of the handle.
    records: RefCell<BTreeMap<(String, String), records::Record>>,
    /// Each record that could not be read, by its signer and its path in the
    /// signer's ref, which is empty for a ref that points at no commit.
    passed_over: RefCell<BTreeMap<(String, String), SeamError>>,
}

fn source() -> Source {
    Source::new(Seam::Landing, "sluice")
}

impl Sluice {
    /// sluice's landings of the repository at `repository`, on `remote`
    /// where one is bound and on the repository's own branches otherwise,
    /// read with `git` and asked for checks with `sluice`, each as found on
    /// `PATH`.
    pub fn new(repository: impl Into<PathBuf>, remote: Option<String>) -> Sluice {
        Sluice {
            repository: repository.into(),
            remote,
            git: Tool::new("git", source()),
            sluice: Tool::new("sluice", source()),
            records: RefCell::default(),
            passed_over: RefCell::default(),
        }
    }

    /// git run as `program`.
    pub fn git_program(mut self, program: impl Into<PathBuf>) -> Sluice {
        self.git = Tool::new(program, source());
        self
    }

    /// sluice run as `program`.
    pub fn sluice_program(mut self, program: impl Into<PathBuf>) -> Sluice {
        self.sluice = Tool::new(program, source());
        self
    }

    /// The landing seam and this profile, as every answer names them.
    pub fn source(&self) -> &Source {
        self.git.source()
    }
}

impl Sluice {
    /// git run in the repository with `args`, answering when it exits
    /// with one of `allowed`.
    fn git<S: AsRef<OsStr>>(&self, args: &[S], allowed: &[i32]) -> SeamResult<Ran> {
        let mut all = vec![OsStr::new("-C"), self.repository.as_os_str()];
        all.extend(args.iter().map(AsRef::as_ref));
        self.git
            .output(None, &all, GIT_REPOSITORY_ENV, &[], allowed)
    }

    /// The last landing of the push that landed the commit `id`, on the line
    /// of any branch that the repository holds: its copy of the landing's
    /// remote, git's own of a remote, or a branch of its own.
    fn last_of_its_push(&self, id: &str) -> SeamResult<Option<Revision>> {
        let contains = format!("--contains={id}");
        let mut args = vec!["for-each-ref", "--format=%(objectname)", &contains];
        let copied = copy::of(HEADS);
        args.extend([copied.as_str(), "refs/remotes/", HEADS]);
        let ran = self.git(&args, &[0])?;
        let heads = String::from_utf8_lossy(&ran.stdout);
        let heads: BTreeSet<&str> = heads.lines().filter(|head| *head != id).collect();
        let format = commit::line_format();
        for head in heads {
            let above = format!("{id}..{head}");
            let args = ["log", "--first-parent", "--reverse", "--no-show-signature"];
            let ran = self.git(&[&args[..], &[&format, &above]].concat(), &[0])?;
            let above = Commit::line(&String::from_utf8_lossy(&ran.stdout));
            if let Some(last) = commit::last_of_its_push(id, &above) {
                return Ok(Some(last));
            }
        }
        Ok(None)
    }

    /// The host's copy of what is fetched from the remote.
    fn copy(&self) -> Refs<'_> {
        Refs {
            git: &self.git,
            repository: &self.repository,
        }
    }

    /// The opening read of every operation, landed's naming `branch`.
    /// With no remote bound, the repository read, and its own branch's
    /// head. With one, the remote's listing of each signer's run records,
    /// and of `branch`'s head, every object it names fetched
    /// ([`Remote::brought`]), and the copy of each remade whole from the
    /// listing; where the listing or the fetch does not answer, what the
    /// operation needs as the copy holds it.
    fn open(&self, branch: Option<&Branch>) -> SeamResult<Opened> {
        let head = branch.map(|branch| format!("{HEADS}{branch}"));
        let Some(remote) = &self.remote else {
            self.git(&["rev-parse", "--git-common-dir"], &[0])?;
            return Ok(Opened {
                listed: BTreeMap::new(),
                head: match &head {
                    Some(head) => self.commit(head)?,
                    None => None,
                },
                read: Read::Source,
            });
        };
        let runs = format!("{}*", records::RUNS);
        let mut patterns = vec![runs.as_str()];
        patterns.extend(head.as_deref());
        let is_head = |name: &str| Some(name) == head.as_deref();
        let brought = Remote {
            git: &self.git,
            repository: &self.repository,
            address: remote,
        }
        .brought(&patterns, |name| read_by_the_landing(name) || is_head(name));
        let (heads, listed): (BTreeMap<_, _>, BTreeMap<_, _>) = match brought {
            Ok(brought) => brought.into_iter().partition(|(name, _)| is_head(name)),
            Err(failed) => return self.as_fetched(head.as_deref(), failed),
        };
        self.copy().remake(SLUICE, &listed)?;
        // A branch the remote does not list leaves the copy, so the copy
        // never holds a branch the remote no longer did.
        if let Some(head) = &head {
            self.copy().remake(head, &heads)?;
        }
        Ok(Opened {
            listed,
            head: heads.into_values().next(),
            read: Read::Source,
        })
    }

    /// The opening read as the copy was last fetched, for `failed`, the
    /// remote's unreadable answer: landed's the copy of the branch's
    /// `head` and when it was fetched, and verdicts-of's and checks-at's the
    /// copy of the run records at the oldest time among them; `failed`
    /// itself where it is not unreadable or the copy holds nothing of it.
    fn as_fetched(&self, head: Option<&str>, failed: SeamError) -> SeamResult<Opened> {
        let said = match &failed {
            SeamError::Unreadable(u) => u.said.clone().unwrap_or_default(),
            _ => return Err(failed),
        };
        let copy = self.copy();
        if let Some(head) = head {
            let Some((commit, at)) = copy.head(head)? else {
                return Err(failed);
            };
            return Ok(Opened {
                listed: BTreeMap::new(),
                head: Some(commit),
                read: Read::Kept { at, said },
            });
        }
        let listed = copy.held(records::RUNS)?;
        let mut oldest: Option<u64> = None;
        for name in listed.keys() {
            let Some(at) = copy.when(name)? else {
                return Err(failed);
            };
            oldest = Some(oldest.map_or(at, |o| o.min(at)));
        }
        let Some(at) = oldest else {
            return Err(failed);
        };
        Ok(Opened {
            listed,
            head: None,
            read: Read::Kept { at, said },
        })
    }

    /// The commit `name` names in the repository, `None` when it holds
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

    /// Whether the repository's copy of the remote names `branch` its
    /// default one; a repository with no such copy names none.
    fn is_the_default(&self, branch: &Branch) -> SeamResult<bool> {
        let Some(remote) = &self.remote else {
            return Ok(false);
        };
        let copy = format!("refs/remotes/{remote}/");
        let head = format!("{copy}HEAD");
        // 128 is git's answer to a remote given by its address, which has no
        // such ref.
        let ran = self.git(&["symbolic-ref", "--quiet", &head], &[0, 1, 128])?;
        let named = String::from_utf8_lossy(&ran.stdout);
        Ok(ran.code == Some(0) && named.trim().strip_prefix(&copy) == Some(branch.as_str()))
    }

    /// Whether the first-parent line of `head`, `head` among it, holds
    /// `commit`.
    fn on_the_line(&self, head: &str, commit: &str) -> SeamResult<bool> {
        let ran = self.git(&["rev-list", "--first-parent", head], &[0])?;
        Ok(String::from_utf8_lossy(&ran.stdout)
            .lines()
            .any(|line| line == commit))
    }
}

/// `answer` on one commit as the seam says it, and how the branch was read.
fn is_landed(answer: commit::Read, read: Read) -> IsLanded {
    let (landed, judging) = match answer {
        commit::Read::NotLanded => (false, None),
        commit::Read::Landed(judging) => (true, judging),
    };
    IsLanded {
        landed,
        judging,
        read,
    }
}

/// `word` as a shell reads it back as one word: as it is where every
/// character is one that no shell reads, and in single quotes otherwise.
fn quoted(word: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "@%+=:,./-_".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        return word.into();
    }
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// The verdicts of one combination, and each record of it that cannot be read.
type Recorded = (Vec<Verdict>, Vec<UnreadRecord>);

impl Landing for Sluice {
    /// Landed only where the revision is one of sluice's landing commits
    /// on the first-parent line of the branch's head, the head among
    /// them; with a yes, the judging revision its `Sluice-Judged-At`
    /// trailer names, or none where it carries none, and each result that
    /// its `Sluice-Signed-Result` trailers name
    /// (timber-reads-each-landing-from-its-landing-commit-alone,
    /// the-policy-is-read-from-a-landed-revision).
    fn landed(&self, branch: &Branch, revision: &Revision) -> SeamResult<IsLanded> {
        let answer = self.open(Some(branch)).and_then(|opened| {
            let read = self.landed_over(&opened, revision)?;
            Ok(is_landed(read, opened.read))
        });
        let said = match &answer {
            Ok(IsLanded {
                landed: false,
                read: Read::Kept { said, .. },
                ..
            }) => said.clone(),
            Err(SeamError::Unreadable(unread)) => unread.said.clone().unwrap_or_default(),
            _ => return answer,
        };
        match self.landed_by_gits_own(branch, revision, said)? {
            Some(landed) => Ok(landed),
            None => answer,
        }
    }

    /// The verdicts of the signed run records, under every signer's ref
    /// on the remote, of the combination the revision's `Sluice-Tested`
    /// trailer names. With no remote bound, sluice signed nothing, and a
    /// revision no trailer names was landed on no verdict: both answer
    /// an empty set. Where the set is empty and an older sluice made the
    /// landing, the answer says so.
    fn verdicts_of(&self, revision: &Revision) -> SeamResult<Verdicts> {
        let opened = self.open(None)?;
        let (verdicts, unread) = self.verdicts_over(&opened, revision)?;
        let lacking = if verdicts.is_empty() {
            self.by_an_older_sluice(revision)?
        } else {
            None
        };
        Ok(Verdicts {
            verdicts,
            unread,
            lacking,
            read: opened.read,
        })
    }

    /// Each branch the remote holds, or the repository where none is
    /// bound, at the newest landing commit on its first-parent line, by
    /// name; a branch whose line holds none is not answered, and where the
    /// remote does not answer, each as last answered from it.
    fn newest(&self) -> SeamResult<Newest> {
        self.each_newest()
    }

    /// The newest landing on the newer of the copy's line of the branch and
    /// git's own copy's ([`Sluice::newest_last_read`]).
    fn last_read(&self, branch: &Branch) -> SeamResult<LastRead> {
        self.newest_last_read(branch)
    }

    fn default_branch(&self) -> SeamResult<Branch> {
        remote::default_branch(&self.git, &self.repository, self.remote.as_deref())
    }

    /// The landing commits dated after `since` that name results, among the
    /// commits that any branch or tag of the remote reaches, or of the
    /// repository where none is bound, by every parent. git's own `--since` is
    /// not asked for: it stops at the first older commit. git passes over a
    /// tag that names no commit. `branch` landed those on the first-parent
    /// line of its head.
    fn naming_since(&self, branch: &Branch, since: u64) -> SeamResult<Vec<RecentLanding>> {
        let refs = whole::every_ref(&self.git, &self.repository, self.remote.as_deref())?;
        // git reads the history of `HEAD` where it is given nothing.
        if refs.is_empty() {
            return Ok(Vec::new());
        }
        let format = commit::line_format();
        let mut args = vec![OsStr::new("-C"), self.repository.as_os_str()];
        args.extend(["log", "--no-show-signature"].map(OsStr::new));
        args.extend(commit::MAY_BE_LANDINGS.map(OsStr::new));
        args.extend([format.as_str(), "--stdin"].map(OsStr::new));
        let objects: String = refs.values().map(|object| format!("{object}\n")).collect();
        let ran = self
            .git
            .fed(None, &args, GIT_REPOSITORY_ENV, &[], objects.as_bytes())?;
        if ran.code != Some(0) {
            return Err(self.git.failed(&args, &ran));
        }
        let commits = Commit::line(&String::from_utf8_lossy(&ran.stdout));
        let own = match refs.get(&format!("{HEADS}{branch}")) {
            Some(head) => {
                let mut args = vec!["log", "--first-parent", "--no-show-signature"];
                args.extend(commit::MAY_BE_LANDINGS);
                args.extend(["--format=%H", head.as_str()]);
                let ran = self.git(&args, &[0])?;
                let ids = String::from_utf8_lossy(&ran.stdout);
                ids.lines().map(str::to_string).collect()
            }
            None => BTreeSet::new(),
        };
        Ok(commit::recent(&commits, &own, since))
    }

    /// The results that the `Sluice-Signed-Result` lines of the revision's
    /// landing commit name. Only where it has none are the landings before
    /// it on its first-parent line read, for the newest that has one; and
    /// only where it says that a later landing of its push names them are
    /// those above it, for that landing.
    fn results_of(
        &self,
        revision: &Revision,
        of: Option<&BTreeSet<Check>>,
    ) -> SeamResult<LandedResults> {
        let id = self.held_commit(revision)?;
        let commit = self.read_commit(&id)?;
        match commit.results(of) {
            Some(Ok(LandedResults::LaterEntry { .. })) => {
                let later = self.last_of_its_push(&id)?;
                return Ok(LandedResults::LaterEntry { later });
            }
            Some(Ok(said)) => return Ok(said),
            Some(Err(why)) => {
                let what = format!("{} of {id}", commit::SIGNED_RESULT);
                let why = SeamError::unreadable(self.source(), what, Some(why));
                let named = commit.each_line().0;
                let named = named.into_iter();
                let named = named.filter(|n| of.is_none_or(|of| of.contains(&n.check)));
                let named = named.collect();
                return Ok(LandedResults::Unread { why, named });
            }
            None => {}
        }
        let mut args = vec!["log", "--first-parent", "--no-show-signature"];
        args.extend(commit::MAY_BE_LANDINGS);
        let format = commit::line_format();
        args.extend([format.as_str(), id.as_str()]);
        let ran = self.git(&args, &[0])?;
        let line = Commit::line(&String::from_utf8_lossy(&ran.stdout));
        Ok(match commit::newest_with_results(&line) {
            Some(earlier) => LandedResults::Silent { earlier },
            None => LandedResults::Before,
        })
    }

    fn read_result(&self, bytes: &[u8]) -> SeamResult<SignedResult> {
        records::result(self.source(), bytes)
    }

    /// `sluice check` for the commit's full id, naming the branch unless the
    /// repository's copy of the remote says that it is the default one. A
    /// job's clone often says nothing of it, and naming the branch is right
    /// for any.
    fn again(&self, branch: &Branch, revision: &Revision, check: &Check) -> SeamResult<String> {
        let id = self.held_commit(revision)?;
        let check = quoted(check.as_str());
        let again = format!("sluice check {id} --check {check} --again");
        Ok(if self.is_the_default(branch)? {
            again
        } else {
            format!("{again} --branch {}", quoted(branch.as_str()))
        })
    }

    /// The results of the signed run records of the revision itself, under
    /// every signer's ref on the remote: those whose statement names the
    /// revision as its combination, read as [`Landing::verdicts_of`] reads
    /// a merge's. With no remote bound, sluice signed nothing, and the
    /// answer is an empty set.
    fn checks_at(&self, revision: &Revision) -> SeamResult<Verdicts> {
        let opened = self.open(None)?;
        let (verdicts, unread) = self.checks_over(&opened, revision)?;
        Ok(Verdicts {
            verdicts,
            unread,
            lacking: None,
            read: opened.read,
        })
    }

    /// By sluice's policy at `judging` and the task's files at `revision`.
    fn runs(
        &self,
        branch: &Branch,
        judging: &Revision,
        revision: &Revision,
        check: &Check,
    ) -> SeamResult<Runs> {
        self.runs_at(branch, judging, revision, check)
    }

    /// The run records that are of no form that sluice writes, each naming
    /// the remote, the signer's ref and its path, and each signer's ref that
    /// points at no commit.
    fn passed_over(&self) -> Vec<SeamError> {
        self.passed_over.borrow().values().cloned().collect()
    }

    /// Asked of sluice by one run of `sluice check` ([`asks`]) at the
    /// revision's whole commit, absent where the repository holds none;
    /// refused with nothing run where no remote is bound, since sluice
    /// signs no result there.
    fn ask_checks(
        &self,
        branch: &Branch,
        revision: &Revision,
        checks: &[Check],
    ) -> SeamResult<AsksAnswered> {
        if self.remote.is_none() {
            let why = asks::not_taken(revision, checks, NoAsk::Unsigned);
            return Err(SeamError::refused(self.source(), why, None));
        }
        let ask = asks::Ask {
            branch,
            revision,
            commit: &self.held_commit(revision)?,
            checks,
        };
        ask.made(&self.sluice, &self.repository)
    }
}

impl Sluice {
    /// `revision` read as a landing of the branch whose head `opened`
    /// holds; a branch with no head, and a revision the repository does not
    /// hold, have landed nothing.
    fn landed_over(&self, opened: &Opened, revision: &Revision) -> SeamResult<commit::Read> {
        let Some(head) = &opened.head else {
            return Ok(commit::Read::NotLanded);
        };
        let Some(id) = self.commit(revision.as_str())? else {
            return Ok(commit::Read::NotLanded);
        };
        if !self.on_the_line(head, &id)? {
            return Ok(commit::Read::NotLanded);
        }
        let format = commit::format();
        let ran = self.git(&["log", "-1", "--no-show-signature", &format, &id], &[0])?;
        let landing = Commit::of(&id, &String::from_utf8_lossy(&ran.stdout));
        let mut named = Vec::new();
        if landing.is_a_landing() {
            for value in &landing.judged_at {
                named.push(self.judging(&landing, value)?);
            }
        }
        landing.read(&named).map_err(|why| {
            let what = format!("{} of {id}", commit::JUDGED_AT);
            SeamError::unreadable(self.source(), what, Some(why))
        })
    }

    /// A yes for `revision` by git's own copy of the remote's `branch`, which a
    /// pull moves and timber's does not follow, at the date of `revision`, the
    /// remote does not answer, with its words, `said`; none where that copy says
    /// no yes.
    fn landed_by_gits_own(
        &self,
        branch: &Branch,
        revision: &Revision,
        said: String,
    ) -> SeamResult<Option<IsLanded>> {
        let Some(remote) = &self.remote else {
            return Ok(None);
        };
        let copy = self.copy();
        let Some(head) = copy.gits_own(remote, branch)? else {
            return Ok(None);
        };
        let opened = Opened {
            listed: BTreeMap::new(),
            head: Some(head),
            read: Read::Source,
        };
        let mut answer = is_landed(self.landed_over(&opened, revision)?, opened.read);
        if !answer.landed {
            return Ok(None);
        }
        let at = copy.dated(revision.as_str())?;
        answer.read = Read::Merged { at, said };
        Ok(Some(answer))
    }

    /// `value`, one that `landing` gives `Sluice-Judged-At`, resolved
    /// against its first-parent line. sluice writes a commit's full id, so
    /// any other value, a ref's name among them, names no commit.
    fn judging(&self, landing: &Commit, value: &str) -> SeamResult<Named> {
        let full = matches!(value.len(), 40 | 64) && value.bytes().all(|b| b.is_ascii_hexdigit());
        let held = if full { self.commit(value)? } else { None };
        let Some(at) = held else {
            return Ok(Named::NotHeld(value.into()));
        };
        Ok(if self.on_the_line(&landing.parents[0], &at)? {
            Named::OnTheLine(at)
        } else {
            Named::OffTheLine(at)
        })
    }

    fn verdicts_over(&self, opened: &Opened, revision: &Revision) -> SeamResult<Recorded> {
        let Some(remote) = &self.remote else {
            return Ok(Recorded::default());
        };
        let commit = self.held_commit(revision)?;
        let ran = self.git(
            &[
                "log",
                "-1",
                "--format=%(trailers:key=Sluice-Tested,valueonly)",
                &commit,
            ],
            &[0],
        )?;
        let trailer = String::from_utf8_lossy(&ran.stdout);
        let Some(combination) = trailer.lines().map(str::trim).find(|l| !l.is_empty()) else {
            return Ok(Recorded::default());
        };
        self.recorded(opened, remote, combination)
    }

    fn checks_over(&self, opened: &Opened, revision: &Revision) -> SeamResult<Recorded> {
        let Some(remote) = &self.remote else {
            return Ok(Recorded::default());
        };
        let commit = self.held_commit(revision)?;
        self.recorded(opened, remote, &commit)
    }

    /// The commit `id` by its parents and its trailers.
    fn read_commit(&self, id: &str) -> SeamResult<Commit> {
        let format = commit::format();
        let ran = self.git(&["log", "-1", "--no-show-signature", &format, id], &[0])?;
        Ok(Commit::of(id, &String::from_utf8_lossy(&ran.stdout)))
    }

    /// That an older sluice made `revision`, where it is a landing commit with
    /// no `Sluice-Signed-Result` line: a sluice that writes them writes one on
    /// each landing, `none` among them.
    fn by_an_older_sluice(&self, revision: &Revision) -> SeamResult<Option<SeamError>> {
        let Some(id) = self.commit(revision.as_str())? else {
            return Ok(None);
        };
        let commit = self.read_commit(&id)?;
        let older = commit.is_a_landing() && commit.signed_results.is_empty();
        Ok(older.then(|| {
            let landing = revision.clone();
            SeamError::refused(self.source(), Why::OlderSluice { landing }, None)
        }))
    }

    /// The full id of the commit `revision` names, absent naming it where
    /// the repository holds none.
    fn held_commit(&self, revision: &Revision) -> SeamResult<String> {
        self.commit(revision.as_str())?
            .ok_or_else(|| SeamError::absent(self.source(), format!("revision {revision}")))
    }

    /// The verdicts of every signer's records of `combination`, and each of
    /// those records that cannot be read.
    fn recorded(&self, opened: &Opened, remote: &str, combination: &str) -> SeamResult<Recorded> {
        let runs: Vec<(String, String)> = opened
            .listed
            .iter()
            .filter_map(|(name, object)| {
                name.strip_prefix(records::RUNS)
                    .map(|signer| (signer.to_string(), object.clone()))
            })
            .collect();
        if runs.is_empty() {
            return Ok(Recorded::default());
        }
        let (under, unread) = self.held(remote, &runs, Some(&format!("{combination}/")))?;
        // Beyond the combination only a pass is sought, so a record there that
        // cannot be read is passed over.
        let verdicts = records::verdicts(remote, combination, &under, || {
            Ok(self.held(remote, &runs, None)?.0)
        })?;
        Ok((verdicts, unread))
    }
}

#[cfg(test)]
mod tests {
    use super::quoted;

    #[test]
    fn a_word_that_a_shell_would_read_is_quoted() {
        for plain in ["cli:build", "bolt/x", "@acme/cli:build"] {
            assert_eq!(quoted(plain), plain);
        }
        assert_eq!(quoted("fix/$(id)"), "'fix/$(id)'");
        assert_eq!(quoted("it's"), r"'it'\''s'");
    }
}
