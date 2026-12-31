//! The Jira target over the stand-in: its marks, its applies and refusals,
//! and the target group.

use std::cell::Cell;
use std::rc::Rc;

use base64::Engine as _;
use serde_json::Value;
use timber_seams::{
    utc_seconds, ChannelId, ChannelName, ComponentName, InstallationName, IssueKey, Version,
};

use super::marks::{key_of, Marker};
use super::*;
use crate::credentials::file::stand_in::given as handing;
use crate::profiles::jira::stand_in::{Jira, ACCOUNT, CLOUD, PROJECT, SITE};

const CREDENTIAL: &str = "JIRA_VERSIONS";
const DAY: u64 = 86_400;

fn repository(name: &str) -> RepositoryName {
    RepositoryName {
        owner: "acme".into(),
        name: name.into(),
    }
}

fn installation(name: &str) -> Installation {
    Installation {
        name: InstallationName::new(name),
        channel: ChannelId::new(Some(ComponentName::new("cli")), ChannelName::new("stable")),
        waits: false,
        settings: json!({
            "site": format!("https://{SITE}"),
            "project": PROJECT,
            "credential": CREDENTIAL,
        }),
    }
}

fn keys(issues: &[&str]) -> Vec<IssueKey> {
    issues.iter().map(|key| key.parse().unwrap()).collect()
}

fn index(version: &str) -> Digest {
    Digest::of(version.as_bytes())
}

/// The version `version` of `cli`, whose commits name `issues`.
fn version(version: &str, issues: &[&str]) -> Verified {
    Verified::new(
        index(version),
        Version::new(version),
        format!("cli-v{version}"),
        Source::new(Seam::Store, "fake"),
    )
    .with_issues(Ok(keys(issues)))
}

fn given() -> Given {
    handing(&[(CREDENTIAL, ACCOUNT)])
}

/// Jira, and the target of `acme/shop` over it, on 2026-12-25.
struct World {
    jira: Jira,
    target: JiraVersion,
    now: Rc<Cell<u64>>,
}

impl World {
    fn over(jira: Jira) -> World {
        let now = Rc::new(Cell::new(utc_seconds("2026-12-25T10:00:00Z").unwrap()));
        let clock = Rc::clone(&now);
        let target = JiraVersion::over(jira.client(), repository("shop"), move || clock.get());
        World { jira, target, now }
    }

    fn with(issues: &[&str]) -> World {
        World::over(Jira::with(issues))
    }

    fn try_apply(&self, version: &Verified) -> SeamResult<()> {
        self.target.apply(&installation("jira"), version, &given())
    }

    fn apply(&self, version: &Verified) {
        self.try_apply(version).unwrap_or_else(|e| panic!("{e}"));
    }

    fn report(&self) -> Running {
        let report = self.target.report(&installation("jira"), &given());
        report.unwrap_or_else(|e| panic!("{e}"))
    }

    fn note(&self) -> Option<String> {
        self.report().note
    }

    /// Why what runs is not read.
    fn unread(&self) -> String {
        let current = self.target.current(&installation("jira"), &given());
        let not = current.expect_err("what runs was read");
        assert!(matches!(not, SeamError::Unreadable(_)), "{not:?}");
        not.to_string()
    }

    /// Whether the version `name` is released, and on which day.
    fn released(&self, name: &str) -> Option<String> {
        let version = self.jira.version(name).expect("the project's version");
        version.released.then_some(version.day.unwrap_or_default())
    }

    /// The marker as the project holds it.
    fn marker(&self) -> Marker {
        let key = key_of(&repository("shop"), &installation("jira"));
        serde_json::from_value(self.jira.holds().properties[&key].clone()).unwrap()
    }
}

fn refused(answer: SeamResult<()>) -> String {
    match answer {
        Err(SeamError::Refused(refusal)) => refusal.said.unwrap(),
        other => panic!("answered {other:?}, not refused"),
    }
}

fn unreadable(answer: SeamResult<()>) -> String {
    match answer {
        Err(not @ SeamError::Unreadable(_)) => not.to_string(),
        other => panic!("answered {other:?}, not unreadable"),
    }
}

// Requirement: timber marks each Jira version that is its own

/// A line of timber's is read from the last place that has one, and no text
/// of a person's is read as one.
#[test]
fn marker_line_reads_back_from_a_persons_description() {
    let whose = Whose::of(&repository("shop"), &installation("jira"));
    let line = whose.line(&version("1.2.0", &[]));
    let text = format!("timber: acme/shop cli/jira 1.2.0 {}", index("1.2.0"));
    assert_eq!(line.to_string(), text);
    for person in ["", "Card payments", "timber: we cut trees", "one\n\ntwo"] {
        let description = line.in_description(person);
        assert!(description.starts_with(person), "{description}");
        assert_eq!(Line::read(&description), Some(line.clone()));
        assert_eq!(line.in_description(&description), description);
        let later = whose.line(&version("1.2.1", &[]));
        let description = later.in_description(&description);
        assert_eq!(Line::read(&description), Some(later));
        assert_eq!(description.matches("cli/jira").count(), 1);
    }
    let foreign = Whose::of(&repository("web"), &installation("jira"));
    assert!(whose.is_of(&line) && !foreign.is_of(&line));
}

// Requirement: What the installation runs is recorded in the project

#[test]
fn marker_is_a_property_named_for_the_repository_and_the_installation() {
    let key = key_of(&repository("shop"), &installation("jira"));
    assert_eq!(key.len(), "timber-".len() + 32);
    assert_ne!(key, key_of(&repository("web"), &installation("jira")));
    assert_ne!(key, key_of(&repository("shop"), &installation("other")));

    let world = World::with(&["SHOP-9"]);
    world.apply(&version("1.2.0", &["SHOP-9", "SHOP-10"]));
    assert_eq!(
        world.jira.holds().properties[&key],
        json!({
            "marker": "timber/jira/v1",
            "repository": "acme/shop",
            "component": "cli",
            "installation": "jira",
            "applied": {
                "index": index("1.2.0"),
                "version": "1.2.0",
                "tag": "cli-v1.2.0",
                "at": "2026-12-25T10:00:00Z",
                "sent": true,
                "unknown": ["SHOP-10"],
            },
        })
    );
}

// Scenario: Never applied

#[test]
fn marker_that_is_not_there_says_that_nothing_is_live() {
    let world = World::with(&[]);
    let current = world.target.current(&installation("jira"), &given());
    match current {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.what, "version live on installation jira of cli");
        }
        other => panic!("answered {other:?}, not absent"),
    }
}

/// Jira answers 404 for the property of a project that the account may not
/// see too.
#[test]
fn marker_of_a_project_that_is_not_seen_is_unread() {
    let world = World::with(&[]);
    let mut elsewhere = installation("jira");
    elsewhere.settings["project"] = json!("OTHER");
    let current = world.target.current(&elsewhere, &given());
    let not = current.expect_err("what runs was read");
    assert!(matches!(not, SeamError::Unreadable(_)), "{not:?}");
}

#[test]
fn marker_answers_what_was_applied_and_when() {
    let world = World::with(&["SHOP-9"]);
    world.apply(&version("1.2.0", &["SHOP-9"]));
    let running = world.report();
    assert_eq!(running.digest, index("1.2.0"));
    assert_eq!(running.converged_at, "2026-12-25T10:00:00Z");
    assert_eq!(running.note, None);
}

// Scenario: A version that was not sent

#[test]
fn marker_answers_a_version_that_was_not_sent() {
    let world = World::with(&[]);
    world.apply(&version("1.2.1", &[]));
    let current = world.target.current(&installation("jira"), &given());
    assert_eq!(current, Ok(index("1.2.1")));
}

// Scenario: Back after an apply that was cut off

#[test]
fn marker_of_an_apply_not_finished_is_unread_naming_the_version() {
    let world = World::with(&["SHOP-9", "SHOP-10"]);
    world.apply(&version("1.2.0", &["SHOP-9"]));
    // The marker, the version, its issue and its release are written, and
    // the last marker is not.
    world.jira.fails_write(5, 503, "");
    unreadable(world.try_apply(&version("1.3.0", &["SHOP-10"])));
    assert!(world.released("cli-v1.3.0").is_some());
    let said = world.unread();
    assert!(said.contains("1.3.0"), "{said}");
    assert_eq!(world.marker().applied.unwrap().index, index("1.2.0"));

    world.apply(&version("1.2.0", &["SHOP-9"]));
    assert_eq!(world.released("cli-v1.3.0"), None);
    assert_eq!(world.report().digest, index("1.2.0"));
}

/// A property of another form is never guessed at, and nothing is written.
#[test]
fn marker_of_another_form_is_unread_and_stops_an_apply() {
    let world = World::with(&["SHOP-9"]);
    world.apply(&version("1.2.0", &["SHOP-9"]));
    let key = key_of(&repository("shop"), &installation("jira"));
    let held = world.jira.holds().properties[&key].clone();
    for (member, value) in [
        ("marker", json!("timber/jira/v2")),
        ("installation", json!("other")),
        ("applied", json!("1.2.0")),
    ] {
        let mut other = held.clone();
        other[member] = value;
        world.jira.holds().properties.insert(key.clone(), other);
        assert!(world.unread().contains(&key));
        let writes = world.jira.writes().len();
        unreadable(world.try_apply(&version("1.3.0", &["SHOP-9"])));
        assert_eq!(world.jira.writes().len(), writes);
    }
}

// Requirement: Each version that the channel takes is a released version in Jira

// Scenario: A version with two issues

#[test]
fn release_ties_the_version_to_its_issues_and_then_releases_it() {
    let world = World::with(&["SHOP-9", "SHOP-142", "WEB-3"]);
    world.apply(&version("1.2.0", &["SHOP-9", "SHOP-142", "WEB-3"]));
    assert_eq!(world.released("cli-v1.2.0").as_deref(), Some("2026-12-25"));
    for key in ["SHOP-9", "SHOP-142"] {
        assert_eq!(world.jira.fixed_in(key), ["cli-v1.2.0"]);
    }
    let asked = world.jira.asked();
    assert!(asked.iter().all(|asked| !asked.path.contains("WEB-3")));
    let writes = world.jira.writes();
    let ends: Vec<&str> = writes
        .iter()
        .filter_map(|w| w.path.rsplit('/').next())
        .collect();
    let marker = key_of(&repository("shop"), &installation("jira"));
    let version = "10000";
    assert_eq!(
        ends,
        [&marker, "version", "SHOP-9", "SHOP-142", version, &marker]
    );
    let quiet = writes.iter().filter(|w| w.path.contains("/issue/"));
    assert!(quiet
        .clone()
        .all(|w| w.query("notifyUsers") == Some("false")));
}

// Scenario: An issue with another fix version

#[test]
fn release_keeps_a_persons_fix_version() {
    let world = World::with(&["SHOP-9"]);
    world.jira.made_by_hand("Spring", "", false);
    let spring = world.jira.version("Spring").unwrap();
    let mut holds = world.jira.holds();
    let issue = holds.issues.get_mut("SHOP-9").unwrap();
    issue.fix_versions.push(spring.id.clone());
    drop(holds);
    world.apply(&version("1.2.0", &["SHOP-9"]));
    assert_eq!(world.jira.fixed_in("SHOP-9"), ["Spring", "cli-v1.2.0"]);
    assert_eq!(world.jira.version("Spring"), Some(spring));
}

// Scenario: A version made ahead by hand

#[test]
fn release_takes_over_a_version_made_by_hand() {
    let world = World::with(&["SHOP-9"]);
    world
        .jira
        .made_by_hand("cli-v1.2.0", "Card payments", false);
    world.apply(&version("1.2.0", &["SHOP-9"]));
    let held = world.jira.version("cli-v1.2.0").unwrap();
    assert!(held.released);
    let line = format!("timber: acme/shop cli/jira 1.2.0 {}", index("1.2.0"));
    assert_eq!(held.description, format!("Card payments\n{line}"));
    assert_eq!(world.jira.holds().versions.len(), 1);
}

// Scenario: Two repositories with one tag

#[test]
fn release_of_another_repositorys_version_is_refused_with_nothing_written() {
    let world = World::with(&["SHOP-9"]);
    world.apply(&version("1.2.0", &["SHOP-9"]));
    let (held, writes) = (world.jira.version("cli-v1.2.0"), world.jira.writes().len());
    let web = JiraVersion::over(world.jira.client(), repository("web"), || 0);
    let said = refused(web.apply(
        &installation("jira"),
        &version("1.2.0", &["SHOP-9"]),
        &given(),
    ));
    assert!(said.contains("cli-v1.2.0"), "{said}");
    assert!(said.contains("cli/jira in acme/shop"), "{said}");
    assert_eq!(world.jira.version("cli-v1.2.0"), held);
    assert_eq!(world.jira.writes().len(), writes);
}

#[test]
fn release_of_an_archived_version_is_refused_with_nothing_written() {
    let world = World::with(&["SHOP-9"]);
    world.jira.made_by_hand("cli-v1.2.0", "", false);
    world.jira.holds().versions[0].archived = true;
    let said = refused(world.try_apply(&version("1.2.0", &["SHOP-9"])));
    assert!(said.contains("cli-v1.2.0"), "{said}");
    assert!(said.contains("archived"), "{said}");
    assert!(world.jira.writes().is_empty());
}

// Scenario: Jira's own words

#[test]
fn release_that_jira_refuses_is_told_in_its_words() {
    let world = World::with(&["SHOP-9"]);
    let words = r#"{"errorMessages":["Field 'fixVersions' cannot be set"]}"#;
    world.jira.fails_write(3, 400, words);
    let said = refused(world.try_apply(&version("1.2.0", &["SHOP-9"])));
    assert!(said.contains("SHOP-9"), "{said}");
    assert!(
        said.ends_with("400 Bad Request: Field 'fixVersions' cannot be set"),
        "{said}"
    );
    assert_eq!(world.released("cli-v1.2.0"), None);
}

// Scenario: Jira repeats the key

#[test]
fn release_that_is_refused_with_the_key_shows_neither_side_of_it() {
    let world = World::with(&["SHOP-9"]);
    let (email, token) = ACCOUNT.split_once(':').unwrap();
    for words in [email, token, r"account\u002dtoken"] {
        let words = format!(r#"{{"errorMessages":["denied for {words}"]}}"#);
        world.jira.fails_write(1, 400, &words);
        let said = refused(world.try_apply(&version("1.2.0", &["SHOP-9"])));
        assert!(said.contains("400 Bad Request"), "{said}");
        assert!(said.contains("its text is not shown"), "{said}");
        assert!(!said.contains(email) && !said.contains(token), "{said}");
    }
}

/// One that was taken and one that takes the key no more among them.
#[test]
fn release_answer_that_repeats_the_key_shows_neither_side_of_it_whatever_its_status() {
    let (email, token) = ACCOUNT.split_once(':').unwrap();
    let encoded = base64::engine::general_purpose::STANDARD.encode(ACCOUNT);
    for (status, named) in [
        (200, "its id is no number"),
        (401, "401"),
        (403, "403"),
        (500, "500"),
    ] {
        for words in [email, token, r"account\u002dtoken", &encoded] {
            let world = World::with(&["SHOP-9"]);
            let body = format!(r#"{{"id":"denied for {words}"}}"#);
            world.jira.fails_each("/rest/api/3/", status, &body);
            let said = unreadable(world.try_apply(&version("1.2.0", &["SHOP-9"])));
            assert!(said.contains(named), "{said}");
            for held in [email, token, &encoded] {
                assert!(!said.contains(held), "{said}");
            }
        }
    }
}

// Requirement: A version with no issue is not sent

// Scenario: No commit names an issue

#[test]
fn issues_of_another_project_alone_send_no_version() {
    let world = World::with(&["WEB-3"]);
    for named in [&[][..], &["WEB-3"], &["UTF-8"]] {
        world.apply(&version("1.2.1", named));
        assert!(world.jira.holds().versions.is_empty());
        assert_eq!(world.report().digest, index("1.2.1"));
        assert_eq!(
            world.note().as_deref(),
            Some("cli-v1.2.1 was not sent to Jira since its commits name no issue of SHOP")
        );
    }
}

/// A version with no issue still leaves the newer ones unreleased.
#[test]
fn issues_of_none_still_unrelease_a_newer_version() {
    let world = World::with(&["SHOP-9"]);
    world.apply(&version("1.3.0", &["SHOP-9"]));
    world.apply(&version("1.2.1", &[]));
    assert_eq!(world.released("cli-v1.3.0"), None);
    assert_eq!(world.jira.version("cli-v1.2.1"), None);
}

// Scenario: A key mistyped in a commit

#[test]
fn issues_that_jira_does_not_know_are_passed_over_and_named() {
    let world = World::with(&["SHOP-142"]);
    world.apply(&version("1.2.0", &["SHOP-142", "SHOP-99999"]));
    assert_eq!(world.jira.fixed_in("SHOP-142"), ["cli-v1.2.0"]);
    assert_eq!(
        world.note().as_deref(),
        Some(
            "Jira holds no issue SHOP-99999 in SHOP, so cli-v1.2.0 is on the other issues of its \
             commits alone"
        )
    );
    world.apply(&version("1.2.1", &["SHOP-99999"]));
    assert_eq!(world.jira.version("cli-v1.2.1"), None);
    assert_eq!(
        world.note().as_deref(),
        Some("cli-v1.2.1 was not sent to Jira since Jira holds none of its issues in SHOP: SHOP-99999")
    );
}

// Scenario: An issue that moved

#[test]
fn issues_that_moved_are_not_changed_and_are_named() {
    let world = World::with(&["SHOP-9", "SHOP-142"]);
    world.jira.holds().issues.get_mut("SHOP-9").unwrap().key = "WEB-31".into();
    world.apply(&version("1.2.0", &["SHOP-9", "SHOP-142"]));
    assert!(world.jira.fixed_in("SHOP-9").is_empty());
    assert!(world.note().unwrap().contains("SHOP-9"));
}

#[test]
fn issues_that_jira_does_not_hold_are_named_up_to_twenty() {
    let world = World::with(&["SHOP-1"]);
    let named: Vec<String> = (1..=24).map(|number| format!("SHOP-{number}")).collect();
    let named: Vec<&str> = named.iter().map(String::as_str).collect();
    world.apply(&version("1.2.0", &named));
    let note = world.note().unwrap();
    assert!(note.contains("SHOP-21 and 3 more in SHOP"), "{note}");
    assert!(!note.contains("SHOP-22"), "{note}");
}

// Scenario: A shallow clone

#[test]
fn issues_that_cannot_be_read_stop_the_apply_with_nothing_asked() {
    let world = World::with(&["SHOP-9"]);
    let history = Source::new(Seam::Policy, "git");
    let not = SeamError::unreadable(&history, "commit 4f2a", None);
    let version = version("1.2.0", &[]).with_issues(Err(not.clone()));
    assert_eq!(world.try_apply(&version), Err(not));
    assert!(world.jira.asked().is_empty());
}

// Requirement: A channel that moves back marks the newer versions unreleased

// Scenarios: Back by two versions; Forward again

#[test]
fn back_by_two_versions_and_forward_again() {
    let world = World::with(&["SHOP-1", "SHOP-2", "SHOP-3"]);
    let (one, two) = (version("1.1.0", &["SHOP-1"]), version("1.2.0", &["SHOP-2"]));
    let three = version("1.10.0", &["SHOP-3"]);
    for version in [&one, &two, &three] {
        world.apply(version);
    }
    world.apply(&one);
    assert_eq!(world.released("cli-v1.1.0").as_deref(), Some("2026-12-25"));
    assert_eq!(world.released("cli-v1.2.0"), None);
    assert_eq!(world.released("cli-v1.10.0"), None);
    assert_eq!(world.jira.fixed_in("SHOP-2"), ["cli-v1.2.0"]);
    let writes = world.jira.writes();
    let unreleased: Vec<&str> = writes[writes.len() - 4..]
        .iter()
        .filter_map(|write| write.path.split_once("/version/"))
        .map(|(_, id)| id)
        .collect();
    let id = |name: &str| world.jira.version(name).unwrap().id;
    assert_eq!(unreleased, [id("cli-v1.2.0"), id("cli-v1.10.0")]);

    world.now.set(world.now.get() + DAY);
    world.apply(&three);
    assert_eq!(world.released("cli-v1.10.0").as_deref(), Some("2026-12-26"));
    assert_eq!(world.released("cli-v1.2.0"), None);
    assert_eq!(world.released("cli-v1.1.0").as_deref(), Some("2026-12-25"));
}

// Scenario: A person's version

#[test]
fn back_leaves_the_versions_that_are_not_the_installations_own() {
    let world = World::with(&["SHOP-1", "SHOP-2"]);
    world.jira.made_by_hand("cli-v9.0.0", "Card payments", true);
    world.apply(&version("1.1.0", &["SHOP-1"]));
    let other = version("1.5.0", &["SHOP-1"]);
    let applied = world.target.apply(&installation("other"), &other, &given());
    applied.unwrap();
    world.apply(&version("1.3.0", &["SHOP-2"]));
    world.apply(&version("1.4.0", &["SHOP-2"]));
    let mut holds = world.jira.holds();
    let archived = holds.versions.iter_mut().find(|v| v.name == "cli-v1.4.0");
    archived.unwrap().archived = true;
    drop(holds);
    world.apply(&version("1.1.0", &["SHOP-1"]));
    assert_eq!(world.released("cli-v1.3.0"), None);
    for left in ["cli-v9.0.0", "cli-v1.5.0", "cli-v1.4.0"] {
        assert!(world.released(left).is_some(), "{left} was unreleased");
    }
}

// Requirement: Jira is read before it is written, and a second run changes nothing

#[test]
fn again_with_nothing_new_writes_nothing() {
    let world = World::with(&["SHOP-9"]);
    for version in [
        version("1.2.0", &["SHOP-9", "SHOP-10"]),
        version("1.2.1", &[]),
    ] {
        world.apply(&version);
        let (writes, note) = (world.jira.writes().len(), world.note());
        world.now.set(world.now.get() + DAY);
        world.apply(&version);
        assert_eq!(world.jira.writes().len(), writes);
        assert_eq!(world.note(), note);
        assert!(note.is_some());
    }
}

/// Each read of an apply comes before its first write.
#[test]
fn again_and_the_first_time_jira_is_read_before_it_is_written() {
    let world = World::with(&["SHOP-9", "SHOP-10"]);
    world.apply(&version("1.2.0", &["SHOP-9", "SHOP-10"]));
    let asked = world.jira.asked();
    let methods: Vec<bool> = asked.iter().map(|asked| asked.method == "GET").collect();
    let first = methods.iter().position(|read| !read).unwrap();
    assert!(methods[first..].iter().all(|read| !read), "{methods:?}");
    assert_eq!(first, 5);
}

// Scenario: An apply that was cut off

/// A move back, cut off at each of its writes in turn, by a write that does
/// nothing and by one whose answer is lost, is finished by the next apply.
#[test]
fn again_after_each_write_that_was_cut_off_finishes_the_apply() {
    let two = version("1.2.0", &["SHOP-9", "SHOP-142"]);
    let whole = |world: &World| {
        let holds = world.jira.holds();
        let marker: Vec<Value> = holds.properties.values().cloned().collect();
        (holds.versions.clone(), holds.issues.clone(), marker)
    };
    let new = || {
        let world = World::with(&["SHOP-9", "SHOP-142", "SHOP-3"]);
        world.apply(&version("1.3.0", &["SHOP-3"]));
        world
    };
    let world = new();
    let before = world.jira.writes().len();
    world.apply(&two);
    let writes = world.jira.writes().len() - before;
    assert_eq!(writes, 7);
    let finished = whole(&world);
    for nth in 1..=writes {
        for lost in [false, true] {
            let world = new();
            match lost {
                true => world.jira.loses_answer_to_write(nth),
                false => world.jira.fails_write(nth, 503, ""),
            }
            unreadable(world.try_apply(&two));
            world.apply(&two);
            assert_eq!(whole(&world), finished, "write {nth}, lost {lost}");
            assert_eq!(world.report().digest, index("1.2.0"));
        }
    }
}

// Requirement: One credential holds the account and its token

// Scenario: A token with scopes

#[test]
fn scoped_token_goes_on_at_atlassians_own_address() {
    let world = World::over(Jira::with(&["SHOP-9"]).scoped());
    world.apply(&version("1.2.0", &["SHOP-9"]));
    assert_eq!(world.report().digest, index("1.2.0"));
    assert!(world.released("cli-v1.2.0").is_some());
    let asked = world.jira.asked();
    let site = asked
        .iter()
        .filter(|a| a.path.starts_with(&format!("/{SITE}/")));
    let keyed = site.filter(|asked| asked.header("authorization").is_some());
    assert_eq!(keyed.count(), 1, "the site was sent the key again");
    let api = format!("/api.atlassian.com/ex/jira/{CLOUD}/rest/api/3/");
    assert!(asked[2..].iter().all(|asked| asked.path.starts_with(&api)));
}

// Scenario: A token that has expired

#[test]
fn scoped_or_not_a_token_that_both_refuse_is_named() {
    let world = World::with(&["SHOP-9"]);
    world.jira.fails_each("/rest/api/3/", 401, "");
    let said = unreadable(world.try_apply(&version("1.2.0", &["SHOP-9"])));
    for part in [CREDENTIAL, "401", "expires"] {
        assert!(said.contains(part), "{said}");
    }
    assert!(world.jira.writes().is_empty());
}

// Scenario: A token alone

#[test]
fn scoped_or_not_a_token_alone_is_refused_with_nothing_asked() {
    let world = World::with(&["SHOP-9"]);
    let given = handing(&[(CREDENTIAL, "account-token")]);
    let version = version("1.2.0", &["SHOP-9"]);
    let applied = world.target.apply(&installation("jira"), &version, &given);
    let said = unreadable(applied);
    assert!(said.contains(CREDENTIAL), "{said}");
    assert!(said.contains("<email>:<API token>"), "{said}");
    assert!(!said.contains("account-token"), "{said}");
    assert!(world.jira.asked().is_empty());
}

// Scenario: Jira answers with another address

#[test]
fn scoped_or_not_a_key_follows_no_redirect() {
    let world = World::with(&["SHOP-9"]);
    world.jira.sends_on(1, "http://127.0.0.1:1/other".into());
    let said = unreadable(world.try_apply(&version("1.2.0", &["SHOP-9"])));
    assert!(said.contains("302"), "{said}");
    assert_eq!(world.jira.asked().len(), 1);
}

mod group {
    use std::collections::BTreeMap;

    use timber_conformance::seams::target::{self, TargetRig};
    use timber_conformance::Rig;
    use timber_seams::Secret;

    use super::*;

    /// The target group's rig over the profile and the stand-in: each
    /// installation is one of its own in the one project, the unreadable one
    /// in a project that Jira does not answer for, and the foreign settings
    /// add a `token` (timber-keeps-no-credential).
    struct JiraRig {
        world: World,
        installations: Cell<u32>,
    }

    impl JiraRig {
        fn new() -> JiraRig {
            let world = World::with(&["SHOP-9"]);
            let words = r#"{"errorMessages":["Jira is being mended"]}"#;
            world.jira.fails_each("/project/GONE", 503, words);
            JiraRig {
                world,
                installations: Cell::new(0),
            }
        }

        fn next(&self) -> Installation {
            self.installations.set(self.installations.get() + 1);
            installation(&format!("jira-{}", self.installations.get()))
        }
    }

    impl Rig for JiraRig {
        fn profile(&self) -> String {
            PROFILE.into()
        }
    }

    impl TargetRig for JiraRig {
        fn target(&self) -> &dyn Target {
            &self.world.target
        }

        fn verified(&self, digest: &Digest) -> Verified {
            let version = version("1.4.0", &["SHOP-9"]);
            Verified::new(
                digest.clone(),
                version.version().clone(),
                version.tag(),
                version.store().clone(),
            )
            .with_issues(version.issues().map(<[IssueKey]>::to_vec))
        }

        /// The target is pushed to, handed the head at desired, so `head`
        /// is left unread.
        fn installation(&self, _head: Option<&Digest>) -> Installation {
            self.next()
        }

        fn unreadable_installation(&self) -> (Installation, String) {
            let mut installation = self.next();
            installation.settings["project"] = json!("GONE");
            let said = "503 Service Unavailable: Jira is being mended";
            (installation, said.into())
        }

        fn foreign_settings(&self) -> (Installation, String) {
            let mut installation = self.next();
            installation.settings["token"] = json!("held-secret");
            (installation, "token".into())
        }

        /// Jira is sent no file of a version.
        fn output_settings(&self) -> (Installation, Vec<OutputSetting>) {
            (self.next(), vec![])
        }

        fn given(&self, _installation: &Installation) -> Given {
            given()
        }

        /// The one account that each request carried.
        fn handed(&self) -> Option<BTreeMap<CredentialName, Secret>> {
            let asked = self.world.jira.asked();
            let keys = asked
                .iter()
                .filter_map(|asked| asked.header("authorization"));
            let mut keys: Vec<&str> = keys.collect();
            keys.dedup();
            let name = CredentialName::of(CREDENTIAL).unwrap();
            let handed = keys.into_iter().map(|key| {
                let encoded = key.strip_prefix("Basic ").unwrap();
                let engine = base64::engine::general_purpose::STANDARD;
                (name.clone(), Secret::new(engine.decode(encoded).unwrap()))
            });
            Some(handed.collect())
        }
    }

    // Requirement: The profile passes the target group

    #[test]
    fn the_target_group_passes_over_the_stand_in_holding_a_marker() {
        let report = timber_conformance::run(target::GROUP, &target::scenarios(), &|| {
            Box::new(JiraRig::new()) as Box<dyn TargetRig>
        });
        report.assert();
        let inapplicable: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
        assert_eq!(
            inapplicable,
            ["applied where no marker is held"],
            "{report}"
        );
    }
}
