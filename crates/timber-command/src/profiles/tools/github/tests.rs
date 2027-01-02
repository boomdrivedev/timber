//! Which address GitHub is told of, and what it holds after each state of a
//! deploy, over a scripted GitHub.

use std::cell::Cell;
use std::time::Duration;

use timber_fakes::FakeStore;
use timber_seams::{
    ComponentName, DeployState, Failure, InstallationAddress, InstallationId, InstallationName,
    IntegrationName, TargetProfile, ToolTold, Tools,
};

use super::address::anyone_can_open;
use super::gh::Payload;
use super::scripted::{Scripted, Wrong};
use super::*;
use crate::profiles::run::stand_in::StandIn;
use crate::profiles::tools::tests::{bound, deploy, inactive, tellers};

// Requirement: Only an installation that anyone can open is shown on GitHub

#[test]
fn address_of_a_public_host_is_one_that_anyone_can_open() {
    for host in [
        "acme.example",
        "ACME.example.",
        "acme.example:8443",
        "contest.example",
        "local.example",
        "93.184.215.14",
        "[2606:2800:21f:cb07:6820:80da:af6b:8b2c]",
    ] {
        assert!(anyone_can_open(&format!("https://{host}")), "{host}");
    }
}

#[test]
fn address_of_one_host_or_one_network_is_not() {
    for host in [
        "site.localhost",
        "localhost",
        "buildbox",
        "buildbox.",
        "printer.local",
        "api.internal",
        "site.test",
        "nas.home.arpa",
        "NAS.Home.Arpa.",
        "127.0.0.1",
        "10.0.0.8",
        "172.16.4.1",
        "192.168.1.9",
        "169.254.169.254",
        "100.64.0.7",
        "0.0.0.0",
        "[::1]",
        "[fd00::8]",
        "[fe80::1]",
        "[::ffff:10.0.0.8]",
        "[2001:db8::1]",
    ] {
        assert!(!anyone_can_open(&format!("https://{host}")), "{host}");
    }
}

// Requirement: GitHub gets one deployment of the version's tag for each
// deploy

const OF: &str = "site-production";
const RUN: &str = "https://github.com/acme/site/actions/runs/7";

/// GitHub told of `1.2.0` on `site/production` from `stable`, in a run.
fn telling(github: &Scripted) -> Github<'static> {
    let store = FakeStore::new();
    let bound = Bound {
        run: Some(RUN.into()),
        ..bound(&store).0
    };
    let backend = github.clone();
    let deploy = deploy(&store);
    let address = shown(&deploy).unwrap();
    Github::over(&bound, &deploy, address, Box::new(backend))
}

fn told(github: &mut Github<'_>, state: &DeployState) -> Result<(), String> {
    github.told(state, &|| Duration::from_secs(60))
}

fn payload(version: &str) -> Payload {
    Payload {
        drive: "drv_home".into(),
        component: "site".into(),
        installation: "production".into(),
        channel: "stable".into(),
        version: version.into(),
    }
}

fn failed_to(name: &str) -> DeployState {
    let installation = InstallationId {
        component: Some(ComponentName::new("site")),
        name: InstallationName::new(name),
    };
    DeployState::Failed {
        why: Failure::unreported(&installation),
    }
}

fn failed() -> DeployState {
    failed_to("production")
}

#[test]
fn deployment_is_one_of_the_versions_tag_and_follows_the_deploy() {
    let github = Scripted::default();
    let mut telling = telling(&github);
    told(&mut telling, &DeployState::Started).unwrap();
    told(&mut telling, &DeployState::Succeeded).unwrap();
    let new = New {
        tag: "site-v1.2.0".into(),
        of: OF.into(),
        payload: payload("1.2.0"),
        auto_merge: false,
        required_contexts: [],
    };
    assert_eq!(github.made(), [new]);
    let status = |state, address: Option<&str>| Status {
        state,
        log_url: Some(RUN.into()),
        address: address.map(str::to_string),
        ..Status::default()
    };
    assert_eq!(
        github.statuses(1),
        [
            status("in_progress", None),
            status("success", Some("https://acme.example"))
        ]
    );
}

#[test]
fn deployment_that_failed_says_why_in_140_characters() {
    let github = Scripted::default();
    let mut telling = telling(&github);
    told(&mut telling, &DeployState::Started).unwrap();
    told(&mut telling, &failed()).unwrap();
    assert_eq!(github.states(), ["FAILURE"]);
    let last = github.statuses(1).pop().unwrap();
    let line = "the deploy ended with no recorded report (site/production)";
    assert_eq!(last.description.as_deref(), Some(line));
    assert_eq!(last.log_url.as_deref(), Some(RUN));

    told(&mut telling, &failed_to(&"é".repeat(200))).unwrap();
    let last = github.statuses(1).pop().unwrap();
    let cut = format!(
        "the deploy ended with no recorded report (site/{}",
        "é".repeat(93)
    );
    assert_eq!(last.description, Some(cut));
}

#[test]
fn deployment_whose_answer_was_lost_is_used_and_no_second_is_made() {
    let github = Scripted::default();
    github.goes_wrong(Wrong::Lost);
    let mut telling = telling(&github);
    assert!(told(&mut telling, &DeployState::Started).is_err());
    told(&mut telling, &DeployState::Started).unwrap();
    assert_eq!(github.made().len(), 1);
    assert_eq!(github.states(), ["IN_PROGRESS"]);
}

#[test]
fn deployment_whose_status_was_refused_is_given_it_at_the_next_try() {
    let github = Scripted::default();
    github.goes_wrong(Wrong::Status);
    let mut telling = telling(&github);
    assert!(told(&mut telling, &DeployState::Started).is_err());
    told(&mut telling, &DeployState::Started).unwrap();
    assert_eq!(github.made().len(), 1);
    assert_eq!(github.states(), ["IN_PROGRESS"]);
}

// Requirement: A state with no deployment of its own apply finds or makes
// one

#[test]
fn deployment_refused_before_it_started_is_one_of_its_own() {
    let github = Scripted::default();
    github.holds(OF, "site-v1.2.0", Some(payload("1.2.0")), "ACTIVE");
    told(&mut telling(&github), &failed()).unwrap();
    assert_eq!(github.states(), ["ACTIVE", "FAILURE"]);
}

#[test]
fn deployment_of_a_report_made_again_is_the_versions_newest() {
    let github = Scripted::default();
    github.holds(OF, "site-v1.2.0", Some(payload("1.2.0")), "INACTIVE");
    github.holds(OF, "site-v1.2.0", Some(payload("1.2.0")), "FAILURE");
    told(&mut telling(&github), &DeployState::Succeeded).unwrap();
    assert_eq!(github.states(), ["INACTIVE", "ACTIVE"]);
    assert!(github.made().is_empty());
}

#[test]
fn deployment_that_is_active_already_is_given_no_status() {
    let github = Scripted::default();
    github.holds(OF, "site-v1.2.0", Some(payload("1.2.0")), "ACTIVE");
    told(&mut telling(&github), &DeployState::Succeeded).unwrap();
    assert!(github.statuses(1).is_empty() && github.made().is_empty());
}

#[test]
fn deployment_that_github_lacks_is_made_once_it_succeeded() {
    let github = Scripted::default();
    told(&mut telling(&github), &DeployState::Succeeded).unwrap();
    assert_eq!(github.states(), ["ACTIVE"]);
}

// Requirement: A newer deploy makes the earlier ones inactive

#[test]
fn deployment_that_succeeded_leaves_the_earlier_ones_inactive_and_others_as_they_are() {
    let github = Scripted::default();
    let other = |change: fn(&mut Payload)| {
        let mut theirs = payload("1.1.0");
        change(&mut theirs);
        Some(theirs)
    };
    let tag = "site-v1.1.0";
    github.holds(OF, tag, Some(payload("1.1.0")), "ACTIVE");
    github.holds(OF, tag, Some(payload("1.1.1")), "IN_PROGRESS");
    github.holds(OF, tag, Some(payload("1.1.2")), "FAILURE");
    github.holds(OF, tag, Some(payload("1.0.0")), "INACTIVE");
    github.holds(OF, tag, None, "ACTIVE");
    github.holds(OF, tag, other(|p| p.channel = "beta".into()), "ACTIVE");
    github.holds(OF, tag, other(|p| p.drive = "drv_other".into()), "ACTIVE");
    let mut telling = telling(&github);
    told(&mut telling, &DeployState::Started).unwrap();
    assert_eq!(
        github.states()[0],
        "ACTIVE",
        "inactive before the deploy ended"
    );
    told(&mut telling, &DeployState::Succeeded).unwrap();
    assert_eq!(
        github.states(),
        ["INACTIVE", "INACTIVE", "FAILURE", "INACTIVE", "ACTIVE", "ACTIVE", "ACTIVE", "ACTIVE"]
    );
    assert!(github.statuses(3).is_empty() && github.statuses(4).is_empty());
}

/// The earlier ones are inactive since `succeeded`, so the state asks nothing.
#[test]
fn deployment_replaced_is_told_by_no_request_of_its_own() {
    let github = Scripted::default();
    github.holds(OF, "site-v1.1.0", Some(payload("1.1.0")), "ACTIVE");
    let mut telling = telling(&github);
    told(&mut telling, &DeployState::Started).unwrap();
    told(&mut telling, &DeployState::Succeeded).unwrap();
    let held = (github.states(), github.statuses(1), github.statuses(2));
    github.goes_wrong(Wrong::Status);
    told(&mut telling, &inactive(Ok(vec![]))).unwrap();
    let after = (github.states(), github.statuses(1), github.statuses(2));
    assert_eq!(after, held);
}

#[test]
fn deployment_that_failed_leaves_the_one_before_active() {
    let github = Scripted::default();
    github.holds(OF, "site-v1.1.0", Some(payload("1.1.0")), "ACTIVE");
    let mut telling = telling(&github);
    told(&mut telling, &DeployState::Started).unwrap();
    told(&mut telling, &failed()).unwrap();
    assert_eq!(github.states(), ["ACTIVE", "FAILURE"]);
}

/// The first of two earlier ones is refused its status: the next try sets
/// it, and success is said once.
#[test]
fn deployment_left_active_by_a_failed_try_is_made_inactive_at_the_next() {
    let github = Scripted::default();
    github.holds(OF, "site-v1.1.0", Some(payload("1.1.0")), "ACTIVE");
    let mut telling = telling(&github);
    told(&mut telling, &DeployState::Started).unwrap();
    assert!(!telling.shows_the_end());
    telling.active = true;
    github.goes_wrong(Wrong::Status);
    assert!(told(&mut telling, &DeployState::Succeeded).is_err());
    assert!(telling.shows_the_end(), "it is shown as active");
    told(&mut telling, &DeployState::Succeeded).unwrap();
    assert_eq!(github.states()[0], "INACTIVE");
    assert_eq!(github.statuses(2).len(), 1);
}

#[test]
fn deployment_of_an_installation_no_one_can_open_is_not_asked_for() {
    let store = FakeStore::new();
    let tools = tellers(&store).0;
    let gh = StandIn::quiet("gh");
    let github = ToolTold {
        integration: IntegrationName::new(NAME),
        adapter: TargetProfile::new(NAME),
        credential: None,
        definition: None,
        settings: Default::default(),
        pass_env: Vec::new(),
        installations: vec![],
    };
    // What a job without its token and a table without a key both answer.
    let unasked = Cell::new(true);
    let key = || {
        unasked.set(false);
        Err("[integrations.github] names no credential".to_string())
    };
    let mut deploy = deploy(&store);
    for (address, words) in [
        (None, "since it names no `address`"),
        (
            Some("https://buildbox"),
            "since its address https://buildbox is",
        ),
    ] {
        deploy.address = address.map(InstallationAddress::new);
        let opened = tools.open(&github, &deploy, &key);
        let why = opened.err().expect("GitHub is told");
        assert!(
            why.contains("site/production") && why.contains(words),
            "{why}"
        );
    }
    assert!(unasked.get(), "a key was read for a deploy not shown");
    assert!(gh.calls().is_empty());
}
