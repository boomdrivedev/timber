//! Jira told of deploys over the stand-in: what its deployment holds, what
//! is not sent, and what the run says.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use timber_fakes::FakeStore;
use timber_seams::{
    ChannelName, ComponentName, CredentialName, Ended, Failure, Fingerprint, InstallationAddress,
    InstallationId, InstallationName, IssueKey, Seam, SeamError, SeamResult, Secret, Source, Step,
    TargetProfile, Tools, Verified, Version,
};

use super::*;
use crate::profiles::jira::stand_in::{Jira as Site, CLIENT, SITE};
use crate::profiles::run::stand_in::StandIn;
use crate::profiles::tools::tests::{bound, inactive, Paused};
use crate::profiles::tools::Tellers;
use DeployState::{Started, Succeeded};

const RUN: &str = "https://github.com/acme/site/actions/runs/7";
const HOME: &str = "https://acme.example";

fn issues(keys: &[&str]) -> SeamResult<Vec<IssueKey>> {
    Ok(keys.iter().map(|key| key.parse().unwrap()).collect())
}

/// The deploy of `version` of `site` to `site/<name>`, the `number`th move
/// of `stable`, at an address.
fn deploy(name: &str, version: &str, number: u64) -> Deploy {
    let version = Verified::new(
        timber_seams::Digest::of(version.as_bytes()),
        Version::new(version),
        format!("site-v{version}"),
        Source::new(Seam::Store, "fake"),
    );
    Deploy {
        installation: InstallationId {
            component: Some(ComponentName::new("site")),
            name: InstallationName::new(name),
        },
        channel: ChannelName::new("stable"),
        number,
        address: Some(InstallationAddress::new(HOME)),
        version: version.with_issues(issues(&["SHOP-9", "SHOP-142"])),
    }
}

fn production() -> Deploy {
    deploy("production", "1.2.0", 4)
}

/// `jira`, as a repository that defines none turns it on.
fn jira() -> ToolTold {
    ToolTold {
        integration: IntegrationName::new("jira"),
        adapter: TargetProfile::new(NAME),
        credential: CredentialName::of("JIRA_DEPLOYS").ok(),
        definition: None,
        settings: [("site".to_string(), format!("https://{SITE}"))].into(),
        pass_env: Vec::new(),
        installations: vec![],
    }
}

fn given(text: &str) -> Given {
    Given::none().with(
        CredentialName::of("JIRA_DEPLOYS").unwrap(),
        Secret::new(text.as_bytes().to_vec()),
        Fingerprint::new("a fingerprint"),
    )
}

fn failed() -> DeployState {
    let installation = production().installation;
    let not = SeamError::unreadable(
        &Source::new(Seam::Target, "a profile"),
        "deploy",
        Some("the target's own words".into()),
    );
    let not = not.ended(Some(Ended::Code(3)));
    DeployState::Failed {
        why: Failure::at(&installation, Step::Apply, &not),
    }
}

/// Jira, and the tellers of one run over it.
struct World {
    site: Site,
    tools: Tellers,
    clock: Paused,
    lines: Rc<RefCell<Vec<String>>>,
}

impl World {
    fn new() -> World {
        World::run_at(Site::with(&["SHOP-9", "SHOP-142"]), Some(RUN))
    }

    /// A run at the address `run`.
    fn run_at(site: Site, run: Option<&str>) -> World {
        let (bound, clock, lines) = bound(&FakeStore::new());
        let tools = Tellers::new(Bound {
            jira: site.client(),
            run: run.map(str::to_string),
            ..bound
        });
        World {
            site,
            tools,
            clock,
            lines,
        }
    }

    /// Each of `states` told of `deploy`, and what each answered.
    fn tell(&self, deploy: &Deploy, states: &[DeployState]) -> Vec<Result<(), String>> {
        let key = || Ok(given(CLIENT));
        let telling = self.tools.open(&jira(), deploy, &key);
        let mut telling = telling.unwrap_or_else(|why| panic!("{why}"));
        states.iter().map(|state| telling.tell(state)).collect()
    }

    fn told(&self, deploy: &Deploy, states: &[DeployState]) {
        for told in self.tell(deploy, states) {
            told.unwrap_or_else(|why| panic!("{why}"));
        }
    }

    /// Why Jira is told nothing of `deploy`, once no key was read and it was
    /// asked nothing.
    fn left_out(&self, deploy: &Deploy) -> String {
        let read = Cell::new(false);
        let key = || {
            read.set(true);
            Ok(given(CLIENT))
        };
        let why = self.tools.open(&jira(), deploy, &key).err();
        assert!(!read.get(), "a key was read");
        assert!(self.site.asked().is_empty(), "Jira was asked");
        why.expect("Jira is told")
    }

    /// The deployments that Jira holds, in order of their numbers.
    fn held(&self) -> Vec<Value> {
        let mut held: Vec<Value> = self.site.holds().deployments.values().cloned().collect();
        held.sort_by_key(|held| held["deploymentSequenceNumber"].as_u64());
        held
    }

    /// Each deployment as it was sent, in order.
    fn sent(&self) -> Vec<Value> {
        let asked = self.site.asked();
        let sent = asked.iter().filter(|asked| asked.path.ends_with("/bulk"));
        let body = |body: &[u8]| serde_json::from_slice::<Value>(body).unwrap();
        sent.map(|asked| body(&asked.body)["deployments"][0].take())
            .collect()
    }
}

// Requirement: A deploy with no address is not told to Jira

#[test]
fn left_out_where_the_installation_names_no_address() {
    let mut deploy = production();
    deploy.address = None;
    let why = World::new().left_out(&deploy);
    assert_eq!(
        why,
        "Jira shows no deploy of site/production, since it names no `address`"
    );
}

// Scenario: An address inside a network

#[test]
fn left_out_is_no_deploy_whose_address_not_everyone_can_open() {
    let world = World::run_at(Site::with(&["SHOP-9"]), None);
    let mut deploy = production();
    deploy.address = Some(InstallationAddress::new("https://deneb.internal"));
    world.told(&deploy, &[Started]);
    assert_eq!(world.held()[0]["url"], "https://deneb.internal");
}

// Requirement: A deploy whose version has no issue is not told to Jira

#[test]
fn left_out_where_no_commit_names_an_issue() {
    let mut deploy = deploy("production", "1.2.1", 5);
    deploy.version = deploy.version.with_issues(issues(&[]));
    let why = World::new().left_out(&deploy);
    assert_eq!(why, "the commits of 1.2.1 name no issue");
}

#[test]
fn left_out_where_the_commits_cannot_be_read_names_the_commit() {
    let history = Source::new(Seam::History, "git");
    let not = SeamError::unreadable(&history, "commit 4f2a", None);
    let mut deploy = production();
    deploy.version = deploy.version.with_issues(Err(not));
    let why = World::new().left_out(&deploy);
    assert!(why.contains("commit 4f2a"), "{why}");
    assert!(!why.contains("name no issue"), "{why}");
}

/// The repository's own `jira` is told by its program, and timber's code
/// asks Jira nothing.
#[test]
fn left_out_of_timbers_code_where_the_repository_defines_jira() {
    let (store, site) = (FakeStore::new(), Site::with(&["SHOP-9"]));
    let tools = Tellers::new(Bound {
        jira: site.client(),
        ..bound(&store).0
    });
    let program = StandIn::quiet("announce");
    let own = ToolTold {
        definition: Some(json!({ "program": ["announce"] })),
        ..jira()
    };
    let deploy = crate::profiles::tools::tests::deploy(&store);
    let opened = tools.open(&own, &deploy, &|| Ok(Given::none()));
    opened.unwrap().tell(&Started).unwrap();
    assert_eq!(program.calls().len(), 1);
    assert!(site.asked().is_empty(), "Jira was asked");
}

// Requirement: Jira gets one deployment for each move that is deployed

// Scenario: A deploy in a job

#[test]
fn deployment_names_the_component_the_version_the_installation_and_the_issues() {
    let world = World::new();
    world.told(&production(), &[Started, Succeeded]);
    let held = world.held();
    assert_eq!(held.len(), 1);
    let held = &held[0];
    let place = &held["environment"]; // boom: allow environment
    for (member, text) in [
        (&held["displayName"], "site 1.2.0"),
        (&held["label"], "1.2.0"),
        (&held["url"], RUN),
        (&held["description"], "site/production runs 1.2.0"),
        (&held["state"], "successful"),
        (&held["pipeline"]["displayName"], "site stable"),
        (&place["displayName"], "site/production"),
        (&place["type"], "production"),
    ] {
        assert_eq!(member, text);
    }
    assert_eq!(held["deploymentSequenceNumber"], 4);
    let associations = json!([{
        "associationType": "issueIdOrKeys",
        "values": ["SHOP-9", "SHOP-142"],
    }]);
    assert_eq!(held["associations"], associations);
    let states: Vec<Value> = world
        .sent()
        .iter()
        .map(|sent| sent["state"].clone())
        .collect();
    assert_eq!(states, ["in_progress", "successful"]);
    assert!(world.lines.borrow().is_empty());
}

// Scenario: The same move deployed again

#[test]
fn deployment_of_one_move_deployed_twice_is_one() {
    let site = Site::with(&["SHOP-9"]);
    let first = World::run_at(site, Some(RUN));
    first.told(&production(), &[Started, failed()]);
    assert_eq!(first.held()[0]["state"], "failed");
    // The stand-in's clock does not run, so the second run is numbered as
    // one of a moment later is.
    for held in first.site.holds().deployments.values_mut() {
        held["updateSequenceNumber"] = json!(1);
    }
    let second = World::run_at(
        first.site,
        Some("https://github.com/acme/site/actions/runs/8"),
    );
    second.told(&production(), &[Started, Succeeded]);
    let held = second.held();
    assert_eq!(held.len(), 1);
    assert_eq!(held[0]["state"], "successful");
}

// Scenario: Back to a version deployed before

#[test]
fn deployment_of_a_move_back_is_later_than_the_one_it_left() {
    let world = World::new();
    for (version, number) in [("1.1.0", 1), ("1.2.0", 2), ("1.1.0", 3)] {
        world.told(
            &deploy("production", version, number),
            &[Started, Succeeded],
        );
    }
    let held = world.held();
    let labels: Vec<&Value> = held.iter().map(|held| &held["label"]).collect();
    assert_eq!(labels, ["1.1.0", "1.2.0", "1.1.0"]);
}

// Requirement: The deployment's state follows the deploy

// Scenario: A deploy that fails

#[test]
fn deployment_that_failed_holds_timbers_own_line_and_no_word_of_the_target() {
    let world = World::new();
    world.told(&production(), &[Started, failed()]);
    let held = &world.held()[0];
    assert_eq!(held["state"], "failed");
    assert_eq!(
        held["description"],
        "the target's apply ended with exit code 3 (site/production)"
    );
    assert_eq!(held["url"], RUN);
    for asked in world.site.asked() {
        let body = String::from_utf8(asked.body).unwrap();
        assert!(!body.contains("the target's own words"), "{body}");
    }
}

// Scenario: The end alone not taken

#[test]
fn deployment_whose_end_is_not_taken_is_said_to_show_as_started() {
    let world = World::new();
    let key = || Ok(given(CLIENT));
    let deploy = production();
    let mut telling = world.tools.open(&jira(), &deploy, &key).ok().unwrap();
    telling.tell(&Started).unwrap();
    world.site.fails_each("/bulk", 503, "");
    let why = telling.tell(&Succeeded).unwrap_err();
    assert_eq!(
        why,
        "the deployment: 503 Service Unavailable; it still shows the deploy as started"
    );
    assert_eq!(world.clock.waited(), [1, 2, 4, 8, 16]);
}

// Requirement: A deploy that never started is not in Jira

#[test]
fn deployment_of_a_deploy_that_never_started_is_not_sent() {
    let world = World::new();
    world.told(&production(), &[Started, Succeeded]);
    let (held, asked) = (world.held(), world.site.asked().len());
    world.told(&production(), &[failed()]);
    assert_eq!(world.held(), held);
    assert_eq!(world.site.asked().len(), asked, "Jira was asked");
    assert_eq!(
        *world.lines.borrow(),
        [
            "timber apply: jira was told nothing of the deploy of 1.2.0 to site/production: the \
             deploy did not start"
        ]
    );
}

// Requirement: Jira shows what kind of installation it is by its name

#[test]
fn deployment_has_the_kind_that_the_installation_is_named_for() {
    let world = World::new();
    let mut ids = Vec::new();
    for (name, kind) in [
        ("development", "development"),
        ("testing", "testing"),
        ("staging", "staging"),
        ("production", "production"),
        ("eu-west", "unmapped"),
    ] {
        world.told(&deploy(name, "1.2.0", 4), &[Started]);
        let place = world.sent().pop().unwrap()["environment"].take(); // boom: allow environment
        assert_eq!(place["type"], kind);
        assert_eq!(place["displayName"], format!("site/{name}"));
        ids.push(place["id"].clone());
    }
    ids.dedup();
    assert_eq!(ids.len(), 5, "two installations have one id");
}

// Requirement: A state that is told twice changes nothing

// Scenario: An answer lost on the way

#[test]
fn twice_sent_since_its_answer_was_lost_is_one_with_one_number() {
    let world = World::new();
    world.site.loses_answer_to_write(2);
    world.told(&production(), &[Started, Succeeded]);
    let sent = world.sent();
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[1], sent[2]);
    assert_eq!(world.held(), [sent[1].clone()]);
}

/// The clock of a unit test stands still, and each state is numbered above
/// the one before.
#[test]
fn twice_is_no_number_of_two_states_though_the_clock_stands_still() {
    let world = World::new();
    world.told(&production(), &[Started, Succeeded, failed()]);
    let numbers: Vec<u64> = world
        .sent()
        .iter()
        .map(|sent| sent["updateSequenceNumber"].as_u64().unwrap())
        .collect();
    let first = crate::clock::MOMENT * 1_000;
    assert_eq!(numbers, [first, first + 1, first + 2]);
}

// Scenario: A report made again

#[test]
fn twice_told_that_it_succeeded_is_one_deployment() {
    let world = World::new();
    world.told(&production(), &[Started, Succeeded]);
    world.told(&production(), &[Succeeded]);
    assert_eq!(world.held().len(), 1);
    assert_eq!(world.held()[0]["state"], "successful");
}

#[test]
fn twice_or_once_jira_is_read_for_its_clouds_id_alone() {
    let world = World::new();
    world.site.fails(3, 503, "");
    world.told(&production(), &[Started, Succeeded]);
    let asked = world.site.asked();
    let read = asked.iter().filter(|asked| asked.method == "GET");
    let read: Vec<&str> = read.map(|asked| asked.path.as_str()).collect();
    assert_eq!(read, [format!("/{SITE}/_edge/tenant_info")]);
}

// Scenario: Keys that are no issue

#[test]
fn unknown_issues_alone_are_said_once_and_end_the_telling() {
    let world = World::new();
    let mut deploy = production();
    deploy.version = deploy.version.with_issues(issues(&["SHA-256", "UTF-8"]));
    world.told(&deploy, &[Started, Succeeded]);
    assert_eq!(world.sent().len(), 1);
    assert!(world.clock.waited().is_empty());
    assert!(world.held().is_empty());
    assert_eq!(
        *world.lines.borrow(),
        [
            "timber apply: jira was told nothing of the deploy of 1.2.0 to site/production: Jira \
             knows none of SHA-256, UTF-8"
        ]
    );
}

#[test]
fn unknown_issues_beside_a_known_one_leave_the_deployment_on_that_one() {
    let world = World::new();
    let mut deploy = production();
    deploy.version = deploy.version.with_issues(issues(&["SHOP-9", "UTF-8"]));
    world.told(&deploy, &[Started, Succeeded]);
    assert_eq!(world.held()[0]["state"], "successful");
    assert!(world.lines.borrow().is_empty());
}

/// A deployment that Jira rejects for another reason is tried again for the
/// minute, and told in Jira's words.
#[test]
fn unknown_reasons_are_tried_for_the_minute() {
    let rejected = json!({
        "acceptedDeployments": [],
        "rejectedDeployments": [{ "key": {}, "errors": [{ "message": "the label is wrong" }] }],
        "unknownIssueKeys": ["SHOP-9"],
    });
    for (status, body, words) in [
        (
            202,
            rejected.to_string(),
            "Jira did not take it: the label is wrong",
        ),
        (429, String::new(), "429 Too Many Requests"),
        (
            400,
            r#"[{"message":"no state"}]"#.to_string(),
            "400 Bad Request: no state",
        ),
    ] {
        let world = World::new();
        world.site.fails_each("/bulk", status, &body);
        let told = world.tell(&production(), &[Started]).remove(0);
        assert_eq!(told, Err(format!("the deployment: {words}")));
        assert_eq!(world.clock.waited(), [1, 2, 4, 8, 16]);
    }
}

// Scenario: A version of 520 issues

#[test]
fn unknown_or_not_issues_above_five_hundred_are_left_out_and_said() {
    let world = World::new();
    let named = (1..=520).map(|number| format!("SHOP-{number}").parse());
    let mut deploy = production();
    deploy.version = deploy
        .version
        .with_issues(Ok(named.map(Result::unwrap).collect()));
    world.told(&deploy, &[Started, Succeeded]);
    let values = world.held()[0]["associations"][0]["values"].take();
    let values = values.as_array().unwrap();
    assert_eq!((values.len(), &values[499]), (500, &json!("SHOP-500")));
    let lines = world.lines.borrow();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("20 were left out"), "{}", lines[0]);
}

// Requirement: Jira is told with the site's own OAuth credential

/// One token serves the apply, and only Atlassian's own host is sent the
/// client's id and secret, or a token.
#[test]
fn key_reaches_one_host_and_is_traded_once() {
    let world = World::new();
    world.told(&production(), &[Started, Succeeded]);
    let asked = world.site.asked();
    let paths: Vec<&str> = asked.iter().map(|asked| asked.path.as_str()).collect();
    let bulk = format!(
        "/{API}/jira/deployments/0.1/cloud/{}/bulk",
        crate::profiles::jira::stand_in::CLOUD
    );
    let token = format!("/{API}/oauth/token");
    let tenant = format!("/{SITE}/_edge/tenant_info");
    assert_eq!(paths, [&tenant, &token, &bulk, &bulk]);
    assert_eq!(asked[0].header("authorization"), None);
    assert!(asked[0].body.is_empty());
}

#[test]
fn key_is_traded_again_once_its_token_is_over() {
    let world = World::new();
    let key = || Ok(given(CLIENT));
    let deploy = production();
    let mut telling = world.tools.open(&jira(), &deploy, &key).ok().unwrap();
    telling.tell(&Started).unwrap();
    world.site.holds().end_tokens();
    telling.tell(&Succeeded).unwrap();
    assert_eq!(world.held()[0]["state"], "successful");
    assert!(world.clock.waited().is_empty(), "it was a failed try");
}

// Scenario: A key of another form

#[test]
fn key_of_another_form_is_named_by_its_form_and_sent_nowhere() {
    let world = World::new();
    let opened = world
        .tools
        .open(&jira(), &production(), &|| Ok(given("held-secret")));
    let why = opened.err().unwrap();
    assert_eq!(
        why,
        "its key JIRA_DEPLOYS: it is not of the form <client id>:<client secret>"
    );
    assert!(world.site.asked().is_empty());
}

// Scenario: Jira repeats the key

#[test]
fn key_and_token_that_jira_repeats_are_in_no_line() {
    let (id, secret) = CLIENT.split_once(':').unwrap();
    for held in [id, secret, "client-token-1", r"client\u002dsecret"] {
        for (status, body) in [
            (200, json!({ "unknownIssueKeys": "held" })),
            (401, json!([{ "message": "held" }])),
            (403, json!([{ "message": "held" }])),
            (
                202,
                json!({ "rejectedDeployments": [{ "errors": [{ "message": "held" }] }] }),
            ),
        ] {
            let world = World::new();
            let body = body.to_string().replace("held", &format!("no {held}"));
            world.site.fails_each("/bulk", status, &body);
            let why = world.tell(&production(), &[Started]).remove(0).unwrap_err();
            for text in [id, secret, "client-token"] {
                assert!(!why.contains(text), "{why}");
            }
            assert!(why.contains("not shown"), "{why}");
        }
    }
}

// Requirement: Jira is not told that a version is inactive

#[test]
fn inactive_is_sent_nowhere_and_said_nowhere() {
    let world = World::new();
    let states = [Started, Succeeded, inactive(issues(&["SHOP-9"]))];
    world.told(&production(), &states[..2]);
    let asked = world.site.asked().len();
    let world = World::new();
    world.told(&production(), &states);
    assert_eq!(world.site.asked().len(), asked);
    let [held] = <[Value; 1]>::try_from(world.held()).unwrap();
    assert_eq!(held["state"], "successful");
    assert!(world.lines.borrow().is_empty(), "{:?}", world.lines);
}
