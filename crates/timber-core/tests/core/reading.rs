//! The reading of a whole policy, over the fake policy, two fake targets
//! and the fake maker of targets: `web`'s installations `docs` and `live`,
//! following beta and stable.

use serde_json::{json, Value};
use timber_core::{reading, AskedFor, FoundTarget, ReadFor, Stated, Targets};
use timber_fakes::{
    AdaptersOp, FakeAdapters, FakePolicy, FakeTarget, Fault, PolicyOp, TargetOp, Times, CI_WORDS,
};
use timber_seams::{
    AgentRules, AppliedBy, Approvers, Audience, ChannelId, ChannelName, ComponentName,
    DeclaredInstallation, InstallationName, Required, Revision, Seam, SeamError, Secrets, Target,
    TargetProfile, TargetTable, Why,
};

const WORDS: &str = "the words of the one that could not read it";

fn head() -> Revision {
    Revision::new("4f2a9c1")
}

fn channel(name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new("web")), ChannelName::new(name))
}

/// The target table `target.<adapter> = settings`.
fn table(adapter: &str, settings: Value) -> Option<TargetTable> {
    Some(TargetTable {
        profile: TargetProfile::new(adapter),
        settings,
        definition: None,
    })
}

/// `web`'s installation `name`, following `on`, which nothing applies.
fn installation(name: &str, on: &str, target: Option<TargetTable>) -> DeclaredInstallation {
    DeclaredInstallation {
        name: InstallationName::new(name),
        channel: channel(on),
        waits: false,
        approvers: vec![],
        target,
        applied_by: None,
        setup: vec![],
        address: None,
        agents: AgentRules::default(),
    }
}

/// `installation` as `runs = { ci = "github-actions" }` makes it.
fn in_ci(installation: DeclaredInstallation) -> DeclaredInstallation {
    DeclaredInstallation {
        applied_by: Some(AppliedBy::Ci("github-actions".into())),
        ..installation
    }
}

/// A policy, the target bound as `fake` and `github_release`, which reads the setting `at`
/// alone, and the maker.
struct Judging {
    policy: FakePolicy,
    target: FakeTarget,
    adapters: FakeAdapters,
}

/// What the reading answered: each installation's name with whether it
/// has a target, or what it refused.
type Answer = Result<Vec<(String, bool)>, Vec<SeamError>>;

impl Judging {
    fn of(installations: impl IntoIterator<Item = DeclaredInstallation>) -> Judging {
        let policy = FakePolicy::new();
        for installation in installations {
            policy.declares_at(&head(), installation);
        }
        let target = FakeTarget::new();
        target.reads(["at"]);
        Judging {
            policy,
            target,
            adapters: FakeAdapters::new(),
        }
    }

    fn read(&self, asked: Option<&str>) -> Answer {
        let bound = ["fake", "github_release"]
            .map(|name| {
                let target = Box::new(self.target.clone()) as Box<dyn Target>;
                (TargetProfile::new(name), target)
            })
            .into();
        let targets = Targets {
            bound: &bound,
            adapters: &self.adapters,
        };
        let name = asked.map(InstallationName::new);
        let web = ComponentName::new("web");
        let asked = name.as_ref().map(|installation| AskedFor {
            component: Some(&web),
            installation,
        });
        let asked = asked.map_or(ReadFor::Check(&[]), ReadFor::Apply);
        reading(Stated::at(&self.policy, &head()), targets, asked, &CI_WORDS).map(|read| {
            read.installations
                .into_iter()
                .map(|i| (i.declared.name.to_string(), i.target.is_some()))
                .collect()
        })
    }

    fn refused(&self, asked: Option<&str>) -> Vec<SeamError> {
        match self.read(asked) {
            Err(refused) => refused,
            Ok(read) => panic!("read {read:?}, and refused nothing"),
        }
    }
}

fn fake(settings: Value) -> Option<TargetTable> {
    table("fake", settings)
}

fn read(names: &[(&str, bool)]) -> Answer {
    Ok(names.iter().map(|(n, t)| (n.to_string(), *t)).collect())
}

/// What `not` names, whatever its answer.
fn what(not: &SeamError) -> &str {
    match not {
        SeamError::Absent(a) => &a.what,
        SeamError::Unreadable(u) => &u.what,
        SeamError::Refused(r) => r.said.as_deref().unwrap_or_default(),
    }
}

fn is_absent(not: &SeamError) -> bool {
    matches!(not, SeamError::Absent(_))
}

#[test]
fn a_policy_that_reads_answers_its_installations_and_their_targets() {
    let judging = Judging::of([
        installation("docs", "beta", fake(json!({ "at": "docs" }))),
        in_ci(installation(
            "live",
            "stable",
            fake(json!({ "at": "live" })),
        )),
    ]);
    assert_eq!(judging.read(None), read(&[("docs", true), ("live", true)]));
    let asked: Vec<TargetOp> = judging.target.calls().iter().map(|c| c.op).collect();
    let each = [TargetOp::SettingsHanded, TargetOp::Credentials];
    assert_eq!(asked, [each, each].concat());
}

// Requirement: The core hands a target the settings that the target gives

#[test]
fn a_reading_asks_the_settings_before_anything_else_and_tells_their_refusal() {
    let judging = Judging::of([in_ci(installation(
        "live",
        "stable",
        fake(json!({ "at": "live" })),
    ))]);
    let target = &judging.target;
    target.credentials(&InstallationName::new("live"), ["KEY"]);
    target.credentials_given_by(AppliedBy::Ci("github-actions".into()));
    let ops = || -> Vec<TargetOp> { target.calls().iter().map(|c| c.op).collect() };
    assert_eq!(judging.read(None), read(&[("live", true)]));
    let whole = [
        TargetOp::SettingsHanded,
        TargetOp::Credentials,
        TargetOp::RunGivesCredentials,
    ];
    assert_eq!(ops(), whole);

    let fault = Fault::Refused(WORDS.into());
    target.fault(TargetOp::SettingsHanded, fault, Times::Once);
    let told = SeamError::refused(&target.source(), Why::Said, Some(WORDS.into()));
    assert_eq!(judging.refused(None), [told]);
    assert_eq!(ops()[whole.len()..], [TargetOp::SettingsHanded]);
}

#[test]
fn an_audience_with_no_table_is_passed_over() {
    let judging = Judging::of([installation("live", "stable", None)]);
    let stated = Stated::at(&judging.policy, &head());
    assert!(is_absent(stated.acceptance.as_ref().unwrap_err()));
    assert!(is_absent(stated.channels[0].as_ref().unwrap_err()));
    assert_eq!(judging.read(None), read(&[("live", false)]));
}

#[test]
fn each_part_is_asked_once_and_each_channel_followed_once() {
    let judging = Judging::of([
        installation("docs", "stable", None),
        installation("live", "stable", None),
        installation("next", "beta", None),
    ]);
    judging.read(None).unwrap();
    let calls = judging.policy.calls();
    for op in [
        PolicyOp::Declarations,
        PolicyOp::Installations,
        PolicyOp::WorkflowAction,
        PolicyOp::Secrets,
        PolicyOp::ToolsTold,
    ] {
        assert_eq!(calls.iter().filter(|c| c.op == op).count(), 1, "{op:?}");
    }
    let audiences: Vec<Value> = calls
        .iter()
        .filter(|c| c.op == PolicyOp::PolicyFor)
        .map(|c| c.given["audience"].clone())
        .collect();
    assert_eq!(
        audiences,
        [
            json!(Audience::Acceptance),
            json!(Audience::Channel(channel("stable"))),
            json!(Audience::Channel(channel("beta"))),
        ]
    );
}

#[test]
fn every_part_refused_is_answered_in_order_and_hides_no_other() {
    let judging = Judging::of([
        installation("docs", "beta", fake(json!({ "flor": 1 }))),
        installation("live", "stable", fake(json!({ "foler": 1 }))),
    ]);
    for (op, words) in [
        (PolicyOp::Declarations, "declarations"),
        (PolicyOp::PolicyFor, "acceptance"),
        (PolicyOp::PolicyFor, "beta"),
        (PolicyOp::PolicyFor, "stable"),
        (PolicyOp::WorkflowAction, "[workflow]"),
    ] {
        judging
            .policy
            .fault(op, Fault::Unreadable(words.into()), Times::Once);
    }
    let said: Vec<String> = judging
        .refused(None)
        .into_iter()
        .map(|not| match not {
            SeamError::Unreadable(u) => u.said.unwrap(),
            other => panic!("answered {other:?}, not unreadable"),
        })
        .collect();
    assert_eq!(
        said,
        [
            "declarations",
            "acceptance",
            "beta",
            "stable",
            "[workflow]",
            "the fake target reads no setting flor",
            "the fake target reads no setting foler",
        ]
    );
}

#[test]
fn installations_that_cannot_be_read_hide_no_other_part() {
    let judging = Judging::of([installation("live", "stable", None)]);
    for op in [PolicyOp::Installations, PolicyOp::WorkflowAction] {
        judging
            .policy
            .fault(op, Fault::Unreadable(WORDS.into()), Times::Once);
    }
    let refused = judging.refused(None);
    assert_eq!(refused.len(), 2, "{refused:?}");
    assert_eq!(what(&refused[0]), "the installations");
}

#[test]
fn a_refusal_given_twice_is_answered_once() {
    let judging = Judging::of([installation("live", "stable", None)]);
    let same = SeamError::unreadable(&judging.policy.source(), "the file", Some(WORDS.into()));
    let mut stated = Stated::at(&judging.policy, &head());
    stated.declarations = Err(same.clone());
    stated.installations = Err(same.clone());
    stated.channels = vec![Err(same.clone())];
    let bound = Default::default();
    let targets = Targets {
        bound: &bound,
        adapters: &judging.adapters,
    };
    assert_eq!(
        reading(stated, targets, ReadFor::Check(&[]), &CI_WORDS).err(),
        Some(vec![same])
    );
}

#[test]
fn an_installation_that_runs_and_names_no_target_is_absent_naming_its_target() {
    let judging = Judging::of([
        in_ci(installation("live", "stable", None)),
        installation("staging", "beta", None),
    ]);
    for asked in [None, Some("live"), Some("staging")] {
        let refused = judging.refused(asked);
        assert!(is_absent(&refused[0]), "{refused:?}");
        assert_eq!(refused[0].source().seam, Seam::Policy);
        assert_eq!(what(&refused[0]), "target of installation live of web");
    }
}

#[test]
fn the_installation_asked_for_with_no_target_is_absent_and_another_passes() {
    let judging = Judging::of([installation("staging", "beta", None)]);
    let refused = judging.refused(Some("staging"));
    assert!(is_absent(&refused[0]), "{refused:?}");
    assert_eq!(what(&refused[0]), "target of installation staging of web");
    assert_eq!(judging.read(None), read(&[("staging", false)]));
    assert_eq!(judging.read(Some("live")), read(&[("staging", false)]));
}

#[test]
fn an_adapter_nothing_gives_is_absent_but_another_installations_is_passed_over() {
    let judging = Judging::of([
        installation("lab", "beta", table("fly", json!({ "app": "lab" }))),
        installation("live", "stable", fake(json!({ "at": "live" }))),
    ]);
    for asked in [None, Some("lab")] {
        let refused = judging.refused(asked);
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(is_absent(&refused[0]), "{refused:?}");
        assert_eq!(what(&refused[0]), "target profile fly");
    }
    assert_eq!(
        judging.read(Some("live")),
        read(&[("lab", false), ("live", true)])
    );
}

#[test]
fn another_installations_settings_refuse_the_one_asked_for() {
    let judging = Judging::of([
        installation("docs", "beta", fake(json!({ "floder": "site" }))),
        installation("live", "stable", fake(json!({ "at": "live" }))),
    ]);
    let refused = judging.refused(Some("live"));
    assert_eq!(what(&refused[0]), "setting floder of docs");
}

// Requirement: timber check refuses a preview at a place that every channel
// shares

/// The whole policy read refuses it, and an apply of another installation does
/// not, since the preview is none of its own.
#[test]
fn a_preview_where_every_channel_meets_is_refused_and_stops_no_other_installation() {
    let judging = Judging::of([
        installation("live", "stable", fake(json!({ "at": "live" }))),
        installation("preview", "alpha/*", fake(json!({ "at": "live" }))),
    ]);
    let both = read(&[("live", true), ("preview", true)]);
    assert_eq!(judging.read(None), both);
    judging
        .target
        .puts_every_channel_at("the Worker site", None);
    let refused = judging.refused(None);
    assert_eq!(refused.len(), 1, "{refused:?}");
    for named in ["web/preview follows alpha/*", "the Worker site"] {
        assert!(what(&refused[0]).contains(named), "{refused:?}");
    }
    assert_eq!(judging.read(Some("live")), both);
}

#[test]
fn the_repositorys_definition_is_made_over_the_target_bound_by_its_name() {
    let definition = json!({ "apply": ["fly", "deploy"] });
    let judging = Judging::of([installation(
        "live",
        "stable",
        Some(TargetTable {
            profile: TargetProfile::new("fake"),
            settings: json!({ "app": "live" }),
            definition: Some(definition.clone()),
        }),
    )]);
    let made = FakeTarget::new();
    judging.adapters.makes(&TargetProfile::new("fake"), &made);
    assert_eq!(judging.read(None), read(&[("live", true)]));
    assert_eq!(
        judging.adapters.handed(),
        [(TargetProfile::new("fake"), definition)]
    );
    let calls = made.calls();
    assert_eq!(calls[0].given["written"], json!({ "app": "live" }));
    assert_eq!(calls[1].given["installation"]["name"], "live");
    assert!(judging.target.calls().is_empty(), "the bound was asked");
}

#[test]
fn a_definition_the_maker_cannot_read_refuses_whichever_installation_names_it() {
    let judging = Judging::of([
        installation(
            "lab",
            "beta",
            Some(TargetTable {
                profile: TargetProfile::new("fly"),
                settings: json!({}),
                definition: Some(json!({})),
            }),
        ),
        installation("live", "stable", fake(json!({ "at": "live" }))),
    ]);
    judging.adapters.refuses(&TargetProfile::new("fly"), WORDS);
    for asked in [None, Some("lab"), Some("live")] {
        let refused = judging.refused(asked);
        assert_eq!(what(&refused[0]), "[adapters.fly]");
    }
    assert_eq!(judging.adapters.calls()[0].op, AdaptersOp::Defined);
}

#[test]
fn a_reading_carries_the_declarations_and_the_target_it_asked() {
    let judging = Judging::of([installation(
        "live",
        "stable",
        fake(json!({ "at": "live" })),
    )]);
    judging.policy.require(
        Audience::Channel(channel("stable")),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
    let bound = [(
        TargetProfile::new("fake"),
        Box::new(judging.target.clone()) as Box<dyn Target>,
    )]
    .into();
    let targets = Targets {
        bound: &bound,
        adapters: &judging.adapters,
    };
    let Ok(read) = reading(
        Stated::at(&judging.policy, &head()),
        targets,
        ReadFor::Check(&[]),
        &CI_WORDS,
    ) else {
        panic!("refused a policy that reads")
    };
    assert_eq!(
        read.declarations,
        timber_seams::Declarations::one_component()
    );
    assert!(matches!(
        read.installations[0].target,
        Some(FoundTarget::Bound(_))
    ));
}

// Requirement: timber check refuses an installation that reads a key where
// the policy holds no `[secrets]`

/// `github`, a GitHub release that `by` runs, and `live` of the target
/// `fake`, which nothing runs, each naming one credential, which
/// `github-actions` gives where it runs the installation. The target reads
/// `credential` too, which a release in a job is given.
fn a_release_and_a_site(by: AppliedBy) -> Judging {
    let release = DeclaredInstallation {
        applied_by: Some(by),
        ..installation("github", "beta", table("github_release", json!({})))
    };
    let judging = Judging::of([
        release,
        installation("live", "stable", fake(json!({ "at": "live" }))),
    ]);
    judging.target.reads(["at", "credential"]);
    for name in ["github", "live"] {
        judging
            .target
            .credentials(&InstallationName::new(name), ["A_KEY"]);
    }
    judging
        .target
        .credentials_given_by(AppliedBy::Ci("github-actions".into()));
    judging
}

#[test]
fn a_key_with_no_store_is_refused_but_for_a_release_in_a_job() {
    let judging = a_release_and_a_site(AppliedBy::Ci("github-actions".into()));
    let refused = judging.refused(None);
    assert_eq!(refused.len(), 1, "{refused:?}");
    for named in ["web/live", "[secrets]", "store", "sign_in", "timber init"] {
        assert!(what(&refused[0]).contains(named), "{refused:?}");
    }
    assert_eq!(judging.refused(Some("live")), refused, "other words");
    assert_eq!(
        judging.read(Some("github")),
        read(&[("github", true), ("live", true)])
    );
}

#[test]
fn a_release_that_a_host_runs_reads_a_key() {
    let judging = a_release_and_a_site(AppliedBy::Kind("timber/apply".into()));
    let refused = judging.refused(None);
    assert_eq!(refused.len(), 2, "{refused:?}");
    assert!(what(&refused[0]).contains("web/github"), "{refused:?}");
    assert_eq!(judging.refused(Some("github")), refused[..1]);
}

#[test]
fn a_store_opened_by_no_sign_in_is_one() {
    let judging = a_release_and_a_site(AppliedBy::Kind("timber/apply".into()));
    let secrets = Secrets::new("awssm://eu-west-1", vec![]).unwrap();
    judging.policy.names_secrets(secrets);
    assert_eq!(
        judging.read(None),
        read(&[("github", true), ("live", true)])
    );
}

/// What cannot be read of `[secrets]` is its own refusal, and says nothing
/// of the installations that read a key.
#[test]
fn a_store_that_cannot_be_read_is_refused_once() {
    let judging = a_release_and_a_site(AppliedBy::Kind("timber/apply".into()));
    judging.policy.fault(
        PolicyOp::Secrets,
        Fault::Unreadable(WORDS.into()),
        Times::Once,
    );
    assert_eq!(judging.refused(None).len(), 1);
}
