//! The version a landed revision takes per component, derived from the
//! history alone by the authors' rule, and which components a landing
//! touched, and the claim of its name in the shared history
//! (the-version-is-derived-from-history-after-the-landing,
//! the-version-is-derived-and-claimed-before-anything-is-packed,
//! a-version-belongs-to-a-declared-component,
//! a-version-is-derived-for-one-declared-component,
//! a-components-paths-hold-every-file-its-release-is-built-from,
//! a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count,
//! a-name-moves-only-from-the-digest-it-is-expected-at). Nothing here
//! takes the build seam: the build never learns the version.

use git_cliff_core::changelog::Changelog;
use git_cliff_core::commit::Commit as CliffCommit;
use git_cliff_core::config::{Bump, ChangelogConfig, Config, GitConfig, RemoteConfig};
use git_cliff_core::release::Release;
use semver::{BuildMetadata, Prerelease, Version};
use timber_seams::{
    Branch, Component, ComponentName, Declarations, Landing, PushedRef, Revision, Seam, SeamError,
    SeamResult, Source, Version as Named, VersionRule, Why, BOUND,
};

use crate::check::{by_precedence, of_a_bolt, BOLT};
use crate::{Commit, History, Landed, Tag, LOCAL};

/// Whether a version is a release or a prerelease of the next one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Release,
    Prerelease,
}

/// Whose versions are read and named: the default branch's, or those of one
/// bolt, each by its name as a version spells it
/// (a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count). The
/// default branch reads no bolt's tag, and a bolt reads its own and the default
/// branch's. A branch that is neither makes no version ([`makes_versions`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VersionsOf {
    Default,
    Bolt(String),
}

/// Refused where `branch` is neither the one that `landing` says is the default
/// one nor a bolt: timber makes versions of those alone.
pub fn makes_versions(landing: &dyn Landing, branch: &Branch) -> SeamResult<()> {
    let default = landing.default_branch()?;
    if *branch == default || branch.bolt().is_some() {
        return Ok(());
    }
    Err(SeamError::refused(
        &Source::new(Seam::Landing, BOUND),
        Why::Said,
        Some(format!(
            "Timber makes versions of {default} and of bolts. {branch} is neither."
        )),
    ))
}

impl VersionsOf {
    /// Whose versions are those of `branch`, by which branch `landing`
    /// says is the default one.
    pub fn branch(landing: &dyn Landing, branch: &Branch) -> SeamResult<VersionsOf> {
        Ok(match landing.default_branch()? == *branch {
            true => VersionsOf::Default,
            false => VersionsOf::bolt(branch),
        })
    }

    /// The bolt `branch`: its name after `bolt/`, each character that a version
    /// cannot hold as a `-`; for a branch that is no bolt, which a reader alone
    /// asks of, its whole name.
    pub(crate) fn bolt(branch: &Branch) -> VersionsOf {
        let name = branch.bolt().unwrap_or(branch.as_str());
        let held = |c: char| match c.is_ascii_alphanumeric() || c == '.' {
            true => c,
            false => '-',
        };
        let name: String = name.chars().map(held).collect();
        // A version holds no number that begins with a 0.
        let parts = name.split('.').map(|part| {
            let number = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
            match part.trim_start_matches('0') {
                "" if number => "0",
                rest if number => rest,
                _ => part,
            }
        });
        VersionsOf::Bolt(parts.collect::<Vec<_>>().join("."))
    }

    /// Whose version `version` is, by its name alone.
    pub fn version(version: &Version) -> VersionsOf {
        match of_a_bolt(version) {
            Some((bolt, _)) => VersionsOf::Bolt(bolt.into()),
            None => VersionsOf::Default,
        }
    }

    /// Whether `version` is one of these. One that is no semantic version is
    /// taken for the default branch's.
    pub(crate) fn names(&self, version: &Named) -> bool {
        let of = Version::parse(version.as_str()).map(|version| VersionsOf::version(&version));
        of.unwrap_or(VersionsOf::Default) == *self
    }

    /// Whether `tag` names a version of these.
    fn makes(&self, tag: &Tag) -> bool {
        VersionsOf::version(&tag.version) == *self
    }

    /// Whether `tag` is read for these: one of them, or one of the default
    /// branch's.
    pub(crate) fn reads(&self, tag: &Tag) -> bool {
        self.makes(tag) || VersionsOf::version(&tag.version) == VersionsOf::Default
    }

    /// The newest version of `tags` for these: the highest of the default
    /// branch's, but for a bolt its own highest where that one's revision holds
    /// it, since a bolt's version sorts before the default branch's of the same
    /// number, whichever came first.
    pub(crate) fn newest<'a>(
        &self,
        history: &History,
        tags: impl Iterator<Item = &'a Tag> + Clone,
    ) -> SeamResult<Option<&'a Tag>> {
        let mains = |t: &&Tag| VersionsOf::Default.makes(t);
        let main = highest(tags.clone().filter(mains));
        if *self == VersionsOf::Default {
            return Ok(main);
        }
        let own = highest(tags.filter(|t| self.makes(t)));
        Ok(match (own, main) {
            (Some(own), Some(main)) if !history.reaches(&own.revision, &main.revision)? => {
                Some(main)
            }
            (Some(own), _) => Some(own),
            (None, main) => main,
        })
    }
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
    /// from a feature. A prerelease of the default branch holds none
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

/// The highest of `tags` by precedence ([`by_precedence`]), never by time,
/// spelling or the order git lists them.
pub(crate) fn highest<'a>(tags: impl Iterator<Item = &'a Tag>) -> Option<&'a Tag> {
    tags.max_by(|a, b| by_precedence(&a.version, &b.version))
}

/// The version of `component` at the landed revision under `rule`, from
/// the history alone
/// (the-version-is-derived-from-history-after-the-landing), as one of `of`,
/// which reads no tag of another bolt ([`VersionsOf`]). The commits
/// since the highest release tag the revision reaches below it that touch
/// the component's paths are read first, and the version keeps them
/// (a-versions-notes-are-rendered-by-the-version-rules-tool). Then, in
/// order: a tag of `of` carrying the component's prefix at the revision itself
/// gives its version; no such commit gives no version; a landing that
/// leaves every path of the component as the revision of its newest tag
/// holds it, a release or a prerelease ([`VersionsOf::newest`]), gives no
/// version, so a name a tag holds is never derived again at another
/// revision
/// (a-components-paths-hold-every-file-its-release-is-built-from);
/// otherwise those commits decide it, a feature, a fix or a breaking
/// change a release by [`bump`], and anything else a prerelease of the
/// next patch numbered by how many there are. A bolt's is a prerelease of the
/// number that they decide, with the bolt's name and a count
/// (a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count).
pub fn derive(
    history: &History,
    landed: &Landed,
    of: &VersionsOf,
    rule: &VersionRule,
    component: &Component,
) -> SeamResult<Derived> {
    let revision = history.revision(landed)?;
    let tags = history.tags(landed, &component.prefix)?;
    let release = |t: &&Tag| t.version.pre.is_empty();
    let here = || {
        tags.iter()
            .filter(|t| t.revision == revision && of.makes(t))
    };
    let held = highest(here().filter(release)).or(highest(here()));
    // A default branch's tag at the revision is below a bolt's version there
    // that is still to be made, and came after one that is made.
    let before = tags
        .iter()
        .filter(|t| of.reads(t) && (t.revision != revision || held.is_none()));
    let last = highest(before.clone().filter(release)).cloned();

    let since = history.commits(landed, last.as_ref().map(|t| &t.revision), &component.paths)?;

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

    if let Some(newest) = of.newest(history, before)? {
        if !history.changes(&newest.revision, &revision, &component.paths)? {
            return Ok(Derived::Unchanged {
                component: component.name.clone(),
                last: Some(newest.clone()),
                touched: true,
            });
        }
    }

    let failed = |said: String| rule_failed(component, said);
    let (mut version, kind) = if since.iter().any(releases) {
        let version = match &last {
            Some(last) => bump(rule, &last.version, &since).map_err(failed)?,
            None => rule.initial.clone(),
        };
        (version, Kind::Release)
    } else {
        let version = match &last {
            Some(last) => Version::new(
                last.version.major,
                last.version.minor,
                last.version.patch + 1,
            ),
            None => rule.initial.clone(),
        };
        (version, Kind::Prerelease)
    };
    let pre = match (of, kind) {
        (VersionsOf::Default, Kind::Release) => None,
        (VersionsOf::Default, Kind::Prerelease) => {
            Some(format!("{}.{}", rule.prerelease, since.len()))
        }
        (VersionsOf::Bolt(bolt), _) => {
            let made = history.every_tag(landed, &component.prefix)?;
            let count = next_count(&made, bolt, &version);
            Some(format!("{BOLT}.{bolt}.{count}"))
        }
    };
    let kind = match &pre {
        Some(_) => Kind::Prerelease,
        None => Kind::Release,
    };
    if let Some(pre) = pre {
        version.build = BuildMetadata::EMPTY;
        version.pre = Prerelease::new(&pre).map_err(|e| failed(e.to_string()))?;
    }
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

/// The count of the next version of `bolt` at `coming`'s number: one after the
/// highest that `made` holds, from 1. Every tag counts, reached or not, since a
/// tag stays where its bolt is dropped and made again
/// (a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count).
fn next_count(made: &[Tag], bolt: &str, coming: &Version) -> u64 {
    let number = |v: &Version| (v.major, v.minor, v.patch);
    let counts = made
        .iter()
        .filter(|t| number(&t.version) == number(coming))
        .filter_map(|t| of_a_bolt(&t.version))
        .filter(|(of, _)| *of == bolt)
        .map(|(_, count)| count);
    counts.max().unwrap_or(0) + 1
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
    of: &VersionsOf,
    declared: &Declarations,
) -> SeamResult<Vec<Derived>> {
    let mut touched = Vec::new();
    for component in &declared.components {
        match derive(history, landed, of, &declared.rule, component)? {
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
