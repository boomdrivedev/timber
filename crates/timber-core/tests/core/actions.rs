//! The installations of a checkout's policy that a CI service runs, given
//! by the core over the fakes from what a test declares: each with what
//! runs it and the credentials its target names, parted into the keys that
//! its own store holds and those that its job gives
//! (the-core-names-no-outside-system,
//! timber-gets-each-credential-through-secretspec).

use serde_json::{json, Value};
use timber_core::{installations_in_ci, InstallationRun, Targets};
use timber_fakes::{FakeTarget, Fault, TargetOp, Times, CI_WORDS};
use timber_seams::{
    AgentRules, AppliedBy, ChannelId, ChannelName, ComponentName, CredentialName,
    DeclaredInstallation, InstallationId, InstallationName, IntegrationName, Seam, SeamError,
    SeamResult, Seams, TargetProfile, TargetTable, ToolTold, Why,
};

use crate::world::World;

/// The Nix cache target's profile, as an installation's table names it.
const NIX_CACHE: &str = "nix_cache";

/// The installations that the core gives of `world`'s checkout.
fn asked(world: &World) -> SeamResult<Vec<InstallationRun>> {
    let seams = world.fakes.seams();
    let declared = seams.policy.workflow()?.installations;
    given(&seams, declared, &[])
}

/// The installations that the core gives of `declared`, with `told` told of
/// their deploys, over `seams`.
fn given(
    seams: &Seams,
    declared: Vec<DeclaredInstallation>,
    told: &[ToolTold],
) -> SeamResult<Vec<InstallationRun>> {
    let targets = Targets::bound_in(seams);
    installations_in_ci(declared, told, targets, seams.tools.as_ref(), &seams.ci)
}

/// `installation` declared in `world`'s checkout, beside what it declares.
fn installed(world: &World, installation: DeclaredInstallation) {
    world
        .fakes
        .policy
        .in_checkout(|checkout| checkout.installations.push(installation));
}

/// The apply of an installation that the service of the fakes' words runs,
/// the one whose installations the core gives.
fn in_ci() -> Option<AppliedBy> {
    Some(AppliedBy::Ci(CI_WORDS.service.into()))
}

/// The installation `name` of `component`, following `stable`, its
/// target the profile `profile` with `settings`, its apply run by
/// `applied_by`.
fn installation(
    component: Option<&str>,
    name: &str,
    profile: &str,
    settings: Value,
    applied_by: Option<AppliedBy>,
) -> DeclaredInstallation {
    DeclaredInstallation {
        name: InstallationName::new(name),
        channel: ChannelId::new(
            component.map(ComponentName::new),
            ChannelName::new("stable"),
        ),
        waits: false,
        approvers: vec![],
        target: Some(TargetTable {
            profile: TargetProfile::new(profile),
            settings,
            definition: None,
        }),
        applied_by,
        setup: vec![],
        address: None,
        agents: AgentRules::default(),
    }
}

/// The target bound for `profile`, whose installation `name` names the
/// credentials `names`.
fn naming(world: &mut World, profile: &str, name: &str, names: &[&str]) -> FakeTarget {
    let target = world.fakes.target(&TargetProfile::new(profile));
    target.credentials(&InstallationName::new(name), names.iter().copied());
    target
}

/// `flake`'s `cache-darwin`, run by the service, whose Nix cache
/// table names `CACHIX_BOOMDRIVE` in its `credentials`.
fn cache_darwin() -> World {
    let mut world = World::new();
    let settings = json!({
        "cachix": "boomdrive",
        "build": "packages",
        "list": "set-aarch64-darwin",
        "credentials": { "CACHIX_AUTH_TOKEN": "CACHIX_BOOMDRIVE" },
    });
    installed(
        &world,
        installation(Some("flake"), "cache-darwin", NIX_CACHE, settings, in_ci()),
    );
    naming(&mut world, NIX_CACHE, "cache-darwin", &["CACHIX_BOOMDRIVE"]);
    world
}

/// The installation `name` of `component`, run by the service
/// through the repository's adapter `cloudflare`, which takes
/// credentials, its `credentials` map `map`.
fn through_an_adapter(component: &str, name: &str, map: Value) -> DeclaredInstallation {
    let mut declared = installation(
        Some(component),
        name,
        "cloudflare",
        json!({ "credentials": map }),
        in_ci(),
    );
    if let Some(table) = declared.target.as_mut() {
        table.definition = Some(json!({ "credentials": "value", "apply": [["wrangler"]] }));
    }
    declared
}

/// The words of a refusal by the core for the policy's names.
fn refused_said(answer: SeamResult<Vec<InstallationRun>>) -> String {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source.seam, Seam::Policy);
            assert_eq!(r.why, Why::Said);
            r.said.expect("the words")
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

// Requirement: The core gives the installations and what runs each one

#[test]
fn installations_in_ci_name_what_runs_each() {
    let mut world = World::new();
    naming(&mut world, "cloudflare", "live", &["CF_PRODUCTION"]);
    let host = naming(&mut world, "dash0", "production", &["DASH0_DASHBOARDS"]);
    let kind = Some(AppliedBy::Kind("timber/apply".into()));
    let declared = vec![
        installation(Some("site"), "live", "cloudflare", json!({}), in_ci()),
        installation(Some("dashboards"), "production", "dash0", json!({}), kind),
        installation(Some("api"), "preview", "cloudflare", json!({}), in_ci()),
    ];
    let seams = world.fakes.seams();
    let given = given(&seams, declared, &[]).unwrap();
    let named: Vec<(Option<&str>, &str, &AppliedBy)> = given
        .iter()
        .map(|run| {
            let component = run.component.as_ref().map(ComponentName::as_str);
            (component, run.name.as_str(), &run.applied_by)
        })
        .collect();
    let service = AppliedBy::Ci(CI_WORDS.service.into());
    assert_eq!(
        named,
        [
            (Some("api"), "preview", &service),
            (Some("site"), "live", &service),
        ]
    );
    assert!(host.calls().is_empty(), "the host's target was asked");
}

/// The service is the one that the words are of: an installation that a build
/// in AWS applies is no part of it, though a CI service runs that too, and one
/// that would join into its name stops nothing.
#[test]
fn service_that_the_words_name_gives_its_installations_alone() {
    let mut world = World::new();
    let codebuild = || Some(AppliedBy::Ci("codebuild".into()));
    naming(&mut world, "cloudflare", "live", &["CF_PRODUCTION"]);
    let staging = naming(&mut world, "pages", "staging", &["CF_STAGING"]);
    let declared = vec![
        installation(Some("a"), "live", "cloudflare", json!({}), in_ci()),
        installation(Some("a"), "staging", "pages", json!({}), codebuild()),
        installation(Some("a-b"), "c", "pages", json!({}), codebuild()),
        installation(Some("a"), "b-c", "pages", json!({}), codebuild()),
    ];
    let seams = world.fakes.seams();
    let given = given(&seams, declared, &[]).unwrap();
    let [live] = given.as_slice() else {
        panic!("not live alone: {given:?}")
    };
    assert_eq!(live.name.as_str(), "live");
    assert_eq!(
        live.credentials,
        [CredentialName::of("CF_PRODUCTION").unwrap()]
    );
    assert_eq!(staging.calls(), [], "the other service's target was asked");
}

/// The code that gives the installations names no service: what GitHub's
/// workflow holds is GitHub's profile's.
#[test]
fn actions_names_no_github() {
    let code = include_str!("../../src/actions.rs").to_lowercase();
    let named: Vec<&str> = code.lines().filter(|l| l.contains("github")).collect();
    assert!(named.is_empty(), "{named:?}");
}

#[test]
fn actions_an_installations_keys() {
    assert_eq!(
        asked(&cache_darwin()).unwrap(),
        [InstallationRun {
            component: Some(ComponentName::new("flake")),
            name: InstallationName::new("cache-darwin"),
            applied_by: in_ci().unwrap(),
            credentials: vec![CredentialName::of("CACHIX_BOOMDRIVE").unwrap()],
            job_token: vec![],
            tools_token: vec![],
        }]
    );
}

#[test]
fn actions_two_installations_each_its_credentials() {
    let world = World::new();
    let adapter = FakeTarget::new();
    adapter.credentials(&InstallationName::new("live"), ["CF_PRODUCTION"]);
    adapter.credentials(
        &InstallationName::new("preview"),
        ["CF_PRODUCTION", "AWS_STAGING"],
    );
    world
        .fakes
        .adapters
        .makes(&TargetProfile::new("cloudflare"), &adapter);
    installed(
        &world,
        through_an_adapter(
            "site",
            "live",
            json!({ "CLOUDFLARE_API_TOKEN": "CF_PRODUCTION" }),
        ),
    );
    installed(
        &world,
        through_an_adapter(
            "api",
            "preview",
            json!({
                "CLOUDFLARE_API_TOKEN": "CF_PRODUCTION",
                "AWS_SHARED_CREDENTIALS_FILE": "AWS_STAGING",
            }),
        ),
    );
    let given = asked(&world).unwrap();
    assert_eq!(world.fakes.adapters.handed().len(), 2);
    assert_eq!(
        given,
        [
            InstallationRun {
                component: Some(ComponentName::new("api")),
                name: InstallationName::new("preview"),
                applied_by: in_ci().unwrap(),
                credentials: vec![
                    CredentialName::of("AWS_STAGING").unwrap(),
                    CredentialName::of("CF_PRODUCTION").unwrap(),
                ],
                job_token: vec![],
                tools_token: vec![],
            },
            InstallationRun {
                component: Some(ComponentName::new("site")),
                name: InstallationName::new("live"),
                applied_by: in_ci().unwrap(),
                credentials: vec![CredentialName::of("CF_PRODUCTION").unwrap()],
                job_token: vec![],
                tools_token: vec![],
            },
        ]
    );
}

#[test]
fn actions_an_installation_a_host_applies() {
    let mut world = World::new();
    let target = naming(&mut world, "dash0", "production", &["DASH0_DASHBOARDS"]);
    installed(
        &world,
        installation(
            Some("dashboards"),
            "production",
            "dash0",
            json!({ "credential": "DASH0_DASHBOARDS" }),
            Some(AppliedBy::Kind("timber/apply".into())),
        ),
    );
    assert_eq!(asked(&world), Ok(vec![]));
    assert!(target.calls().is_empty(), "the target was asked");
}

/// The credentials that the target says its run gives are the job's own
/// token, and no key of the installation's place.
#[test]
fn actions_a_releases_credential_is_the_jobs_token() {
    let mut world = World::new();
    let settings = json!({ "credential": "TIMBER_RELEASES", "files": [] });
    installed(
        &world,
        installation(
            Some("timber"),
            "github",
            "github_release",
            settings,
            in_ci(),
        ),
    );
    naming(&mut world, "github_release", "github", &["TIMBER_RELEASES"])
        .credentials_given_by(in_ci().unwrap());
    assert_eq!(
        asked(&world).unwrap(),
        [InstallationRun {
            component: Some(ComponentName::new("timber")),
            name: InstallationName::new("github"),
            applied_by: in_ci().unwrap(),
            credentials: vec![],
            job_token: vec![CredentialName::of("TIMBER_RELEASES").unwrap()],
            tools_token: vec![],
        }]
    );
}

/// What the run gives to the target stands apart from what it gives to a tool
/// that is told, though both are one name, and a tool that it gives nothing
/// has its own key. The target is asked once for its settings.
#[test]
fn actions_what_a_run_gives_the_target_and_the_tools_is_apart() {
    let mut world = World::new();
    let target = world.fakes.target(&TargetProfile::new("cloudflare"));
    target.names_credential_in("credential");
    target.fills(in_ci().unwrap(), "credential", "RUN_TOKEN");
    target.credentials_given_by(in_ci().unwrap());
    let tools = &world.fakes.tools;
    tools.credential_given_by("shown", in_ci().unwrap(), "RUN_TOKEN");
    let declared = installation(Some("site"), "live", "cloudflare", json!({}), in_ci());
    let told = ["shown", "tracker"].map(|name| ToolTold {
        integration: IntegrationName::new(name),
        adapter: TargetProfile::new(name),
        credential: CredentialName::of("TRACKER").ok(),
        definition: None,
        settings: Default::default(),
        pass_env: Vec::new(),
        installations: vec![InstallationId::of(&declared.channel, &declared.name)],
    });
    let seams = world.fakes.seams();
    let names = |name: &str| vec![CredentialName::of(name).unwrap()];
    let run = given(&seams, vec![declared.clone()], &told)
        .unwrap()
        .remove(0);
    assert_eq!(run.credentials, names("TRACKER"));
    assert_eq!(run.job_token, names("RUN_TOKEN"));
    assert_eq!(run.tools_token, names("RUN_TOKEN"));
    let calls = target.calls();
    let settings: Vec<&Value> = calls
        .iter()
        .filter(|c| c.op == TargetOp::SettingsHanded)
        .map(|c| &c.given)
        .collect();
    assert_eq!(settings, [&json!({ "written": {}, "runs": in_ci() })]);

    tools.knows_no("shown", "nothing defines shown");
    let not = given(&seams, vec![declared], &told).unwrap_err();
    assert!(not.to_string().contains("nothing defines shown"), "{not}");
}

// Requirement: The core hands a target the settings that the target gives

#[test]
fn actions_ask_the_settings_before_anything_else_and_tell_their_refusal() {
    let world = cache_darwin();
    let target = &world.fakes.targets[&TargetProfile::new(NIX_CACHE)];
    let ops = || -> Vec<TargetOp> { target.calls().iter().map(|c| c.op).collect() };
    asked(&world).unwrap();
    let whole = [
        TargetOp::SettingsHanded,
        TargetOp::Credentials,
        TargetOp::RunGivesCredentials,
    ];
    assert_eq!(ops(), whole);

    let words = "the target gives no settings";
    let fault = Fault::Refused(words.into());
    target.fault(TargetOp::SettingsHanded, fault, Times::Once);
    let told = SeamError::refused(&target.source(), Why::Said, Some(words.into()));
    assert_eq!(asked(&world), Err(told));
    assert_eq!(ops()[whole.len()..], [TargetOp::SettingsHanded]);
}

// Requirement: Two installations applied in CI of one name are refused

#[test]
fn actions_two_installations_of_one_name() {
    for (component, name) in [("a-b", "c"), ("A-b", "C")] {
        let mut world = World::new();
        let target = naming(&mut world, "cloudflare", name, &["CF_PRODUCTION"]);
        for (component, name) in [("a", "b-c"), (component, name)] {
            installed(
                &world,
                installation(Some(component), name, "cloudflare", json!({}), in_ci()),
            );
        }
        let said = refused_said(asked(&world));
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
fn actions_one_name_in_two_components() {
    let mut world = World::new();
    naming(&mut world, "cloudflare", "live", &["CF_PRODUCTION"]);
    for component in ["site", "api"] {
        installed(
            &world,
            installation(Some(component), "live", "cloudflare", json!({}), in_ci()),
        );
    }
    assert_eq!(asked(&world).unwrap().len(), 2);
}

// Requirement: Init actions writes nothing where an answer it needs is
// missing

#[test]
fn actions_a_target_profile_not_bound() {
    let world = World::new();
    installed(
        &world,
        installation(Some("flake"), "cache-darwin", "nowhere", json!({}), in_ci()),
    );
    match asked(&world) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source.seam, Seam::Target);
            assert_eq!(a.what, "target profile nowhere");
        }
        other => panic!("answered {other:?}, not absent"),
    }
}
