//! The shared history reached with the git command
//! (the-version-is-derived-and-claimed-before-anything-is-packed,
//! every-record-is-readable-with-no-timber-process-running;
//! timber-keeps-no-credential): the one way the core asks a remote for
//! its refs, pushes a version's tag or the record of roots to it, and
//! fetches the record from it, so a remote asks the host's own credential
//! helper and never a terminal. It is also how the core has git merge two
//! revisions of the repository itself
//! (each-version-carries-the-path-of-what-caused-it).

use std::path::Path;
use std::process::{Command, Output};

use timber_seams::{
    MergedTree, PushedRef, Revision, SeamError, SeamResult, SharedHistory, Source, TreeMerge,
};

use crate::LOCAL;

/// The git command at the repository, reaching the shared history and
/// merging.
#[derive(Clone, Copy, Debug, Default)]
pub struct GitCommand;

/// What git said to stderr.
fn said(output: &Output) -> Option<String> {
    Some(String::from_utf8_lossy(&output.stderr).into_owned())
}

impl GitCommand {
    /// The git command at `repository` with `args`, with no prompt;
    /// unreadable naming `remote` and `what` where it cannot start.
    fn run(
        &self,
        repository: &Path,
        remote: &str,
        what: &str,
        args: &[&str],
    ) -> SeamResult<Output> {
        Command::new("git")
            .arg("-C")
            .arg(repository)
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .map_err(|e| SeamError::unreadable(&Source::history(remote), what, Some(e.to_string())))
    }
}

impl SharedHistory for GitCommand {
    /// `git ls-remote`, which writes nothing, limited to the remote's tags
    /// where `pattern` names tags.
    fn list(
        &self,
        repository: &Path,
        remote: &str,
        pattern: &str,
        what: &str,
    ) -> SeamResult<Vec<(String, String)>> {
        let mut args = vec!["ls-remote"];
        if pattern.starts_with("refs/tags/") {
            args.push("--tags");
        }
        args.extend([remote, pattern]);
        let out = self.run(repository, remote, what, &args)?;
        if !out.status.success() {
            return Err(SeamError::unreadable(
                &Source::history(remote),
                what,
                said(&out),
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .map(|(oid, name)| (name.to_string(), oid.to_string()))
            .collect())
    }

    /// `git push --porcelain` of `from:to`, read from the line git prints
    /// for `to`: made, up to date, or for a ref that is no tag moved
    /// forward, held; refused, rejected with what git printed. git moves
    /// no tag without force, so a tag is held only made or up to date.
    fn push(
        &self,
        repository: &Path,
        remote: &str,
        from: &str,
        to: &str,
        what: &str,
    ) -> SeamResult<PushedRef> {
        let refspec = format!("{from}:{to}");
        let out = self.run(
            repository,
            remote,
            what,
            &["push", "--porcelain", remote, &refspec],
        )?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        // Each ref's line is its flag, the refspec and git's summary.
        let flag = stdout.lines().find_map(|line| {
            let mut fields = line.split('\t');
            let flag = fields.next()?;
            fields.next()?.ends_with(&format!(":{to}")).then_some(flag)
        });
        let moved_forward = !to.starts_with("refs/tags/");
        match flag {
            Some("*" | "=") if out.status.success() => Ok(PushedRef::Held),
            Some(" ") if moved_forward && out.status.success() => Ok(PushedRef::Held),
            Some("!") => Ok(PushedRef::Rejected(format!(
                "{stdout}{}",
                String::from_utf8_lossy(&out.stderr)
            ))),
            _ => Err(SeamError::unreadable(
                &Source::history(remote),
                what,
                said(&out),
            )),
        }
    }

    /// `git fetch` of `name` alone, with no tags and no `FETCH_HEAD`.
    fn fetch(&self, repository: &Path, remote: &str, name: &str, what: &str) -> SeamResult<()> {
        let out = self.run(
            repository,
            remote,
            what,
            &[
                "fetch",
                "--quiet",
                "--no-tags",
                "--no-write-fetch-head",
                remote,
                name,
            ],
        )?;
        if !out.status.success() {
            return Err(SeamError::unreadable(
                &Source::history(remote),
                what,
                said(&out),
            ));
        }
        Ok(())
    }
}

impl TreeMerge for GitCommand {
    /// `git merge-tree --write-tree`, which exits 1 where it left a
    /// conflict and names each path in one after the tree.
    fn merged(
        &self,
        repository: &Path,
        first: &Revision,
        second: &Revision,
    ) -> SeamResult<MergedTree> {
        let what = format!("the merge of {first} and {second}");
        let args = [
            "merge-tree",
            "--write-tree",
            "-z",
            "--name-only",
            "--no-messages",
            first.as_str(),
            second.as_str(),
        ];
        let out = self.run(repository, LOCAL, &what, &args)?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        let mut parts = stdout.split('\0').filter(|part| !part.is_empty());
        match (out.status.code(), parts.next()) {
            (Some(0 | 1), Some(tree)) => Ok(MergedTree {
                tree: tree.trim_end().to_string(),
                conflicts: parts.map(str::to_string).collect(),
            }),
            _ => Err(SeamError::unreadable(
                &Source::history(LOCAL),
                what,
                said(&out),
            )),
        }
    }
}
