//! The version a landed revision takes per component, derived from the
//! history alone by the authors' rule, and which components a landing
//! touched, and the claim of its name in the shared history
//! (the-version-is-derived-from-history-after-the-landing,
//! the-version-is-derived-and-claimed-before-anything-is-packed,
//! a-version-belongs-to-a-declared-component,
//! a-version-is-derived-for-one-declared-component,
//! a-components-paths-hold-every-file-its-release-is-built-from,
//! a-name-moves-only-from-the-digest-it-is-expected-at). Nothing here
//! takes the build seam: the build never learns the version.

use git_cliff_core::changelog::Changelog;
use git_cliff_core::commit::Commit as CliffCommit;
use git_cliff_core::config::{Bump, ChangelogConfig, Config, GitConfig, RemoteConfig};
use git_cliff_core::release::Release;
use semver::{BuildMetadata, Prerelease, Version};
use timber_seams::{
    Component, ComponentName, Declarations, PushedRef, Revision, SeamError, SeamResult, Source,
    Version as Named, VersionRule, Why,
};

use crate::{Commit, History, Landed, Tag, LOCAL};

/// Whether a version is a release or a prerelease of the next one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Release,
    Prerelease,
}

/// A component's version at a landed revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Versioned {
    pub component: ComponentName,
    /// The version, bare of the component's prefix.
    pub version: Named,
    /// The version's name, the component's prefix then the version
    /// (the-version-is-derived-and-claimed-before-anything-is-packed).
    pub name: String,
    pub kind: Kind,
    /// The component's last release tag before this version.
    pub last: Option<Tag>,
    /// The commits the version is derived from: those the landed
    /// revision reaches since `last` that touch the component's paths, in
    /// the order the history gives them, the same on a revision a tag
    /// already names as on its first publish
    /// (a-versions-notes-are-rendered-by-the-version-rules-tool).
    pub since: Vec<Commit>,
    /// Whether a tag of this name already names the landed revision.
    pub claimed: bool,
}

impl Versioned {
    /// Whether one of the commits the version is derived from holds a
    /// breaking change, by the reading that chose the number and whatever
    /// part of it changed: below 1.0 the number alone cannot tell a break
    /// from a feature. A prerelease holds none
    /// (a-version-that-timber-calls-breaking-is-offered-as-a-major-one,
    /// a-breaking-change-bumps-the-minor-version-while-the-major-is-0).
    pub fn breaking(&self) -> bool {
        self.since
            .iter()
            .any(|commit| change(commit) == Some(Change::Breaking))
    }
}

/// What the rule derives for a component at a landed revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Derived {
    Versioned(Versioned),
    /// The landing leaves every path of the component as `last`'s
    /// revision holds it, so it gets no new version
    /// (a-version-is-derived-for-one-declared-component,
    /// a-components-paths-hold-every-file-its-release-is-built-from):
    /// either no commit since the component's last release tag touched
    /// its paths, `touched` false and `last` that tag; or commits since
    /// it did, `touched` true, and none since its newest tag, a release
    /// or a prerelease, changed them, `last` that newest tag.
    Unchanged {
        component: ComponentName,
        last: Option<Tag>,
        touched: bool,
    },
}

fn rule_failed(component: &Component, said: String) -> SeamError {
    SeamError::unreadable(
        &Source::history(LOCAL),
        format!("the version of {}", component.name),
        Some(said),
    )
}

/// The highest of `tags` by semantic version precedence, never by time,
/// spelling or the order git lists them.
pub(crate) fn highest<'a>(tags: impl Iterator<Item = &'a Tag>) -> Option<&'a Tag> {
    tags.max_by(|a, b| a.version.cmp_precedence(&b.version))
}

/// The version of `component` at the landed revision under `rule`, from
/// the history alone
/// (the-version-is-derived-from-history-after-the-landing). The commits
/// since the highest release tag the revision reaches below it that touch
/// the component's paths are read first, and the version keeps them
/// (a-versions-notes-are-rendered-by-the-version-rules-tool). Then, in
/// order: a tag carrying the component's prefix at the revision itself
/// gives its version; no such commit gives no version; a landing that
/// leaves every path of the component as the revision of its newest tag
/// below it holds it, a release or a prerelease by precedence, gives no
/// version, so a name a tag holds is never derived again at another
/// revision
/// (a-components-paths-hold-every-file-its-release-is-built-from);
/// otherwise those commits decide it, a feature, a fix or a breaking
/// change a release by [`bump`], and anything else a prerelease of the
/// next patch numbered by how many there are.
pub fn derive(
    history: &History,
    landed: &Landed,
    rule: &VersionRule,
    component: &Component,
) -> SeamResult<Derived> {
    let revision = history.revision(landed)?;
    let tags = history.tags(landed, &component.prefix)?;
    let release = |t: &&Tag| t.version.pre.is_empty();
    let (here, before): (Vec<&Tag>, Vec<&Tag>) = tags.iter().partition(|t| t.revision == revision);
    let last = highest(before.iter().copied().filter(release)).cloned();

    let since = history.commits(landed, last.as_ref().map(|t| &t.revision), &component.paths)?;

    let held = highest(here.iter().copied().filter(release)).or(highest(here.iter().copied()));
    if let Some(tag) = held {
        return Ok(Derived::Versioned(Versioned {
            component: component.name.clone(),
            version: Named::new(tag.version.to_string()),
            name: tag.name.clone(),
            kind: if tag.version.pre.is_empty() {
                Kind::Release
            } else {
                Kind::Prerelease
            },
            last,
            since,
            claimed: true,
        }));
    }

    if since.is_empty() {
        return Ok(Derived::Unchanged {
            component: component.name.clone(),
            last,
            touched: false,
        });
    }

    if let Some(newest) = highest(before.iter().copied()) {
        if !history.changes(&newest.revision, &revision, &component.paths)? {
            return Ok(Derived::Unchanged {
                component: component.name.clone(),
                last: Some(newest.clone()),
                touched: true,
            });
        }
    }

    let (version, kind) = if since.iter().any(releases) {
        let version = match &last {
            Some(last) => {
                bump(rule, &last.version, &since).map_err(|said| rule_failed(component, said))?
            }
            None => rule.initial.clone(),
        };
        (version, Kind::Release)
    } else {
        let mut version = match &last {
            Some(last) => Version::new(
                last.version.major,
                last.version.minor,
                last.version.patch + 1,
            ),
            None => rule.initial.clone(),
        };
        version.build = BuildMetadata::EMPTY;
        version.pre = Prerelease::new(&format!("{}.{}", rule.prerelease, since.len()))
            .map_err(|e| rule_failed(component, e.to_string()))?;
        (version, Kind::Prerelease)
    };
    Ok(Derived::Versioned(Versioned {
        component: component.name.clone(),
        name: format!("{}{version}", component.prefix),
        version: Named::new(version.to_string()),
        kind,
        last,
        since,
        claimed: false,
    }))
}

/// Whether `version` is a prerelease: it parses as a semantic version
/// with a prerelease part, the test [`derive`] makes of a tag
/// (the-version-is-derived-from-history-after-the-landing).
pub fn is_prerelease(version: &Named) -> bool {
    Version::parse(version.as_str()).is_ok_and(|v| !v.pre.is_empty())
}

/// A commit that makes a release, as git-cliff reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Breaking,
    Feature,
    Fix,
}

/// What git-cliff reads `commit` as: a conventional breaking change,
/// feature or fix, or none of these.
fn change(commit: &Commit) -> Option<Change> {
    let conv = cliff_commit(commit).into_conventional().ok()?.conv?;
    let kind = conv.type_();
    if conv.breaking() {
        Some(Change::Breaking)
    } else if kind.as_str().eq_ignore_ascii_case("feat") {
        Some(Change::Feature)
    } else if kind.as_str().eq_ignore_ascii_case("fix") {
        Some(Change::Fix)
    } else {
        None
    }
}

/// Whether `commit` makes a release: a feature, a fix or a breaking
/// change.
fn releases(commit: &Commit) -> bool {
    change(commit).is_some()
}

pub(crate) fn cliff_commit(commit: &Commit) -> CliffCommit<'static> {
    CliffCommit::new(
        commit.revision.to_string(),
        commit.message.trim_end().to_string(),
    )
}

/// The release after `last` over `since`, which hold a commit that makes
/// one. While the major version is 0, a feature or a breaking change
/// gives the next minor version and a fix alone the next patch, so no
/// commit moves a component to 1.0.0, which is a person's act
/// (a-breaking-change-bumps-the-minor-version-while-the-major-is-0).
/// From 1.0.0, git-cliff's conventional bump gives it
/// (a-version-belongs-to-a-declared-component).
fn bump(rule: &VersionRule, last: &Version, since: &[Commit]) -> Result<Version, String> {
    if last.major == 0 {
        let minor = since
            .iter()
            .filter_map(change)
            .any(|c| matches!(c, Change::Breaking | Change::Feature));
        return Ok(if minor {
            Version::new(0, last.minor + 1, 0)
        } else {
            Version::new(0, last.minor, last.patch + 1)
        });
    }
    let config = Config {
        changelog: ChangelogConfig::default(),
        git: GitConfig {
            conventional_commits: true,
            ..GitConfig::default()
        },
        remote: RemoteConfig {
            offline: true,
            ..RemoteConfig::default()
        },
        bump: Bump {
            initial_tag: Some(rule.initial.to_string()),
            ..Bump::default()
        },
    };
    let previous = Release {
        version: Some(last.to_string()),
        ..Release::default()
    };
    let unreleased = Release {
        version: None,
        commits: since.iter().map(cliff_commit).collect(),
        previous: Some(Box::new(previous)),
        ..Release::default()
    };
    let mut changelog =
        Changelog::new(vec![unreleased], config, None).map_err(|e| e.to_string())?;
    let next = changelog
        .bump_version()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("git-cliff gave no version after {last}"))?;
    Version::parse(&next).map_err(|e| format!("{next}: {e}"))
}

/// Every component the landed revision touched since its last release
/// tag, in the order the policy declares them, each with what the rule
/// derives: its version, or unchanged since its newest tag where the
/// landing leaves its paths as that tag's revision holds them
/// (a-components-paths-hold-every-file-its-release-is-built-from). A
/// commit under a path two components name touches both, and a component
/// no such commit touched is not answered
/// (a-version-is-derived-for-one-declared-component).
pub fn touched(
    history: &History,
    landed: &Landed,
    declared: &Declarations,
) -> SeamResult<Vec<Derived>> {
    let mut touched = Vec::new();
    for component in &declared.components {
        match derive(history, landed, &declared.rule, component)? {
            Derived::Unchanged { touched: false, .. } => {}
            derived => touched.push(derived),
        }
    }
    Ok(touched)
}

/// A version's name claimed at a landed revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claimed {
    pub name: String,
    pub revision: Revision,
    /// The remote holding the shared history the name was claimed in;
    /// none when the branch shares no history beyond the local one.
    pub shared: Option<String>,
}

/// Claims `versioned`'s name as a tag at the landed revision, in the
/// local history and then the shared one, before anything is packed
/// (the-version-is-derived-and-claimed-before-anything-is-packed). A
/// lightweight tag is made without force and pushed without force, so a
/// name the same revision already holds is claimed again with nothing
/// changed, and a name another revision holds, in either history, is
/// refused [`Why::NameHeld`] naming both with git's words, the local tag
/// this claim made removed and no tag moved
/// (a-name-moves-only-from-the-digest-it-is-expected-at). A shared
/// history that cannot be reached is unreadable with git's words, and the
/// local tag stays for a later claim at the revision to push again.
pub fn claim(history: &History, landed: &Landed, versioned: &Versioned) -> SeamResult<Claimed> {
    let name = &versioned.name;
    let revision = history.revision(landed)?;
    let held = |at: &str, other: Revision, said: Option<String>| {
        SeamError::refused(
            &Source::history(at),
            Why::NameHeld {
                name: name.clone(),
                revision: revision.clone(),
                other,
            },
            said,
        )
    };

    let made = match history.tag_at(name)? {
        Some(other) if other != revision => return Err(held(LOCAL, other, None)),
        Some(_) => false,
        None => {
            history.make_tag(name, landed)?;
            true
        }
    };
    let claimed = |shared: Option<String>| Claimed {
        name: name.clone(),
        revision: revision.clone(),
        shared,
    };
    let Some(remote) = history.remote(landed.branch())? else {
        return Ok(claimed(None));
    };
    match history.push_tag(&remote, name)? {
        PushedRef::Held => Ok(claimed(Some(remote))),
        PushedRef::Rejected(words) => match history.remote_tag(&remote, name)? {
            Some(other) if other == revision => Ok(claimed(Some(remote))),
            other => {
                if made {
                    history.drop_tag(name)?;
                }
                Err(match other {
                    Some(other) => held(&remote, other, Some(words)),
                    None => SeamError::refused(&Source::history(&remote), Why::Said, Some(words)),
                })
            }
        },
    }
}
