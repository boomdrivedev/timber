//! Each branch's newest landing as sluice's logs record it: each branch
//! whose log sluice keeps and whose head the repository holds, at the
//! revision the last landing done in its log moved it to (77, sluice 23,
//! prune-removes-each-cache-entry-once-its-keeping-time-has-passed). A
//! log that records no landing done answers nothing of its branch, and a
//! branch deleted with its log left is no branch of the repository's.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use timber_seams::{Branch, NewestLanding, Revision, SeamError, SeamResult, Source};

use super::log::{self, Log, LOG_FILE};
use super::{Opened, Sluice, HEADS, STATE};

impl Sluice {
    /// Each branch's newest landing over `opened`: each branch whose log
    /// the listing holds, of those whose head it holds where it lists
    /// them; with no remote bound, each log the host keeps, of the
    /// repository's own branches.
    pub(super) fn newest_over(&self, opened: &Opened) -> SeamResult<Vec<NewestLanding>> {
        let (branches, heads) = match &self.remote {
            Some(_) => (
                opened
                    .listed
                    .keys()
                    .filter_map(|name| name.strip_prefix(STATE).map(Branch::new))
                    .collect::<Vec<_>>(),
                opened.heads.clone(),
            ),
            None => (self.host_logs()?, Some(self.own_heads()?)),
        };
        let mut logs = Vec::new();
        for branch in branches {
            let log = self.log(opened, &branch)?;
            logs.push((branch, log));
        }
        newest_of(self.source(), logs, heads.as_ref())
    }

    /// Each branch the repository holds.
    fn own_heads(&self) -> SeamResult<BTreeSet<Branch>> {
        let ran = self.git(&["for-each-ref", "--format=%(refname)", HEADS], &[0])?;
        Ok(String::from_utf8_lossy(&ran.stdout)
            .lines()
            .filter_map(|name| name.strip_prefix(HEADS).map(Branch::new))
            .collect())
    }

    /// Each branch whose log the host keeps, under the common directory's
    /// `sluice/`, a branch's name its folder's path there; none where the
    /// host keeps no records.
    fn host_logs(&self) -> SeamResult<Vec<Branch>> {
        let under = self.common()?.join("sluice");
        let mut branches = Vec::new();
        self.logs_under(&under, &under, &mut branches)?;
        branches.sort();
        Ok(branches)
    }

    fn logs_under(&self, root: &Path, dir: &Path, found: &mut Vec<Branch>) -> SeamResult<()> {
        let unreadable = |e: std::io::Error| {
            SeamError::unreadable(
                self.source(),
                dir.display().to_string(),
                Some(e.to_string()),
            )
        };
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(unreadable(e)),
        };
        for entry in entries {
            let path = entry.map_err(unreadable)?.path();
            if path.is_dir() {
                self.logs_under(root, &path, found)?;
            } else if path.file_name().is_some_and(|name| name == LOG_FILE) {
                if let Some(branch) = path
                    .parent()
                    .and_then(|folder| folder.strip_prefix(root).ok())
                    .and_then(|folder| folder.to_str())
                    .filter(|folder| !folder.is_empty())
                {
                    found.push(Branch::new(branch));
                }
            }
        }
        Ok(())
    }
}

/// Each branch of `logs` at the revision the last landing done in its log
/// moved it to, by name, of those `heads` holds where it is given; a log
/// that records no landing done answers nothing of its branch, and one
/// that is not sluice's is unreadable naming where it was read.
fn newest_of(
    source: &Source,
    logs: Vec<(Branch, Log)>,
    heads: Option<&BTreeSet<Branch>>,
) -> SeamResult<Vec<NewestLanding>> {
    let mut newest = Vec::new();
    for (branch, log) in logs {
        if heads.is_some_and(|heads| !heads.contains(&branch)) {
            continue;
        }
        let done = log::landings(&log.bytes)
            .map_err(|why| SeamError::unreadable(source, &log.at, Some(why)))?;
        if let Some(last) = done.last() {
            newest.push(NewestLanding {
                branch,
                revision: Revision::new(&last.to),
            });
        }
    }
    newest.sort_by(|a, b| a.branch.cmp(&b.branch));
    Ok(newest)
}

#[cfg(test)]
mod tests {
    use timber_seams::Seam;

    use super::*;

    fn source() -> Source {
        Source::new(Seam::Landing, "sluice")
    }

    /// `lines` as a branch's log read from the remote.
    fn log_of(branch: &str, lines: &str) -> Log {
        Log {
            at: format!("origin refs/sluice/state/{branch}:log.jsonl"),
            bytes: lines.as_bytes().to_vec(),
        }
    }

    fn heads(branches: &[&str]) -> BTreeSet<Branch> {
        branches.iter().map(|b| Branch::new(*b)).collect()
    }

    /// sluice's log of `bolt/x` holds one landing done, to `b1`, and a
    /// later landing begun, to `c2`, and not done: newest answers
    /// `bolt/x` at `b1`.
    #[test]
    fn newest_takes_the_last_landing_done() {
        let log = log_of(
            "bolt/x",
            r#"{"schema":"sluice/log@1","event":"landing","ids":[1],"from":"a0","to":"b1"}
{"schema":"sluice/log@1","event":"landed","ids":[1],"to":"b1"}
{"schema":"sluice/log@1","event":"landing","ids":[2],"from":"b1","to":"c2"}
"#,
        );
        let bolt = Branch::new("bolt/x");
        assert_eq!(
            newest_of(
                &source(),
                vec![(bolt.clone(), log)],
                Some(&heads(&["bolt/x", "main"]))
            ),
            Ok(vec![NewestLanding {
                branch: bolt,
                revision: Revision::new("b1"),
            }])
        );
    }

    /// The remote holds sluice's log of `bolt/x`, which records a landing
    /// done, and no branch `bolt/x`: newest answers `main` alone.
    #[test]
    fn newest_leaves_out_a_branch_the_remote_no_longer_holds() {
        let done = |to: &str| {
            format!(
                "{{\"event\":\"landing\",\"ids\":[1],\"from\":\"a0\",\"to\":\"{to}\"}}\n\
                 {{\"event\":\"landed\",\"ids\":[1],\"to\":\"{to}\"}}\n"
            )
        };
        let logs = vec![
            (Branch::new("bolt/x"), log_of("bolt/x", &done("b1"))),
            (Branch::new("main"), log_of("main", &done("m1"))),
        ];
        assert_eq!(
            newest_of(&source(), logs, Some(&heads(&["main"]))),
            Ok(vec![NewestLanding {
                branch: Branch::new("main"),
                revision: Revision::new("m1"),
            }])
        );
    }
}
