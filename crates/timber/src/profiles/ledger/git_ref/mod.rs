//! The ledger seam held as git refs: one ref per channel,
//! `refs/timber/ledger/<channel>` where the repository declares no
//! component and `refs/timber/ledger/<component>/<channel>` where it
//! declares components (a-channel-is-its-component-and-its-name), each
//! commit holding one promotion claim and naming as its one parent the
//! commit of the claim before it, the first a commit with no parent
//! (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
//!
//! Where a remote is bound, every chain and append first reads the
//! remote's ref into the repository's own copy, which moves only forward:
//! a remote that no longer extends what this repository read is a fork,
//! or a loss of the claims it no longer holds, reported and never chosen
//! between
//! (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
//! Append is a push that only fast-forwards, never forced, and a push
//! refused is answered after a read again, never retried
//! (a-name-moves-only-from-the-digest-it-is-expected-at). A remote that
//! does not answer leaves the chain answered from the repository's copy
//! as last fetched, saying when, with git's words, and nothing appended
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). The
//! copy keeps an empty read as any other: beside the fetched refs, in the
//! repository's common git directory, `timber/fetched/<channel>` holds
//! when the remote last held none of the channel, so a channel read empty
//! is answered as a chain of no claims as last read, never absent. With
//! no remote, the repository's own ref is the ledger, moved only from the
//! commit it was read at.
//!
//! The push reaches the remote with the host's own git credentials at the
//! moment of use, and the profile keeps none
//! (timber-keeps-no-credential).

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

use timber_seams::{
    canonical, Chain, ChannelId, Claim, Digest, Envelope, Ledger, Promotion, Read, Seam, SeamError,
    SeamResult, Source, Why,
};

use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};

/// The file of each commit's tree holding its claim.
const FILE: &str = "promotion.json";

/// Who writes every commit of the ledger, with the claim's own time.
const IDENTITY: &str = "timber <timber@localhost>";

/// The ledger seam held as refs of the repository at a path, pushed to
/// and fetched from a remote where one is bound.
#[derive(Clone, Debug)]
pub struct GitRef {
    repository: PathBuf,
    remote: Option<String>,
    git: Tool,
}

fn source() -> Source {
    Source::new(Seam::Ledger, "git_ref")
}

/// The ref holding `channel`'s chain, the channel as it is spelled: a
/// component's slash is a segment of the ref's path, which git allows.
fn ledger(channel: &ChannelId) -> String {
    format!("refs/timber/ledger/{}", channel.spelled())
}

/// The ref the remote's chain of `channel` is fetched into, made anew at
/// every fetch, so its reflog says when the remote was last read.
fn fetched(channel: &ChannelId) -> String {
    format!("refs/timber/fetched/{}", channel.spelled())
}

/// The time now, in seconds since the Unix epoch.
fn now() -> u64 {
    crate::clock::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// A chain as a read found it: each claim by the commit holding it, from
/// the first, and how it was read.
struct Held {
    links: Vec<(String, Envelope)>,
    read: Read,
}

impl Held {
    fn head(&self) -> Option<&(String, Envelope)> {
        self.links.last()
    }

    fn head_digest(&self) -> Option<Digest> {
        self.head().map(|(_, e)| e.digest())
    }
}

fn digests(links: &[(String, Envelope)]) -> String {
    links
        .iter()
        .map(|(_, e)| e.digest().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

impl GitRef {
    /// The chains of the repository at `repository`, as `remote` holds
    /// them where one is bound and as the repository does otherwise, with
    /// `git` as found on `PATH`.
    pub fn new(repository: impl Into<PathBuf>, remote: Option<String>) -> GitRef {
        GitRef {
            repository: repository.into(),
            remote,
            git: Tool::new("git", source()),
        }
    }

    /// The ledger seam and this profile, as every answer names them.
    pub fn source(&self) -> &Source {
        self.git.source()
    }

    fn args<'a, S: AsRef<OsStr>>(&'a self, args: &'a [S]) -> Vec<&'a OsStr> {
        let mut all = vec![
            OsStr::new("-C"),
            self.repository.as_os_str(),
            OsStr::new("-c"),
            OsStr::new("core.logAllRefUpdates=always"),
        ];
        all.extend(args.iter().map(AsRef::as_ref));
        all
    }

    /// git run in the repository with `args`, answering when it exits
    /// with one of `allowed`.
    fn git<S: AsRef<OsStr>>(&self, args: &[S], allowed: &[i32]) -> SeamResult<Ran> {
        self.git
            .output(None, &self.args(args), GIT_REPOSITORY_ENV, &[], allowed)
    }

    /// git run with `input` on its stdin, answering what it printed,
    /// trimmed, when it exits 0.
    fn fed<S: AsRef<OsStr>>(&self, args: &[S], input: &[u8]) -> SeamResult<String> {
        let all = self.args(args);
        let ran = self.git.fed(None, &all, GIT_REPOSITORY_ENV, &[], input)?;
        if ran.code != Some(0) {
            return Err(self.git.failed(&all, &ran));
        }
        Ok(String::from_utf8_lossy(&ran.stdout).trim().to_string())
    }

    /// The commit `name` names, `None` when it names none.
    fn commit_at(&self, name: &str) -> SeamResult<Option<String>> {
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

    fn is_ancestor(&self, ancestor: &str, of: &str) -> SeamResult<bool> {
        let ran = self.git(&["merge-base", "--is-ancestor", ancestor, of], &[0, 1])?;
        Ok(ran.code == Some(0))
    }

    /// `name` moved to `to` from `from`, or made where `from` is `None`,
    /// its move logged.
    fn move_ref(&self, name: &str, to: &str, from: Option<&str>, why: &str) -> SeamResult<Ran> {
        self.git(
            &[
                "update-ref",
                "--create-reflog",
                "-m",
                why,
                name,
                to,
                from.unwrap_or(""),
            ],
            &[0, 128],
        )
    }

    /// The claim `commit` holds; unreadable naming the commit where its
    /// tree holds no claim.
    fn envelope_at(&self, channel: &ChannelId, commit: &str) -> SeamResult<Envelope> {
        let ran = self.git(
            &["cat-file", "blob", &format!("{commit}:{FILE}")],
            &[0, 128],
        )?;
        let envelope = (ran.code == Some(0))
            .then(|| serde_json::from_slice::<Envelope>(&ran.stdout).ok())
            .flatten();
        envelope.ok_or_else(|| {
            SeamError::unreadable(
                self.source(),
                format!("the chain of {channel} at {commit}"),
                Some(format!("{commit} holds no {FILE} holding a claim")),
            )
        })
    }

    /// Every claim from the first commit to `tip`, in order; unreadable
    /// naming the first commit with two parents, or holding no claim,
    /// never answered in part.
    fn walk(&self, channel: &ChannelId, tip: &str) -> SeamResult<Vec<(String, Envelope)>> {
        let ran = self.git(&["rev-list", "--reverse", "--parents", tip], &[0])?;
        let mut links = Vec::new();
        for line in String::from_utf8_lossy(&ran.stdout).lines() {
            let mut ids = line.split_whitespace();
            let Some(commit) = ids.next() else { continue };
            if ids.count() > 1 {
                return Err(SeamError::unreadable(
                    self.source(),
                    format!("the chain of {channel} at {commit}"),
                    Some(format!("{commit} has more than one parent")),
                ));
            }
            links.push((commit.to_string(), self.envelope_at(channel, commit)?));
        }
        Ok(links)
    }

    /// The newest time, in seconds since the Unix epoch, the repository
    /// wrote `channel`'s ref or fetched its remote's, from their reflogs;
    /// `None` where neither logged a write.
    fn when(&self, channel: &ChannelId) -> SeamResult<Option<u64>> {
        let mut newest = None;
        for name in [ledger(channel), fetched(channel)] {
            if self.commit_at(&name)?.is_none() {
                continue;
            }
            let ran = self.git(
                &[
                    "reflog",
                    "show",
                    "--date=unix",
                    "--format=%gd",
                    "-n",
                    "1",
                    &name,
                ],
                &[0],
            )?;
            let text = String::from_utf8_lossy(&ran.stdout);
            let at = text
                .rsplit_once("@{")
                .and_then(|(_, rest)| rest.trim().strip_suffix('}'))
                .and_then(|n| n.parse::<u64>().ok());
            newest = newest.max(at);
        }
        Ok(newest)
    }

    /// Where the copy keeps when the remote last held none of
    /// `channel`, in the repository's common git directory beside the
    /// fetched refs
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
    fn empty_mark(&self, channel: &ChannelId) -> SeamResult<PathBuf> {
        let ran = self.git(
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
            &[0],
        )?;
        let common = PathBuf::from(String::from_utf8_lossy(&ran.stdout).trim());
        Ok(common
            .join("timber")
            .join("fetched")
            .join(channel.spelled()))
    }

    fn cannot(path: &std::path::Path, e: &io::Error) -> SeamError {
        SeamError::unreadable(
            &Source::host(path),
            path.display().to_string(),
            Some(e.to_string()),
        )
    }

    /// The remote answered that it holds none of `channel`, now: kept
    /// beside the fetched refs, so a later read the remote does not
    /// answer is that empty chain as last read
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
    fn keep_empty(&self, channel: &ChannelId) -> SeamResult<()> {
        let path = self.empty_mark(channel)?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| Self::cannot(dir, &e))?;
        }
        fs::write(&path, format!("{}\n", now())).map_err(|e| Self::cannot(&path, &e))
    }

    /// When the remote last held none of `channel`, `None` where no read
    /// found it so.
    fn kept_empty(&self, channel: &ChannelId) -> SeamResult<Option<u64>> {
        let path = self.empty_mark(channel)?;
        match fs::read_to_string(&path) {
            Ok(text) => text.trim().parse::<u64>().map(Some).map_err(|e| {
                SeamError::unreadable(
                    &Source::host(&path),
                    path.display().to_string(),
                    Some(e.to_string()),
                )
            }),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Self::cannot(&path, &e)),
        }
    }

    /// The remote not answering, for `failed`, git's own words: the
    /// repository's copy of `channel`'s chain as last fetched or
    /// appended, saying when, a channel last read holding none a chain of
    /// no claims; `failed` itself where the copy holds nothing of it
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
    fn kept(&self, channel: &ChannelId, failed: SeamError) -> SeamResult<Held> {
        let said = match &failed {
            SeamError::Unreadable(u) => u.said.clone().unwrap_or_default(),
            _ => return Err(failed),
        };
        let Some(local) = self.commit_at(&ledger(channel))? else {
            return match self.kept_empty(channel)? {
                Some(at) => Ok(Held {
                    links: Vec::new(),
                    read: Read::Kept { at, said },
                }),
                None => Err(failed),
            };
        };
        let links = self.walk(channel, &local)?;
        let Some(at) = self.when(channel)? else {
            return Err(failed);
        };
        Ok(Held {
            links,
            read: Read::Kept { at, said },
        })
    }

    /// The opening read of every operation. With a remote: its ref
    /// listed, and fetched, into the repository's copy where it extends
    /// what was read; a remote holding less than was read unreadable
    /// naming the claims it lost, and a remote and a copy that part a
    /// fork naming the first claim of each side, the copy kept
    /// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
    /// With none, the repository's own ref.
    fn read(&self, channel: &ChannelId) -> SeamResult<Held> {
        let name = ledger(channel);
        let Some(remote) = &self.remote else {
            let links = match self.commit_at(&name)? {
                Some(local) => self.walk(channel, &local)?,
                None => Vec::new(),
            };
            return Ok(Held {
                links,
                read: Read::Source,
            });
        };
        let listed = match self.git(&["ls-remote", remote, &name], &[0]) {
            Ok(ran) => String::from_utf8_lossy(&ran.stdout)
                .lines()
                .filter_map(|line| line.split_once('\t'))
                .find(|(_, listed)| *listed == name)
                .map(|(object, _)| object.to_string()),
            Err(failed) => return self.kept(channel, failed),
        };
        let local = self.commit_at(&name)?;
        let Some(_) = listed else {
            return match local {
                None => {
                    self.keep_empty(channel)?;
                    Ok(Held {
                        links: Vec::new(),
                        read: Read::Source,
                    })
                }
                Some(local) => Err(self.lost(channel, remote, &self.walk(channel, &local)?)),
            };
        };

        let scratch = fetched(channel);
        self.git(&["update-ref", "-d", &scratch], &[0])?;
        let fetch = self.git(
            &[
                "fetch",
                "--quiet",
                "--no-tags",
                "--no-write-fetch-head",
                remote,
                &format!("+{name}:{scratch}"),
            ],
            &[0],
        );
        if let Err(failed) = fetch {
            return self.kept(channel, failed);
        }
        let Some(theirs) = self.commit_at(&scratch)? else {
            return Err(SeamError::unreadable(
                self.source(),
                format!("the chain of {channel} fetched from {remote}"),
                Some(format!("{scratch} names no commit after the fetch")),
            ));
        };
        let source = |links| {
            Ok(Held {
                links,
                read: Read::Source,
            })
        };
        let Some(local) = local else {
            let links = self.walk(channel, &theirs)?;
            self.move_ref(&name, &theirs, None, "fetch")?;
            return source(links);
        };
        if local == theirs {
            return source(self.walk(channel, &local)?);
        }
        if self.is_ancestor(&local, &theirs)? {
            let links = self.walk(channel, &theirs)?;
            self.move_ref(&name, &theirs, Some(&local), "fetch")?;
            return source(links);
        }
        let ours = self.walk(channel, &local)?;
        let fetched_links = self.walk(channel, &theirs)?;
        let shared = ours
            .iter()
            .zip(&fetched_links)
            .take_while(|(a, b)| a.0 == b.0)
            .count();
        if shared == fetched_links.len() {
            return Err(self.lost(channel, remote, &ours[shared..]));
        }
        Err(SeamError::refused(
            self.source(),
            Why::Fork {
                predecessor: shared.checked_sub(1).map(|i| ours[i].1.digest()),
                claims: vec![ours[shared].1.digest(), fetched_links[shared].1.digest()],
            },
            None,
        ))
    }

    /// `remote` no longer holds `claims`, which this repository read from
    /// it.
    fn lost(&self, channel: &ChannelId, remote: &str, claims: &[(String, Envelope)]) -> SeamError {
        SeamError::unreadable(
            self.source(),
            format!(
                "the chain of {channel} on {remote}, which no longer holds {}",
                digests(claims)
            ),
            Some(format!(
                "{remote}'s {} does not descend from what this repository read",
                ledger(channel)
            )),
        )
    }

    /// The commit holding `promotion` on `parent`: a tree of one blob,
    /// the envelope's canonical JSON, written by timber at the claim's
    /// time where it reads as a promotion, so no index or working tree is
    /// touched.
    fn commit_of(&self, promotion: &Envelope, parent: Option<&str>) -> SeamResult<String> {
        let blob = self.fed(&["hash-object", "-w", "--stdin"], &canonical(promotion))?;
        let tree = self.fed(
            &["mktree"],
            format!("100644 blob {blob}\t{FILE}\n").as_bytes(),
        )?;
        let at = Claim::from_envelope(promotion)
            .as_ref()
            .and_then(Promotion::of)
            .map_or(0, |p| p.at);
        let mut text = format!("tree {tree}\n");
        if let Some(parent) = parent {
            text.push_str(&format!("parent {parent}\n"));
        }
        text.push_str(&format!(
            "author {IDENTITY} {at} +0000\ncommitter {IDENTITY} {at} +0000\n\npromotion {}\n",
            promotion.digest()
        ));
        self.fed(
            &["hash-object", "-t", "commit", "-w", "--stdin"],
            text.as_bytes(),
        )
    }
}

impl Ledger for GitRef {
    /// The claim's commit on the head's, held when `predecessor` is the
    /// head as the remote holds it; pushed so the remote takes only a
    /// fast-forward. A push refused is read again: refused naming the
    /// remote's head where it moved, and with git's words where it did
    /// not (absent-refused-and-unreadable-are-three-answers). Unreadable
    /// with git's words where the remote does not answer, never appended
    /// to the copy alone.
    fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest> {
        let held = self.read(channel)?;
        if let Read::Kept { said, .. } = &held.read {
            return Err(SeamError::unreadable(
                self.source(),
                format!("the chain of {channel}"),
                Some(said.clone()),
            ));
        }
        let head = held.head_digest();
        if head.as_ref() != predecessor {
            return Err(SeamError::refused(
                self.source(),
                Why::NotHead { head },
                None,
            ));
        }
        let parent = held.head().map(|(commit, _)| commit.as_str());
        let commit = self.commit_of(promotion, parent)?;
        let name = ledger(channel);
        let Some(remote) = &self.remote else {
            let moved = self.move_ref(&name, &commit, parent, "append")?;
            if moved.code == Some(0) {
                return Ok(promotion.digest());
            }
            let head = self.read(channel)?.head_digest();
            return Err(SeamError::refused(
                self.source(),
                Why::NotHead { head },
                None,
            ));
        };
        let pushed = self.git(
            &["push", "--quiet", remote, &format!("{commit}:{name}")],
            &[0, 1],
        )?;
        if pushed.code == Some(0) {
            // The remote holds it; the copy follows, and a copy another
            // writer moved meanwhile is brought forward by the next read.
            self.move_ref(&name, &commit, parent, "append")?;
            return Ok(promotion.digest());
        }
        let words = String::from_utf8_lossy(&pushed.stderr).trim().to_string();
        let now = self.read(channel)?.head_digest();
        let why = if now == head {
            Why::Said
        } else {
            Why::NotHead { head: now }
        };
        Err(SeamError::refused(self.source(), why, Some(words)))
    }

    /// Every claim of `channel` from the first, read from the remote
    /// where one is bound and answers, and from the repository's copy as
    /// last fetched where it does not, a channel last read holding none a
    /// chain of no claims so read
    /// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target);
    /// absent where the source holds none.
    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        let held = self.read(channel)?;
        if held.links.is_empty() && held.read == Read::Source {
            return Err(SeamError::absent(
                self.source(),
                format!("chain of {channel}"),
            ));
        }
        Ok(Chain {
            claims: held.links.into_iter().map(|(_, e)| e).collect(),
            read: held.read,
        })
    }
    /// Unreadable: this profile keeps chains alone, and records nothing
    /// beside them.
    fn record(&self, _: &timber_seams::Record) -> SeamResult<()> {
        Err(SeamError::unreadable(
            &Source::new(Seam::Ledger, "git_ref"),
            "the record",
            Some("the git_ref ledger keeps no publish, report or refusal".into()),
        ))
    }

    /// Absent: this profile holds no publish.
    fn published(
        &self,
        _: Option<&timber_seams::ComponentName>,
    ) -> SeamResult<Vec<timber_seams::Publish>> {
        Err(SeamError::absent(
            &Source::new(Seam::Ledger, "git_ref"),
            "publishes, which the git_ref ledger keeps none of",
        ))
    }

    /// Absent: this profile holds no report.
    fn reports(
        &self,
        _: &timber_seams::EnvironmentName,
        _: &timber_seams::ComponentName,
    ) -> SeamResult<timber_seams::HeldReports> {
        Err(SeamError::absent(
            &Source::new(Seam::Ledger, "git_ref"),
            "reports, which the git_ref ledger keeps none of",
        ))
    }

    /// No backend: nothing of this profile syncs.
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        Ok(timber_seams::StoreSync::NoBackend)
    }
}
