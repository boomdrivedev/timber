//! The host's copy of what a landing profile reads from its remote:
//! timber's own refs under `refs/timber/landing/`, each the remote's
//! ref name with its `refs/` dropped, and each branch's newest landing,
//! worked out from the remote's, under a name of its own, remade at every
//! fetch so its
//! reflog's newest entry says when it was fetched and none older is kept
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target). A copy
//! the remote still lists is never deleted, so two reads of one checkout
//! at once both answer. The fetch writes the copy and nothing else: no
//! remote-tracking ref, no `FETCH_HEAD` and no branch. The copy is the
//! repository's own refs, readable with git and no timber process, and
//! rebuilt by the next read that reaches the remote
//! (every-record-is-readable-with-no-timber-process-running).

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::Path;
use std::time::UNIX_EPOCH;

use timber_seams::{Branch, LastRead, ProvenAt, Revision, SeamError, SeamResult, Why};

use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};

/// Where a remote's branches are, and the copy keeps them.
pub(super) const HEADS: &str = "refs/heads/";

/// Where the copy is kept.
const COPY: &str = "refs/timber/landing/";

/// Which of the copy's branches the remote named its default one, last.
const HEAD: &str = "refs/timber/landing/HEAD";

/// The message of each entry the copy's reflogs hold.
const FETCHED: &str = "timber: fetched from the landing's remote";

/// The copy of the remote's ref `name`.
pub(super) fn of(name: &str) -> String {
    format!("{COPY}{}", name.strip_prefix("refs/").unwrap_or(name))
}

/// The ref where git keeps `remote`'s `branch`.
fn gits(remote: &str, branch: &Branch) -> String {
    format!("refs/remotes/{remote}/{branch}")
}

/// The moment of one landing that has two: the later of timber's, which prove
/// more than its commit's.
fn later(one: ProvenAt, other: ProvenAt) -> ProvenAt {
    match (one, other) {
        (ProvenAt::Read(a), ProvenAt::Read(b)) => ProvenAt::Read(a.max(b)),
        (read @ ProvenAt::Read(_), _) | (_, read) => read,
    }
}

/// Whether git can hold no ref `one` beside `other`, since one's name is a
/// folder of the other's.
fn cannot_stand_beside(one: &str, other: &str) -> bool {
    let holds = |folder: &str, name: &str| {
        name.strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
    };
    holds(one, other) || holds(other, one)
}

/// The copy kept in the repository at `repository`, written and read
/// with `git`.
pub(super) struct Refs<'a> {
    pub git: &'a Tool,
    pub repository: &'a Path,
}

impl Refs<'_> {
    /// git run in the repository with every ref update logged, so a
    /// copy made has a reflog, and waiting seconds rather than git's
    /// tenth of one for a copy's lock another read of the checkout holds.
    fn args<'a, S: AsRef<OsStr>>(&'a self, args: &'a [S]) -> Vec<&'a OsStr> {
        let mut all = vec![
            OsStr::new("-C"),
            self.repository.as_os_str(),
            OsStr::new("-c"),
            OsStr::new("core.logAllRefUpdates=always"),
            OsStr::new("-c"),
            OsStr::new("core.filesRefLockTimeout=5000"),
        ];
        all.extend(args.iter().map(AsRef::as_ref));
        all
    }

    fn git<S: AsRef<OsStr>>(&self, args: &[S], allowed: &[i32]) -> SeamResult<Ran> {
        self.git
            .output(None, &self.args(args), GIT_REPOSITORY_ENV, &[], allowed)
    }

    /// One `update-ref --stdin` transaction of `lines`.
    fn transaction(&self, lines: &str) -> SeamResult<()> {
        let args = ["update-ref", "--create-reflog", "-m", FETCHED, "--stdin"];
        let all = self.args(&args);
        let ran = self
            .git
            .fed(None, &all, GIT_REPOSITORY_ENV, &[], lines.as_bytes())?;
        if ran.code != Some(0) {
            return Err(self.git.failed(&all, &ran));
        }
        Ok(())
    }

    /// The copy of what the remote's `under` names, one ref or, where it
    /// ends in `/`, every ref under it, remade to `fetched`, the remote's
    /// listing of them by the object each names. One transaction deletes
    /// each copy held and not listed and makes or moves each listed one,
    /// so the copy is the listing whole, and a crash leaves it as it was,
    /// never a wrong one. A listed copy is never deleted: another read of
    /// the checkout at once, as a serving process's two panes make, would
    /// find the directory it locks the copy in pruned with the last ref
    /// under it. A copy not listed whose name git cannot hold beside a
    /// listed one's, as `fix` and `fix/a`, goes in a transaction of its own
    /// before, since git refuses both in one; a crash between the two
    /// leaves the copy without a ref that the remote no longer lists.
    /// Each listed copy's reflog then has an entry from now, one
    /// written where the copy did not move, since git logs no update that
    /// leaves a ref where it was, so a crash before it leaves the earlier
    /// fetch's time, never a later one; every entry from before this
    /// remake is then pruned. What is held is read after the remake's
    /// time is taken, so where another read moved a copy meanwhile its
    /// entry is kept.
    pub fn remake(&self, under: &str, fetched: &BTreeMap<String, String>) -> SeamResult<()> {
        let at = crate::clock::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        let held: BTreeMap<String, String> = self
            .held(under)?
            .into_iter()
            .filter(|(name, _)| under.ends_with('/') || name == under)
            .collect();
        let unmoved = |name: &String, object: &String| held.get(name) == Some(object);
        let (in_the_way, gone): (Vec<&String>, Vec<&String>) = held
            .keys()
            .filter(|name| !fetched.contains_key(*name))
            .partition(|name| fetched.keys().any(|made| cannot_stand_beside(name, made)));
        let delete = |name: &String| format!("delete {}\n", of(name));
        let first: String = in_the_way.into_iter().map(delete).collect();
        if !first.is_empty() {
            self.transaction(&first)?;
        }
        let deleted = gone.into_iter().map(delete);
        let made = fetched
            .iter()
            .filter(|(name, object)| !unmoved(name, object))
            .map(|(name, object)| format!("update {} {object}\n", of(name)));
        let lines: String = deleted.chain(made).collect();
        if !lines.is_empty() {
            self.transaction(&lines)?;
        }
        for (name, object) in fetched
            .iter()
            .filter(|(name, object)| unmoved(name, object))
        {
            self.git(
                &["reflog", "write", &of(name), object, object, FETCHED],
                &[0],
            )?;
        }
        if fetched.is_empty() {
            return Ok(());
        }
        let mut expire = vec![
            "reflog".to_string(),
            "expire".to_string(),
            format!("--expire=@{at}"),
            format!("--expire-unreachable=@{at}"),
        ];
        expire.extend(fetched.keys().map(|name| of(name)));
        self.git(&expire, &[0])?;
        Ok(())
    }

    /// Every ref the copy holds under the remote's `under`, by the
    /// remote's name, each by the object it names.
    pub fn held(&self, under: &str) -> SeamResult<BTreeMap<String, String>> {
        let ran = self.git(
            &[
                "for-each-ref",
                "--format=%(objectname) %(refname)",
                &of(under),
            ],
            &[0],
        )?;
        Ok(String::from_utf8_lossy(&ran.stdout)
            .lines()
            .filter_map(|line| line.split_once(' '))
            .filter_map(|(object, copy)| {
                let name = copy.strip_prefix(COPY)?;
                Some((format!("refs/{name}"), object.to_string()))
            })
            .collect())
    }

    /// The commit the copy of the remote's branch `name`, its whole ref
    /// name, holds, and when it was fetched; `None` where the copy holds
    /// no such branch. The one reading of a branch's head as last fetched,
    /// which every landing answers from where its remote does not answer.
    pub fn head(&self, name: &str) -> SeamResult<Option<(String, u64)>> {
        let head = self.held(name)?.remove(name);
        Ok(head.zip(self.when(name)?))
    }

    /// Keeps `branch` as the default one that the remote just named, where the
    /// copy names another.
    pub fn keep_default(&self, branch: &Branch) -> SeamResult<()> {
        if self.default()?.as_ref() == Some(branch) {
            return Ok(());
        }
        let name = of(&format!("{HEADS}{branch}"));
        self.git(&["symbolic-ref", "-m", FETCHED, HEAD, &name], &[0])
            .map(|_| ())
    }

    /// The default branch that the remote named last; `None` where timber
    /// never read it there.
    pub fn default(&self) -> SeamResult<Option<Branch>> {
        let ran = self.git(&["symbolic-ref", "--quiet", HEAD], &[0, 1])?;
        let said = String::from_utf8_lossy(&ran.stdout);
        Ok(said.trim().strip_prefix(&of(HEADS)).map(Branch::new))
    }

    /// The commit that git's own copy of `remote`'s `branch` names, as a fetch,
    /// a pull or a push of the person's left it; `None` where git keeps none, as
    /// in a bare clone, or for a remote given by its address.
    pub fn gits_own(&self, remote: &str, branch: &Branch) -> SeamResult<Option<String>> {
        let name = gits(remote, branch);
        let ran = self.git(
            &["for-each-ref", "--format=%(objectname) %(refname)", &name],
            &[0],
        )?;
        // The pattern matches a folder of refs too.
        Ok(String::from_utf8_lossy(&ran.stdout)
            .lines()
            .filter_map(|line| line.split_once(' '))
            .find(|(_, held)| *held == name)
            .map(|(object, _)| object.to_string()))
    }

    /// The date of `commit`, as its committer wrote it.
    pub fn dated(&self, commit: &str) -> SeamResult<u64> {
        let args = ["log", "-1", "--no-show-signature", "--format=%ct", commit];
        let ran = self.git(&args, &[0])?;
        let date = String::from_utf8_lossy(&ran.stdout);
        date.trim().parse().map_err(|_| {
            let what = format!("the date of {commit}");
            SeamError::unreadable(self.git.source(), what, Some(date.trim().to_string()))
        })
    }

    /// The newest landing among `read`, those of `remote`'s `branch` that the
    /// host read, each with its moment: the one that holds every other, at the
    /// latest moment that timber read it, and at the commit's own only where
    /// git alone holds it. Absent where there is none, and refused naming two
    /// where neither holds the other.
    pub fn newest_read(
        &self,
        (remote, branch): (&str, &Branch),
        read: Vec<LastRead>,
    ) -> SeamResult<LastRead> {
        let mut read = read.into_iter();
        let Some(mut newest) = read.next() else {
            let what = format!("branch {branch} as last read from {remote}");
            return Err(SeamError::absent(self.git.source(), what));
        };
        for next in read {
            if next.revision == newest.revision {
                newest.when = later(newest.when, next.when);
            } else if self.holds(&next.revision, &newest.revision)? {
                newest = next;
            } else if !self.holds(&newest.revision, &next.revision)? {
                let words = format!(
                    "timber last read {remote}'s {branch} at {}, and git's {} is at {}: neither \
                     holds the other, so which policy is the newest is not known until the \
                     landing's remote answers",
                    newest.revision,
                    gits(remote, branch),
                    next.revision,
                );
                return Err(SeamError::refused(
                    self.git.source(),
                    Why::Said,
                    Some(words),
                ));
            }
        }
        Ok(newest)
    }

    /// Whether `later` holds `earlier`, each a commit of the repository.
    fn holds(&self, later: &Revision, earlier: &Revision) -> SeamResult<bool> {
        let args = [
            "merge-base",
            "--is-ancestor",
            earlier.as_str(),
            later.as_str(),
        ];
        Ok(self.git(&args, &[0, 1])?.code == Some(0))
    }

    /// When the copy of the remote's ref `name` was fetched, in seconds
    /// since the Unix epoch, from its reflog's newest entry; `None` where
    /// the copy holds no such ref, or one with no reflog.
    pub fn when(&self, name: &str) -> SeamResult<Option<u64>> {
        let copy = of(name);
        let held = self.git(&["rev-parse", "--verify", "--quiet", &copy], &[0, 1])?;
        if held.code != Some(0) {
            return Ok(None);
        }
        let ran = self.git(
            &[
                "reflog",
                "show",
                "--date=unix",
                "--format=%gd",
                "-n",
                "1",
                &copy,
            ],
            &[0],
        )?;
        Ok(String::from_utf8_lossy(&ran.stdout)
            .rsplit_once("@{")
            .and_then(|(_, rest)| rest.trim().strip_suffix('}'))
            .and_then(|n| n.parse::<u64>().ok()))
    }
}
