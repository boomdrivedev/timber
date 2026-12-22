//! The landing seam bound to sluice's records: landed from the branch's
//! log, and verdicts-of from the signed run records of the combination
//! that landed the revision, each envelope carried whole as sluice wrote
//! it (timber-reads-sluice-and-moon-and-neither-knows-timber). The
//! landing reads what sluice keeps and asks sluice to do nothing: it
//! verifies no signature and signs nothing
//! (a-claim-counts-only-through-a-signer-the-policy-names,
//! timber-signs-only-what-its-own-party-observed).
//!
//! With a remote bound, every operation opens with the remote's listing
//! of sluice's refs, fetches each branch's log and each signer's records
//! it names in one fetch, and remakes the host's copy of them whole, so
//! the copy is the listing as of one fetch and says when
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). The
//! fetch writes the copy and nothing else. Where the remote does not
//! answer, the listing is read from the copy, nothing is fetched, and
//! both operations answer over it as over the remote, saying when it was
//! fetched and carrying git's words; where the copy holds nothing an
//! operation needs, the remote's failure is its answer
//! (absent-refused-and-unreadable-are-three-answers). With no remote
//! bound, the host's own records are the landing. Newest widens the
//! listing to the remote's branches, and answers each branch whose log
//! and head the remote holds at the revision its last landing done moved
//! it to.

mod dsse;
mod log;
mod newest;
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
}

#[cfg(test)]
mod followed;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::PathBuf;

use timber_seams::{
    Branch, Envelope, IsLanded, Landing, Newest, Read, Revision, Seam, SeamError, SeamResult,
    Source, Verdict, Verdicts,
};

use super::copy::Refs;
use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};

/// Where sluice keeps its refs, and the copy keeps them.
const SLUICE: &str = "refs/sluice/";

/// Where sluice keeps each branch's log.
const STATE: &str = "refs/sluice/state/";

/// Where the repository keeps its branches.
const HEADS: &str = "refs/heads/";

/// The refs of sluice's that the landing reads: each branch's log and
/// each signer's run records.
fn read_by_the_landing(name: &str) -> bool {
    name.starts_with(STATE) || name.starts_with(records::RUNS)
}

/// The opening read of an operation: the listing of sluice's refs the
/// landing reads, each by the object it names, and how it was read. As
/// last fetched, `failed` is the remote's answer, the answer of an
/// operation that needs what the copy does not hold. `heads` is each
/// branch the remote's listing holds, where the operation asked for
/// them and the remote answered.
struct Opened {
    listed: BTreeMap<String, String>,
    read: Read,
    failed: Option<SeamError>,
    heads: Option<BTreeSet<Branch>>,
}

impl Opened {
    /// The remote's failure, where the listing was read from the copy;
    /// `None` where the remote answered.
    fn failed(&self) -> Option<SeamError> {
        self.failed.clone()
    }
}

/// The landing seam bound to sluice over the repository at a path, and
/// the remote that holds sluice's records of its branches, where one is
/// bound.
#[derive(Clone, Debug)]
pub struct Sluice {
    repository: PathBuf,
    remote: Option<String>,
    git: Tool,
    /// Each run record read, by the signer whose ref holds it and its
    /// blob, kept for the life of the handle.
    records: RefCell<BTreeMap<(String, String), records::Record>>,
}

fn source() -> Source {
    Source::new(Seam::Landing, "sluice")
}

/// `envelope` as sluice wrote its run record: for a verdict's envelope,
/// the bytes of the record it was found in, a host's bare DSSE envelope
/// in DSSE's own form and a pool's Sigstore bundle as its signature
/// carries it (timber-signs-only-what-its-own-party-observed).
pub fn as_written(envelope: &Envelope) -> Vec<u8> {
    dsse::write(envelope)
}

impl Sluice {
    /// sluice's records of the repository at `repository`, on `remote`
    /// where one is bound and in the host's own files otherwise, read
    /// with `git` as found on `PATH`.
    pub fn new(repository: impl Into<PathBuf>, remote: Option<String>) -> Sluice {
        Sluice {
            repository: repository.into(),
            remote,
            git: Tool::new("git", source()),
            records: RefCell::default(),
        }
    }

    /// git run as `program`.
    pub fn git_program(mut self, program: impl Into<PathBuf>) -> Sluice {
        self.git = Tool::new(program, source());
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

    /// The opening read of every operation. With no remote bound, the
    /// repository's common directory read, and no refs. With one, the
    /// remote's listing of sluice's refs, each the landing reads fetched
    /// in one fetch, `branch`'s head among them where its log is listed,
    /// and the copy remade whole from the listing; where the listing or
    /// the fetch does not answer, the listing as the copy holds it, and
    /// nothing fetched.
    fn open(&self, branch: Option<&Branch>) -> SeamResult<Opened> {
        self.opened(branch, false)
    }

    /// [`Sluice::open`]'s read, the listing widened to the remote's
    /// branches where `heads`, each answered in [`Opened::heads`] and
    /// none fetched or kept in the copy.
    fn opened(&self, branch: Option<&Branch>, heads: bool) -> SeamResult<Opened> {
        let Some(remote) = &self.remote else {
            self.common()?;
            return Ok(Opened {
                listed: BTreeMap::new(),
                read: Read::Source,
                failed: None,
                heads: None,
            });
        };
        let mut patterns = vec![format!("{SLUICE}*")];
        if heads {
            patterns.push(format!("{HEADS}*"));
        }
        let mut args = vec!["ls-remote", remote.as_str()];
        args.extend(patterns.iter().map(String::as_str));
        let ran = match self.git(&args, &[0]) {
            Ok(ran) => ran,
            Err(failed) => return self.as_fetched(failed),
        };
        let stdout = String::from_utf8_lossy(&ran.stdout);
        let lines: Vec<(&str, &str)> = stdout
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect();
        let listed: BTreeMap<String, String> = lines
            .iter()
            .filter(|(_, name)| read_by_the_landing(name))
            .map(|(object, name)| (name.to_string(), object.to_string()))
            .collect();
        let heads = heads.then(|| {
            lines
                .iter()
                .filter_map(|(_, name)| name.strip_prefix(HEADS).map(Branch::new))
                .collect()
        });
        let mut fetched: Vec<String> = listed.keys().cloned().collect();
        if let Some(branch) = branch {
            if listed.contains_key(&format!("{STATE}{branch}")) {
                fetched.push(format!("{HEADS}{branch}"));
            }
        }
        if !fetched.is_empty() {
            let refs: Vec<&str> = fetched.iter().map(String::as_str).collect();
            if let Err(failed) = self.fetch(remote, &refs) {
                return self.as_fetched(failed);
            }
        }
        self.copy().remake(SLUICE, &listed)?;
        Ok(Opened {
            listed,
            read: Read::Source,
            failed: None,
            heads,
        })
    }

    /// The opening read as the copy was last fetched, for `failed`, the
    /// remote's unreadable answer, at the oldest time among the copy's
    /// refs, all of one fetch; `failed` itself where it is not unreadable
    /// or the copy holds nothing.
    fn as_fetched(&self, failed: SeamError) -> SeamResult<Opened> {
        let said = match &failed {
            SeamError::Unreadable(u) => u.said.clone().unwrap_or_default(),
            _ => return Err(failed),
        };
        let copy = self.copy();
        let listed = copy.held(SLUICE)?;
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
            read: Read::Kept { at, said },
            failed: Some(failed),
            heads: None,
        })
    }

    /// The commit `revision` names in the repository, `None` when it
    /// holds none.
    fn commit(&self, revision: &Revision) -> SeamResult<Option<String>> {
        let ran = self.git(
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{revision}^{{commit}}"),
            ],
            &[0, 1],
        )?;
        Ok((ran.code == Some(0)).then(|| String::from_utf8_lossy(&ran.stdout).trim().to_string()))
    }

    /// The repository's common git directory, where sluice keeps a
    /// branch's records on one host.
    fn common(&self) -> SeamResult<PathBuf> {
        let ran = self.git(
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
            &[0],
        )?;
        Ok(PathBuf::from(
            String::from_utf8_lossy(&ran.stdout).trim_end_matches('\n'),
        ))
    }

    /// `refs` fetched from `remote` into the repository's objects, with
    /// no ref written but the copy, not the remote-tracking one a
    /// configured refspec would move nor `FETCH_HEAD`: each is read after
    /// by the object the remote's listing named.
    fn fetch(&self, remote: &str, refs: &[&str]) -> SeamResult<()> {
        let mut args = vec![
            "fetch",
            "--quiet",
            "--no-tags",
            "--no-write-fetch-head",
            "--refmap=",
            remote,
        ];
        args.extend(refs);
        self.git(&args, &[0]).map(|_| ())
    }

    /// The file at `path` in the tree of `commit`, `None` when the tree
    /// holds none.
    fn file_at(&self, commit: &str, path: &str) -> SeamResult<Option<Vec<u8>>> {
        let listed = self.git(&["ls-tree", "-z", commit, "--", path], &[0])?;
        let Some(blob) = String::from_utf8_lossy(&listed.stdout)
            .split('\0')
            .find_map(|entry| entry.split_whitespace().nth(2).map(str::to_string))
        else {
            return Ok(None);
        };
        Ok(Some(self.git(&["cat-file", "blob", &blob], &[0])?.stdout))
    }
}

impl Landing for Sluice {
    /// Landed only when the branch's log records a landing done whose
    /// commits, the first-parent line from the revision it moved the
    /// branch to back to the one it moved it from, include the revision.
    fn landed(&self, branch: &Branch, revision: &Revision) -> SeamResult<IsLanded> {
        let opened = self.open(Some(branch))?;
        let landed = self.landed_over(&opened, branch, revision)?;
        Ok(IsLanded {
            landed,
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
        let verdicts = self.verdicts_over(&opened, revision)?;
        Ok(Verdicts {
            verdicts,
            read: opened.read,
        })
    }

    /// Each branch whose log sluice keeps and whose head the remote
    /// holds, at the revision the last landing done in its log moved it
    /// to, by name; with no remote bound, the host's own logs and the
    /// repository's branches; from the copy, each branch whose log the
    /// copy holds, since it keeps no heads.
    fn newest(&self) -> SeamResult<Newest> {
        let opened = self.opened(None, true)?;
        let landings = self.newest_over(&opened)?;
        Ok(Newest {
            landings,
            read: opened.read,
        })
    }
}

impl Sluice {
    fn landed_over(
        &self,
        opened: &Opened,
        branch: &Branch,
        revision: &Revision,
    ) -> SeamResult<bool> {
        let log = self.log(opened, branch)?;
        let done = log::landings(&log.bytes)
            .map_err(|why| SeamError::unreadable(self.source(), &log.at, Some(why)))?;
        if done.is_empty() {
            return Ok(false);
        }
        let Some(commit) = self.commit(revision)? else {
            return Ok(false);
        };
        for landing in done {
            let range = format!("{}..{}", landing.from, landing.to);
            let ran = self.git(&["rev-list", "--first-parent", &range], &[0])?;
            if String::from_utf8_lossy(&ran.stdout)
                .lines()
                .any(|line| line == commit)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn verdicts_over(&self, opened: &Opened, revision: &Revision) -> SeamResult<Vec<Verdict>> {
        let Some(remote) = &self.remote else {
            return Ok(vec![]);
        };
        let Some(commit) = self.commit(revision)? else {
            return Err(SeamError::absent(
                self.source(),
                format!("revision {revision}"),
            ));
        };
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
            return Ok(vec![]);
        };
        let runs: Vec<(String, String)> = opened
            .listed
            .iter()
            .filter_map(|(name, object)| {
                name.strip_prefix(records::RUNS)
                    .map(|signer| (signer.to_string(), object.clone()))
            })
            .collect();
        if runs.is_empty() {
            return Ok(vec![]);
        }
        let under = self.held(remote, &runs, Some(&format!("{combination}/")))?;
        records::verdicts(remote, combination, &under, || {
            self.held(remote, &runs, None)
        })
    }
}
