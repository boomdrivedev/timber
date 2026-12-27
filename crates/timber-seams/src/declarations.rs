//! What a repository declares of its versions and its builds, as the
//! policy seam answers it at a landed revision: its components, its
//! outputs and each output's build task, its version rule and its
//! projections (a-version-belongs-to-a-declared-component;
//! `the-policy-seam-answers-the-repositorys-declarations`). The core and
//! the build take them from that answer, and only the policy profile
//! reads them from where the repository keeps them.

use std::collections::BTreeMap;

use semver::Version;
use serde::{Deserialize, Serialize};

use crate::{
    Component, ComponentName, Ecosystem, OutputName, SetupName, ARTIFACT, CACHE, CHANNEL,
    REPOSITORY_COMPONENT,
};

/// The spaces of the store's names no component's tag may enter: an
/// artifact's, a cache entry's and a channel's
/// (an-artifacts-name-points-at-its-versions-index).
pub const RESERVED: [&str; 3] = [ARTIFACT, CACHE, CHANNEL];

/// The ecosystem the file projection packs in, as an index names the
/// artifact of an output packed as a file.
pub const FILE: &str = "file";

/// The ecosystem a version's notes are carried in, which no output is
/// packed in (a-versions-notes-are-rendered-by-the-version-rules-tool).
pub const NOTES: &str = "notes";

/// The version rule: a release bumped from the last one by its
/// conventional commits, and a prerelease where no commit makes a
/// release (the-version-is-derived-from-history-after-the-landing). The
/// bump has no setting: while the major version is 0, a feature and a
/// breaking change each bump the minor version
/// (a-breaking-change-bumps-the-minor-version-while-the-major-is-0), and
/// from 1.0.0 git-cliff's conventional bump gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionRule {
    /// The prefix of the one component's tags, when none is declared.
    pub prefix: String,
    /// The version of a component no release tag carries.
    pub initial: Version,
    /// The identifier of a prerelease, before its number.
    pub prerelease: String,
}

impl Default for VersionRule {
    /// The given rule: the prefix `v`, the initial version `0.1.0` and the
    /// prerelease `pre`.
    fn default() -> Self {
        VersionRule {
            prefix: "v".into(),
            initial: Version::new(0, 1, 0),
            prerelease: "pre".into(),
        }
    }
}

text! {
    /// The build task that makes an output, by its target, such as
    /// `web:build`.
    BuildTask
}

/// An output as the build is handed it, with the build task the
/// declarations name for it, where they name one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputTask {
    pub output: OutputName,
    pub task: Option<BuildTask>,
}

/// What the repository declares at a landed revision: the version rule,
/// its components, the build task of each output that names one, and per
/// component the ecosystem each of its outputs is packed in and the setup
/// that it names, where it names one
/// (a-version-belongs-to-a-declared-component,
/// a-component-that-a-ci-publish-builds-names-its-setup).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declarations {
    pub rule: VersionRule,
    pub components: Vec<Component>,
    pub tasks: BTreeMap<OutputName, BuildTask>,
    pub projections: BTreeMap<ComponentName, BTreeMap<OutputName, Ecosystem>>,
    /// The setup of each component that names one, the names in the order of
    /// their install; a component that names none has no entry, and a JSON
    /// with no entry has no `setups`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub setups: BTreeMap<ComponentName, Vec<SetupName>>,
    /// The policy file a revision that holds none lacks, as the policy
    /// profile names it, beside the one component such a revision
    /// declares; none for a revision that holds one, and then left out of
    /// the JSON
    /// (`the-policy-seam-answers-the-repositorys-declarations`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lacks: Option<String>,
}

impl Declarations {
    /// What a repository that declares nothing declares: the one
    /// component `repository` over every path, under the given rule, with
    /// no output, no task and no projection, naming no file it lacks
    /// (a-version-belongs-to-a-declared-component).
    pub fn one_component() -> Declarations {
        let rule = VersionRule::default();
        let name = ComponentName::new(REPOSITORY_COMPONENT);
        Declarations {
            components: vec![Component {
                name: name.clone(),
                outputs: vec![],
                paths: vec!["**".into()],
                prefix: rule.prefix.clone(),
            }],
            tasks: BTreeMap::new(),
            projections: BTreeMap::from([(name, BTreeMap::new())]),
            setups: BTreeMap::new(),
            rule,
            lacks: None,
        }
    }

    /// The ecosystem of the projection that packs `output` of
    /// `component`; `None` where the declarations name none.
    pub fn projection_of(
        &self,
        component: &ComponentName,
        output: &OutputName,
    ) -> Option<&Ecosystem> {
        self.projections.get(component)?.get(output)
    }

    /// `output` with the build task the declarations name for it, as the
    /// build is handed it.
    pub fn task_of(&self, output: &OutputName) -> OutputTask {
        OutputTask {
            output: output.clone(),
            task: self.tasks.get(output).cloned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn declarations_that_name_a_file_they_lack_read_back() {
        let none = Declarations::one_component();
        let written = serde_json::to_value(&none).unwrap();
        assert_eq!(written.get("lacks"), None, "{written}");
        assert_eq!(
            serde_json::from_value::<Declarations>(written).unwrap(),
            none
        );

        let lacking = Declarations {
            lacks: Some("a policy file".into()),
            ..none
        };
        let written = serde_json::to_value(&lacking).unwrap();
        assert_eq!(written["lacks"], json!("a policy file"), "{written}");
        assert_eq!(
            serde_json::from_value::<Declarations>(written).unwrap(),
            lacking
        );
    }
}
