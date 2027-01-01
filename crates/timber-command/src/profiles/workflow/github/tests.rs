//! The workflow made over the fakes from the policy that a test sets for
//! the checkout: its triggers from the channel patterns, its dispatch, its
//! job and its one step
//! (every-merge-and-each-deploy-runs-one-timber-workflow).

use serde_json::{json, Value};
use timber_fakes::{FakeTarget, Fakes, Fault, PolicyOp, TargetOp, Times};
use timber_seams::{
    AgentRules, ChannelId, ChannelName, ChannelPattern, ComponentName, DeclaredInstallation,
    InstallationId, InstallationName, IntegrationName, Revision, Seam, SeamError, TargetProfile,
    TargetTable, ToolTold,
};

use super::*;
use crate::bindings::tools_over_nothing;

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

fn main() -> Branch {
    Branch::new("main")
}

fn asked(fakes: &Fakes) -> SeamResult<WrittenWorkflow> {
    let mut seams = fakes.seams();
    seams.tools = Box::new(tools_over_nothing());
    workflow(&seams, &main())
}

/// The workflow's text, the answer being one.
fn text(fakes: &Fakes) -> String {
    asked(fakes).expect("the workflow").text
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

/// `pattern` declared in `fakes`'s checkout, beside what it declares.
fn patterned(fakes: &Fakes, pattern: ChannelPattern) {
    fakes
        .policy
        .in_checkout(|checkout| checkout.patterns.push(pattern));
}

/// `installation` declared in `fakes`'s checkout, beside what it declares.
fn installed(fakes: &Fakes, installation: DeclaredInstallation) {
    fakes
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
fn naming(fakes: &mut Fakes, profile: &str, name: &str, names: &[&str]) -> FakeTarget {
    let target = fakes.target(&TargetProfile::new(profile));
    target.credentials(&InstallationName::new(name), names.iter().copied());
    target
}

/// `flake`'s `cache-darwin`, run by `github-actions`, whose Nix cache
/// table names `CACHIX_BOOMDRIVE` in its `credentials`.
fn cache_darwin() -> Fakes {
    let mut fakes = Fakes::new();
    let settings = json!({
        "cachix": "boomdrive",
        "build": "packages",
        "list": "set-aarch64-darwin",
        "credentials": { "CACHIX_AUTH_TOKEN": "CACHIX_BOOMDRIVE" },
    });
    installed(
        &fakes,
        installation(Some("flake"), "cache-darwin", NIX_CACHE, settings, in_ci()),
    );
    naming(&mut fakes, NIX_CACHE, "cache-darwin", &["CACHIX_BOOMDRIVE"]);
    fakes
}

// Requirement: The workflow is one job of one step, timber's action

#[test]
fn actions_a_policy_of_no_installation_and_no_pattern() {
    let fakes = Fakes::new();
    let workflow = asked(&fakes).unwrap();
    assert!(workflow.branches.is_empty());
    assert!(workflow.installations.is_empty());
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

/// The workflow is made of a head that the landing is never asked about, and
/// the policy is asked once, for the workflow's policy alone, at no
/// revision (the-policy-is-read-from-a-landed-revision).
#[test]
fn actions_the_landing_is_asked_nothing() {
    let fakes = Fakes::new();
    asked(&fakes).expect("the workflow of a head not landed");
    assert!(fakes.landing.calls().is_empty(), "the landing was asked");
    let asked: Vec<PolicyOp> = fakes.policy.calls().iter().map(|call| call.op).collect();
    assert_eq!(asked, [PolicyOp::Workflow]);
}

// Requirement: The step names the action's commit the policy names while
// timber's release is stuck

/// The commit of timber's action that names timber's fix build
/// `timber-2cbefac`.
const FIX_BUILD: &str = "ac1f56638787cfcb935fb41984584ae95ca201f5";

#[test]
fn actions_a_fix_builds_commit() {
    let fakes = Fakes::new();
    fakes
        .policy
        .in_checkout(|checkout| checkout.action = Some(ActionCommit::new(FIX_BUILD)));
    let workflow = asked(&fakes).unwrap();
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
    let fakes = Fakes::new();
    fakes
        .policy
        .in_checkout(|checkout| checkout.action = Some(ActionCommit::new(FIX_BUILD)));
    let pinned = text(&fakes);
    let released = text(&Fakes::new());
    assert!(
        holds_line(&released, "      - uses: boomdrivedev/timber-action@v1"),
        "{released}"
    );
    assert!(!released.contains("stuck"), "{released}");
    assert!(!released.contains("[workflow]"), "{released}");
    assert_ne!(pinned, released);
    assert_eq!(pinned, text(&fakes), "the same policy wrote other bytes");
}

// Requirement: The workflow runs on a push of the governed branch and of
// each branch a channel pattern names

#[test]
fn actions_two_patterns_one_branch_named_twice() {
    let fakes = Fakes::new();
    patterned(&fakes, pattern(Some("site"), "alpha/*", "bolt/*"));
    patterned(&fakes, pattern(Some("api"), "alpha/*", "bolt/*"));
    patterned(&fakes, pattern(Some("api"), "lts/*", "bolt/api/*"));
    let workflow = asked(&fakes).unwrap();
    assert_eq!(
        workflow.branches,
        [
            BranchPattern::new("bolt/*"),
            BranchPattern::new("bolt/api/*")
        ]
    );
    assert!(
        holds_line(
            &workflow.text,
            "    branches: [main, 'bolt/**', 'bolt/api/**']"
        ),
        "{}",
        workflow.text
    );
}

#[test]
fn actions_a_pattern_of_branches_that_are_no_bolts_starts_nothing() {
    let fakes = Fakes::new();
    patterned(&fakes, pattern(None, "lts/*", "release/*"));
    assert_eq!(text(&fakes), text(&Fakes::new()));
}

// Requirement: The workflow runs on the deletion of a branch a channel
// pattern names

#[test]
fn actions_a_patterns_branches_deleted() {
    let fakes = Fakes::new();
    patterned(&fakes, pattern(Some("flake"), "alpha/*", "bolt/*"));
    let text = text(&fakes);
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
    let fakes = Fakes::new();
    let text = text(&fakes);
    assert!(holds_line(&text, "    branches: [main]"), "{text}");
    assert!(!text.contains("delete:"), "{text}");
    assert!(!text.lines().any(|l| l.starts_with("    if:")), "{text}");
}

// Requirement: The workflow runs on the cloud's dispatch with its
// inputs

#[test]
fn actions_the_dispatchs_inputs() {
    let text = text(&Fakes::new());
    assert_eq!(
        under(&text, "    inputs:", "      "),
        [
            "      drive: {required: true}",
            "      component: {}",
            "      environment: {}", // boom: allow environment
            "      channel: {}",
            "      after: {}",
            "      machine: {}",
            "      start: {}",
        ]
    );
}

// Requirement: The job ends within an hour

#[test]
fn the_workflow_takes_the_dispatchs_start() {
    let text = text(&Fakes::new());
    let inputs = under(&text, "    inputs:", "      ");
    assert_eq!(inputs.last(), Some(&"      start: {}"), "{text}");
    assert!(holds_line(&text, "    timeout-minutes: 60"), "{text}");
}

// Requirement: The job runs on the machine the dispatch names

#[test]
fn actions_the_jobs_runner() {
    let text = text(&Fakes::new());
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
    let text = text(&Fakes::new());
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
    let text = text(&Fakes::new());
    assert_eq!(variables(&text)[0], ADDRESS[0], "{text}");
}

// Requirement: Each branch publishes and each installation applies one
// run at a time

#[test]
fn actions_the_jobs_concurrency() {
    let text = text(&Fakes::new());
    assert_eq!(
        under(&text, "    concurrency:", "      "),
        [
            "      group: timber-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }}-${{ inputs.component }}", // boom: allow environment
            "      cancel-in-progress: false",
        ]
    );
}

// Requirement: The job is handed each sign-in that the policy names

/// `fakes`'s policy names a store opened by `sign_in`.
fn opened_by(fakes: &Fakes, sign_in: &[&str]) {
    let sign_in = sign_in.iter().map(ToString::to_string).collect();
    let secrets = Secrets::new("vault://kv/{installation}", sign_in).unwrap();
    fakes
        .policy
        .in_checkout(|checkout| checkout.secrets = Some(secrets));
}

#[test]
fn actions_two_sign_ins_in_the_policys_order() {
    let fakes = cache_darwin();
    opened_by(&fakes, &["role_id", "secret_id"]);
    let text = text(&fakes);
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

    let fakes = cache_darwin();
    opened_by(&fakes, &["secret_id", "role_id"]);
    let other = self::text(&fakes);
    assert!(
        variables(&other)[1].contains("TIMBER_SIGN_IN_SECRET_ID"),
        "{other}"
    );
}

#[test]
fn actions_an_empty_sign_in_and_no_secrets_name_none() {
    let fakes = cache_darwin();
    let none = text(&fakes);
    opened_by(&fakes, &[]);
    let empty = text(&fakes);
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
    let fakes = cache_darwin();
    let workflow = asked(&fakes).unwrap();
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
fn actions_an_installation_a_host_applies() {
    let mut fakes = Fakes::new();
    naming(&mut fakes, "dash0", "deneb", &["DASH0_DASHBOARDS"]);
    installed(
        &fakes,
        installation(
            Some("dashboards"),
            "deneb",
            "dash0",
            json!({ "credential": "DASH0_DASHBOARDS" }),
            Some(AppliedBy::Kind("timber/apply".into())),
        ),
    );
    let workflow = asked(&fakes).unwrap();
    assert!(workflow.installations.is_empty());
    assert_eq!(workflow.text, text(&Fakes::new()));
}

/// The GitHub release target's profile, as an installation's table names
/// it.
const GITHUB_RELEASE: &str = "github_release";

/// The target bound for a GitHub release, whose installation `name` names
/// the credentials `names`, which `github-actions` gives.
fn releasing(fakes: &mut Fakes, name: &str, names: &[&str]) {
    let target = naming(fakes, GITHUB_RELEASE, name, names);
    target.credentials_given_by(AppliedBy::Ci("github-actions".into()));
}

/// `timber`'s `github`, run by `github-actions`, whose GitHub release
/// names `TIMBER_RELEASES`.
fn github_release() -> Fakes {
    let mut fakes = Fakes::new();
    let settings = json!({ "credential": "TIMBER_RELEASES", "files": [] });
    installed(
        &fakes,
        installation(Some("timber"), "github", GITHUB_RELEASE, settings, in_ci()),
    );
    releasing(&mut fakes, "github", &["TIMBER_RELEASES"]);
    fakes
}

#[test]
fn actions_a_github_releases_credential() {
    let fakes = github_release();
    opened_by(&fakes, &["access_token"]);
    let workflow = asked(&fakes).unwrap();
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

/// `target` as timber's own `github_release` is: it reads its credential in
/// its table, where it fills in the job's token for a job's.
fn filling(target: &FakeTarget) {
    let job = in_ci().unwrap();
    target.names_credential_in("credential");
    target.fills(job.clone(), "credential", TOKEN);
    target.credentials_given_by(job);
}

/// `cli`'s and `web`'s `github`, whose GitHub releases hold `cli` and `web`,
/// run by `by`, on a target that reads the credential of its settings.
fn releases(cli: Value, web: Value, by: Option<AppliedBy>) -> Fakes {
    let mut fakes = Fakes::new();
    for (component, settings) in [("cli", cli), ("web", web)] {
        let declared = installation(
            Some(component),
            "github",
            GITHUB_RELEASE,
            settings,
            by.clone(),
        );
        installed(&fakes, declared);
    }
    let target = fakes.target(&TargetProfile::new(GITHUB_RELEASE));
    filling(&target);
    fakes
}

/// Each installation of the workflow, with its keys and its job's tokens.
fn named(workflow: &WrittenWorkflow) -> Vec<(String, Vec<String>, Vec<String>)> {
    let names = |of: &[CredentialName]| of.iter().map(ToString::to_string).collect();
    workflow
        .installations
        .iter()
        .map(|i| {
            let component = i.component.as_ref().unwrap();
            let name = format!("{component}/{}", i.name);
            let token = [i.job_token.clone(), i.tools_token.clone()].concat();
            (name, names(&i.credentials), names(&token))
        })
        .collect()
}

/// One line for each release that names none, and each is named.
#[test]
fn release_token_is_set_once_for_each_release_that_names_none() {
    let fakes = releases(json!({ "files": [] }), json!({}), in_ci());
    let workflow = asked(&fakes).unwrap();
    let line = format!("      {TOKEN}: ${{{{ github.token }}}}");
    assert_eq!(variables(&workflow.text), [ADDRESS[0], &line]);
    let github = |component: &str| (format!("{component}/github"), vec![], vec![TOKEN.into()]);
    assert_eq!(named(&workflow), [github("cli"), github("web")]);
}

#[test]
fn release_token_leaves_a_credential_that_the_table_names() {
    let fakes = releases(
        json!({ "credential": "CLI_RELEASES" }),
        json!({ "credential": "WEB_RELEASES" }),
        in_ci(),
    );
    let workflow = asked(&fakes).unwrap();
    assert!(!workflow.text.contains(TOKEN), "{}", workflow.text);
    let tokens: Vec<_> = named(&workflow).into_iter().map(|i| i.2).collect();
    assert_eq!(tokens, [["CLI_RELEASES"], ["WEB_RELEASES"]]);
}

/// A release that a kind runs has no job, so no line of the workflow is
/// its.
#[test]
fn release_token_is_none_of_a_release_that_a_kind_runs() {
    let kind = Some(AppliedBy::Kind("timber/apply".into()));
    let fakes = releases(json!({}), json!({}), kind);
    let workflow = asked(&fakes).unwrap();
    assert!(workflow.installations.is_empty());
    assert_eq!(variables(&workflow.text), ADDRESS);
}

/// The repository's own `github_release` reads its own settings, so its
/// table is handed as written.
#[test]
fn release_token_leaves_the_repositorys_own_definition() {
    let mut fakes = Fakes::new();
    let mut declared = installation(Some("cli"), "github", GITHUB_RELEASE, json!({}), in_ci());
    let table = declared.target.as_mut().unwrap();
    table.definition = Some(json!({ "apply": [["tool"]] }));
    installed(&fakes, declared);
    let target = naming(&mut fakes, "ours", "github", &[]);
    let name = TargetProfile::new(GITHUB_RELEASE);
    fakes.adapters.makes(&name, &target);
    let workflow = asked(&fakes).unwrap();
    assert_eq!(variables(&workflow.text), ADDRESS);
    let mut handed = target.calls();
    handed.retain(|c| c.op == TargetOp::Credentials);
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
        pass_env: Vec::new(),
        installations: vec![installation("production"), installation("staging")],
    }
}

/// `site/production`, which `github-actions` runs, and `site/staging`, which
/// a kind runs, on a target that names `CF_PRODUCTION`, with `tools` told.
fn deploys(tools: Vec<ToolTold>) -> Fakes {
    let mut fakes = Fakes::new();
    let kind = Some(AppliedBy::Kind("timber/apply".into()));
    for (name, by) in [("production", in_ci()), ("staging", kind)] {
        let declared = installation(Some("site"), name, "cloudflare", json!({}), by);
        installed(&fakes, declared);
    }
    naming(&mut fakes, "cloudflare", "production", &["CF_PRODUCTION"]);
    fakes.policy.in_checkout(|checkout| checkout.tools = tools);
    fakes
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
    let mut fakes = deploys(vec![told("github", None, None)]);
    let release = installation(Some("cli"), "github", GITHUB_RELEASE, json!({}), in_ci());
    installed(&fakes, release);
    let target = fakes.target(&TargetProfile::new(GITHUB_RELEASE));
    filling(&target);
    let text = text(&fakes);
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
    let fakes = deploys(vec![
        told("announce", None, Some(keyless)),
        told("tracker", Some("TRACKER"), Some(keyed)),
    ]);
    let workflow = asked(&fakes).unwrap();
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
    let fakes = deploys(vec![told("github", Some("DEPLOYS"), Some(own))]);
    let workflow = asked(&fakes).unwrap();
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
    let mut fakes = deploys(vec![told("jira", Some("JIRA_DEPLOYS"), None)]);
    let release = installation(Some("cli"), "jira", "jira_version", json!({}), in_ci());
    installed(&fakes, release);
    naming(&mut fakes, "jira_version", "jira", &["JIRA_VERSIONS"]);
    let workflow = asked(&fakes).unwrap();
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

// Requirement: A test holds the workflow's bytes

/// `flake`'s `cache-darwin` and `github`, under a policy that names every
/// part that changes the text: a pattern, a commit of timber's action, a
/// sign-in and a GitHub release's credential.
fn every_part() -> Fakes {
    let mut fakes = cache_darwin();
    let settings = json!({ "credential": "FLAKE_RELEASES", "files": [] });
    installed(
        &fakes,
        installation(Some("flake"), "github", GITHUB_RELEASE, settings, in_ci()),
    );
    releasing(&mut fakes, "github", &["FLAKE_RELEASES"]);
    patterned(&fakes, pattern(Some("flake"), "alpha/*", "bolt/*"));
    fakes
        .policy
        .in_checkout(|checkout| checkout.action = Some(ActionCommit::new(FIX_BUILD)));
    opened_by(&fakes, &["access_token"]);
    fakes
}

#[test]
fn actions_every_part_at_once() {
    let text = text(&every_part());
    insta::with_settings!({description => GROUP}, {
        insta::assert_snapshot!(text);
    });
}

/// The same policy, which tells GitHub of the deploys of `site/production`
/// too.
#[test]
fn actions_a_release_and_a_deploy_told_to_github() {
    let mut fakes = every_part();
    naming(&mut fakes, "cloudflare", "production", &["CF_PRODUCTION"]);
    let site = installation(Some("site"), "production", "cloudflare", json!({}), in_ci());
    installed(&fakes, site);
    fakes
        .policy
        .in_checkout(|checkout| checkout.tools = vec![told("github", None, None)]);
    let text = text(&fakes);
    insta::with_settings!({description => GROUP}, {
        insta::assert_snapshot!(text);
    });
}

/// The repository's own `github_release`, whose job gives its credentials,
/// names none here, so no credential of a release is the job's token and the
/// header says nothing of one.
#[test]
fn actions_a_repositorys_own_release_of_no_credential_has_no_line() {
    let mut fakes = Fakes::new();
    let mut declared = installation(Some("cli"), "github", GITHUB_RELEASE, json!({}), in_ci());
    let table = declared.target.as_mut().unwrap();
    table.definition = Some(json!({ "apply": [["tool"]] }));
    installed(&fakes, declared);
    let target = naming(&mut fakes, "ours", "github", &[]);
    target.credentials_given_by(in_ci().unwrap());
    let name = TargetProfile::new(GITHUB_RELEASE);
    fakes.adapters.makes(&name, &target);
    let workflow = asked(&fakes).unwrap();
    assert_eq!(workflow.installations.len(), 1);
    assert!(!holds_line(&workflow.text, RELEASES), "{}", workflow.text);
    assert_eq!(workflow.text, text(&Fakes::new()));
}

// Requirement: The same policy writes the same file

#[test]
fn actions_two_heads_of_one_policy() {
    let heads = ["1", "2"].map(|n| Revision::new(n.repeat(40)));
    let [first, second] = heads.each_ref().map(|head| {
        let fakes = cache_darwin();
        fakes.landing.land(&main(), head);
        text(&fakes)
    });
    assert_eq!(first, second);
    for head in &heads {
        assert!(!first.contains(head.as_str()), "{first}");
    }
}

#[test]
fn actions_credentials_leave_the_file_as_it_is() {
    let named = cache_darwin();
    patterned(&named, pattern(Some("flake"), "alpha/*", "bolt/*"));
    let none = Fakes::new();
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
    let mut fakes = Fakes::new();
    let target = naming(&mut fakes, NIX_CACHE, "cache-darwin", &["CACHIX_BOOMDRIVE"]);
    installed(
        &fakes,
        installation(Some("flake"), "cache-darwin", NIX_CACHE, json!({}), in_ci()),
    );
    fakes.policy.fault(
        PolicyOp::Workflow,
        Fault::Unreadable("not well formed".into()),
        Times::Once,
    );
    match asked(&fakes) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Policy);
            assert_eq!(u.said.as_deref(), Some("not well formed"));
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
    assert!(target.calls().is_empty(), "the target was asked");
}

// Requirement: Only GitHub's installations are read for its workflow

/// `c` of `a-b` and `b-c` of `a` join into one name, and nothing binds
/// their target.
#[test]
fn actions_another_ci_services_installation_stops_nothing() {
    let mut fakes = Fakes::new();
    naming(&mut fakes, "cloudflare", "live", &["CF_PRODUCTION"]);
    installed(
        &fakes,
        installation(Some("site"), "live", "cloudflare", json!({}), in_ci()),
    );
    let alone = text(&fakes);
    for (component, name) in [("a-b", "c"), ("a", "b-c")] {
        let by = Some(AppliedBy::Ci("builds".into()));
        installed(
            &fakes,
            installation(Some(component), name, "nowhere", json!({}), by),
        );
    }
    let written = asked(&fakes).expect("the workflow");
    let [live] = written.installations.as_slice() else {
        panic!("not one installation: {:?}", written.installations)
    };
    assert_eq!(live.component, Some(ComponentName::new("site")));
    assert_eq!(live.name, InstallationName::new("live"));
    assert_eq!(written.text, alone);
}

// Requirement: timber.yml is the workflow that timber init actions writes

/// The function that a check of a checkout calls gives, of the parts that
/// the policy seam answers, what the command's answer holds, byte for byte:
/// a pattern, a commit of timber's action, a sign-in of `[secrets]`, a
/// release's job token and a target's credentials each among them.
#[test]
fn written_from_the_policys_parts_is_what_workflow_writes() {
    let commit = ActionCommit::new("80a7b3ab2dbf9746b7fea6bd0ac36c1e24b8348b");
    let mut fakes = cache_darwin();
    let release = installation(
        Some("flake"),
        "github",
        "github_release",
        json!({}),
        in_ci(),
    );
    installed(&fakes, release);
    releasing(&mut fakes, "github", &["FLAKE_RELEASES"]);
    patterned(&fakes, pattern(Some("flake"), "alpha/*", "bolt/*"));
    fakes
        .policy
        .in_checkout(|checkout| checkout.action = Some(commit.clone()));
    opened_by(&fakes, &["access_token"]);

    let answered = asked(&fakes).unwrap();
    let seams = fakes.seams();
    let policy = seams.policy.workflow().unwrap();
    let targets = Targets::bound_in(&seams);
    let written = written_from(&main(), policy, targets, &tools_over_nothing()).unwrap();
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

// Requirement: A workflow whose publish runs elsewhere runs on the dispatch
// alone

/// A checkout that names `publish`, whose `flake` moves `alpha/*` by `bolt/*`
/// and whose `cache-darwin` GitHub Actions applies.
fn published_by(publish: Option<StartedBy>) -> Fakes {
    let fakes = cache_darwin();
    patterned(&fakes, pattern(Some("flake"), "alpha/*", "bolt/*"));
    let set = |checkout: &mut WorkflowPolicy| checkout.publish = publish;
    fakes.policy.in_checkout(set);
    fakes
}

#[test]
fn publish_in_aws_and_a_deploy_on_github() {
    let workflow = asked(&published_by(Some(StartedBy::Ci("codebuild".into())))).unwrap();
    let text = &workflow.text;
    assert_eq!(workflow.branches, []);
    assert_eq!(workflow.installations.len(), 1);
    assert_eq!(
        under(text, "on:", "  "),
        [
            "  workflow_dispatch:",
            "    inputs:",
            "      drive: {required: true}",
            "      component: {}",
            "      environment: {}", // boom: allow environment
            "      channel: {}",
            "      after: {}",
            "      machine: {}",
            "      start: {}",
        ]
    );
    assert!(!text.contains("    if:"), "{text}");
    insta::with_settings!({description => GROUP}, {
        insta::assert_snapshot!(text);
    });
}

#[test]
fn publish_on_github_is_the_file_of_a_policy_that_names_nothing() {
    let on_github = text(&published_by(Some(StartedBy::Ci("github-actions".into()))));
    assert_eq!(on_github, text(&published_by(None)));
    assert!(
        holds_line(&on_github, "    branches: [main, 'bolt/**']"),
        "{on_github}"
    );
}

/// The header names a kind and a scheduler as the policy writes it, and a
/// name that ends a line ends none of the file's.
#[test]
fn publish_elsewhere_is_named_in_the_header_on_one_line() {
    for (publish, line) in [
        (
            StartedBy::Kind("timber/publish".into()),
            "# the kind timber/publish",
        ),
        (
            StartedBy::Schedule("launchd".into()),
            "# the scheduler launchd",
        ),
        (
            StartedBy::Schedule("a\non: push".into()),
            "# the scheduler a\\non: push",
        ),
    ] {
        let text = text(&published_by(Some(publish)));
        assert!(holds_line(&text, line), "{line} is not in\n{text}");
        assert!(!text.contains("  push:"), "{text}");
    }
}

// Requirement: The workflow serves the installations of its own service

#[test]
fn publish_and_each_deploy_in_aws_leave_no_name_in_the_file() {
    let mut fakes = Fakes::new();
    naming(&mut fakes, "cloudflare", "live", &["CF_PRODUCTION"]);
    let staging = naming(&mut fakes, "pages", "staging", &["CF_STAGING"]);
    let in_aws = Some(AppliedBy::Ci("codebuild".into()));
    for declared in [
        installation(Some("site"), "live", "cloudflare", json!({}), in_ci()),
        installation(Some("site"), "staging", "pages", json!({}), in_aws),
    ] {
        installed(&fakes, declared);
    }
    let workflow = asked(&fakes).unwrap();
    let [live] = workflow.installations.as_slice() else {
        panic!("not live alone: {:?}", workflow.installations)
    };
    assert_eq!(live.name.as_str(), "live");
    assert_eq!(
        live.credentials,
        [CredentialName::of("CF_PRODUCTION").unwrap()]
    );
    for named in ["staging", "CF_STAGING"] {
        assert!(!workflow.text.contains(named), "{}", workflow.text);
    }
    assert!(staging.calls().is_empty(), "staging's target was asked");
}
