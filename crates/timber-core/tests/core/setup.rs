//! What each installation of the landed policy needs of `timber init`,
//! read by the core over the fakes: what runs its deploy, its keys, and
//! the credentials that are the job's own token.

use serde_json::json;
use timber_core::{setup, Credentials, SetupAsk, SetupInstallations};
use timber_fakes::CI_WORDS;
use timber_seams::{
    AgentRules, AppliedBy, ChannelId, ChannelName, Component, ComponentName, CredentialName,
    Declarations, DeclaredInstallation, InstallationId, InstallationName, IntegrationName,
    SeamError, SeamResult, Secrets, TargetProfile, TargetTable, ToolTold, Why,
};

use crate::world::World;

/// The world whose policy declares `components`.
fn world_of(components: &[&str]) -> World {
    let world = World::new();
    world.fakes.policy.declares(Declarations {
        components: components
            .iter()
            .map(|name| Component {
                name: ComponentName::new(*name),
                outputs: vec![],
                paths: vec![format!("{name}/**")],
                prefix: format!("{name}-v"),
            })
            .collect(),
        ..Declarations::one_component()
    });
    world
}

fn asked(world: &World) -> SeamResult<SetupInstallations> {
    let ask = SetupAsk {
        branch: world.main.clone(),
    };
    setup(&world.fakes.seams(), &world.history(), &ask)
}

fn in_ci() -> Option<AppliedBy> {
    Some(AppliedBy::Ci("github-actions".into()))
}

/// `world`'s policy declares the installation `name` of `component`, its
/// target `profile`'s, its deploy run by `applied_by`.
fn declare(
    world: &World,
    component: &str,
    name: &str,
    profile: &str,
    applied_by: Option<AppliedBy>,
) {
    world.fakes.policy.declares_at(
        &world.head,
        DeclaredInstallation {
            name: InstallationName::new(name),
            channel: ChannelId::new(
                Some(ComponentName::new(component)),
                ChannelName::new("stable"),
            ),
            waits: false,
            approvers: vec![],
            target: Some(TargetTable {
                profile: TargetProfile::new(profile),
                settings: json!({}),
                definition: None,
            }),
            applied_by,
            setup: vec![],
            address: None,
            agents: AgentRules::default(),
        },
    );
}

/// The target bound for `profile` names `names` for the installation
/// `name`; `github-actions` gives those of `github_release` alone.
fn names(world: &mut World, profile: &str, name: &str, names: &[&str]) {
    let target = world.fakes.target(&TargetProfile::new(profile));
    target.credentials(&InstallationName::new(name), names.iter().copied());
    if profile == "github_release" {
        target.credentials_given_by(AppliedBy::Ci("github-actions".into()));
    }
}

fn credentials(names: &[&str]) -> Vec<CredentialName> {
    names
        .iter()
        .map(|name| CredentialName::of(*name).unwrap())
        .collect()
}

#[test]
fn a_head_not_landed_is_refused_before_the_policy() {
    let world = world_of(&["site"]);
    let unlanded = world.repo.touch("feat: lib grows again", &["crates/lib"]);
    let Err(SeamError::Refused(r)) = asked(&world) else {
        panic!("a head not landed was answered")
    };
    let Why::NotLanded { branch, revision } = r.why else {
        panic!("refused for {:?}", r.why)
    };
    assert_eq!(branch, world.main);
    assert_eq!(revision.as_str(), unlanded.as_str());
    assert!(world.fakes.policy.calls().is_empty());
}

#[test]
fn a_github_release_has_no_key() {
    let mut world = world_of(&["timber"]);
    declare(&world, "timber", "github", "github_release", in_ci());
    names(&mut world, "github_release", "github", &["TIMBER_RELEASES"]);
    let answer = asked(&world).unwrap();
    assert_eq!(answer.revision, world.head);
    let [github] = answer.installations.as_slice() else {
        panic!("{answer:?}")
    };
    assert_eq!(github.applied_by, in_ci());
    assert_eq!(
        github.credentials,
        Ok(Credentials {
            keys: vec![],
            job_token: credentials(&["TIMBER_RELEASES"]),
        })
    );
}

#[test]
fn a_github_release_that_a_kind_runs_has_its_credential_for_a_key() {
    let mut world = world_of(&["timber"]);
    let kind = Some(AppliedBy::Kind("timber/apply".into()));
    declare(&world, "timber", "github", "github_release", kind);
    names(&mut world, "github_release", "github", &["GITHUB_TOKEN"]);
    let answer = asked(&world).unwrap();
    assert_eq!(
        answer.installations[0].credentials,
        Ok(Credentials {
            keys: credentials(&["GITHUB_TOKEN"]),
            job_token: vec![],
        })
    );
}

#[test]
fn each_installation_has_the_address_of_its_place() {
    let world = world_of(&["api", "site"]);
    declare(&world, "site", "live", "nowhere", in_ci());
    declare(&world, "api", "live", "nowhere", in_ci());
    let secrets = Secrets::new(
        "onepassword+token://acme-{installation}",
        vec!["service_account_token".into()],
    )
    .unwrap();
    world.fakes.policy.names_secrets(secrets.clone());
    let answer = asked(&world).unwrap();
    assert_eq!(answer.secrets, Some(secrets));
    let places: Vec<(&str, Option<&str>)> = answer
        .installations
        .iter()
        .map(|i| (i.joined.as_str(), i.address.as_deref()))
        .collect();
    assert_eq!(
        places,
        [
            ("api-live", Some("onepassword+token://acme-api-live")),
            ("site-live", Some("onepassword+token://acme-site-live")),
        ]
    );
}

#[test]
fn a_policy_that_names_no_store_answers_none() {
    let world = world_of(&["site"]);
    declare(&world, "site", "live", "nowhere", in_ci());
    let answer = asked(&world).unwrap();
    assert_eq!(answer.secrets, None);
    assert_eq!(answer.installations[0].address, None);
}

#[test]
fn two_keys_are_answered_in_order() {
    let mut world = world_of(&["control-plane"]);
    let kind = Some(AppliedBy::Kind("timber/apply".into()));
    declare(
        &world,
        "control-plane",
        "production",
        "cloudflare",
        kind.clone(),
    );
    names(
        &mut world,
        "cloudflare",
        "production",
        &["WORKOS_API_KEY", "CLOUDFLARE_API", "WORKOS_API_KEY"],
    );
    let answer = asked(&world).unwrap();
    let production = &answer.installations[0];
    assert_eq!(production.applied_by, kind);
    assert_eq!(
        production.credentials,
        Ok(Credentials {
            keys: credentials(&["CLOUDFLARE_API", "WORKOS_API_KEY"]),
            job_token: vec![],
        })
    );
}

#[test]
fn a_target_that_cannot_be_read_is_its_installations_answer_alone() {
    let mut world = world_of(&["api", "site"]);
    declare(&world, "site", "live", "cloudflare", in_ci());
    declare(&world, "api", "deneb", "nowhere", None);
    names(&mut world, "cloudflare", "live", &["CLOUDFLARE_API"]);
    let answer = asked(&world).unwrap();
    let [deneb, live] = answer.installations.as_slice() else {
        panic!("{answer:?}")
    };
    assert_eq!((deneb.name.as_str(), live.name.as_str()), ("deneb", "live"));
    assert_eq!(deneb.applied_by, None);
    assert!(
        matches!(&deneb.credentials, Err(SeamError::Absent(a)) if a.what == "target profile nowhere"),
        "{deneb:?}"
    );
    assert_eq!(
        live.credentials.as_ref().unwrap().keys,
        credentials(&["CLOUDFLARE_API"])
    );
}

// Requirement: The core's code names no GitHub

/// The two rules that the core's comments cite whose names hold the word.
/// A comment that cites a third fails the test until its name is here.
const CITED: [&str; 2] = [
    "timbers-setup-makes-each-installations-github-environment", // <!-- boom: allow environment -->
    "a-github-release-target-runs-gh-with-a-token-read-at-use",
];

#[test]
fn the_core_names_no_github_but_in_a_cited_rules_name() {
    for (file, text) in [
        ("place.rs", include_str!("../../src/place.rs")),
        ("setup.rs", include_str!("../../src/setup.rs")),
        ("apply.rs", include_str!("../../src/apply.rs")),
        ("lib.rs", include_str!("../../src/lib.rs")),
        (
            "output_settings.rs",
            include_str!("../../src/output_settings.rs"),
        ),
    ] {
        for (at, line) in text.lines().enumerate() {
            let left = CITED
                .iter()
                .fold(line.to_string(), |left, name| left.replace(name, ""));
            assert!(
                !left.to_lowercase().contains("github"),
                "{file}:{} names GitHub: {line}",
                at + 1
            );
        }
    }
}

#[test]
fn two_names_that_join_alike_are_refused_whatever_runs_them() {
    for (component, name) in [("a-b", "c"), ("A-b", "C")] {
        let mut world = world_of(&["a", component]);
        declare(&world, "a", "b-c", "cloudflare", in_ci());
        declare(&world, component, name, "cloudflare", None);
        let target = world.fakes.target(&TargetProfile::new("cloudflare"));
        let Err(SeamError::Refused(r)) = asked(&world) else {
            panic!("two installations of one joined name were answered")
        };
        let said = r.said.expect("the words");
        for named in [
            "installation b-c of a",
            &format!("installation {name} of {component}"),
            "a-b-c",
            CI_WORDS.shares,
        ] {
            assert!(said.contains(named), "{said} does not name {named}");
        }
        assert!(!said.contains("GitHub"), "{said}");
        assert!(target.calls().is_empty(), "a target was asked");
    }
}

#[test]
fn one_name_in_two_components_is_two() {
    let world = world_of(&["api", "site"]);
    declare(&world, "site", "live", "nowhere", in_ci());
    declare(&world, "api", "live", "nowhere", in_ci());
    assert_eq!(asked(&world).unwrap().installations.len(), 2);
}

// Requirement: An installation's keys are those its target and its tools
// name

/// `integration` told of `site/production` and `site/staging`, by timber's
/// own code or by `definition`.
fn told(integration: &str, credential: &str, definition: Option<serde_json::Value>) -> ToolTold {
    let installation = |name: &str| InstallationId {
        component: Some(ComponentName::new("site")),
        name: InstallationName::new(name),
    };
    ToolTold {
        integration: IntegrationName::new(integration),
        adapter: TargetProfile::new(integration),
        credential: CredentialName::of(credential).ok(),
        definition,
        settings: Default::default(),
        pass_env: Vec::new(),
        installations: vec![installation("production"), installation("staging")],
    }
}

#[test]
fn tells_a_tool_with_a_key_that_is_among_the_installations() {
    let mut world = world_of(&["site"]);
    declare(&world, "site", "production", "cloudflare", in_ci());
    names(&mut world, "cloudflare", "production", &["CF_PRODUCTION"]);
    let program = json!({
        "program": ["tracker"],
        "credentials": "value",
        "credential": "TRACKER_TOKEN",
    });
    let tracker = told("tracker", "TRACKER", Some(program));
    world.fakes.policy.tells_at(&world.head, vec![tracker]);
    let answer = asked(&world).unwrap();
    assert_eq!(
        answer.installations[0].credentials,
        Ok(Credentials {
            keys: credentials(&["CF_PRODUCTION", "TRACKER"]),
            job_token: vec![],
        })
    );
}

#[test]
fn tells_github_with_a_key_on_a_host_and_with_the_jobs_token_in_a_job() {
    let mut world = world_of(&["site"]);
    let kind = Some(AppliedBy::Kind("timber/apply".into()));
    declare(&world, "site", "production", "cloudflare", kind);
    declare(&world, "site", "staging", "cloudflare", in_ci());
    names(&mut world, "cloudflare", "production", &[]);
    let github = told("github", "DEPLOYS", None);
    let job = in_ci().unwrap();
    let tools = &world.fakes.tools;
    tools.credential_given_by("github", job, "TIMBER_GITHUB_TOKEN");
    world.fakes.policy.tells_at(&world.head, vec![github]);
    let answer = asked(&world).unwrap();
    let named: Vec<_> = answer
        .installations
        .iter()
        .map(|i| (i.joined.as_str(), i.credentials.clone().unwrap()))
        .collect();
    let of = |keys: &[&str], job_token: &[&str]| Credentials {
        keys: credentials(keys),
        job_token: credentials(job_token),
    };
    assert_eq!(
        named,
        [
            ("site-production", of(&["DEPLOYS"], &[])),
            ("site-staging", of(&[], &["TIMBER_GITHUB_TOKEN"])),
        ]
    );
}

/// A release into Jira and an installation whose deploys Jira is told of
/// each name their own key, on a host and in a job, where the job's own
/// token serves neither.
#[test]
fn tells_jira_with_a_key_of_each_place_on_a_host_and_in_a_job() {
    let mut world = world_of(&["cli", "site"]);
    let kind = Some(AppliedBy::Kind("timber/apply".into()));
    declare(&world, "cli", "jira", "jira_version", in_ci());
    declare(&world, "cli", "tracker", "jira_version", kind.clone());
    declare(&world, "site", "production", "cloudflare", kind);
    declare(&world, "site", "staging", "cloudflare", in_ci());
    for release in ["jira", "tracker"] {
        names(&mut world, "jira_version", release, &["JIRA_VERSIONS"]);
    }
    names(&mut world, "cloudflare", "production", &[]);
    let jira = told("jira", "JIRA_DEPLOYS", None);
    world.fakes.policy.tells_at(&world.head, vec![jira]);
    let answer = asked(&world).unwrap();
    let named: Vec<_> = answer
        .installations
        .iter()
        .map(|i| (i.joined.as_str(), i.credentials.clone().unwrap()))
        .collect();
    let of = |key: &str| Credentials {
        keys: credentials(&[key]),
        job_token: vec![],
    };
    assert_eq!(
        named,
        [
            ("cli-jira", of("JIRA_VERSIONS")),
            ("cli-tracker", of("JIRA_VERSIONS")),
            ("site-production", of("JIRA_DEPLOYS")),
            ("site-staging", of("JIRA_DEPLOYS")),
        ]
    );
}
