//! The workflow `timber init actions` writes, made by the core over the
//! fakes from the policy that a test sets for the checkout: its triggers from
//! the channel patterns, its dispatch, its job and its one step; and,
//! beside it, each installation applied in CI with the credentials its
//! target names, which its own store holds
//! (every-merge-and-each-deploy-runs-one-timber-workflow,
//! timber-gets-each-credential-through-secretspec).

use serde_json::{json, Value};
use timber_core::{
    actions, written_from, ActionsAsk, ActionsWorkflow, Targets, WorkflowInstallation,
};
use timber_fakes::{FakeTarget, Fault, PolicyOp, Times};
use timber_seams::{
    ActionCommit, AgentRules, AppliedBy, BranchPattern, ChannelId, ChannelName, ChannelPattern,
    ComponentName, CredentialName, DeclaredInstallation, InstallationId, InstallationName,
    IntegrationName, Seam, SeamError, SeamResult, Secrets, TargetProfile, TargetTable, ToolTold,
    Why,
};

use crate::world::World;

/// The Nix cache target's profile, as an installation's table names it.
const NIX_CACHE: &str = "nix_cache";

/// The job's line that gives the address of the dispatch's installation's
/// place, the job's one variable where the policy names no sign-in and no
/// GitHub release.
const ADDRESS: [&str; 1] = ["      SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }}"];

/// The job's variables in `text`.
fn variables(text: &str) -> Vec<&str> {
    under(text, "    env:", "      ")
}

/// The description of each snapshot of the whole text: the version whose
/// group the text holds.
const GROUP: &str = "The job's group is that of \
    every-merge-and-each-deploy-runs-one-timber-workflow@7f26827cd36a, proposed, \
    which ends it with the component. It departs from the accepted @cd1675e7209f \
    until the person accepts @7f26827cd36a.";

fn ask(world: &World) -> ActionsAsk {
    ActionsAsk {
        branch: world.main.clone(),
    }
}

fn asked(world: &World) -> SeamResult<ActionsWorkflow> {
    actions(&world.fakes.seams(), &ask(world))
}

/// The workflow's text, the answer being one.
fn text(world: &World) -> String {
    asked(world).expect("the workflow").text
}

/// Whether `text` holds `line` as one of its lines.
fn holds_line(text: &str, line: &str) -> bool {
    text.lines().any(|l| l == line)
}

/// The lines under `heading`, the first line equal to it, as long as each
/// is indented by `indent` or more.
fn under<'t>(text: &'t str, heading: &str, indent: &str) -> Vec<&'t str> {
    text.lines()
        .skip_while(|l| *l != heading)
        .skip(1)
        .take_while(|l| l.starts_with(indent))
        .collect()
}

fn pattern(component: Option<&str>, name: &str, branches: &str) -> ChannelPattern {
    ChannelPattern {
        component: component.map(ComponentName::new),
        name: name.into(),
        branches: BranchPattern::new(branches),
    }
}

/// `pattern` declared in `world`'s checkout, beside what it declares.
fn patterned(world: &World, pattern: ChannelPattern) {
    world
        .fakes
        .policy
        .in_checkout(|checkout| checkout.patterns.push(pattern));
}

/// `installation` declared in `world`'s checkout, beside what it declares.
fn installed(world: &World, installation: DeclaredInstallation) {
    world
        .fakes
        .policy
        .in_checkout(|checkout| checkout.installations.push(installation));
}

/// The apply of an installation that `github-actions` runs.
fn in_ci() -> Option<AppliedBy> {
    Some(AppliedBy::Ci("github-actions".into()))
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

/// `flake`'s `cache-darwin`, run by `github-actions`, whose Nix cache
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

/// The installation `name` of `component`, run by `github-actions`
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
fn refused_said(answer: SeamResult<ActionsWorkflow>) -> String {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source.seam, Seam::Policy);
            assert_eq!(r.why, Why::Said);
            r.said.expect("the words")
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

// Requirement: The workflow is one job of one step, timber's action

#[test]
fn actions_a_policy_of_no_installation_and_no_pattern() {
    let world = World::new();
    let workflow = asked(&world).unwrap();
    assert_eq!(workflow.branch, world.main);
    assert!(workflow.branches.is_empty());
    assert!(workflow.installations.is_empty());
    assert_eq!(workflow.action, None);
    let text = &workflow.text;
    for line in [
        "name: timber",
        "permissions: {}",
        "  timber:",
        "      - uses: boomdrivedev/timber-action@v1",
        "          drive: ${{ vars.TIMBER_DRIVE }}",
    ] {
        assert!(holds_line(text, line), "{line} is not in\n{text}");
    }
    assert_eq!(
        under(text, "    permissions:", "      "),
        [
            "      contents: write",
            "      deployments: write",
            "      id-token: write",
            "      packages: write",
        ]
    );
    assert_eq!(variables(text), ADDRESS);
    assert!(!text.contains("registry"), "{text}");
    assert!(!text.contains("credentials:"), "{text}");
    insta::with_settings!({description => GROUP}, {
        insta::assert_snapshot!(text);
    });
}

#[test]
fn actions_no_step_but_timbers_action() {
    let text = text(&cache_darwin());
    let steps: Vec<&str> = text
        .lines()
        .skip_while(|l| *l != "    steps:")
        .skip(1)
        .collect();
    assert_eq!(
        steps,
        [
            "      - uses: boomdrivedev/timber-action@v1",
            "        with:",
            "          drive: ${{ vars.TIMBER_DRIVE }}",
        ],
        "{text}"
    );
    assert!(!text.contains("# timber:"), "{text}");
}

// Requirement: The workflow says that it is written from the policy
// beside it

#[test]
fn actions_the_headers_first_line() {
    let text = text(&cache_darwin());
    assert_eq!(
        text.lines().next(),
        Some("# Written by `timber init actions` from the policy beside it:")
    );
    assert!(!text.contains("landed head"), "{text}");
}

/// The branch's head is a commit that it has not landed, and the workflow
/// is made all the same: the landing is asked nothing, and the policy is
/// asked for the workflow's policy alone, at no revision
/// (the-policy-is-read-from-a-landed-revision).
#[test]
fn actions_the_landing_is_asked_nothing() {
    let world = World::new();
    world.repo.touch("feat: lib grows again", &["crates/lib"]);
    let landing = world.fakes.landing.calls().len();
    let policy = world.fakes.policy.calls().len();
    asked(&world).expect("the workflow of a head not landed");
    assert_eq!(world.fakes.landing.calls().len(), landing);
    let asked: Vec<PolicyOp> = world.fakes.policy.calls()[policy..]
        .iter()
        .map(|call| call.op)
        .collect();
    assert_eq!(asked, [PolicyOp::Workflow]);
}

// Requirement: The step names the action's commit the policy names while
// timber's release is stuck

/// The commit of timber's action that names timber's fix build
/// `timber-2cbefac`.
const FIX_BUILD: &str = "ac1f56638787cfcb935fb41984584ae95ca201f5";

#[test]
fn actions_a_fix_builds_commit() {
    let world = World::new();
    world
        .fakes
        .policy
        .in_checkout(|checkout| checkout.action = Some(ActionCommit::new(FIX_BUILD)));
    let workflow = asked(&world).unwrap();
    assert_eq!(workflow.action, Some(ActionCommit::new(FIX_BUILD)));
    let text = &workflow.text;
    let steps: Vec<&str> = text
        .lines()
        .skip_while(|l| *l != "    steps:")
        .skip(1)
        .collect();
    assert_eq!(
        steps,
        [
            format!("      - uses: boomdrivedev/timber-action@{FIX_BUILD}").as_str(),
            "        with:",
            "          drive: ${{ vars.TIMBER_DRIVE }}",
        ],
        "{text}"
    );
    assert!(!text.contains("timber-action@v1"), "{text}");
    assert!(
        holds_line(
            text,
            "# commit the policy's [workflow] action names, by its full hash, in"
        ),
        "{text}"
    );
    insta::with_settings!({description => GROUP}, {
        insta::assert_snapshot!(text);
    });
}

#[test]
fn actions_the_commit_removed_after_the_next_version() {
    let world = World::new();
    world
        .fakes
        .policy
        .in_checkout(|checkout| checkout.action = Some(ActionCommit::new(FIX_BUILD)));
    let pinned = text(&world);
    let released = text(&World::new());
    assert!(
        holds_line(&released, "      - uses: boomdrivedev/timber-action@v1"),
        "{released}"
    );
    assert!(!released.contains("stuck"), "{released}");
    assert!(!released.contains("[workflow]"), "{released}");
    assert_ne!(pinned, released);
    assert_eq!(pinned, text(&world), "the same policy wrote other bytes");
}

// Requirement: The workflow runs on a push of the governed branch and of
// each branch a channel pattern names

#[test]
fn actions_two_patterns_one_branch_named_twice() {
    let world = World::new();
    patterned(&world, pattern(Some("site"), "alpha/*", "bolt/*"));
    patterned(&world, pattern(Some("api"), "alpha/*", "bolt/*"));
    patterned(&world, pattern(Some("api"), "lts/*", "release/*"));
    let workflow = asked(&world).unwrap();
    assert_eq!(
        workflow.branches,
        [
            BranchPattern::new("bolt/*"),
            BranchPattern::new("release/*")
        ]
    );
    assert!(
        holds_line(
            &workflow.text,
            "    branches: [main, 'bolt/**', 'release/**']"
        ),
        "{}",
        workflow.text
    );
}

// Requirement: The workflow runs on the deletion of a branch a channel
// pattern names

#[test]
fn actions_a_patterns_branches_deleted() {
    let world = World::new();
    patterned(&world, pattern(Some("flake"), "alpha/*", "bolt/*"));
    let text = text(&world);
    assert!(holds_line(&text, "  delete:"), "{text}");
    assert!(
        holds_line(
            &text,
            "    if: github.event_name != 'delete' || (github.event.ref_type == 'branch' && (startsWith(github.event.ref, 'bolt/')))"
        ),
        "{text}"
    );
}

#[test]
fn actions_no_pattern_no_deletion() {
    let world = World::new();
    let text = text(&world);
    assert!(holds_line(&text, "    branches: [main]"), "{text}");
    assert!(!text.contains("delete:"), "{text}");
    assert!(!text.lines().any(|l| l.starts_with("    if:")), "{text}");
}

// Requirement: The workflow runs on the cloud's dispatch with its six
// inputs

#[test]
fn actions_the_dispatchs_inputs() {
    let text = text(&World::new());
    assert_eq!(
        under(&text, "    inputs:", "      "),
        [
            "      drive: {required: true}",
            "      component: {}",
            "      environment: {}", // boom: allow environment
            "      channel: {}",
            "      after: {}",
            "      machine: {}",
        ]
    );
}

// Requirement: The job runs on the machine the dispatch names

#[test]
fn actions_the_jobs_runner() {
    let text = text(&World::new());
    assert!(
        holds_line(
            &text,
            "    runs-on: ${{ inputs.machine || 'ubuntu-latest' }}"
        ),
        "{text}"
    );
}

// Requirement: The job reads the dispatch's installation's secrets and
// records no deployment

#[test]
fn actions_the_jobs_secrets_set() {
    let text = text(&World::new());
    assert_eq!(
        under(&text, "    environment:", "      "), // boom: allow environment
        [
            "      name: ${{ inputs.environment && format('{0}-{1}', inputs.component || 'repository', inputs.environment) || '' }}", // boom: allow environment
            "      deployment: false",
        ],
        "{text}"
    );
}

// Requirement: The job is handed the address kept for its installation

#[test]
fn actions_the_jobs_variable() {
    let text = text(&World::new());
    assert_eq!(variables(&text)[0], ADDRESS[0], "{text}");
}

// Requirement: Each branch publishes and each installation applies one
// run at a time

#[test]
fn actions_the_jobs_concurrency() {
    let text = text(&World::new());
    assert_eq!(
        under(&text, "    concurrency:", "      "),
        [
            "      group: timber-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }}-${{ inputs.component }}", // boom: allow environment
            "      cancel-in-progress: false",
        ]
    );
}

// Requirement: The job is handed each sign-in that the policy names

/// `world`'s policy names a store opened by `sign_in`.
fn opened_by(world: &World, sign_in: &[&str]) {
    let sign_in = sign_in.iter().map(ToString::to_string).collect();
    let secrets = Secrets::new("vault://kv/{installation}", sign_in).unwrap();
    world
        .fakes
        .policy
        .in_checkout(|checkout| checkout.secrets = Some(secrets));
}

#[test]
fn actions_two_sign_ins_in_the_policys_order() {
    let world = cache_darwin();
    opened_by(&world, &["role_id", "secret_id"]);
    let text = text(&world);
    assert_eq!(
        variables(&text),
        [
            ADDRESS[0],
            "      TIMBER_SIGN_IN_ROLE_ID: ${{ secrets.TIMBER_SIGN_IN_ROLE_ID }}",
            "      TIMBER_SIGN_IN_SECRET_ID: ${{ secrets.TIMBER_SIGN_IN_SECRET_ID }}",
        ]
    );
    assert!(!text.contains("OP_SERVICE_ACCOUNT_TOKEN"), "{text}");
    assert!(!text.contains("vault"), "{text}");
    insta::with_settings!({description => GROUP}, {
        insta::assert_snapshot!(text);
    });

    let world = cache_darwin();
    opened_by(&world, &["secret_id", "role_id"]);
    let other = self::text(&world);
    assert!(
        variables(&other)[1].contains("TIMBER_SIGN_IN_SECRET_ID"),
        "{other}"
    );
}

#[test]
fn actions_an_empty_sign_in_and_no_secrets_name_none() {
    let world = cache_darwin();
    let none = text(&world);
    opened_by(&world, &[]);
    let empty = text(&world);
    for text in [&none, &empty] {
        assert_eq!(variables(text), ADDRESS);
        assert!(!text.contains("TIMBER_SIGN_IN_"), "{text}");
    }
    assert_eq!(none, empty);
}

// Requirement: The job sets each GitHub release's credential to its own
// token

#[test]
fn actions_one_installations_credential() {
    let world = cache_darwin();
    let workflow = asked(&world).unwrap();
    assert_eq!(
        workflow.installations,
        [WorkflowInstallation {
            component: Some(ComponentName::new("flake")),
            name: InstallationName::new("cache-darwin"),
            credentials: vec![CredentialName::of("CACHIX_BOOMDRIVE").unwrap()],
            job_token: vec![],
        }]
    );
    let text = &workflow.text;
    assert_eq!(variables(text), ADDRESS);
    assert!(
        !text.contains("CACHIX_BOOMDRIVE") && !text.contains("cache-darwin"),
        "{text}"
    );
    insta::with_settings!({description => GROUP}, {
        insta::assert_snapshot!(workflow.text);
    });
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
    let workflow = asked(&world).unwrap();
    assert_eq!(world.fakes.adapters.handed().len(), 2);
    assert_eq!(
        workflow.installations,
        [
            WorkflowInstallation {
                component: Some(ComponentName::new("api")),
                name: InstallationName::new("preview"),
                credentials: vec![
                    CredentialName::of("AWS_STAGING").unwrap(),
                    CredentialName::of("CF_PRODUCTION").unwrap(),
                ],
                job_token: vec![],
            },
            WorkflowInstallation {
                component: Some(ComponentName::new("site")),
                name: InstallationName::new("live"),
                credentials: vec![CredentialName::of("CF_PRODUCTION").unwrap()],
                job_token: vec![],
            },
        ]
    );
}

#[test]
fn actions_an_installation_a_host_applies() {
    let mut world = World::new();
    let target = naming(&mut world, "dash0", "deneb", &["DASH0_DASHBOARDS"]);
    installed(
        &world,
        installation(
            Some("dashboards"),
            "deneb",
            "dash0",
            json!({ "credential": "DASH0_DASHBOARDS" }),
            Some(AppliedBy::Kind("timber/apply".into())),
        ),
    );
    let workflow = asked(&world).unwrap();
    assert!(workflow.installations.is_empty());
    assert_eq!(variables(&workflow.text), ADDRESS);
    assert!(
        !workflow.text.contains("DASH0_DASHBOARDS"),
        "{}",
        workflow.text
    );
    assert!(target.calls().is_empty(), "the target was asked");
}

/// The GitHub release target's profile, as an installation's table names
/// it.
const GITHUB_RELEASE: &str = "github_release";

/// `timber`'s `github`, run by `github-actions`, whose GitHub release
/// names `TIMBER_RELEASES`.
fn github_release() -> World {
    let mut world = World::new();
    let settings = json!({ "credential": "TIMBER_RELEASES", "files": [] });
    installed(
        &world,
        installation(Some("timber"), "github", GITHUB_RELEASE, settings, in_ci()),
    );
    naming(&mut world, GITHUB_RELEASE, "github", &["TIMBER_RELEASES"]);
    world
}

#[test]
fn actions_a_github_releases_credential() {
    let world = github_release();
    opened_by(&world, &["access_token"]);
    let workflow = asked(&world).unwrap();
    assert_eq!(
        workflow.installations,
        [WorkflowInstallation {
            component: Some(ComponentName::new("timber")),
            name: InstallationName::new("github"),
            credentials: vec![],
            job_token: vec![CredentialName::of("TIMBER_RELEASES").unwrap()],
        }]
    );
    let text = &workflow.text;
    assert_eq!(
        variables(text),
        [
            ADDRESS[0],
            "      TIMBER_SIGN_IN_ACCESS_TOKEN: ${{ secrets.TIMBER_SIGN_IN_ACCESS_TOKEN }}",
            "      TIMBER_RELEASES: ${{ github.token }}",
        ],
        "{text}"
    );
    assert!(
        holds_line(text, "      contents: write"),
        "the job is granted no contents: write\n{text}"
    );
    assert!(
        holds_line(
            text,
            "# Each credential of a GitHub release is the job's own token, which"
        ),
        "{text}"
    );
    insta::with_settings!({description => GROUP}, {
        insta::assert_snapshot!(text);
    });
}

#[test]
fn actions_a_github_releases_credential_changes_the_file() {
    let released = text(&github_release());
    let cached = text(&cache_darwin());
    assert_eq!(variables(&cached), ADDRESS);
    assert_ne!(released, cached);
    assert_eq!(released, text(&github_release()));
}

// Requirement: A release in a job that names no credential takes the job's
// token by timber's name

/// The job's token by timber's name.
const TOKEN: &str = "TIMBER_GITHUB_TOKEN";

/// `cli`'s and `web`'s `github`, whose GitHub releases hold `cli` and `web`,
/// run by `by`, on a target that reads the credential of its settings.
fn releases(cli: Value, web: Value, by: Option<AppliedBy>) -> World {
    let mut world = World::new();
    for (component, settings) in [("cli", cli), ("web", web)] {
        let declared = installation(
            Some(component),
            "github",
            GITHUB_RELEASE,
            settings,
            by.clone(),
        );
        installed(&world, declared);
    }
    let target = world.fakes.target(&TargetProfile::new(GITHUB_RELEASE));
    target.names_credential_in("credential");
    world
}

/// Each installation of the workflow, with its keys and its job's tokens.
fn named(workflow: &ActionsWorkflow) -> Vec<(String, Vec<String>, Vec<String>)> {
    let names = |of: &[CredentialName]| of.iter().map(ToString::to_string).collect();
    workflow
        .installations
        .iter()
        .map(|i| {
            let component = i.component.as_ref().unwrap();
            let name = format!("{component}/{}", i.name);
            (name, names(&i.credentials), names(&i.job_token))
        })
        .collect()
}

/// One line for each release that names none, and each is named.
#[test]
fn release_token_is_set_once_for_each_release_that_names_none() {
    let world = releases(json!({ "files": [] }), json!({}), in_ci());
    let workflow = asked(&world).unwrap();
    let line = format!("      {TOKEN}: ${{{{ github.token }}}}");
    assert_eq!(variables(&workflow.text), [ADDRESS[0], &line]);
    let github = |component: &str| (format!("{component}/github"), vec![], vec![TOKEN.into()]);
    assert_eq!(named(&workflow), [github("cli"), github("web")]);
}

#[test]
fn release_token_leaves_a_credential_that_the_table_names() {
    let world = releases(
        json!({ "credential": "CLI_RELEASES" }),
        json!({ "credential": "WEB_RELEASES" }),
        in_ci(),
    );
    let workflow = asked(&world).unwrap();
    assert!(!workflow.text.contains(TOKEN), "{}", workflow.text);
    let tokens: Vec<_> = named(&workflow).into_iter().map(|i| i.2).collect();
    assert_eq!(tokens, [["CLI_RELEASES"], ["WEB_RELEASES"]]);
}

/// A release that a kind runs has no job, so no line of the workflow is
/// its.
#[test]
fn release_token_is_none_of_a_release_that_a_kind_runs() {
    let kind = Some(AppliedBy::Kind("timber/apply".into()));
    let world = releases(json!({}), json!({}), kind);
    let workflow = asked(&world).unwrap();
    assert!(workflow.installations.is_empty());
    assert_eq!(variables(&workflow.text), ADDRESS);
}

/// The repository's own `github_release` reads its own settings, so its
/// table is handed as written.
#[test]
fn release_token_leaves_the_repositorys_own_definition() {
    let mut world = World::new();
    let mut declared = installation(Some("cli"), "github", GITHUB_RELEASE, json!({}), in_ci());
    let table = declared.target.as_mut().unwrap();
    table.definition = Some(json!({ "apply": [["tool"]] }));
    installed(&world, declared);
    let target = naming(&mut world, "ours", "github", &[]);
    let name = TargetProfile::new(GITHUB_RELEASE);
    world.fakes.adapters.makes(&name, &target);
    let workflow = asked(&world).unwrap();
    assert_eq!(variables(&workflow.text), ADDRESS);
    let handed = target.calls();
    assert_eq!(handed.len(), 1, "{handed:?}");
    assert_eq!(handed[0].given["installation"]["settings"], json!({}));
}

// Requirement: The job sets each GitHub release's credential to its own
// token

/// `integration`, whose tool is told of `site/production` and
/// `site/staging`, by timber's own code or by `definition`.
fn told(integration: &str, credential: Option<&str>, definition: Option<Value>) -> ToolTold {
    let installation = |name: &str| InstallationId {
        component: Some(ComponentName::new("site")),
        name: InstallationName::new(name),
    };
    ToolTold {
        integration: IntegrationName::new(integration),
        adapter: TargetProfile::new(integration),
        credential: credential.map(|name| CredentialName::of(name).unwrap()),
        definition,
        settings: Default::default(),
        installations: vec![installation("production"), installation("staging")],
    }
}

/// `site/production`, which `github-actions` runs, and `site/staging`, which
/// a kind runs, on a target that names `CF_PRODUCTION`, with `tools` told.
fn deploys(tools: Vec<ToolTold>) -> World {
    let mut world = World::new();
    let kind = Some(AppliedBy::Kind("timber/apply".into()));
    for (name, by) in [("production", in_ci()), ("staging", kind)] {
        let declared = installation(Some("site"), name, "cloudflare", json!({}), by);
        installed(&world, declared);
    }
    naming(&mut world, "cloudflare", "production", &["CF_PRODUCTION"]);
    world
        .fakes
        .policy
        .in_checkout(|checkout| checkout.tools = tools);
    world
}

/// `site/production` with `keys` in its place and `tokens` of the job's.
fn production(keys: &[&str], tokens: &[&str]) -> [(String, Vec<String>, Vec<String>); 1] {
    let names = |of: &[&str]| of.iter().map(ToString::to_string).collect();
    [("site/production".into(), names(keys), names(tokens))]
}

const SHOWS: &str = "# TIMBER_GITHUB_TOKEN is the job's own token, which deployments: write";
const RELEASES: &str = "# Each credential of a GitHub release is the job's own token, which";

#[test]
fn tells_github_with_the_jobs_token_whatever_credential_its_table_names() {
    for credential in [None, Some("DEPLOYS")] {
        let workflow = asked(&deploys(vec![told("github", credential, None)])).unwrap();
        let line = format!("      {TOKEN}: ${{{{ github.token }}}}");
        assert_eq!(variables(&workflow.text), [ADDRESS[0], &line]);
        assert!(!workflow.text.contains("DEPLOYS"), "{}", workflow.text);
        assert_eq!(named(&workflow), production(&["CF_PRODUCTION"], &[TOKEN]));
        assert!(holds_line(&workflow.text, SHOWS), "{}", workflow.text);
        assert!(!holds_line(&workflow.text, RELEASES), "{}", workflow.text);
    }
}

#[test]
fn tells_github_and_releases_with_one_line_and_says_both() {
    let mut world = deploys(vec![told("github", None, None)]);
    let release = installation(Some("cli"), "github", GITHUB_RELEASE, json!({}), in_ci());
    installed(&world, release);
    let target = world.fakes.target(&TargetProfile::new(GITHUB_RELEASE));
    target.names_credential_in("credential");
    let text = text(&world);
    let line = format!("      {TOKEN}: ${{{{ github.token }}}}");
    assert_eq!(variables(&text), [ADDRESS[0], &line]);
    assert!(
        holds_line(&text, SHOWS) && holds_line(&text, RELEASES),
        "{text}"
    );
}

#[test]
fn tells_another_tool_with_a_key_of_the_installations_place() {
    let keyed = json!({
        "program": ["tracker"],
        "credentials": "value",
        "credential": "TRACKER_TOKEN",
    });
    let keyless = json!({ "program": ["announce"] });
    let world = deploys(vec![
        told("announce", None, Some(keyless)),
        told("tracker", Some("TRACKER"), Some(keyed)),
    ]);
    let workflow = asked(&world).unwrap();
    assert_eq!(workflow.text, text(&deploys(vec![])), "the file changed");
    let keys = production(&["CF_PRODUCTION", "TRACKER"], &[]);
    assert_eq!(named(&workflow), keys);
}

/// The repository's own `github` is told by its program with its table's
/// key.
#[test]
fn tells_the_repositorys_own_github_with_its_key() {
    let own = json!({
        "program": ["announce"],
        "credentials": "value",
        "credential": "ANNOUNCE_TOKEN",
    });
    let world = deploys(vec![told("github", Some("DEPLOYS"), Some(own))]);
    let workflow = asked(&world).unwrap();
    assert_eq!(variables(&workflow.text), ADDRESS);
    let keys = production(&["CF_PRODUCTION", "DEPLOYS"], &[]);
    assert_eq!(named(&workflow), keys);
}

/// GitHub told only of what a kind runs has no line in the workflow.
#[test]
fn tells_github_of_a_hosts_deploy_with_no_line() {
    let mut tool = told("github", Some("DEPLOYS"), None);
    tool.installations.remove(0);
    let workflow = asked(&deploys(vec![tool])).unwrap();
    assert_eq!(workflow.text, text(&deploys(vec![])));
    assert_eq!(named(&workflow), production(&["CF_PRODUCTION"], &[]));
}

/// A release into Jira names its own key and an installation that Jira is
/// told of has Jira's beside its target's, each of the installation's place:
/// the job's own token serves neither, so the workflow has no line for it.
#[test]
fn tells_jira_with_a_key_of_each_place_and_no_token_of_the_job() {
    let mut world = deploys(vec![told("jira", Some("JIRA_DEPLOYS"), None)]);
    let release = installation(Some("cli"), "jira", "jira_version", json!({}), in_ci());
    installed(&world, release);
    naming(&mut world, "jira_version", "jira", &["JIRA_VERSIONS"]);
    let workflow = asked(&world).unwrap();
    assert_eq!(variables(&workflow.text), ADDRESS);
    let of = |name: &str, keys: &[&str]| {
        let keys: Vec<String> = keys.iter().map(ToString::to_string).collect();
        (name.to_string(), keys, vec![])
    };
    assert_eq!(
        named(&workflow),
        [
            of("cli/jira", &["JIRA_VERSIONS"]),
            of("site/production", &["CF_PRODUCTION", "JIRA_DEPLOYS"]),
        ]
    );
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
        ] {
            assert!(said.contains(named), "{said} does not name {named}");
        }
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
    assert_eq!(asked(&world).unwrap().installations.len(), 2);
}

// Requirement: The same policy writes the same file

#[test]
fn actions_two_heads_of_one_policy() {
    let first = cache_darwin();
    let second = cache_darwin();
    let later = second.next("feat: lib grows again");
    assert_ne!(first.head, later);
    let (first_text, second_text) = (text(&first), text(&second));
    assert_eq!(first_text, second_text);
    for head in [&first.head, &later] {
        assert!(!first_text.contains(head.as_str()), "{first_text}");
    }
}

#[test]
fn actions_credentials_leave_the_file_as_it_is() {
    let named = cache_darwin();
    patterned(&named, pattern(Some("flake"), "alpha/*", "bolt/*"));
    let none = World::new();
    patterned(&none, pattern(Some("flake"), "alpha/*", "bolt/*"));
    let (named, none) = (asked(&named).unwrap(), asked(&none).unwrap());
    assert_eq!(named.installations.len(), 1);
    assert!(none.installations.is_empty());
    assert_eq!(named.text, none.text);
}

// Requirement: Init actions writes nothing where an answer it needs is
// missing

/// A policy that cannot be read is the answer, in its own words, and no
/// target is asked.
#[test]
fn actions_a_policy_that_cannot_be_read() {
    let mut world = World::new();
    let target = naming(&mut world, NIX_CACHE, "cache-darwin", &["CACHIX_BOOMDRIVE"]);
    installed(
        &world,
        installation(Some("flake"), "cache-darwin", NIX_CACHE, json!({}), in_ci()),
    );
    world.fakes.policy.fault(
        PolicyOp::Workflow,
        Fault::Unreadable("not well formed".into()),
        Times::Once,
    );
    match asked(&world) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Policy);
            assert_eq!(u.said.as_deref(), Some("not well formed"));
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
    assert!(target.calls().is_empty(), "the target was asked");
}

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

// Requirement: timber.yml is the workflow that timber init actions writes

/// The function that a check of a checkout calls gives, of the parts that
/// the policy seam answers, what the command's answer holds, byte for byte:
/// a pattern, a commit of timber's action, a sign-in of `[secrets]`, a
/// release's job token and a target's credentials each among them.
#[test]
fn written_from_the_policys_parts_is_what_actions_writes() {
    let commit = ActionCommit::new("80a7b3ab2dbf9746b7fea6bd0ac36c1e24b8348b");
    let mut world = cache_darwin();
    let release = installation(
        Some("flake"),
        "github",
        "github_release",
        json!({}),
        in_ci(),
    );
    installed(&world, release);
    naming(&mut world, "github_release", "github", &["FLAKE_RELEASES"]);
    patterned(&world, pattern(Some("flake"), "alpha/*", "bolt/*"));
    world
        .fakes
        .policy
        .in_checkout(|checkout| checkout.action = Some(commit.clone()));
    opened_by(&world, &["access_token"]);

    let answered = asked(&world).unwrap();
    let seams = world.fakes.seams();
    let policy = seams.policy.workflow().unwrap();
    let written = written_from(
        &world.main,
        policy.patterns,
        policy.installations,
        &policy.tools,
        Targets::bound_in(&seams),
        Some(&commit),
        policy.secrets.as_ref(),
    )
    .unwrap();
    for held in [
        "'bolt/**'",
        commit.as_str(),
        "FLAKE_RELEASES: ${{ github.token }}",
        "TIMBER_SIGN_IN_ACCESS_TOKEN: ${{ secrets.TIMBER_SIGN_IN_ACCESS_TOKEN }}",
    ] {
        assert!(written.text.contains(held), "{}", written.text);
    }
    assert_eq!(written.text, answered.text);
    assert_eq!(written.branches, answered.branches);
    assert_eq!(written.installations, answered.installations);
}
