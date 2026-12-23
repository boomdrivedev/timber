//! What caused a version and the way each cause came
//! (each-version-carries-the-path-of-what-caused-it): the version of the
//! component before it, whose index the new one names and since which its
//! changes are read. Each way of being unsure ends at the version counting
//! as new, said in the publish's answer, and never at a path that says
//! less than is true.

use timber_seams::{Component, Digest, SeamResult, Seams};

use crate::publish::published;
use crate::{History, Landed, Tag};

/// A component's last version: the tag that claimed it and its index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Last {
    pub tag: Tag,
    pub index: Digest,
}

/// The version of `component` before the one at the landed revision: the
/// nearest that is published on the branch's own line, following each
/// merge's first parent, the highest where one revision carries several;
/// none where the line carries none. A version of a branch merged in is
/// not on the line, and a tag whose publish stopped before its index is
/// passed over, so the changes since the answer hold every one that no
/// earlier version named.
pub fn last_version(
    seams: &Seams,
    history: &History,
    landed: &Landed,
    component: &Component,
) -> SeamResult<Option<Last>> {
    let mut tags = history.tags(landed, &component.prefix)?;
    if tags.is_empty() {
        return Ok(None);
    }
    tags.sort_by(|one, two| two.version.cmp(&one.version));
    for revision in history.line_before(landed)? {
        for tag in tags.iter().filter(|tag| tag.revision == revision) {
            if let Some(index) = published(seams, &component.name, tag)? {
                let tag = tag.clone();
                return Ok(Some(Last { tag, index }));
            }
        }
    }
    Ok(None)
}
