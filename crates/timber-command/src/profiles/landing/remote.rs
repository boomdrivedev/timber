//! The one read of a landing's remote, which both landing profiles make:
//! its refs listed, and every object the listing names brought into the
//! repository. The listing is the remote at one moment, so the fetch asks
//! for the objects it names and never for the refs, which another push may
//! have moved or deleted since: a branch that merges is deleted just as a
//! release job reads it. A ref that moves or goes meanwhile is read as it
//! was listed.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::Path;

use timber_seams::SeamResult;

use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};

/// How many times the remote is listed for objects it then does not give.
const LOOKS: usize = 3;

/// The remote at `address`, a name or a URL, read with `git` into the
/// repository at `repository`.
pub(super) struct Remote<'a> {
    pub git: &'a Tool,
    pub repository: &'a Path,
    pub address: &'a str,
}

impl Remote<'_> {
    fn git<S: AsRef<OsStr>>(&self, args: &[S]) -> SeamResult<Ran> {
        let mut all = vec![OsStr::new("-C"), self.repository.as_os_str()];
        all.extend(args.iter().map(AsRef::as_ref));
        self.git.output(None, &all, GIT_REPOSITORY_ENV, &[], &[0])
    }

    /// The remote's listing of the refs that `patterns` match, each by the
    /// object it names. git matches a pattern against the end of a ref's
    /// name, so a caller compares each name listed whole. A ref that names a tag
    /// is listed once, by the tag: git gives what the tag is of on a line of its
    /// own, whose name ends in `^{}` and is no ref's.
    pub fn listed(&self, patterns: &[&str]) -> SeamResult<BTreeMap<String, String>> {
        let mut args = vec!["ls-remote", self.address];
        args.extend(patterns);
        let ran = self.git(&args)?;
        Ok(String::from_utf8_lossy(&ran.stdout)
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .filter(|(_, name)| !name.ends_with("^{}"))
            .map(|(object, name)| (name.to_string(), object.to_string()))
            .collect())
    }

    /// The remote's listing of the refs that `patterns` match and `wanted`
    /// takes, with every object it names in the repository. Where the
    /// remote does not give one, as where a deleted ref's commits were
    /// swept away or a server gives no object but a ref's own, the remote
    /// is listed again, [`LOOKS`] times in all, and then the fetch's
    /// failure is the answer, as of a remote that does not answer.
    pub fn brought(
        &self,
        patterns: &[&str],
        wanted: impl Fn(&str) -> bool,
    ) -> SeamResult<BTreeMap<String, String>> {
        let mut look = 1;
        loop {
            let mut listed = self.listed(patterns)?;
            listed.retain(|name, _| wanted(name));
            match self.fetch(&listed) {
                Ok(()) => return Ok(listed),
                Err(failed) if look == LOOKS => return Err(failed),
                Err(_) => look += 1,
            }
        }
    }

    /// The objects `listed` names fetched into the repository, with no ref
    /// written, not the remote-tracking one a configured refspec would
    /// move nor `FETCH_HEAD`. Protocol 2 is stated, since a server of an
    /// earlier one refuses an object that no ref names any more.
    fn fetch(&self, listed: &BTreeMap<String, String>) -> SeamResult<()> {
        if listed.is_empty() {
            return Ok(());
        }
        let mut args = vec![
            "-c",
            "protocol.version=2",
            "fetch",
            "--quiet",
            "--no-tags",
            "--no-write-fetch-head",
            "--refmap=",
            self.address,
        ];
        let objects: BTreeSet<&str> = listed.values().map(String::as_str).collect();
        args.extend(objects);
        self.git(&args).map(|_| ())
    }
}
