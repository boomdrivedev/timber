//! Each branch's newest landing as its landing commits say it: the newest
//! landing commit on the first-parent line of each branch's head, as
//! landed reads a landing (77,
//! timber-reads-each-landing-from-its-landing-commit-alone,
//! prune-removes-each-cache-entry-once-its-keeping-time-has-passed). A
//! branch whose line holds no landing commit is not answered, and a branch
//! deleted is no branch of the repository's. No record that sluice keeps
//! of a branch is read.
//!
//! With a remote bound the branches are the remote's, and what is answered
//! is kept whole in the host's copy, under a name of its own: the copy of
//! the branches' heads holds only those that landed was asked of, so an
//! answer from it would leave a branch out and say nothing of it.

use std::collections::BTreeMap;

use timber_seams::{Branch, Newest, NewestLanding, Read, Revision, SeamError, SeamResult};

use super::commit::{self, Commit};
use super::{read_by_the_landing, records, Sluice, HEADS, SLUICE};
use crate::profiles::landing::remote::Remote;

/// Where the copy keeps each branch's newest landing, as a ref of the
/// remote's would be named.
const NEWEST: &str = "refs/newest/";

impl Sluice {
    /// Each branch's newest landing, by name: the remote's branches where
    /// one is bound, and as last answered where it does not answer; the
    /// repository's own otherwise.
    pub(super) fn each_newest(&self) -> SeamResult<Newest> {
        let Some(address) = &self.remote else {
            return Ok(Newest {
                landings: answered(&self.newest_of_each(&self.own_heads()?)?),
                read: Read::Source,
            });
        };
        let runs = format!("{}*", records::RUNS);
        let every_head = format!("{HEADS}*");
        let brought = Remote {
            git: &self.git,
            repository: &self.repository,
            address,
        }
        .brought(&[&runs, &every_head], |name| {
            read_by_the_landing(name) || name.starts_with(HEADS)
        });
        let (heads, listed): (BTreeMap<_, _>, BTreeMap<_, _>) = match brought {
            Ok(brought) => brought
                .into_iter()
                .partition(|(name, _)| name.starts_with(HEADS)),
            Err(failed) => return self.newest_as_fetched(failed),
        };
        self.copy().remake(SLUICE, &listed)?;
        let newest = self.newest_of_each(&heads)?;
        self.copy().remake(NEWEST, &newest)?;
        Ok(Newest {
            landings: answered(&newest),
            read: Read::Source,
        })
    }

    /// Each branch the repository holds, by its ref's name, at its head.
    fn own_heads(&self) -> SeamResult<BTreeMap<String, String>> {
        let ran = self.git(
            &["for-each-ref", "--format=%(objectname) %(refname)", HEADS],
            &[0],
        )?;
        Ok(String::from_utf8_lossy(&ran.stdout)
            .lines()
            .filter_map(|line| line.split_once(' '))
            .map(|(object, name)| (name.to_string(), object.to_string()))
            .collect())
    }

    /// The newest landing commit on the line of each of `heads`, by the
    /// name the copy keeps it under.
    fn newest_of_each(
        &self,
        heads: &BTreeMap<String, String>,
    ) -> SeamResult<BTreeMap<String, String>> {
        let mut newest = BTreeMap::new();
        for (name, head) in heads {
            let Some(branch) = name.strip_prefix(HEADS) else {
                continue;
            };
            let mut args = vec!["log", "--first-parent", "--no-show-signature"];
            args.extend(commit::MAY_BE_LANDINGS);
            let format = commit::line_format();
            args.extend([format.as_str(), head.as_str()]);
            let ran = self.git(&args, &[0])?;
            let line = Commit::line(&String::from_utf8_lossy(&ran.stdout));
            if let Some(landing) = line.into_iter().find(Commit::is_a_landing) {
                newest.insert(format!("{NEWEST}{branch}"), landing.id);
            }
        }
        Ok(newest)
    }

    /// The newest landings as last answered from the remote, at the oldest
    /// time among them, for `failed`, the remote's unreadable answer;
    /// `failed` itself where it is not unreadable or the copy holds none.
    fn newest_as_fetched(&self, failed: SeamError) -> SeamResult<Newest> {
        let said = match &failed {
            SeamError::Unreadable(u) => u.said.clone().unwrap_or_default(),
            _ => return Err(failed),
        };
        let copy = self.copy();
        let held = copy.held(NEWEST)?;
        let mut oldest: Option<u64> = None;
        for name in held.keys() {
            let Some(at) = copy.when(name)? else {
                return Err(failed);
            };
            oldest = Some(oldest.map_or(at, |o| o.min(at)));
        }
        let Some(at) = oldest else {
            return Err(failed);
        };
        Ok(Newest {
            landings: answered(&held),
            read: Read::Kept { at, said },
        })
    }
}

/// Each branch of `newest`, by the name the copy keeps it under, at its
/// newest landing.
fn answered(newest: &BTreeMap<String, String>) -> Vec<NewestLanding> {
    newest
        .iter()
        .filter_map(|(name, commit)| {
            Some(NewestLanding {
                branch: Branch::new(name.strip_prefix(NEWEST)?),
                revision: Revision::new(commit),
            })
        })
        .collect()
}
