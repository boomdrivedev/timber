//! The settings of an installation that name outputs, read at the
//! revision whose gate judged the landing of the version applied, since a
//! version carries the outputs that revision declares, and every other
//! setting at the branch's landed head
//! (the-policy-is-read-from-a-landed-revision,
//! a-github-release-target-runs-gh-with-a-token-read-at-use).
//!
//! The target says which of its settings name outputs, so nothing here
//! names an adapter or a setting's key. Where the judging revision does
//! not declare the installation, or declares it with another target, those
//! settings are the head's, as a setting that the target requires is where
//! the judged table does not give it. What cannot be read at the judging
//! revision stops the apply, and the head is never read in its place
//! (absent-refused-and-unreadable-are-three-answers).

use serde_json::Value;
use timber_seams::{
    IndexMeta, Installation, OutputSetting, Policy, Revision, SeamError, SeamResult, Source,
    Target, TargetProfile,
};

use crate::{At, Judging, Landed};

/// An installation as its target is handed it, and each of its settings
/// that names outputs.
pub(crate) struct Handed {
    pub(crate) installation: Installation,
    outputs: Vec<ReadAt>,
}

/// A setting that names outputs, and the revision it was read at.
struct ReadAt {
    setting: OutputSetting,
    revision: Revision,
}

/// Where the settings are read: the policy, the landed head whose table
/// the installation holds, and the judging revision of the version
/// applied.
pub(crate) struct Revisions<'a> {
    pub(crate) policy: &'a dyn Policy,
    pub(crate) head: &'a Landed,
    pub(crate) judging: &'a Judging,
}

/// `installation`, whose settings are the head's table of `profile`, as
/// `target` is handed it: each setting that names outputs as the judging
/// revision's table gives it, or left out where that table leaves it to
/// its default. The policy is read at no other revision than the head
/// where no setting names outputs, and where the head is the judging
/// revision.
pub(crate) fn read(
    at: &Revisions<'_>,
    target: &dyn Target,
    installation: Installation,
    profile: &TargetProfile,
) -> SeamResult<Handed> {
    let outputs = target.outputs(&installation)?;
    let (head, judging) = (at.head.revision(), at.judging.revision());
    let read_at_head = |installation: Installation, outputs: Vec<OutputSetting>| Handed {
        installation,
        outputs: outputs
            .into_iter()
            .map(|setting| ReadAt {
                setting,
                revision: head.clone(),
            })
            .collect(),
    };
    if outputs.is_empty() || head == judging {
        return Ok(read_at_head(installation, outputs));
    }
    let Some(judged) = judged(at, &installation, profile)? else {
        return Ok(read_at_head(installation, outputs));
    };

    let mut merged = installation.clone();
    let Some(table) = merged.settings.as_object_mut() else {
        return Ok(read_at_head(installation, outputs));
    };
    let mut kept = Vec::new();
    for OutputSetting { key, required, .. } in &outputs {
        match judged.get(key) {
            Some(value) => {
                table.insert(key.clone(), value.clone());
            }
            None if *required => kept.push(key.clone()),
            None => {
                table.remove(key);
            }
        }
    }
    // The head's table was read above, so what cannot be read here is a
    // value of the judging revision's.
    let outputs = match merged.settings == installation.settings {
        true => outputs,
        false => target
            .outputs(&merged)
            .map_err(|not| unread_at(not, judging))?,
    };
    Ok(Handed {
        installation: merged,
        outputs: outputs
            .into_iter()
            .map(|setting| ReadAt {
                revision: match kept.contains(&setting.key) {
                    true => head.clone(),
                    false => judging.clone(),
                },
                setting,
            })
            .collect(),
    })
}

/// The settings that the policy at the judging revision gives
/// `installation` of its component, where it declares it with the target
/// `profile`; none where it declares no such installation, as where that
/// revision holds no policy file, or declares it with another target. It is
/// read as an older revision's, not being the head's, and the check of the
/// move answers each key left out there
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
fn judged(
    at: &Revisions<'_>,
    installation: &Installation,
    profile: &TargetProfile,
) -> SeamResult<Option<Value>> {
    let revision = at.judging.revision();
    let declared = at
        .policy
        .older()
        .installations(revision)
        .map_err(|not| unread_at(not, revision))?;
    Ok(declared
        .into_iter()
        .find(|d| {
            d.name == installation.name
                && d.channel.component_name() == installation.channel.component_name()
        })
        .and_then(|d| d.target)
        .filter(|table| table.profile == *profile)
        .map(|table| table.settings))
}

/// `not`, what stopped a read of the judging revision `revision`, as an
/// unreadable answer that names it, in the words it gave.
fn unread_at(not: SeamError, revision: &Revision) -> SeamError {
    match not {
        SeamError::Unreadable(u) if u.what.contains(revision.as_str()) => SeamError::Unreadable(u),
        SeamError::Unreadable(u) => {
            SeamError::unreadable(&u.source, format!("{} at {revision}", u.what), u.said)
        }
        SeamError::Absent(ref a) => unread(&a.source, &not, revision),
        SeamError::Refused(ref r) => unread(&r.source, &not, revision),
    }
}

/// The settings at `revision` unreadable from `source`, for `not`.
fn unread(source: &Source, not: &SeamError, revision: &Revision) -> SeamError {
    SeamError::unreadable(
        source,
        format!("the settings that name outputs at {revision}"),
        Some(not.to_string()),
    )
}

impl Handed {
    /// Absent from `store`, naming the first output a setting names of
    /// which `index`, the version's, holds no file, with the version, the
    /// installation, the setting and the revision it was read at.
    pub(crate) fn held(&self, index: &IndexMeta, store: &Source) -> SeamResult<()> {
        for ReadAt { setting, revision } in &self.outputs {
            for output in &setting.names {
                if index.file_of(output).is_none() {
                    return Err(SeamError::absent(
                        store,
                        format!(
                            "output {output} in version {} of {}, which the installation {} names \
                             in {} at {revision}",
                            index.version(),
                            index.component(),
                            self.installation.name,
                            setting.key
                        ),
                    ));
                }
            }
        }
        Ok(())
    }
}
