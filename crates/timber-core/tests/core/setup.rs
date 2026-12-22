//! What each installation of the landed policy needs of `timber init`,
//! read by the core over the fakes: what runs its deploy, its keys, and
//! the credentials that are the job's own token.

use serde_json::json;
use timber_core::{setup, Credentials, SetupAsk, SetupInstallations};
use timber_seams::{
    AgentRules, AppliedBy, ChannelId, ChannelName, Component, ComponentName, CredentialName,
    Declarations, DeclaredInstallation, InstallationName, SeamError, SeamResult, TargetProfile,
    TargetTable, Why,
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

/// The target bound for `profile` names `names` for the installation `name`.
fn names(world: &mut World, profile: &str, name: &str, names: &[&str]) {
    world
        .fakes
        .target(&TargetProfile::new(profile))
        .credentials(&InstallationName::new(name), names.iter().copied());
}

fn credentials(names: &[&str]) -> Vec<CredentialName> {
    names
        .iter()
        .map(|name| CredentialName::new(*name))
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
    names(&mut world, "github_release", "github", &["timber-releases"]);
    let answer = asked(&world).unwrap();
    assert_eq!(answer.revision, world.head);
    let [github] = answer.installations.as_slice() else {
        panic!("{answer:?}")
    };
    assert!(github.in_github_actions());
    assert_eq!(
        github.credentials,
        Ok(Credentials {
            keys: vec![],
            job_token: credentials(&["timber-releases"]),
        })
    );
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
    assert!(!production.in_github_actions());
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

#[test]
fn two_names_that_differ_by_case_alone_are_refused() {
    let mut world = world_of(&["api", "site"]);
    declare(&world, "site", "live", "cloudflare", in_ci());
    declare(&world, "api", "Live", "cloudflare", in_ci());
    let target = world.fakes.target(&TargetProfile::new("cloudflare"));
    let Err(SeamError::Refused(r)) = asked(&world) else {
        panic!("two installations of one name on GitHub were answered")
    };
    let said = r.said.expect("the words");
    for named in ["installation live of site", "installation Live of api"] {
        assert!(said.contains(named), "{said} does not name {named}");
    }
    assert!(target.calls().is_empty(), "a target was asked");

    let apart = world_of(&["api", "site"]);
    declare(&apart, "site", "live", "nowhere", in_ci());
    declare(&apart, "api", "Live", "nowhere", None);
    assert_eq!(asked(&apart).unwrap().installations.len(), 2);
}
