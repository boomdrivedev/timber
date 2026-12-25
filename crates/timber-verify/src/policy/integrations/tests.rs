//! `[integrations]` read into the installations that its releases are, over
//! whole policy files. What each table that breaks its form answers is a
//! case of `../wrong/`.

use timber_seams::{
    AppliedBy, ChannelId, ChannelName, DeclaredInstallation, Policy, TargetProfile,
};

use super::super::tests::{component, id, installation, said, Repo};
use super::*;

/// The installations that the file `text` declares, committed.
fn installations(text: &str) -> Vec<DeclaredInstallation> {
    let repo = Repo::new();
    let at = repo.at(text);
    let read = repo.policy().installations(&at);
    read.unwrap_or_else(|e| panic!("{text}\n{e:?}"))
}

/// The words that refuse the file `text`, which name each of `named`.
fn refused(text: &str, named: &[&str]) {
    let repo = Repo::new();
    let at = repo.at(text);
    let words = said(repo.policy().installations(&at));
    for name in named {
        assert!(words.contains(name), "{text}\n{words}");
    }
}

/// Each installation's component, name and target's adapter.
fn targets(text: &str) -> Vec<(Option<String>, String, String)> {
    installations(text)
        .into_iter()
        .map(|i| {
            let of = i.channel.component.as_ref().map(ToString::to_string);
            let target = i.target.expect("a release names a target");
            (of, i.name.to_string(), target.profile.to_string())
        })
        .collect()
}

fn of_cli(name: &str, target: &str) -> (Option<String>, String, String) {
    (Some("cli".into()), name.into(), target.into())
}

/// The settings of the target of `name` of `component`.
fn settings(text: &str, component: &str, name: &str) -> serde_json::Value {
    installations(text)
        .into_iter()
        .find(|i| {
            i.name.as_str() == name
                && i.channel.component.as_ref().map(ComponentName::as_str) == Some(component)
        })
        .and_then(|i| i.target)
        .unwrap_or_else(|| panic!("{text}\ndeclares no {component}/{name} with a target"))
        .settings
}

/// `cli` declared, and `[integrations.github.releases.cli]` with `keys`.
fn github_of_cli(keys: &str) -> String {
    format!(
        "{}[integrations.github.releases.cli]\n{keys}",
        component("cli")
    )
}

fn github_actions() -> Option<AppliedBy> {
    installations("[installations.live]\nchannel = \"beta\"\nruns = { ci = \"github-actions\" }\n")
        .remove(0)
        .applied_by
}

fn a_kind(name: &str) -> Option<AppliedBy> {
    installations(&format!(
        "[installations.live]\nchannel = \"beta\"\nruns = {{ kind = \"{name}\" }}\n"
    ))
    .remove(0)
    .applied_by
}

// Requirement: An integration's adapter is defined by the policy or by timber

/// timber's own `github`: a GitHub release that GitHub Actions runs.
#[test]
fn definition_of_github_is_timbers_own() {
    let own = definitions(&File::none()).unwrap();
    assert_eq!(own.keys().collect::<Vec<_>>(), ["github"]);
    assert_eq!(given(), ["github"]);

    let found = installations(&github_of_cli(
        "channel = \"stable\"\nfiles = [\"cli-x86_64-linux.tar.gz\"]\n",
    ));
    let mut github = installation(
        Some("cli"),
        "github",
        "stable",
        false,
        &[],
        Some((
            "github_release",
            serde_json::json!({ "files": ["cli-x86_64-linux.tar.gz"] }),
        )),
    );
    github.applied_by = github_actions();
    assert!(github.applied_by.is_some());
    assert_eq!(found, [github]);
}

/// The repository's definition stands over timber's own whole, so its
/// `runs` is not taken either.
#[test]
fn definition_of_the_repositorys_stands_over_timbers_whole() {
    let ours = |runs: &str| {
        format!(
            "{}[adapters.github]\nrelease = \"our_release\"\n\n\
             [integrations.github.releases.cli]\nchannel = \"stable\"\n{runs}",
            component("cli")
        )
    };
    let text = ours("runs = { kind = \"ours/apply\" }\n");
    assert_eq!(targets(&text), [of_cli("github", "our_release")]);
    refused(&ours(""), &["[integrations.github.releases.cli]", "runs"]);
}

/// A tool of the repository's own.
#[test]
fn definition_of_a_tool_of_the_repositorys_own() {
    let text = format!(
        "{}[adapters.tracker]\nrelease = \"tracker_version\"\n\n\
         [integrations.tracker.releases.cli]\nchannel = \"stable\"\n\
         runs = {{ kind = \"ours/apply\" }}\n",
        component("cli")
    );
    assert_eq!(targets(&text), [of_cli("tracker", "tracker_version")]);
}

#[test]
fn definition_that_nothing_gives_is_refused_naming_those_timber_gives() {
    refused(
        "[integrations.linear]\n",
        &["[integrations.linear]", "adapter linear", "github"],
    );
}

/// A definition with `release` holds it and `runs` alone, whether an
/// integration names it or not.
#[test]
fn definition_with_a_key_beside_release_is_refused() {
    refused(
        "[adapters.tracker]\nrelease = \"tracker_version\"\napply = [[\"tool\"]]\n",
        &["[adapters.tracker]", "apply", "release"],
    );
}

#[test]
fn definition_with_runs_or_release_out_of_form_is_refused() {
    refused(
        "[adapters.tracker]\nrelease = \"tracker_version\"\nruns = \"ci\"\n",
        &["[adapters.tracker]", "runs"],
    );
    refused(
        "[adapters.tracker]\nrelease = [\"tracker_version\"]\n",
        &["[adapters.tracker]", "release"],
    );
}

// Requirement: A release's table is an installation of its component

/// The tables of a release answer as the same installation written under
/// `[installations]` does, its made channel and its rules for agents among
/// them.
#[test]
fn release_table_answers_as_the_same_installation_does() {
    let keys = "channel = \"stable\"\npolicy = \"manual\"\napprovers = [\"@release\"]\n\
                agents = { policy = \"auto\" }\n";
    let new = github_of_cli(&format!("{keys}files = [\"cli.tar.gz\"]\n"));
    let old = format!(
        "{}[installations.cli.github]\n{keys}runs = {{ ci = \"github-actions\" }}\n\
         target.github_release = {{ files = [\"cli.tar.gz\"] }}\n",
        component("cli")
    );
    let repo = Repo::new();
    let (new, old) = (repo.at(&new), repo.at(&old));
    let policy = repo.policy();
    assert_eq!(policy.installations(&new), policy.installations(&old));
    assert_eq!(policy.channels(&new), policy.channels(&old));

    let declared = policy.installations(&new).unwrap();
    let [github] = declared.as_slice() else {
        panic!("{declared:?}")
    };
    assert_eq!(github.channel, id(Some("cli"), "github"));
    assert!(github.waits);
    assert_eq!(
        github.target.as_ref().unwrap().settings,
        serde_json::json!({ "files": ["cli.tar.gz"] })
    );
}

/// One tool turned on twice, under two names.
#[test]
fn release_of_each_name_that_a_tool_is_turned_on_by() {
    let text = format!(
        "{}[integrations.github.releases.cli]\nchannel = \"stable\"\n\n\
         [integrations.mirror]\nadapter = \"github\"\n\n\
         [integrations.mirror.releases.cli]\nchannel = \"beta\"\n",
        component("cli")
    );
    assert_eq!(
        targets(&text),
        [
            of_cli("github", "github_release"),
            of_cli("mirror", "github_release")
        ]
    );
}

/// With no component declared, the table is named `repository`.
#[test]
fn release_of_a_repository_with_no_component_is_named_repository() {
    let found = installations("[integrations.github.releases.repository]\nchannel = \"stable\"\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name.as_str(), "github");
    assert_eq!(
        found[0].channel,
        ChannelId {
            component: None,
            name: ChannelName::new("stable")
        }
    );
    refused(
        "[integrations.github.releases.cli]\nchannel = \"stable\"\n",
        &["[integrations.github.releases.cli]", "cli", "repository"],
    );
}

/// The same name in another component is another installation.
#[test]
fn release_beside_an_installation_of_another_component() {
    let text = format!(
        "{}{}[installations.web.github]\nchannel = \"stable\"\n",
        component("web"),
        github_of_cli("channel = \"stable\"\n"),
    );
    let found = installations(&text);
    let of = |i: &DeclaredInstallation| i.channel.component.clone().unwrap().to_string();
    assert_eq!(found.iter().map(of).collect::<Vec<_>>(), ["cli", "web"]);
}

// Requirement: A release takes the settings that it does not name from its
// integration

#[test]
fn release_takes_each_setting_that_it_does_not_name() {
    let text = format!(
        "{}{}[integrations.github]\ndraft = true\n\n\
         [integrations.github.releases.cli]\nchannel = \"stable\"\n\n\
         [integrations.github.releases.web]\nchannel = \"stable\"\ndraft = false\n",
        component("cli"),
        component("web")
    );
    assert_eq!(
        settings(&text, "cli", "github"),
        serde_json::json!({ "draft": true })
    );
    assert_eq!(
        settings(&text, "web", "github"),
        serde_json::json!({ "draft": false })
    );
}

/// The reader judges no setting: a misspelled one, the old name and a
/// credential are each the adapter's to read.
#[test]
fn release_settings_are_carried_as_written() {
    let text = github_of_cli(
        "channel = \"stable\"\nassets = [\"a\"]\nfile = [\"a\"]\ncredential = \"RELEASES\"\n",
    );
    assert_eq!(
        settings(&text, "cli", "github"),
        serde_json::json!({ "assets": ["a"], "file": ["a"], "credential": "RELEASES" })
    );
}

// Requirement: What runs a release is named by its table, its integration
// or its adapter

#[test]
fn release_runs_by_its_table_then_its_integration_then_its_adapter() {
    let text = |integration: &str, release: &str| {
        format!(
            "{}[integrations.github]\n{integration}\n\
             [integrations.github.releases.cli]\nchannel = \"stable\"\n{release}",
            component("cli")
        )
    };
    let run_by = |text: String| installations(&text).remove(0).applied_by;
    let (theirs, ours) = (
        "runs = { kind = \"timber/apply\" }\n",
        "runs = { kind = \"ours/apply\" }\n",
    );
    assert_eq!(run_by(text(theirs, ours)), a_kind("ours/apply"));
    assert_eq!(run_by(text(theirs, "")), a_kind("timber/apply"));
    assert_eq!(run_by(text("", "")), github_actions());
}

/// A release carries the repository's own definition of the adapter that
/// applies it, as an installation does.
#[test]
fn release_carries_the_repositorys_definition_of_its_target() {
    let text = format!(
        "{}\n[adapters.github_release]\napply = [[\"tool\"]]\n",
        github_of_cli("channel = \"stable\"\n")
    );
    let target = installations(&text).remove(0).target.unwrap();
    assert_eq!(target.profile, TargetProfile::new("github_release"));
    assert_eq!(
        target.definition,
        Some(serde_json::json!({ "apply": [["tool"]] }))
    );
}

// Requirement: An integration that is off has no installation

/// `cli` and `web`, `extra`, and the integration `github`, off or on, with
/// a release of `cli`.
fn switched(on: bool, extra: &str) -> String {
    format!(
        "{}{}{extra}\n[integrations.github]\non = {on}\n\n\
         [integrations.github.releases.cli]\nchannel = \"stable\"\npolicy = \"auto\"\n\
         files = [\"cli.tar.gz\"]\n",
        component("cli"),
        component("web")
    )
}

/// Off, it declares nothing and makes no channel; on, what its tables name.
#[test]
fn off_declares_nothing_until_it_is_turned_on() {
    let repo = Repo::new();
    let policy = repo.policy();
    let bare = repo.at(&format!("{}{}", component("cli"), component("web")));
    let off = repo.at(&switched(false, ""));
    assert_eq!(policy.installations(&off), Ok(vec![]));
    assert_eq!(policy.channels(&off), policy.channels(&bare));

    assert_eq!(
        targets(&switched(true, "")),
        [of_cli("github", "github_release")]
    );
}

/// Neither its adapter nor what it asks of one is judged, and a release of
/// a component that has gone is left.
#[test]
fn off_asks_nothing_of_its_adapter() {
    for text in [
        "[integrations.linear]\non = false\ndeployments = true\ncredential = \"LINEAR\"\n",
        "[integrations.linear]\non = false\nteam = \"core\"\n",
        "[integrations.github]\non = false\n\n[integrations.github.releases.gone]\nchannel = \"stable\"\n",
    ] {
        assert_eq!(installations(text), [], "{text}");
    }
}

/// The tables that it holds are still held to their keys, and a name that
/// an installation has is still refused.
#[test]
fn off_tables_are_still_held_to_their_form() {
    refused(
        "[integrations.github]\non = false\nadaptr = \"github\"\n",
        &["[integrations.github]", "adaptr", "write adapter"],
    );
    refused(
        "[integrations.github]\non = false\nruns = { cii = \"github-actions\" }\n",
        &["[integrations.github.runs]", "cii", "write ci"],
    );
    refused(
        &switched(false, "[installations.cli.github]\nchannel = \"stable\"\n"),
        &[
            "[installations.cli.github]",
            "[integrations.github.releases.cli]",
            "cli/github",
        ],
    );
}

/// Each table that names a release of it says that it is off, and reads
/// once it is on.
#[test]
fn off_is_named_where_a_table_names_a_release_of_it() {
    let off = "[integrations.github] is off";
    for (table, extra, name) in [
        (
            "[signers.releases]",
            "[signers.releases]\nssh = \"ssh-ed25519 RRRR\"\nkinds = [\"report\"]\n\
             installations = [\"cli.github\"]\n",
            "cli.github",
        ),
        (
            "[installations.cli.live]",
            "[installations.cli.live]\nchannel = \"stable\"\nafter = [\"github\"]\n",
            "github",
        ),
        (
            "[channels.cli.edge]",
            "[signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"report\"]\n\n\
             [channels.cli.edge]\npolicy = \"manual\"\n\
             require = [{ kind = \"report\", installation = \"github\", soak_time = \"1h\", signers = [\"deployer\"] }]\n",
            "github",
        ),
        (
            "[channels.cli.stable]",
            "[channels.cli.stable]\nfollowers_see = [\"github\"]\n",
            "github",
        ),
    ] {
        let repo = Repo::new();
        let at = repo.at(&switched(false, extra));
        let words = said(repo.policy().installations(&at));
        assert!(
            words.contains(name) && words.contains(off),
            "{table}: {words}"
        );
        assert!(!installations(&switched(true, extra)).is_empty());
        assert!(
            words.contains(table.trim_end_matches(']')),
            "{table}: {words}"
        );
    }
}
