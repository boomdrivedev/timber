//! Spec landed-policy: the components and the rule, read from the policy
//! file at the landed revision.

use std::fs;

use crate::common::{landed, Fixture, Repo};
use semver::Version;
use timber_core::{Declared, Rule, POLICY_FILE};
use timber_seams::{Component, ComponentName, Not, OutputName, Seam, Why};

const TWO: &str = r#"
[[component]]
name = "lib"
outputs = ["lib-pack"]
paths = ["crates/lib/**"]
prefix = "lib-v"

[[component]]
name = "web"
outputs = ["site", "cli"]
paths = ["site/**", "crates/web/**"]
prefix = "web-v"
"#;

fn component(name: &str, outputs: &[&str], paths: &[&str], prefix: &str) -> Component {
    Component {
        name: ComponentName::new(name),
        outputs: outputs.iter().map(|o| OutputName::new(*o)).collect(),
        paths: paths.iter().map(|p| p.to_string()).collect(),
        prefix: prefix.into(),
    }
}

fn read(repo: &Repo) -> Result<Declared, Not> {
    Declared::read(&repo.history(), &landed(&repo.head()))
}

#[test]
fn a_checkouts_edit_is_not_read() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit("chore: policy", &[(POLICY_FILE, TWO)]);
    fs::write(repo.path.join(POLICY_FILE), "[version]\nprefix = \"x\"\n").unwrap();

    let declared = read(&repo).unwrap();
    assert_eq!(declared.components.len(), 2);
    assert_eq!(declared.rule, Rule::default());
}

#[test]
fn a_file_committed_after_the_revision_is_not_read() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let earlier = repo.commit("chore: policy", &[(POLICY_FILE, TWO)]);
    repo.commit(
        "chore: one component",
        &[(POLICY_FILE, "[version]\nprefix = \"x\"\n")],
    );

    let declared = Declared::read(&repo.history(), &landed(&earlier)).unwrap();
    assert_eq!(
        declared
            .components
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        ["lib", "web"]
    );
}

#[test]
fn two_components_are_read_each_with_its_own_outputs_paths_and_prefix() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit("chore: policy", &[(POLICY_FILE, TWO)]);
    assert_eq!(
        read(&repo).unwrap().components,
        [
            component("lib", &["lib-pack"], &["crates/lib/**"], "lib-v"),
            component(
                "web",
                &["site", "cli"],
                &["site/**", "crates/web/**"],
                "web-v"
            ),
        ]
    );
}

#[test]
fn two_components_with_one_prefix_are_refused_naming_both() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit(
        "chore: policy",
        &[(POLICY_FILE, &TWO.replace("web-v", "lib-v"))],
    );
    let Err(Not::Refused(r)) = read(&repo) else {
        panic!("one prefix twice was read")
    };
    assert_eq!(
        r.why,
        Why::DeclaredTwice {
            first: ComponentName::new("lib"),
            second: ComponentName::new("web"),
            what: "prefix \"lib-v\"".into(),
        }
    );
    assert_eq!(r.source.seam, Seam::History);
}

#[test]
fn two_components_with_one_name_are_refused_naming_both() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit(
        "chore: policy",
        &[(POLICY_FILE, &TWO.replace("\"web\"", "\"lib\""))],
    );
    let Err(Not::Refused(r)) = read(&repo) else {
        panic!("one name twice was read")
    };
    assert_eq!(
        r.why,
        Why::DeclaredTwice {
            first: ComponentName::new("lib"),
            second: ComponentName::new("lib"),
            what: "name \"lib\"".into(),
        }
    );
}

#[test]
fn no_policy_file_is_one_component_over_every_path_under_the_default_rule() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.touch("feat: one", &["a"]);
    let declared = read(&repo).unwrap();
    assert_eq!(declared.rule, Rule::default());
    assert_eq!(
        declared.components,
        [component("repository", &[], &["**"], "v")]
    );
}

#[test]
fn a_file_with_no_component_is_one_component_under_its_rule() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let policy = r#"
outputs = ["site"]

[version]
prefix = "release-"
initial = "1.0.0"
prerelease = "dev"
features_always_bump_minor = false
breaking_always_bump_major = false

[projections.site]
ecosystem = "a later reader's"
"#;
    repo.commit("chore: policy", &[(POLICY_FILE, policy)]);
    let declared = read(&repo).unwrap();
    assert_eq!(
        declared.rule,
        Rule {
            prefix: "release-".into(),
            initial: Version::new(1, 0, 0),
            prerelease: "dev".into(),
            features_always_bump_minor: false,
            breaking_always_bump_major: false,
        }
    );
    assert_eq!(
        declared.components,
        [component("repository", &["site"], &["**"], "release-")]
    );
}

#[test]
fn a_malformed_file_is_unreadable_naming_the_file_and_revision_with_the_parsers_words() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let rev = repo.commit(
        "chore: policy",
        &[(POLICY_FILE, "[[component]\nname = 1\n")],
    );
    let Err(Not::Unreadable(u)) = read(&repo) else {
        panic!("a malformed file was read")
    };
    assert_eq!(u.what, format!("{POLICY_FILE} at {rev}"));
    let parser = toml::from_str::<toml::Table>("[[component]\nname = 1\n")
        .unwrap_err()
        .to_string();
    assert_eq!(u.said.as_deref(), Some(parser.as_str()));
}

#[test]
fn a_component_missing_a_key_is_unreadable_with_the_parsers_words() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit(
        "chore: policy",
        &[(
            POLICY_FILE,
            "[[component]]\nname = \"lib\"\noutputs = []\npaths = [\"a/**\"]\n",
        )],
    );
    let Err(Not::Unreadable(u)) = read(&repo) else {
        panic!("a component with no prefix was read")
    };
    let said = u.said.unwrap();
    assert!(said.contains("missing field `prefix`"), "{said}");
}

#[test]
fn a_components_outputs_are_read_with_their_ecosystems() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let policy = TWO
        .replace(
            "prefix = \"lib-v\"\n",
            "prefix = \"lib-v\"\nprojections = { lib-pack = \"eco-a\" }\n",
        )
        .replace(
            "prefix = \"web-v\"\n",
            "prefix = \"web-v\"\n[component.projections]\nsite = \"file\"\ncli = { ecosystem = \"eco-b\", later = \"a later reader's\" }\n",
        );
    repo.commit("chore: policy", &[(POLICY_FILE, &policy)]);
    let declared = read(&repo).unwrap();
    let of = |c: &str, o: &str| {
        declared
            .projection_of(&ComponentName::new(c), &OutputName::new(o))
            .map(|e| e.as_str().to_string())
    };
    assert_eq!(of("lib", "lib-pack").as_deref(), Some("eco-a"));
    assert_eq!(of("web", "site").as_deref(), Some("file"));
    assert_eq!(of("web", "cli").as_deref(), Some("eco-b"));
    assert_eq!(of("lib", "site"), None);
    assert_eq!(of("other", "lib-pack"), None);
    assert_eq!(declared.projections[&ComponentName::new("web")].len(), 2);
}

#[test]
fn the_one_components_projections_are_read_from_the_top_level() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit(
        "chore: policy",
        &[(
            POLICY_FILE,
            "outputs = [\"site\", \"cli\"]\n[projections]\nsite = \"file\"\n",
        )],
    );
    let declared = read(&repo).unwrap();
    let one = ComponentName::new("repository");
    assert_eq!(
        declared
            .projection_of(&one, &OutputName::new("site"))
            .map(|e| e.as_str()),
        Some("file")
    );
    assert_eq!(declared.projection_of(&one, &OutputName::new("cli")), None);
}

#[test]
fn a_projection_naming_an_undeclared_output_is_unreadable_naming_it() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let policy = TWO.replace(
        "prefix = \"lib-v\"\n",
        "prefix = \"lib-v\"\nprojections = { site = \"file\" }\n",
    );
    let rev = repo.commit("chore: policy", &[(POLICY_FILE, &policy)]);
    let Err(Not::Unreadable(u)) = read(&repo) else {
        panic!("a projection for an output lib does not declare was read")
    };
    assert_eq!(u.what, format!("{POLICY_FILE} at {rev}"));
    let said = u.said.unwrap();
    assert!(
        said.contains("component lib: projections names site"),
        "{said}"
    );

    let one = Fixture::new();
    let repo = one.repo("repo");
    repo.commit(
        "chore: policy",
        &[(
            POLICY_FILE,
            "outputs = [\"site\"]\n[projections]\ncli = \"file\"\n",
        )],
    );
    let Err(Not::Unreadable(u)) = read(&repo) else {
        panic!("a projection for an output the repository does not declare was read")
    };
    assert!(u.said.unwrap().contains("projections names cli"));
}

#[test]
fn an_output_packed_as_notes_is_refused_naming_the_component_and_the_output() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit(
        "chore: policy",
        &[(
            POLICY_FILE,
            "outputs = [\"site\", \"changelog\"]\n[projections]\nsite = \"file\"\nchangelog = \"notes\"\n",
        )],
    );
    let Err(Not::Refused(r)) = read(&repo) else {
        panic!("an output packed as notes was read")
    };
    assert_eq!(r.why, Why::Said);
    assert_eq!(r.source.seam, Seam::History);
    let said = r.said.unwrap();
    assert!(
        said.contains("component repository: projections packs changelog as notes"),
        "{said}"
    );
}

#[test]
fn a_components_output_packed_as_notes_is_refused_naming_both() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let policy = TWO.replace(
        "prefix = \"web-v\"\n",
        "prefix = \"web-v\"\nprojections = { site = \"file\", cli = { ecosystem = \"notes\" } }\n",
    );
    repo.commit("chore: policy", &[(POLICY_FILE, &policy)]);
    let Err(Not::Refused(r)) = read(&repo) else {
        panic!("a component's output packed as notes was read")
    };
    assert_eq!(r.why, Why::Said);
    let said = r.said.unwrap();
    assert!(
        said.contains("component web: projections packs cli as notes"),
        "{said}"
    );
}

// Requirement: No component's tag enters a reserved space

fn reserved(component: &str, what: &str, space: &str) -> Why {
    Why::Reserved {
        component: ComponentName::new(component),
        what: what.into(),
        space: space.into(),
    }
}

fn refused_reading(policy: &str) -> timber_seams::Refusal {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit("chore: policy", &[(POLICY_FILE, policy)]);
    match read(&repo) {
        Err(Not::Refused(r)) => r,
        other => panic!("{policy} was read: {other:?}"),
    }
}

#[test]
fn a_prefix_in_the_artifact_space_is_refused_naming_the_component_the_prefix_and_the_space() {
    let r = refused_reading(&TWO.replace("web-v", "artifact/web-v"));
    assert_eq!(
        r.why,
        reserved("web", "prefix \"artifact/web-v\"", "artifact/")
    );
    assert_eq!(r.source.seam, Seam::History);
    let channel = refused_reading(&TWO.replace("lib-v", "channel/lib-v"));
    assert_eq!(
        channel.why,
        reserved("lib", "prefix \"channel/lib-v\"", "channel/")
    );
}

#[test]
fn the_rules_prefix_in_the_cache_space_is_refused_naming_it() {
    let r = refused_reading("[version]\nprefix = \"cache/\"\n");
    assert_eq!(r.why, reserved("repository", "prefix \"cache/\"", "cache/"));
    let text = r.why.to_string();
    assert!(
        text.contains("prefix \"cache/\"") && text.contains("enters cache/"),
        "{text}"
    );
}

#[test]
fn a_prefix_that_only_begins_like_a_space_is_read() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit(
        "chore: policy",
        &[(POLICY_FILE, &TWO.replace("web-v", "artifact-v"))],
    );
    let declared = read(&repo).unwrap();
    assert_eq!(declared.components[1].prefix, "artifact-v");
}

// Requirement: A component's name names one repository

#[test]
fn a_component_named_for_a_reserved_space_is_refused_naming_it_and_the_space() {
    let r = refused_reading(&TWO.replace("\"web\"", "\"cache\""));
    assert_eq!(r.why, reserved("cache", "name \"cache\"", "cache/"));
    let r = refused_reading(&TWO.replace("\"lib\"", "\"artifact\""));
    assert_eq!(
        r.why,
        reserved("artifact", "name \"artifact\"", "artifact/")
    );
}

#[test]
fn a_component_named_as_the_undeclared_one_is_refused_naming_it() {
    let r = refused_reading(&TWO.replace("\"web\"", "\"repository\""));
    let Why::Reserved { component, .. } = &r.why else {
        panic!("refused for {:?}", r.why)
    };
    assert_eq!(component.as_str(), "repository");
    assert!(r.why.to_string().contains("component repository"));
}

#[test]
fn a_reserved_name_in_another_case_is_refused_naming_it_and_the_space() {
    let r = refused_reading(&TWO.replace("\"web\"", "\"Cache\""));
    assert_eq!(r.why, reserved("Cache", "name \"Cache\"", "cache/"));
    let r = refused_reading(&TWO.replace("\"lib\"", "\"ARTIFACT\""));
    assert_eq!(
        r.why,
        reserved("ARTIFACT", "name \"ARTIFACT\"", "artifact/")
    );
    let r = refused_reading(&TWO.replace("\"web\"", "\"Repository\""));
    let Why::Reserved { component, .. } = &r.why else {
        panic!("refused for {:?}", r.why)
    };
    assert_eq!(component.as_str(), "Repository");
}

#[test]
fn a_component_whose_name_holds_a_slash_or_a_colon_is_refused_naming_it() {
    for name in ["web/app", "web:app"] {
        let r = refused_reading(&TWO.replace("\"web\"", &format!("\"{name}\"")));
        let Why::Reserved {
            component, what, ..
        } = &r.why
        else {
            panic!("{name} refused for {:?}", r.why)
        };
        assert_eq!(component.as_str(), name);
        assert_eq!(what, &format!("name \"{name}\""));
    }
}

#[test]
fn two_components_whose_names_differ_only_by_case_are_refused_naming_both() {
    let r = refused_reading(&TWO.replace("\"web\"", "\"Lib\""));
    assert_eq!(
        r.why,
        Why::DeclaredTwice {
            first: ComponentName::new("lib"),
            second: ComponentName::new("Lib"),
            what: "name once lowercased, \"lib\" and \"Lib\"".into(),
        }
    );
}
