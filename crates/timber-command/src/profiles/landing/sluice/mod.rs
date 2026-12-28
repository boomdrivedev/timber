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
//! bound, the repository's own branch is the landing.

mod asks;
mod commit;
mod dsse;
mod records;

/// sluice's run records as its signers wrote them, each in one of its two
/// forms, kept byte for byte.
#[cfg(test)]
mod fixtures {
    /// A host's record in sluice v0.37.0's shape, a bare DSSE envelope: an
    /// in-toto statement of one result, signed by `ssh-keygen -Y sign -n
    /// sluice-run` over DSSE's pre-authentication encoding, the key named
    /// by its fingerprint.
    pub const HOST: &str = include_str!("fixtures/host-record-linux-x64.json");

    /// A pool's record, a Sigstore bundle, as sluice's GitHub Actions pool
    /// signed it for timber's main on 2026-12-17: the file
    /// `7e96a39b4169f63c9da4733a544925a65a9270d1/linux-arm64/df32f393ebcd5fc4.json`
    /// of `refs/sluice/runs/forge` at bf3c5deb7e76, which timber v0.16.1's
    /// publish refused as no DSSE envelope.
    pub const POOL: &str = include_str!("fixtures/pool-record-linux-arm64.json");

    /// sluice 0.135.0's pool records, as sluice's GitHub Actions pool
    /// signed them for the combination
    /// `5307e627d375c13ea6f473bd1393a643affd32b2`, which landed as c04db597
    /// on boomdrivedev/sluice's main: the files
    /// `linux-x64/4a273cee9eb3422e.json` and
    /// `linux-arm64/2dfdd7a9cfa05c0c.json` under it in
    /// `refs/sluice/runs/forge`, which the publish of 0.135.0 counted and
    /// its follow to beta refused.
    pub const SLUICE_X64: &str = include_str!("fixtures/sluice-0.135.0-linux-x64.json");
    pub const SLUICE_ARM64: &str = include_str!("fixtures/sluice-0.135.0-linux-arm64.json");

    /// sluice's example of a signed run that names its files, the envelope
    /// as a signer's ref holds it, byte for byte: `signed-run.json` of
    /// `crates/sluice/tests/signing/run-with-files/`, the folder that
    /// sluice's change `sluice-reads-a-signed-run-that-names-its-files`
    /// adds, as its commit 905d7231a fixes it.
    pub const NAMED: &str = include_str!("fixtures/run-with-files/signed-run.json");

    /// The statement that [`NAMED`] holds, decoded, byte for byte:
    /// `statement.json` of the same folder
    /// `crates/sluice/tests/signing/run-with-files/`, change and commit
    /// 905d7231a of sluice.
    pub const NAMED_STATEMENT: &str = include_str!("fixtures/run-with-files/statement.json");

    /// The public key of the signer of [`NAMED`].
    pub const NAMED_KEY: &str =
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKsPoRE1n3H/52LTPidFwYDcHGgPs2xXBYxBVWai5Qp6";
}

#[cfg(test)]
mod computer;
#[cfg(test)]
mod counted;

#[cfg(test)]
mod followed;

#[cfg(test)]
mod published;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::PathBuf;

use timber_seams::{
    AsksAnswered, Branch, Check, Envelope, IsLanded, Landing, NamedResult, NoAsk, Read, Revision, Seam,
    SeamError, SeamResult, Source, UnreadRecord, Verdict, Verdicts,
};

use super::copy::{Refs, HEADS};
use super::remote::Remote;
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

/// `envelope` as sluice wrote its run record: for a verdict's envelope,
/// the bytes of the record it was found in, a host's bare DSSE envelope
/// in DSSE's own form and a pool's Sigstore bundle as its signature
/// carries it (timber-signs-only-what-its-own-party-observed).
pub fn as_written(envelope: &Envelope) -> Vec<u8> {
    timber_verify::run::written(envelope)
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

    /// Whether the first-parent line of `head`, `head` among it, holds
    /// `commit`.
    fn on_the_line(&self, head: &str, commit: &str) -> SeamResult<bool> {
        let ran = self.git(&["rev-list", "--first-parent", head], &[0])?;
        Ok(String::from_utf8_lossy(&ran.stdout)
            .lines()
            .any(|line| line == commit))
    }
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
        let opened = self.open(Some(branch))?;
        let (read, results) = self.landed_over(&opened, revision)?;
        let (landed, judging) = match read {
            commit::Read::NotLanded => (false, None),
            commit::Read::Landed(judging) => (true, judging),
        };
        Ok(IsLanded {
            landed,
            judging,
            results,
            read: opened.read,
        })
    }

    /// The verdicts of the signed run records, under every signer's ref
    /// on the remote, of the combination the revision's `Sluice-Tested`
    /// trailer names. With no remote bound, sluice signed nothing, and a
    /// revision no trailer names was landed on no verdict: both answer
    /// an empty set.
    fn verdicts_of(&self, revision: &Revision) -> SeamResult<Verdicts> {
        let opened = self.open(None)?;
        let (verdicts, unread) = self.verdicts_over(&opened, revision)?;
        Ok(Verdicts {
            verdicts,
            unread,
            read: opened.read,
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
            read: opened.read,
        })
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
    /// holds, with the signed results that a landing names; a branch with no head, and a revision the repository does
    /// not hold, have landed nothing.
    fn landed_over(
        &self,
        opened: &Opened,
        revision: &Revision,
    ) -> SeamResult<(commit::Read, Vec<NamedResult>)> {
        let Some(head) = &opened.head else {
            return Ok((commit::Read::NotLanded, Vec::new()));
        };
        let Some(id) = self.commit(revision.as_str())? else {
            return Ok((commit::Read::NotLanded, Vec::new()));
        };
        if !self.on_the_line(head, &id)? {
            return Ok((commit::Read::NotLanded, Vec::new()));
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
        let unreadable = |trailer: &str, why: String| {
            SeamError::unreadable(self.source(), format!("{trailer} of {id}"), Some(why))
        };
        let read = landing
            .read(&named)
            .map_err(|why| unreadable(commit::JUDGED_AT, why))?;
        let results = match read {
            commit::Read::NotLanded => Vec::new(),
            commit::Read::Landed(_) => landing
                .results()
                .map_err(|why| unreadable(commit::SIGNED_RESULT, why))?,
        };
        Ok((read, results))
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

    /// The commit `revision` names, absent naming it where the repository
    /// holds none.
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
