//! timber's own `github_release` adapter, a definition timber ships, read
//! by the one reader as a host's or a repository's is, and bound on every
//! host by its name: the GitHub release of a version's tag in the
//! checkout's repository on github.com, made and read through `gh` by
//! timber's `github_release` code, which picks each run by its role and
//! reads its answer (timber-meets-each-system-through-an-adapter,
//! a-github-release-target-runs-gh-with-a-token-read-at-use). Every run
//! names its host and repository, `--hostname github.com` or `--repo
//! github.com/<owner>/<name>`, sees none of the host's `GH_*` or
//! `GITHUB_*`, reads its configuration from the operation's empty
//! folder, and is handed the installation's credential in `GH_TOKEN`
//! alone (timber-keeps-no-credential).

use timber_seams::{Installation, TargetPlace};

use super::definition::Typed;
use super::table::Table;

/// The adapter's name.
pub const NAME: &str = "github_release";

/// The definition, as timber ships it.
pub const DEFINITION: &str = include_str!("github_release.toml");

/// What an apply moves to its version in the checkout's repository: the one
/// release that GitHub marks latest, or, for a table that sets `draft = true`,
/// the tag of the version's major.
pub fn place(_: &Installation, table: &Table) -> Option<TargetPlace> {
    let place = match table.settings.get("draft") {
        Some(Typed::Boolean(true)) => "the repository's tag v<major>",
        _ => "the release that GitHub marks latest",
    };
    Some(TargetPlace {
        place: place.into(),
        also: None,
        setting: None,
        holds_the_channel: false,
        not_taken: None,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;

    use serde_json::json;
    use timber_fakes::FakeStore;
    use timber_seams::{
        ChannelId, ChannelName, ComponentName, Installation, InstallationName, OutputName,
        OutputSetting, RepositoryName, Target,
    };

    use super::super::definition::{Handed, Kind, Setting, Typed};
    use super::super::Adapter;
    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::target::{one_store, read_shipped};

    #[test]
    fn the_shipped_definition_reads() {
        let definition = read_shipped(NAME, DEFINITION).unwrap();
        assert_eq!(definition.origin, "timber's own github_release");
        assert_eq!(definition.code.as_deref(), Some("github_release"));
        assert!(definition.apply.is_empty() && definition.read.is_none());
        assert_eq!(
            definition.settings,
            BTreeMap::from([
                (
                    "files".to_string(),
                    Setting {
                        kind: Kind::Outputs,
                        default: Some(Typed::Outputs(vec![])),
                    }
                ),
                (
                    "draft".to_string(),
                    Setting {
                        kind: Kind::Boolean,
                        default: Some(Typed::Boolean(false)),
                    }
                ),
                (
                    "proof".to_string(),
                    Setting {
                        kind: Kind::Boolean,
                        default: Some(Typed::Boolean(false)),
                    }
                ),
            ])
        );
        assert_eq!(definition.credentials, Some(Handed::Value));
        assert_eq!(definition.credential.as_deref(), Some("GH_TOKEN"));
        assert!(definition.pass_env.is_empty(), "gh is given all by timber");
        assert_eq!(
            definition.env,
            BTreeMap::from([
                ("GH_CONFIG_DIR".to_string(), "{{scratch}}".to_string()),
                ("GH_NO_UPDATE_NOTIFIER".to_string(), "1".to_string()),
                ("GH_PROMPT_DISABLED".to_string(), "1".to_string()),
            ])
        );
        let roles: Vec<&str> = definition.runs.keys().map(String::as_str).collect();
        assert_eq!(
            roles,
            [
                "create",
                "latest",
                "publish",
                "reference",
                "release",
                "releases",
                "set",
                "tag",
                "tag_object",
                "tags",
                "upload",
                "write"
            ]
        );
        for run in definition.runs.values() {
            assert_eq!(run[0], "gh", "{run:?}");
            assert!(
                run.iter().any(|a| a == "--hostname" || a == "--repo"),
                "a run names no host: {run:?}"
            );
        }
        assert_eq!(
            definition.runs["upload"],
            [
                "gh",
                "release",
                "upload",
                "{{tag}}",
                "--repo",
                "github.com/{{repository}}",
                "--clobber",
                "{{lacking}}"
            ]
        );
    }

    // Requirement: A target answers which of its settings name outputs

    #[test]
    fn the_files_to_attach_are_the_one_output_setting() {
        let definition = read_shipped(NAME, DEFINITION).unwrap();
        let lists: Vec<&String> = definition
            .settings
            .iter()
            .filter(|(_, setting)| setting.kind == Kind::Outputs)
            .map(|(key, _)| key)
            .collect();
        let [key] = lists.as_slice() else {
            panic!("github_release has {} lists of outputs", lists.len())
        };
        let files = ["app-arm64.tar.gz", "app-x64.tar.gz"];
        let gh = StandIn::quiet("gh");
        let target = Adapter::new(
            definition.clone(),
            Path::new("/work/app"),
            Ok(RepositoryName {
                owner: "acme".into(),
                name: "app".into(),
            }),
            one_store(FakeStore::new()),
        );
        let installation = Installation {
            name: InstallationName::new("github"),
            channel: ChannelId::new(Some(ComponentName::new("app")), ChannelName::new("stable")),
            waits: false,
            settings: json!({ key.as_str(): files, "credential": "APP_RELEASES" }),
        };
        assert_eq!(
            target.outputs(&installation),
            Ok(vec![OutputSetting {
                key: key.to_string(),
                required: false,
                names: files.map(OutputName::new).to_vec(),
            }])
        );
        assert!(gh.calls().is_empty(), "gh was run");
    }
}
