//! Whether a clone holds the whole history of every branch and tag of its
//! remote, which both landing profiles ask before they answer the recent
//! landings (prune-removes-each-cache-entry-once-its-keeping-time-has-passed):
//! what a clone does not hold, a landing can still name. A shallow clone and
//! a partial one are refused. With a remote bound, each branch and tag that it
//! lists is brought into the clone. With none bound the landing reads the
//! repository's own branches, so each branch that a remote of the repository
//! lists has to be there by its name and hold the remote's head; else a clone
//! of one branch would say nothing of what it does not see. What is refused,
//! and its words, is [`lacks`]'s, over what git answered.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::Path;

use timber_seams::{SeamError, SeamResult, Why};

use super::copy::HEADS;
use super::remote::Remote;
use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};

/// Where a repository's tags are.
const TAGS: &str = "refs/tags/";

/// The settings of a clone that leaves objects on its remote, as
/// `git config --get-regexp` matches a name, whose section and variable it
/// gives in lowercase.
const PARTIAL: &str = r"^(extensions\.partialclone|remote\..*\.promisor)$";

/// How the repository's own branch stands to one of a remote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Own {
    /// The repository has no branch of the name.
    Missing,
    /// It has one, which does not hold the remote's head.
    Behind,
    /// It has one, which holds the remote's head.
    Holds,
}

/// A branch that a remote of the repository lists.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Theirs {
    remote: String,
    branch: String,
    own: Own,
}

/// What git answered of a clone: whether it is shallow, the settings that
/// [`PARTIAL`] matches, each its name, a line's end and its value, ended by a
/// NUL, and each branch of its remotes where none is bound.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Checkout {
    shallow: bool,
    settings: String,
    branches: Vec<Theirs>,
}

/// Whether `settings` say that the clone is partial. git reads a setting with
/// no value as true.
fn partial(settings: &str) -> bool {
    let off = ["", "false", "no", "off", "0"];
    settings
        .split('\0')
        .filter(|setting| !setting.is_empty())
        .any(|setting| match setting.split_once('\n') {
            Some((_, value)) => !off.contains(&value.to_ascii_lowercase().as_str()),
            None => true,
        })
}

/// What `clone` lacks and how to make it whole, in the words of a refusal;
/// none where it is whole.
fn lacks(clone: &Checkout) -> Option<String> {
    if clone.shallow {
        return Some(
            "the clone is shallow, and a landing that it does not hold can still name a \
             result: fetch the whole history with `git fetch --unshallow`"
                .into(),
        );
    }
    if partial(&clone.settings) {
        return Some(
            "the clone is partial, and leaves on its remote what a landing can still name: \
             fetch the whole history into a clone made with no --filter"
                .into(),
        );
    }
    let theirs = clone.branches.iter().find(|b| b.own != Own::Holds)?;
    let Theirs { remote, branch, .. } = theirs;
    let what = match theirs.own {
        Own::Missing => {
            format!("the clone has no branch {branch}, which its remote {remote} holds")
        }
        _ => format!(
            "the clone's branch {branch} does not hold the head that its remote {remote} has"
        ),
    };
    Some(format!(
        "{what}: name the remote in `[landing]` `remote`, whose every branch is then read, or \
         fetch the branch with `git fetch {remote} {branch}:{branch}`"
    ))
}

/// The repository at a path, asked with `git`.
struct Asked<'a> {
    git: &'a Tool,
    repository: &'a Path,
}

impl Asked<'_> {
    fn git(&self, args: &[&str], allowed: &[i32]) -> SeamResult<Ran> {
        let mut all = vec![OsStr::new("-C"), self.repository.as_os_str()];
        all.extend(args.iter().map(OsStr::new));
        self.git
            .output(None, &all, GIT_REPOSITORY_ENV, &[], allowed)
    }

    fn text(&self, args: &[&str], allowed: &[i32]) -> SeamResult<String> {
        let ran = self.git(args, allowed)?;
        Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
    }

    fn remote<'b>(&'b self, address: &'b str) -> Remote<'b> {
        Remote {
            git: self.git,
            repository: self.repository,
            address,
        }
    }

    fn refused_where_it_lacks(&self, clone: &Checkout) -> SeamResult<()> {
        match lacks(clone) {
            Some(words) => Err(SeamError::refused(
                self.git.source(),
                Why::Said,
                Some(words),
            )),
            None => Ok(()),
        }
    }

    /// Each ref of the repository's own under `under`, by the object it names.
    fn own(&self, under: &str) -> SeamResult<BTreeMap<String, String>> {
        let args = ["for-each-ref", "--format=%(objectname) %(refname)", under];
        Ok(self
            .text(&args, &[0])?
            .lines()
            .filter_map(|line| line.split_once(' '))
            .map(|(object, name)| (name.to_string(), object.to_string()))
            .collect())
    }

    /// How the repository's own branch `name` of `heads` stands to `theirs`,
    /// a remote's head of it.
    fn standing(
        &self,
        heads: &BTreeMap<String, String>,
        name: &str,
        theirs: &str,
    ) -> SeamResult<Own> {
        let Some(own) = heads.get(name) else {
            return Ok(Own::Missing);
        };
        if own == theirs {
            return Ok(Own::Holds);
        }
        // git refuses to compare a commit that the repository does not hold.
        let commit = format!("{theirs}^{{commit}}");
        let held = self.git(&["rev-parse", "--verify", "--quiet", &commit], &[0, 1])?;
        if held.code != Some(0) {
            return Ok(Own::Behind);
        }
        let ran = self.git(&["merge-base", "--is-ancestor", theirs, own], &[0, 1])?;
        Ok(if ran.code == Some(0) {
            Own::Holds
        } else {
            Own::Behind
        })
    }

    /// Each branch that each of the repository's remotes lists, beside
    /// `heads`, the repository's own.
    fn theirs(&self, heads: &BTreeMap<String, String>) -> SeamResult<Vec<Theirs>> {
        let mut branches = Vec::new();
        let every = format!("{HEADS}*");
        for remote in self.text(&["remote"], &[0])?.lines() {
            for (name, head) in self.remote(remote).listed(&[&every])? {
                if let Some(branch) = name.strip_prefix(HEADS) {
                    branches.push(Theirs {
                        remote: remote.into(),
                        branch: branch.into(),
                        own: self.standing(heads, &name, &head)?,
                    });
                }
            }
        }
        Ok(branches)
    }
}

/// Every branch and tag that the clone at `repository` is to answer for, by
/// its ref's name and the object it names, each with its whole history there:
/// those of the remote at `bound`, brought into the clone, or the repository's
/// own where none is bound. Refused saying what the clone lacks where it is not
/// whole, and unreadable where a remote does not answer or does not give one.
pub(super) fn every_ref(
    git: &Tool,
    repository: &Path,
    bound: Option<&str>,
) -> SeamResult<BTreeMap<String, String>> {
    let asked = Asked { git, repository };
    let shallow = asked.text(&["rev-parse", "--is-shallow-repository"], &[0])?;
    let mut clone = Checkout {
        shallow: shallow.trim() == "true",
        // 1 is git's answer where no setting matches.
        settings: asked.text(&["config", "-z", "--get-regexp", PARTIAL], &[0, 1])?,
        branches: Vec::new(),
    };
    asked.refused_where_it_lacks(&clone)?;
    if let Some(address) = bound {
        let (heads, tags) = (format!("{HEADS}*"), format!("{TAGS}*"));
        // A tag's object is listed again as what it names, under `^{}`.
        return asked.remote(address).brought(&[&heads, &tags], |name| {
            (name.starts_with(HEADS) || name.starts_with(TAGS)) && !name.ends_with("^{}")
        });
    }
    let mut refs = asked.own(HEADS)?;
    clone.branches = asked.theirs(&refs)?;
    asked.refused_where_it_lacks(&clone)?;
    refs.extend(asked.own(TAGS)?);
    Ok(refs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theirs(branch: &str, own: Own) -> Theirs {
        Theirs {
            remote: "origin".into(),
            branch: branch.into(),
            own,
        }
    }

    /// The words that `clone` is refused with hold each of `parts`.
    fn refused(clone: &Checkout, parts: &[&str]) {
        let words = lacks(clone).expect("a clone that is not whole");
        for part in parts {
            assert!(words.contains(part), "{words:?} does not say {part:?}");
        }
    }

    #[test]
    fn a_shallow_clone_is_refused_first_and_told_to_fetch_the_rest() {
        let clone = Checkout {
            shallow: true,
            settings: "remote.origin.promisor\ntrue\0".into(),
            branches: vec![theirs("bolt/x", Own::Missing)],
        };
        refused(&clone, &["the clone is shallow", "`git fetch --unshallow`"]);
    }

    #[test]
    fn a_partial_clone_is_refused_by_either_setting() {
        for settings in [
            "remote.origin.promisor\ntrue\0",
            "remote.origin.promisor\0",
            "extensions.partialclone\norigin\0",
            "remote.a.promisor\nfalse\0remote.b.promisor\nyes\0",
        ] {
            let clone = Checkout {
                settings: settings.into(),
                ..Checkout::default()
            };
            refused(&clone, &["the clone is partial", "whole history"]);
        }
        assert!(!partial("remote.origin.promisor\nfalse\0"));
    }

    #[test]
    fn a_branch_missing_or_behind_is_refused_naming_it_and_the_remote() {
        for (own, what) in [
            (Own::Missing, "has no branch bolt/x"),
            (Own::Behind, "branch bolt/x does not hold the head"),
        ] {
            let clone = Checkout {
                branches: vec![theirs("main", Own::Holds), theirs("bolt/x", own)],
                ..Checkout::default()
            };
            refused(&clone, &[what, "remote origin", "`[landing]` `remote`"]);
        }
    }

    #[test]
    fn a_clone_with_no_remote_or_with_every_branch_is_whole() {
        assert_eq!(lacks(&Checkout::default()), None);
        let clone = Checkout {
            branches: vec![theirs("main", Own::Holds), theirs("bolt/x", Own::Holds)],
            ..Checkout::default()
        };
        assert_eq!(lacks(&clone), None);
    }
}
