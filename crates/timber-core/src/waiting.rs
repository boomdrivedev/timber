//! The merges that wait for a component's next version: those of a branch
//! that changed one of its paths since its newest version, and what a publish
//! says of them where it does not make the version of the newest
//! (a-publish-names-what-runs-it-as-an-apply-does,
//! a-version-holds-every-file-built-for-its-own-merge).

use serde::{Serialize, Serializer};
use timber_seams::{Check, Component, ComponentName, OutputName, Revision, SeamError, SeamResult};

use crate::{answer_json, History, Landed, Tag, VersionsOf};

/// The first-parent line from a landed revision back to a component's newest
/// version, the newest first, or back to its start where the component has
/// none, and which of its commits changed the component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Line {
    /// The component's newest tag, a release or a prerelease.
    pub newest: Option<Tag>,
    pub revisions: Vec<Revision>,
    /// Where on the line each commit that waits is, the newest first.
    pub waits: Vec<usize>,
}

impl Line {
    /// The merges that wait, the newest first.
    pub fn merges(&self) -> Vec<Revision> {
        let at = self.waits.iter();
        at.map(|n| self.revisions[*n].clone()).collect()
    }
}

/// The merges of `landed`'s branch, up to it, that wait for the next version
/// of `component`, one of `of`. A commit that leaves the component's paths as its newest
/// version holds them waits for nothing, and nothing before it does.
pub(crate) fn line(
    history: &History,
    landed: &Landed,
    of: &VersionsOf,
    component: &Component,
) -> SeamResult<Line> {
    let revision = history.revision(landed)?;
    let tags = history.tags(landed, &component.prefix)?;
    let newest = of.newest(history, tags.iter())?.cloned();
    let revisions = match &newest {
        Some(tag) => history.line_after(&revision, &tag.revision)?,
        None => {
            let mut line = vec![revision];
            line.extend(history.line_before(landed)?);
            line
        }
    };
    let mut waits = Vec::new();
    for (n, at) in revisions.iter().enumerate() {
        if !history.changed_by(at, &component.paths)? {
            continue;
        }
        if let Some(tag) = &newest {
            if !history.changes(&tag.revision, at, &component.paths)? {
                break;
            }
        }
        waits.push(n);
    }
    Ok(Line {
        newest,
        revisions,
        waits,
    })
}

/// The merges of a component that wait for its next version, each the newest
/// first, or why they are not known.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unversioned {
    pub component: ComponentName,
    #[serde(serialize_with = "one_answer")]
    pub merges: SeamResult<Vec<Revision>>,
}

fn one_answer<S: Serializer>(
    answer: &SeamResult<Vec<Revision>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    answer_json(answer).serialize(serializer)
}

/// Why no check has built an output's file, where that is no fault.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "why", rename_all = "snake_case")]
pub enum NotBuilt {
    /// The branch's policy names no check that makes the output.
    NoCheck { output: OutputName, check: Check },
    /// The check that makes it runs after the merge, and has not ended.
    NotEnded { output: OutputName, check: Check },
}

/// What a publish says of a component whose newest merge has no version: which
/// merges wait for the next one, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Waiting {
    #[serde(skip)]
    pub component: ComponentName,
    /// Whether the merge that the publish was started for, its whole push,
    /// changed the component, as the first whose policy declares it does.
    pub by_this_merge: bool,
    /// Whether the component has no version yet, so its first one waits.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub first: bool,
    /// Each merge that waits for the next version, the newest first.
    pub merges: Vec<Revision>,
    /// Why the newest of them has no version.
    #[serde(serialize_with = "crate::one_error")]
    pub missing: SeamError,
    /// Why each file that it lacks was not built, empty where one should have
    /// been.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_built: Vec<NotBuilt>,
}

impl Waiting {
    /// Why the publish is no success for what waits: the merge that it was
    /// started for should have a file, and has none. A merge that changed
    /// nothing of the component has no such fault, which the merge that has it
    /// said (a-publish-names-what-runs-it-as-an-apply-does).
    pub fn fault(&self) -> Option<&SeamError> {
        (self.by_this_merge && self.not_built.is_empty()).then_some(&self.missing)
    }
}
