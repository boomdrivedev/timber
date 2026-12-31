//! `[integrations]` read into the installations that its releases are, over
//! whole policy files. What each table that breaks its form answers is a
//! case of `../wrong/`.

use timber_seams::{AppliedBy, ChannelId, ChannelName, DeclaredInstallation, Policy};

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
    assert_eq!(own.keys().collect::<Vec<_>>(), ["github", "jira"]);
    assert_eq!(given(), ["github", "jira"]);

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

/// A definition with `release` or `tells` holds them and `runs` alone,
/// whether an integration names it or not.
#[test]
fn definition_with_a_key_beside_release_or_tells_is_refused() {
    for marked in [
        "release = \"tracker_version\"",
        "tells.deployment = { program = [\"tracker\"] }",
    ] {
        let named = marked.split([' ', '.']).next().unwrap();
        refused(
            &format!("[adapters.tracker]\napply = [[\"tool\"]]\n{marked}\n"),
            &["[adapters.tracker]", "apply", named],
        );
    }
}

/// A tell reads as it is written, whichever keys it holds.
#[test]
fn definition_that_tells_of_deploys_reads_as_written() {
    for (tell, takes_a_key) in [
        ("program = [\"tracker\", \"{{version}}\", \"\"]\n", false),
        (
            "program = [\"tracker\"]\ncredentials = \"value\"\ncredential = \"TRACKER_TOKEN\"\n",
            true,
        ),
        (
            "program = [\"tracker\"]\ncredentials = \"path\"\ncredential = \"TRACKER_FILE\"\n",
            true,
        ),
    ] {
        let text = format!("[adapters.tracker.tells.deployment]\n{tell}");
        let file = File {
            adapters: toml::from_str::<Table>(&text).unwrap().remove("adapters"),
            ..File::none()
        };
        let read = definitions(&file).unwrap().remove("tracker").unwrap();
        assert_eq!((read.release, read.runs), (None, None), "{text}");
        let tell = read.tells.unwrap();
        assert_eq!(tell.takes_a_key, takes_a_key, "{text}");
        let written: Table = serde_json::from_value(tell.written.unwrap()).unwrap();
        let written = Table::from_iter([("deployment".to_string(), Value::Table(written))]);
        let written = Table::from_iter([("tells".to_string(), Value::Table(written))]);
        assert_eq!(
            toml::from_str::<Table>(&text).unwrap()["adapters"]["tracker"],
            Value::Table(written)
        );
    }
}

/// The settings that a tell takes are timber's own to name.
#[test]
fn definition_that_tells_with_settings_is_timbers_own_alone() {
    let own = definitions(&File::none()).unwrap();
    let taken = |name: &str| own[name].tells.as_ref().unwrap().settings.clone();
    assert_eq!(taken("jira"), ["site"]);
    assert_eq!(taken("github"), [""; 0]);
    refused(
        "[adapters.tracker.tells.deployment]\nprogram = [\"tracker\"]\nsettings = [\"site\"]\n",
        &["[adapters.tracker.tells.deployment]", "settings"],
    );
}

/// Beside `release`, a tell leaves the releases as they are.
#[test]
fn definition_with_a_release_and_a_tell_gives_both() {
    let text = format!(
        "{}[adapters.tracker]\nrelease = \"tracker_version\"\nruns = {{ ci = \"github-actions\" }}\n\
         tells.deployment = {{ program = [\"tracker\"] }}\n\n\
         [integrations.tracker.releases.cli]\nchannel = \"stable\"\n",
        component("cli")
    );
    assert_eq!(targets(&text), [of_cli("tracker", "tracker_version")]);
    assert_eq!(installations(&text)[0].applied_by, github_actions());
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

// Requirement: An integration says which deploys its tool is told of

/// The tools that the file `text` tells of deploys, committed, which are
/// those that it answers written in a checkout.
fn told(text: &str) -> Vec<ToolTold> {
    let repo = Repo::new();
    let at = repo.at(text);
    let read = repo.policy().tools_told(&at);
    let told = read.unwrap_or_else(|e| panic!("{text}\n{e:?}"));
    repo.write(text);
    assert_eq!(repo.policy().workflow().unwrap().tools, told, "{text}");
    told
}

/// Each tool of `text` told of deploys, with the installations it is told
/// of.
fn told_of(text: &str) -> Vec<(String, Vec<String>)> {
    let of = |tool: ToolTold| {
        let installations = tool.installations.iter().map(ToString::to_string);
        (tool.integration.to_string(), installations.collect())
    };
    told(text).into_iter().map(of).collect()
}

/// `site/production`, `site/staging` and the release `cli/github`, with
/// `keys` in `[integrations.github]`.
fn site_and_a_release(keys: &str) -> String {
    format!(
        "{}{}[installations.site.staging]\nchannel = \"beta\"\n\n\
         [installations.site.production]\nchannel = \"stable\"\n\n\
         [integrations.github]\n{keys}\n\
         [integrations.github.releases.cli]\nchannel = \"stable\"\ncredential = \"RELEASES\"\n",
        component("site"),
        component("cli")
    )
}

fn github_told_of(installations: &[&str]) -> Vec<(String, Vec<String>)> {
    vec![(
        "github".into(),
        installations.iter().map(ToString::to_string).collect(),
    )]
}

#[test]
fn deployments_true_is_each_installation_that_is_no_release() {
    assert_eq!(
        told_of(&site_and_a_release("deployments = true\n")),
        github_told_of(&["site/production", "site/staging"])
    );
}

#[test]
fn deployments_only_is_those_that_it_lists() {
    for only in [
        "\"site/production\"",
        "\"site/production\", \"site/production\"",
    ] {
        let text = site_and_a_release(&format!("deployments = {{ only = [{only}] }}\n"));
        assert_eq!(told_of(&text), github_told_of(&["site/production"]));
    }
}

#[test]
fn deployments_false_or_unwritten_is_none() {
    for keys in ["", "deployments = false\n"] {
        assert_eq!(told(&site_and_a_release(keys)), [], "{keys}");
    }
    assert_eq!(told(""), []);
}

/// Off, it is told of none, and an installation that its list names may
/// have gone.
#[test]
fn deployments_of_an_integration_that_is_off_are_none() {
    for deployments in ["true", "{ only = [\"gone/production\"] }"] {
        let text = format!(
            "[installations.live]\nchannel = \"beta\"\n\n\
             [integrations.github]\non = false\ndeployments = {deployments}\n"
        );
        assert_eq!(told(&text), [], "{text}");
    }
}

/// With no component declared, an installation is one of `repository`.
#[test]
fn deployments_of_a_repository_with_no_component_name_repository() {
    for deployments in ["true", "{ only = [\"repository/live\"] }"] {
        let text = format!(
            "[installations.live]\nchannel = \"beta\"\n\n\
             [integrations.github]\ndeployments = {deployments}\n"
        );
        assert_eq!(told_of(&text), github_told_of(&["repository/live"]));
        assert_eq!(told(&text)[0].installations[0].component, None);
    }
}

// Requirement: timber's github tells of deploys

/// By timber's own code, which takes a key, whether the table names one or
/// not.
#[test]
fn deployments_told_by_timbers_own_github() {
    let github = |credential: &str| {
        let keys = format!("deployments = true\n{credential}");
        told(&site_and_a_release(&keys)).remove(0)
    };
    let none = github("");
    assert_eq!(none.adapter.as_str(), "github");
    assert_eq!((&none.definition, &none.credential), (&None, &None));
    assert!(none.takes_a_key());
    let named = github("credential = \"DEPLOYS\"\n");
    assert_eq!(named.credential.unwrap().as_str(), "DEPLOYS");
}

// Requirement: An integration names the key that tells its tool

/// Two tools by their names, the key of each its own table's, and a
/// release's its own.
#[test]
fn deployments_of_two_tools_are_ordered_and_each_is_told_with_its_key() {
    let text = site_and_a_release("deployments = true\ncredential = \"DEPLOYS\"\n");
    let text = format!(
        "{text}\n[adapters.chat.tells.deployment]\nprogram = [\"chat\"]\n\n\
         [adapters.tracker.tells.deployment]\nprogram = [\"tracker\", \"add\"]\n\
         credentials = \"value\"\ncredential = \"TRACKER_TOKEN\"\n\n\
         [integrations.alerts]\nadapter = \"tracker\"\ncredential = \"ALERTS\"\n\
         deployments = {{ only = [\"site/production\"] }}\n\n\
         [integrations.chat]\ndeployments = true\n"
    );
    let told = told(&text);
    let of = |tool: &ToolTold| {
        (
            tool.integration.to_string(),
            tool.adapter.to_string(),
            tool.credential.as_ref().map(ToString::to_string),
            tool.takes_a_key(),
        )
    };
    assert_eq!(
        told.iter().map(of).collect::<Vec<_>>(),
        [
            (
                "alerts".into(),
                "tracker".into(),
                Some("ALERTS".into()),
                true
            ),
            ("chat".into(), "chat".into(), None, false),
            (
                "github".into(),
                "github".into(),
                Some("DEPLOYS".into()),
                true
            ),
        ]
    );
    assert_eq!(
        told[0].definition,
        Some(serde_json::json!({
            "program": ["tracker", "add"],
            "credentials": "value",
            "credential": "TRACKER_TOKEN",
        }))
    );
    assert_eq!(
        settings(&text, "cli", "github"),
        serde_json::json!({ "credential": "RELEASES" })
    );
}

/// A refusal of `credential` never holds what the table wrote, which may be
/// the key itself.
#[test]
fn deployments_credential_that_is_no_name_is_in_no_words() {
    let text = "[integrations.github]\ndeployments = true\ncredential = \"ghp-4f2a9c1\"\n";
    refused(text, &["[integrations.github]", "credential"]);
    let repo = Repo::new();
    let at = repo.at(text);
    assert!(!said(repo.policy().tools_told(&at)).contains("4f2a9c1"));
}

// Requirement: An integration names what its tell's program sees of the host

const TELL: &str = "\n[adapters.tracker.tells.deployment]\nprogram = [\"tracker\"]\n";

#[test]
fn deployments_told_by_a_program_pass_what_the_integrations_table_names() {
    let tracker = |keys: &str| {
        let site = "[installations.site.production]\nchannel = \"stable\"\n";
        format!(
            "{}{site}{TELL}\n[integrations.tracker]\n{keys}",
            component("site")
        )
    };
    let named = "pass_env = [\"TRACKER_SITE\"]\n";
    let told_with = |keys: &str| told(&tracker(keys)).remove(0).pass_env;
    assert_eq!(told_with("deployments = true\n"), [""; 0]);
    assert_eq!(
        told_with(&format!("deployments = true\n{named}")),
        ["TRACKER_SITE"]
    );
    refused(&tracker(named), &["[integrations.tracker]", "pass_env"]);
    refused(
        &tracker("deployments = true\npass_env = [\"TRACKER_*\"]\n"),
        &["[integrations.tracker]", "whole name"],
    );
}

/// The words say the line to write, and in the table of each integration that
/// tells by it.
#[test]
fn definition_of_a_tell_that_names_pass_env_is_refused_with_the_line_to_write() {
    let tell = format!("{TELL}pass_env = [\"TRACKER_SITE\"]\n");
    let line = "write pass_env = [\"TRACKER_SITE\"] in [integrations.";
    refused(
        &tell,
        &[
            "[adapters.tracker.tells.deployment]",
            &format!("{line}tracker]"),
        ],
    );
    let alerts = format!("{tell}\n[integrations.alerts]\nadapter = \"tracker\"\n");
    refused(&alerts, &[&format!("{line}alerts]")]);
}

// Requirement: timber gives the adapter jira

const SITE: &str = "https://acme.atlassian.net";

/// `site/production` and the component `cli`, with `keys` in
/// `[integrations.jira]` and, where `release` is given, `cli`'s release
/// table with it.
fn jira(keys: &str, release: Option<&str>) -> String {
    let release = release.map(|keys| format!("\n[integrations.jira.releases.cli]\n{keys}"));
    format!(
        "{}{}[installations.site.production]\nchannel = \"stable\"\n\n\
         [integrations.jira]\n{keys}{}",
        component("site"),
        component("cli"),
        release.unwrap_or_default()
    )
}

const RELEASE: &str = "channel = \"stable\"\nproject = \"SHOP\"\ncredential = \"JIRA_VERSIONS\"\n";

/// Both halves of one table: the release takes the integration's `site` and
/// `runs`, its own project and key, and the tell the same `site` and the
/// integration's key.
#[test]
fn jira_keeps_versions_and_is_told_of_deploys() {
    let keys = format!(
        "site = \"{SITE}\"\nruns = {{ ci = \"github-actions\" }}\ndeployments = true\n\
         credential = \"JIRA_DEPLOYS\"\n"
    );
    let text = jira(&keys, Some(RELEASE));
    let found = installations(&text);
    let release = found.iter().find(|i| i.name.as_str() == "jira").unwrap();
    assert_eq!(release.applied_by, github_actions());
    let target = release.target.as_ref().unwrap();
    assert_eq!(target.profile.as_str(), "jira_version");
    assert_eq!(
        target.settings,
        serde_json::json!({ "site": SITE, "project": "SHOP", "credential": "JIRA_VERSIONS" })
    );
    assert_eq!(
        told(&text),
        [ToolTold {
            integration: IntegrationName::new("jira"),
            adapter: TargetProfile::new("jira"),
            credential: CredentialName::of("JIRA_DEPLOYS").ok(),
            definition: None,
            settings: BTreeMap::from([("site".into(), SITE.into())]),
            pass_env: Vec::new(),
            installations: vec![InstallationId {
                component: Some(ComponentName::new("site")),
                name: InstallationName::new("production"),
            }],
        }]
    );
}

#[test]
fn jira_told_of_deploys_alone_reads_its_site() {
    let told = told(&jira(
        &format!("site = \"{SITE}\"\ndeployments = true\n"),
        None,
    ));
    assert_eq!(told[0].settings["site"], SITE);
}

/// `jira_version` judges the site of a release, so no `deployments` asks the
/// policy's reading for one.
#[test]
fn jira_releases_alone_need_no_deployments() {
    let runs = "runs = { ci = \"github-actions\" }\n";
    let text = jira(&format!("site = \"{SITE}\"\n{runs}"), Some(RELEASE));
    assert_eq!(told(&text), []);
    assert_eq!(settings(&text, "cli", "jira")["site"], SITE);
    settings(&jira(runs, Some(RELEASE)), "cli", "jira");
}

#[test]
fn jira_with_nothing_that_runs_its_releases_is_refused() {
    let text = jira(&format!("site = \"{SITE}\"\n"), Some(RELEASE));
    refused(&text, &["[integrations.jira.releases.cli]", "runs"]);
}

#[test]
fn jira_site_that_nothing_takes_or_that_lacks_is_refused() {
    let named = ["[integrations.jira]", "site"];
    let site = format!("site = \"{SITE}\"\n");
    refused(&jira(&site, None), &named);
    refused(&jira(&format!("{site}deployments = false\n"), None), &named);
    refused(&jira("deployments = true\n", None), &named);
    let runs = "runs = { ci = \"github-actions\" }\ndeployments = true\n";
    refused(&jira(runs, Some(RELEASE)), &named);
    let misspelled = format!("sites = \"{SITE}\"\ndeployments = true\n");
    refused(&jira(&misspelled, None), &["names sites", "write site"]);
}

/// The repository's own `jira` tells by its program, takes no setting and is
/// handed none.
#[test]
fn jira_of_the_repositorys_own_is_told_by_its_program() {
    let ours = "\n[adapters.jira.tells.deployment]\nprogram = [\"our-jira\"]\n";
    let told = told(&format!("{}{ours}", jira("deployments = true\n", None)));
    assert_eq!(
        told[0].definition,
        Some(serde_json::json!({ "program": ["our-jira"] }))
    );
    assert_eq!(told[0].settings, BTreeMap::new());
    let text = format!(
        "{}{ours}",
        jira(&format!("site = \"{SITE}\"\ndeployments = true\n"), None)
    );
    refused(&text, &["[integrations.jira]", "site"]);
}

// Requirement: An integration's table holds the settings that its tell takes

#[test]
fn site_is_https_and_a_host_alone() {
    for (site, host) in [
        (SITE, "acme.atlassian.net"),
        ("https://jira.acme-corp.example", "jira.acme-corp.example"),
        ("https://Acme2.atlassian.net", "Acme2.atlassian.net"),
    ] {
        assert_eq!(site_host(site), Some(host));
    }
    for site in [
        "",
        "acme.atlassian.net",
        "http://acme.atlassian.net",
        "HTTPS://acme.atlassian.net",
        "https://",
        "https:acme.atlassian.net",
        "https://acme.atlassian.net/",
        "https://acme.atlassian.net/jira",
        "https://acme.atlassian.net?a=b",
        "https://acme.atlassian.net#a",
        "https://acme.atlassian.net:8443",
        "https://me:key@acme.atlassian.net",
        "https://acme..net",
        "https://.acme.net",
        "https://acme.net.",
        "https://-acme.net",
        "https://acme net",
        "https://acme.net\n",
        "https://acm\u{e9}.net",
        "https://acme_corp.net",
        "https://[::1]",
    ] {
        assert_eq!(site_host(site), None, "{site:?}");
    }
}

/// One of another form names the table and the key, and never the text.
#[test]
fn site_of_another_form_is_in_no_words() {
    for site in ["\"https://me:key-4f2a@acme.example\"", "[\"key-4f2a\"]"] {
        let text = jira(&format!("site = {site}\ndeployments = true\n"), None);
        refused(&text, &["[integrations.jira]", "site", "https://"]);
        let repo = Repo::new();
        let at = repo.at(&text);
        assert!(!said(repo.policy().tools_told(&at)).contains("4f2a"));
    }
}
