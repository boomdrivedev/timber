//! The repository's declarations as the policy file writes them, which
//! this profile alone reads (a-version-belongs-to-a-declared-component;
//! `the-policy-seam-answers-the-repositorys-declarations`):
//!
//! - `outputs`, a list of output names: the one component's outputs when
//!   no component is declared; none when absent.
//! - `[version]`, the rule: `prefix` (default `"v"`), the one component's
//!   tag prefix; `initial` (default `"0.1.0"`), a semantic version;
//!   `prerelease` (default `"pre"`), a prerelease identifier;
//!   `features_always_bump_minor`, read only where `true`, and
//!   `breaking_always_bump_major`, read only where `false`: the bump the
//!   rule always takes while a major version is 0, which the keys may
//!   name and never change
//!   (a-breaking-change-bumps-the-minor-version-while-the-major-is-0).
//! - `[projections]`, a table from output name to ecosystem, written
//!   `site = "file"` or `site = { ecosystem = "file" }` with the table's
//!   other keys left to their readers: the ecosystem of the projection
//!   that packs each of the one component's outputs, when no component is
//!   declared; none when absent.
//! - `[[component]]`, each with `name`, `outputs`, `paths` (glob
//!   patterns, at least one) and `prefix`, every key required, and
//!   `projections` as the top-level table is for the one component. No
//!   two share a name or a prefix. `withdrawn`, none when absent, lists
//!   the component's withdrawn versions, each `{ version, reason }`: a
//!   semantic version, listed once, and a reason of 1 to 1,000 characters
//!   (a-withdrawn-version-stays-published-and-no-channel-moves-to-it).
//! - `[build.outputs.<output>]`, whose `task` names the build task that
//!   makes the output, such as `web:build`, which the core hands the
//!   build with the output.
//!
//! With no file, or no `[[component]]`, the repository is one component
//! named `repository` over the paths `["**"]`, with the rule's prefix,
//! the top-level `outputs` and the top-level `projections`. The answer
//! for a revision with no file names the file it lacks, and that for one
//! with a file names none. A projections key naming an output its component does not declare is
//! unreadable naming it. A projections key naming the ecosystem `notes`,
//! which a version's notes are carried in, is refused naming the
//! component and the output. A component's prefix, or the rule's where
//! none is declared, beginning with a space of [`RESERVED`] is refused
//! naming the component, the prefix and the space
//! (an-artifacts-name-points-at-its-versions-index). A `[version]` key
//! that would bump a 0.x component's major version for a breaking change,
//! or its patch version for a feature, is refused naming the key and the
//! claim. A component named
//! `artifact`, `cache` or `repository`, or whose name holds a `/` or a
//! `:`, is refused naming it and what it would enter, and two whose names
//! are one once lowercased are refused naming both, so every declared
//! component has a repository of its own on every store
//! (a-channel-is-its-component-and-its-name).

use std::collections::BTreeMap;

use semver::{Prerelease, Version};
use serde::Deserialize;
use timber_seams::{
    BuildTask, Component, ComponentName, Declarations, Ecosystem, OutputName, SeamError,
    SeamResult, VersionRule, Why, Withdrawn, NOTES, REPOSITORY_COMPONENT as REPOSITORY, RESERVED,
};

use super::{File, Parsed, POLICY_FILE};

/// An output's projection: its ecosystem, or a table naming it.
#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum RawProjection {
    Ecosystem(Ecosystem),
    Table { ecosystem: Ecosystem },
}

fn ecosystems(raw: &BTreeMap<OutputName, RawProjection>) -> BTreeMap<OutputName, Ecosystem> {
    raw.iter()
        .map(|(output, p)| match p {
            RawProjection::Ecosystem(e) | RawProjection::Table { ecosystem: e } => {
                (output.clone(), e.clone())
            }
        })
        .collect()
}

/// `[version]` as written, each key its default where absent.
#[derive(Default, Deserialize)]
pub(super) struct RawRule {
    prefix: Option<String>,
    initial: Option<String>,
    prerelease: Option<String>,
    features_always_bump_minor: Option<bool>,
    breaking_always_bump_major: Option<bool>,
}

/// The claim the rule's bump holds while a component's major version is
/// 0.
const MINOR_WHILE_0: &str = "a-breaking-change-bumps-the-minor-version-while-the-major-is-0";

impl RawRule {
    /// Whether the bump keys name the bump the rule takes: a key that
    /// would bump a 0.x component otherwise is refused, in words naming
    /// it and [`MINOR_WHILE_0`]. Either key changes git-cliff's bump only
    /// while the major version is 0, so no other value of it has a use.
    fn bump(&self) -> Result<(), String> {
        if self.breaking_always_bump_major == Some(true) {
            return Err(format!(
                "breaking_always_bump_major = true would make a breaking change bump a 0.x \
                 component's major version, where {MINOR_WHILE_0} bumps its minor version and a \
                 move to 1.0.0 is a person's act"
            ));
        }
        if self.features_always_bump_minor == Some(false) {
            return Err(format!(
                "features_always_bump_minor = false would make a feature bump a 0.x component's \
                 patch version, where {MINOR_WHILE_0} bumps its minor version"
            ));
        }
        Ok(())
    }
}

/// A `[[component]]` table: every key required but its projections.
#[derive(Deserialize)]
pub(super) struct RawComponent {
    pub(super) name: ComponentName,
    outputs: Vec<OutputName>,
    paths: Vec<String>,
    pub(super) prefix: String,
    #[serde(default)]
    projections: BTreeMap<OutputName, RawProjection>,
    #[serde(default)]
    withdrawn: Vec<Withdrawn>,
}

/// The most characters of a withdrawal's reason, as timber's store holds one.
const REASON: usize = 1000;

impl RawComponent {
    /// The versions that the component withdraws, or what is wrong with the
    /// first entry that is: a version that no version of a component can be
    /// would withdraw nothing and say so nowhere.
    fn withdraws(&self) -> Result<Vec<Withdrawn>, String> {
        for (place, entry) in self.withdrawn.iter().enumerate() {
            let Withdrawn { version, reason } = entry;
            let wrong = |said: String| format!("component {}: withdrawn: {said}", self.name);
            Version::parse(version.as_str()).map_err(|e| {
                wrong(format!(
                    "{:?} is no version, which is written with no prefix, as 1.0.0: {e}",
                    version.as_str()
                ))
            })?;
            if self.withdrawn[..place]
                .iter()
                .any(|e| e.version == *version)
            {
                return Err(wrong(format!("{version} is listed twice")));
            }
            if reason.trim().is_empty() || reason.chars().count() > REASON {
                return Err(wrong(format!(
                    "the reason of {version} says why in 1 to {REASON} characters"
                )));
            }
        }
        Ok(self.withdrawn.clone())
    }
}

/// `[build]`: each output's table under `[build.outputs]`.
#[derive(Default, Deserialize)]
pub(super) struct BuildTable {
    #[serde(default)]
    outputs: BTreeMap<OutputName, OutputTable>,
}

/// `[build.outputs.<output>]`: the build task that makes the output.
#[derive(Deserialize)]
struct OutputTable {
    task: Option<BuildTask>,
}

impl Parsed {
    /// The components, each output's build task, the rule and the
    /// projections the file at the revision declares; the one component
    /// under the given rule where the revision holds no file, naming
    /// [`POLICY_FILE`] as the file it lacks
    /// (a-version-belongs-to-a-declared-component). Unreadable naming
    /// the file and the revision, with the parser's words, where it is
    /// not well formed
    /// (absent-refused-and-unreadable-are-three-answers); refused
    /// [`Why::DeclaredTwice`] when two components share a name, once
    /// lowercased, or a prefix, [`Why::Reserved`] when a prefix enters a
    /// space of [`RESERVED`] or a name would name no repository of its
    /// own, and [`Why::Said`] when an output is packed as `notes`.
    pub fn declarations(&self) -> SeamResult<Declarations> {
        let Some(read) = &self.read else {
            return Ok(Declarations {
                lacks: Some(POLICY_FILE.into()),
                ..Declarations::one_component()
            });
        };
        let file: &File = &read.file;
        let unreadable = |said: String| self.unreadable(said);
        let source = &self.source;

        let default = VersionRule::default();
        let initial = match &file.version.initial {
            Some(text) => Version::parse(text).map_err(|e| unreadable(format!("initial: {e}")))?,
            None => default.initial,
        };
        let prerelease = file
            .version
            .prerelease
            .clone()
            .unwrap_or(default.prerelease);
        Prerelease::new(&format!("{prerelease}.1"))
            .map_err(|e| unreadable(format!("prerelease: {e}")))?;
        file.version.bump().map_err(|said| {
            SeamError::refused(&self.source, Why::Said, Some(format!("[version]: {said}")))
        })?;
        let rule = VersionRule {
            prefix: file.version.prefix.clone().unwrap_or(default.prefix),
            initial,
            prerelease,
        };
        let tasks: BTreeMap<OutputName, BuildTask> = file
            .build
            .outputs
            .iter()
            .filter_map(|(output, table)| Some((output.clone(), table.task.clone()?)))
            .collect();

        let undeclared = |name: &ComponentName,
                          outputs: &[OutputName],
                          projections: &BTreeMap<OutputName, Ecosystem>| {
            match projections.keys().find(|o| !outputs.contains(o)) {
                Some(output) => Err(unreadable(format!(
                    "component {name}: projections names {output}, which it does not declare as an output"
                ))),
                None => Ok(()),
            }
        };
        let reserved = |name: &ComponentName, projections: &BTreeMap<OutputName, Ecosystem>| {
            match projections.iter().find(|(_, e)| e.as_str() == NOTES) {
                Some((output, _)) => Err(SeamError::refused(
                    source,
                    Why::Said,
                    Some(format!(
                        "component {name}: projections packs {output} as {NOTES}, the ecosystem of a version's notes, which no output is packed in"
                    )),
                )),
                None => Ok(()),
            }
        };

        // A prefix is followed by a version, which begins with a digit,
        // so a prefix enters a space only by beginning with it
        // (an-artifacts-name-points-at-its-versions-index).
        let in_space = |name: &ComponentName, prefix: &str| match RESERVED
            .iter()
            .find(|space| prefix.starts_with(**space))
        {
            Some(space) => Err(SeamError::refused(
                source,
                Why::Reserved {
                    component: name.clone(),
                    what: format!("prefix \"{prefix}\""),
                    space: space.to_string(),
                },
                None,
            )),
            None => Ok(()),
        };

        // A declared component's name is one path segment of its own,
        // apart from the store's spaces and the undeclared component's,
        // so every store can place what it names
        // (a-channel-is-its-component-and-its-name). A registry writes
        // each path part in lower case, so a reserved name is compared
        // in lower case, as two components' names are.
        let own_repository = |name: &ComponentName| {
            let text = name.as_str();
            let lower = text.to_lowercase();
            let space = if text.contains('/') {
                "a repository path of more than one part".to_string()
            } else if text.contains(':') {
                "a version's store name, `<component>:<tag>`".to_string()
            } else if lower == REPOSITORY {
                "the undeclared component's repository".to_string()
            } else {
                match RESERVED[..2]
                    .iter()
                    .find(|space| space.strip_suffix('/') == Some(lower.as_str()))
                {
                    Some(space) => space.to_string(),
                    None => return Ok(()),
                }
            };
            Err(SeamError::refused(
                source,
                Why::Reserved {
                    component: name.clone(),
                    what: format!("name \"{name}\""),
                    space,
                },
                None,
            ))
        };

        if file.component.is_empty() {
            let name = ComponentName::new(REPOSITORY);
            in_space(&name, &rule.prefix)?;
            let packed_by = ecosystems(&file.projections);
            undeclared(&name, &file.outputs, &packed_by)?;
            reserved(&name, &packed_by)?;
            return Ok(Declarations {
                components: vec![Component {
                    name: name.clone(),
                    outputs: file.outputs.clone(),
                    paths: vec!["**".into()],
                    prefix: rule.prefix.clone(),
                }],
                projections: BTreeMap::from([(name, packed_by)]),
                withdrawn: BTreeMap::new(),
                tasks,
                rule,
                lacks: None,
            });
        }

        let mut components: Vec<Component> = Vec::new();
        let mut projections = BTreeMap::new();
        let mut withdrawn = BTreeMap::new();
        for raw in &file.component {
            in_space(&raw.name, &raw.prefix)?;
            own_repository(&raw.name)?;
            let packed_by = ecosystems(&raw.projections);
            undeclared(&raw.name, &raw.outputs, &packed_by)?;
            reserved(&raw.name, &packed_by)?;
            if raw.paths.is_empty() {
                return Err(unreadable(format!(
                    "component {} declares no paths",
                    raw.name
                )));
            }
            for path in &raw.paths {
                glob::Pattern::new(path)
                    .map_err(|e| unreadable(format!("component {}: {path}: {e}", raw.name)))?;
            }
            for other in &components {
                let what = if other.name == raw.name {
                    format!("name \"{}\"", raw.name)
                } else if other.prefix == raw.prefix {
                    format!("prefix \"{}\"", raw.prefix)
                } else if other.name.as_str().to_lowercase() == raw.name.as_str().to_lowercase() {
                    format!(
                        "name once lowercased, \"{}\" and \"{}\"",
                        other.name, raw.name
                    )
                } else {
                    continue;
                };
                return Err(SeamError::refused(
                    source,
                    Why::DeclaredTwice {
                        first: other.name.clone(),
                        second: raw.name.clone(),
                        what,
                    },
                    None,
                ));
            }
            let withdraws = raw.withdraws().map_err(unreadable)?;
            if !withdraws.is_empty() {
                withdrawn.insert(raw.name.clone(), withdraws);
            }
            projections.insert(raw.name.clone(), packed_by);
            components.push(Component {
                name: raw.name.clone(),
                outputs: raw.outputs.clone(),
                paths: raw.paths.clone(),
                prefix: raw.prefix.clone(),
            });
        }
        Ok(Declarations {
            rule,
            components,
            tasks,
            projections,
            withdrawn,
            lacks: None,
        })
    }
}
