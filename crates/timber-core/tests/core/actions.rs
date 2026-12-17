//! The workflow `timber init actions` writes, made by the core over the
//! fakes from the policy at the branch's landed head: its triggers from
//! the channel patterns, its dispatch, its job, and each credential an
//! installation applied in CI names, asked of its target
//! (every-merge-and-each-deploy-runs-one-timber-workflow).

use serde_json::{json, Value};
use timber_core::{
    actions, ActionsAsk, ActionsWorkflow, WorkflowCredential, ROOM_CLOSE, ROOM_OPEN,
};
use timber_fakes::FakeTarget;
use timber_seams::{
    AgentRules, AppliedBy, BranchPattern, ChannelId, ChannelName, ChannelPattern, Component,
    ComponentName, CredentialName, Declarations, DeclaredInstallation, InstallationName, Revision,
    Seam, SeamError, SeamResult, TargetProfile, TargetTable, Why,
};

use crate::world::World;

/// The Nix cache target's profile, as an installation's table names it.
const NIX_CACHE: &str = "nix_cache";

/// What the repository declares: each of `components`, by name.
fn declaring(components: &[&str]) -> Declarations {
    Declarations {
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
    }
}

/// The world whose policy declares `components` and, until a test adds
/// them, no channel pattern and no installation.
fn world_of(components: &[&str]) -> World {
    let world = World::new();
    world.fakes.policy.declares(declaring(components));
    world
}

fn ask(world: &World) -> ActionsAsk {
    ActionsAsk {
        branch: world.main.clone(),
    }
}

fn asked(world: &World) -> SeamResult<ActionsWorkflow> {
    actions(&world.fakes.seams(), &world.history(), &ask(world))
}

/// The workflow's text, the answer being one.
fn text(world: &World) -> String {
    asked(world).expect("the workflow").text
}

/// Whether `text` holds `line` as one of its lines.
fn holds_line(text: &str, line: &str) -> bool {
    text.lines().any(|l| l == line)
}

fn pattern(component: Option<&str>, name: &str, branches: &str) -> ChannelPattern {
    ChannelPattern {
        component: component.map(ComponentName::new),
        name: name.into(),
        branches: BranchPattern::new(branches),
    }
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
/// table names `cachix-boomdrive`, in a policy declaring `flake` alone.
fn cache_darwin() -> World {
    let mut world = world_of(&["flake"]);
    let settings = json!({
        "cachix": "boomdrive",
        "credential": "cachix-boomdrive",
        "closures": ["set-aarch64-darwin"],
    });
    world.fakes.policy.declares_at(
        &world.head,
        installation(Some("flake"), "cache-darwin", NIX_CACHE, settings, in_ci()),
    );
    naming(&mut world, NIX_CACHE, "cache-darwin", &["cachix-boomdrive"]);
    world
}

// Requirement: The workflow is one job of one step, timber's action

#[test]
fn actions_a_policy_of_no_installation_and_no_pattern() {
    let world = world_of(&["flake"]);
    let workflow = asked(&world).unwrap();
    assert_eq!(workflow.branch, world.main);
    assert_eq!(workflow.revision, world.head);
    assert!(workflow.branches.is_empty());
    assert!(workflow.credentials.is_empty());
    let text = &workflow.text;
    for line in [
        "name: timber",
        "permissions: {}",
        "  timber:",
        "      contents: write",
        "      id-token: write",
        "      packages: write",
        "      - uses: boomdrivedev/timber-action@v1",
        "          registry: ${{ vars.TIMBER_REGISTRY }}",
        "          drive: ${{ vars.TIMBER_DRIVE }}",
    ] {
        assert!(holds_line(text, line), "{line} is not in\n{text}");
    }
    assert!(!text.contains("credentials:"), "{text}");
    insta::assert_snapshot!(text);
}

// Requirement: The workflow runs on a push of the governed branch and of
// each branch a channel pattern names

#[test]
fn actions_two_patterns_one_branch_named_twice() {
    let world = world_of(&["site", "api"]);
    world
        .fakes
        .policy
        .pattern(pattern(Some("site"), "alpha/*", "bolt/*"));
    world
        .fakes
        .policy
        .pattern(pattern(Some("api"), "alpha/*", "bolt/*"));
    world
        .fakes
        .policy
        .pattern(pattern(Some("api"), "lts/*", "release/*"));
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
    let world = world_of(&["flake"]);
    world
        .fakes
        .policy
        .pattern(pattern(Some("flake"), "alpha/*", "bolt/*"));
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
    let world = world_of(&["flake"]);
    let text = text(&world);
    assert!(holds_line(&text, "    branches: [main]"), "{text}");
    assert!(!text.contains("delete:"), "{text}");
    assert!(!text.lines().any(|l| l.starts_with("    if:")), "{text}");
}

// Requirement: The workflow runs on the cloud's dispatch with its six
// inputs

#[test]
fn actions_the_dispatchs_inputs() {
    let text = text(&world_of(&["flake"]));
    let inputs: Vec<&str> = text
        .lines()
        .skip_while(|l| *l != "    inputs:")
        .skip(1)
        .take_while(|l| l.starts_with("      "))
        .collect();
    assert_eq!(
        inputs,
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
fn actions_the_jobs_runner_and_its_secrets_set() {
    let text = text(&world_of(&["flake"]));
    for line in [
        "    runs-on: ${{ inputs.machine || 'ubuntu-latest' }}",
        "    environment: ${{ inputs.environment }}", // boom: allow environment
    ] {
        assert!(holds_line(&text, line), "{line} is not in\n{text}");
    }
}

// Requirement: Each branch publishes and each installation applies one
// run at a time

#[test]
fn actions_the_jobs_concurrency() {
    let text = text(&world_of(&["flake"]));
    for line in [
        "    concurrency:",
        "      group: timber-${{ inputs.component }}-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }}", // boom: allow environment
        "      cancel-in-progress: false",
    ] {
        assert!(holds_line(&text, line), "{line} is not in\n{text}");
    }
}

// Requirement: The step passes each credential an installation applied
// in CI names

#[test]
fn actions_one_installations_credential() {
    let world = cache_darwin();
    let workflow = asked(&world).unwrap();
    assert_eq!(
        workflow.credentials,
        [WorkflowCredential {
            name: CredentialName::new("cachix-boomdrive"),
            secret: "TIMBER_CACHIX_BOOMDRIVE".into(),
            installations: vec![(
                Some(ComponentName::new("flake")),
                InstallationName::new("cache-darwin")
            )],
        }]
    );
    let lines: Vec<&str> = workflow
        .text
        .lines()
        .skip_while(|l| *l != "          credentials: |")
        .skip(1)
        .collect();
    assert_eq!(
        lines,
        ["            ${{ (inputs.environment == 'cache-darwin') && format('cachix-boomdrive={0}', env.TIMBER_CACHIX_BOOMDRIVE || secrets.TIMBER_CACHIX_BOOMDRIVE) || '' }}"] // boom: allow environment
    );
    insta::assert_snapshot!(workflow.text);
}

#[test]
fn actions_two_components_two_installations_naming_one_credential() {
    let world = world_of(&["site", "api"]);
    let adapter = FakeTarget::new();
    adapter.credentials(&InstallationName::new("live"), ["cf-production"]);
    world
        .fakes
        .adapters
        .makes(&TargetProfile::new("cloudflare"), &adapter);
    for component in ["site", "api"] {
        let mut live = installation(
            Some(component),
            "live",
            "cloudflare",
            json!({ "credentials": { "CLOUDFLARE_API_TOKEN": "cf-production" } }),
            in_ci(),
        );
        if let Some(table) = live.target.as_mut() {
            table.definition = Some(json!({ "credentials": "value", "apply": [["wrangler"]] }));
        }
        world.fakes.policy.declares_at(&world.head, live);
    }
    let workflow = asked(&world).unwrap();
    assert_eq!(world.fakes.adapters.handed().len(), 2);
    let lines: Vec<&str> = workflow
        .text
        .lines()
        .skip_while(|l| *l != "          credentials: |")
        .skip(1)
        .collect();
    assert_eq!(
        lines,
        ["            ${{ ((inputs.component == 'api' && inputs.environment == 'live') || (inputs.component == 'site' && inputs.environment == 'live')) && format('cf-production={0}', env.TIMBER_CF_PRODUCTION || secrets.TIMBER_CF_PRODUCTION) || '' }}"] // boom: allow environment
    );
}

#[test]
fn actions_an_installation_a_host_applies() {
    let mut world = world_of(&["dashboards"]);
    let target = naming(&mut world, "dash0", "deneb", &["dash0-dashboards"]);
    world.fakes.policy.declares_at(
        &world.head,
        installation(
            Some("dashboards"),
            "deneb",
            "dash0",
            json!({ "credential": "dash0-dashboards" }),
            Some(AppliedBy::Kind("timber/apply".into())),
        ),
    );
    let workflow = asked(&world).unwrap();
    assert!(workflow.credentials.is_empty());
    assert!(!workflow.text.contains("credentials:"), "{}", workflow.text);
    assert!(target.calls().is_empty(), "the target was asked");
}

// Requirement: A credential's value is the job's variable or the
// repository's secret

#[test]
fn actions_a_name_with_a_dash() {
    let mut world = world_of(&["flume"]);
    world.fakes.policy.declares_at(
        &world.head,
        installation(
            Some("flume"),
            "github",
            "github_release",
            json!({ "credential": "gh-release", "assets": [] }),
            in_ci(),
        ),
    );
    naming(&mut world, "github_release", "github", &["gh-release"]);
    let text = text(&world);
    assert!(
        text.contains(
            "format('gh-release={0}', env.TIMBER_GH_RELEASE || secrets.TIMBER_GH_RELEASE)"
        ),
        "{text}"
    );
    assert!(!text.contains("ghp_"), "{text}");
}

// Requirement: A credential the workflow cannot pass is refused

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

#[test]
fn actions_two_names_one_secret() {
    let mut world = world_of(&["web"]);
    for (name, credential) in [("a", "cf-prod"), ("b", "cf_prod")] {
        world.fakes.policy.declares_at(
            &world.head,
            installation(Some("web"), name, "cloudflare", json!({}), in_ci()),
        );
        naming(&mut world, "cloudflare", name, &[credential]);
    }
    let said = refused_said(asked(&world));
    for named in [
        "cf-prod",
        "cf_prod",
        "TIMBER_CF_PROD",
        "installation a of web",
        "installation b of web",
    ] {
        assert!(said.contains(named), "{said} does not name {named}");
    }
}

/// A credential's name of another form than letters, digits, `-` and
/// `_`, or an installation's name holding a control character, cannot be
/// written in the workflow, and is refused naming it.
#[test]
fn actions_a_name_the_workflow_cannot_write() {
    let mut world = world_of(&["web"]);
    world.fakes.policy.declares_at(
        &world.head,
        installation(Some("web"), "live", "cloudflare", json!({}), in_ci()),
    );
    naming(&mut world, "cloudflare", "live", &["cf.production"]);
    let said = refused_said(asked(&world));
    assert!(
        said.contains("cf.production") && said.contains("installation live of web"),
        "{said}"
    );

    let mut world = world_of(&["web"]);
    world.fakes.policy.declares_at(
        &world.head,
        installation(Some("web"), "li\nve", "cloudflare", json!({}), in_ci()),
    );
    naming(&mut world, "cloudflare", "li\nve", &["cf-production"]);
    let said = refused_said(asked(&world));
    assert!(said.contains("li\\nve"), "{said}");
    assert!(said.contains("control character"), "{said}");
}

// Requirement: The same policy writes the same file

#[test]
fn actions_two_heads_of_one_policy() {
    let world = cache_darwin();
    let first = asked(&world).unwrap();
    let later = world.next("feat: lib grows again");
    let settings = json!({ "cachix": "boomdrive", "credential": "cachix-boomdrive" });
    world.fakes.policy.declares_at(
        &later,
        installation(Some("flake"), "cache-darwin", NIX_CACHE, settings, in_ci()),
    );
    let second = asked(&world).unwrap();
    assert_eq!(second.revision, later);
    assert_ne!(first.revision, second.revision);
    assert_eq!(first.text, second.text);
    assert!(!first.text.contains(first.revision.as_str()));
}

// Requirement: The job leaves room for one step of the repository's own

#[test]
fn actions_the_room_as_written() {
    let text = text(&world_of(&["flake"]));
    let steps = format!(
        "    steps:\n{ROOM_OPEN}\n{ROOM_CLOSE}\n      - uses: boomdrivedev/timber-action@v1\n"
    );
    assert!(text.contains(&steps), "{text}");
    assert_eq!(
        ROOM_OPEN,
        "      # timber: your own step, before timber's action"
    );
    assert_eq!(ROOM_CLOSE, "      # timber: end of your own step");
}

// Requirement: Init actions writes nothing where an answer it needs is
// missing

#[test]
fn actions_a_head_not_landed() {
    let world = world_of(&["flake"]);
    let unlanded = world.repo.touch("feat: lib grows again", &["crates/lib"]);
    let Err(SeamError::Refused(r)) = asked(&world) else {
        panic!("a head not landed was answered")
    };
    assert_eq!(
        r.why,
        Why::NotLanded {
            branch: world.main.clone(),
            revision: Revision::new(unlanded.as_str()),
        }
    );
    assert!(
        world.fakes.policy.calls().is_empty(),
        "the policy was asked before the landing said yes"
    );
}

#[test]
fn actions_a_target_profile_not_bound() {
    let world = world_of(&["flake"]);
    world.fakes.policy.declares_at(
        &world.head,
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
