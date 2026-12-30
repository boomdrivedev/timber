//! When a merge that sluice lands runs a check, read from sluice's own policy
//! at the revision whose gate judged the merge, and from the task's files at
//! the merged commit
//! (the-policy-is-read-from-a-landed-revision).

use timber_seams::{Branch, Check, Revision, Runs, SeamError, SeamResult};

use super::Sluice;
use crate::commands::check::gates::SLUICE_FILE;
use crate::commands::check::runs;
use crate::commands::check::tasks::Tree;

/// The tree of one commit that the repository holds, by its full id.
struct AtCommit<'a>(&'a Sluice, String);

impl AtCommit<'_> {
    /// Each file under `path`, or the one at it, with its object.
    fn listed(&self, path: &str) -> SeamResult<Vec<(String, String)>> {
        let ran = self.0.git(
            &["ls-tree", "-r", "-z", "--full-tree", &self.1, "--", path],
            &[0],
        )?;
        let said = String::from_utf8_lossy(&ran.stdout).into_owned();
        // `<mode> <kind> <object>\t<path>`
        let entry = |line: &str| {
            let (about, path) = line.split_once('\t')?;
            let object = about.rsplit(' ').next()?;
            Some((path.to_string(), object.to_string()))
        };
        Ok(said.split('\0').filter_map(entry).collect())
    }
}

impl Tree for AtCommit<'_> {
    fn file(&self, path: &str) -> SeamResult<Option<Vec<u8>>> {
        let listed = self.listed(path)?;
        let Some((_, object)) = listed.into_iter().find(|(name, _)| name == path) else {
            return Ok(None);
        };
        let ran = self.0.git(&["cat-file", "blob", &object], &[0])?;
        Ok(Some(ran.stdout))
    }

    fn under(&self, folder: &str) -> SeamResult<Vec<String>> {
        let listed = self.listed(&format!("{folder}/"))?;
        Ok(listed.into_iter().map(|(path, _)| path).collect())
    }
}

impl Sluice {
    /// When a merge into `branch` runs `check` ([`runs::runs`]).
    pub(super) fn runs_at(
        &self,
        branch: &Branch,
        judging: &Revision,
        revision: &Revision,
        check: &Check,
    ) -> SeamResult<Runs> {
        let judging = AtCommit(self, self.held_commit(judging)?);
        let policy = judging.file(SLUICE_FILE)?.map(String::from_utf8);
        let policy = policy
            .transpose()
            .map_err(|e| SeamError::unreadable(self.source(), SLUICE_FILE, Some(e.to_string())))?;
        let merged = AtCommit(self, self.held_commit(revision)?);
        runs::runs(policy.as_deref(), branch, &merged, check)
    }
}
