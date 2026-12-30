//! What the setup does to the repository as a whole: the places that no
//! installation needs, and its variable `TIMBER_DRIVE`.

use timber_seams::{SeamError, Source};

use super::fakes::{address, github, installation, kind, World, NAME, SIGN_IN};
use super::{code, document, set_up, text, DriveVariable, SetUp, Systems};
use crate::profiles::setup::DRIVE_VARIABLE;

const KEY: &str = "CLOUDFLARE_API";

/// `site/live` ready on GitHub, so what is written is the repository's.
fn ready() -> World {
    let at = address("site-live");
    World::new()
        .holding(&at, &[KEY])
        .ready("site-live", "site/live", &at)
}

/// `site/live` set up with a person there, who is asked for no key.
fn attended(world: &World) -> SetUp {
    let site = vec![installation("site/live", github(), &[KEY])];
    world.sets_up(site, "local", true)
}

fn sets_up(world: &World, drive: &str) -> SetUp {
    world.sets_up(
        vec![installation("site/live", github(), &[KEY])],
        drive,
        false,
    )
}

fn none() -> Vec<String> {
    Vec::new()
}

#[test]
fn a_drive_not_named_is_named() {
    let world = ready();
    let made = sets_up(&world, "d1");
    assert_eq!(made.drive_variable, Some(Ok(DriveVariable::Made)));
    assert_eq!(world.writes(), ["variable TIMBER_DRIVE: d1"]);
    let again = sets_up(&world, "d1");
    assert_eq!(again.drive_variable, Some(Ok(DriveVariable::There)));
    assert_eq!(world.writes(), none());
}

#[test]
fn another_drives_is_left_and_both_are_named() {
    let world = ready();
    world
        .variables
        .borrow_mut()
        .insert(DRIVE_VARIABLE.into(), "d2".into());
    let made = sets_up(&world, "d1");
    let Some(Err(SeamError::Refused(r))) = made.drive_variable else {
        panic!("answered {:?}, not refused", made.drive_variable)
    };
    let said = r.said.unwrap();
    assert!(said.contains("d1") && said.contains("d2"), "{said}");
    assert_eq!(world.variables.borrow()[DRIVE_VARIABLE], "d2");
    assert_eq!(world.writes(), none());
}

#[test]
fn the_drive_local_is_never_written() {
    let world = ready();
    let made = sets_up(&world, "local");
    assert_eq!(made.drive_variable, Some(Ok(DriveVariable::NotNamed)));
    assert_eq!(world.writes(), none());
}

#[test]
fn with_none_in_a_job_no_drive_is_named() {
    let at = address("site-live");
    let world = World::new().holding(&at, &[KEY]).on_host("site/live", &at);
    let made = world.sets_up(vec![installation("site/live", kind(), &[KEY])], "d1", false);
    assert_eq!(made.drive_variable, None);
    assert_eq!(world.writes(), none());
}

/// `site/live` ready, beside the place of an installation that is gone and
/// one that timber did not mark.
fn with_one_gone() -> World {
    let preview = address("site-preview");
    ready()
        .holding(&preview, &[KEY])
        .ready("site-preview", "site/preview", &preview)
        .place("github-pages", &[], &[])
}

// Requirement: A marked place that no installation needs is removed

#[test]
fn a_marked_one_gone_is_listed_and_stands_until_a_person_agrees() {
    let line = "the GitHub environment site-preview, made for site/preview, stands, and no installation needs it: timber init removes it once a person agrees at a terminal"; // boom: allow environment
    for there in [true, false] {
        let world = with_one_gone();
        let made = match there {
            true => attended(&world),
            false => sets_up(&world, "local"),
        };
        let calls = world.take();
        let asked: Vec<&String> = calls.iter().filter(|it| it.starts_with("ask ")).collect();
        match there {
            true => assert_eq!(asked, ["ask remove what is named?"]),
            false => assert!(asked.is_empty(), "{asked:?}"),
        }
        assert!(
            !calls.iter().any(|it| it.starts_with("write ")),
            "{calls:?}"
        );
        assert_eq!(world.shown.borrow().len(), usize::from(there));
        assert!(world.places.borrow().contains_key("site-preview"));
        assert_eq!(made.removed, Ok(vec![]));
        let mut out = Vec::new();
        text(&mut out, &Ok(made.clone())).unwrap();
        let printed = String::from_utf8(out).unwrap();
        assert!(printed.lines().any(|it| it == line), "{printed}");
        let document = document(&Ok(made.clone()));
        assert_eq!(document["value"]["warnings"], serde_json::json!([line]));
        assert_eq!(code(&Ok(made)), crate::render::OK);
    }
}

#[test]
fn a_marked_one_gone_is_removed_after_the_yes_and_its_keys_left() {
    let preview = address("site-preview");
    let world = with_one_gone().agreeing();
    let made = attended(&world);
    assert_eq!(
        *world.shown.borrow(),
        ["the GitHub environment site-preview, made for site/preview, is to be removed with what it holds: no installation needs it"] // boom: allow environment
    );
    let mut calls = world.calls.borrow().clone();
    calls.retain(|it| it.starts_with("ask ") || it.starts_with("write "));
    assert_eq!(
        calls,
        ["ask remove what is named?", "write removal of site-preview"]
    );
    assert!(made.standing.is_empty());
    let removed = made.removed.unwrap();
    assert_eq!(removed.len(), 1);
    assert_eq!(
        (removed[0].name.as_str(), removed[0].mark.as_str()),
        ("site-preview", "site/preview")
    );
    assert_eq!(world.writes(), ["removal of site-preview"]);
    assert!(world.held.borrow().contains_key(&preview));
    assert!(world.places.borrow().contains_key("github-pages"));
}

#[test]
fn a_name_taken_over_is_removed_with_its_sign_in_and_made_anew() {
    let at = address("a-b-c");
    let world = World::new()
        .holding(&at, &[KEY])
        .ready("a-b-c", "a/b-c", &at)
        .agreeing()
        .giving(&[None]);
    let taken = vec![installation("a-b/c", github(), &[KEY])];
    let made = world.sets_up(taken, "local", true);
    assert_eq!(made.removed.unwrap()[0].mark, "a/b-c");
    let sign_in = made.installations[0].sign_in.as_ref().unwrap();
    assert_eq!(sign_in.missing, [NAME]);
    assert!(world.places.borrow()["a-b-c"].1.secrets.is_empty());
}

#[test]
fn a_name_taken_over_that_still_stands_is_refused_and_nothing_asked() {
    let at = address("a-b-c");
    let world = || {
        World::new()
            .holding(&at, &[KEY])
            .ready("a-b-c", "a/b-c", &at)
            .giving(&[Some(SIGN_IN)])
    };
    // GitHub refuses the removal, and the person does.
    let failed = world().agreeing().refusing("write removal", "HTTP 403: no");
    for world in [failed, world()] {
        let made = world.sets_up(vec![installation("a-b/c", github(), &[KEY])], "local", true);
        let [SeamError::Refused(r)] = made.installations[0].not.as_slice() else {
            panic!("answered {made:?}, not refused")
        };
        let said = r.said.as_deref().unwrap();
        assert!(said.contains("a/b-c"), "{said}");
        assert_eq!(world.asks(), ["remove what is named?"]);
        assert!(world.places.borrow().contains_key("a-b-c"));
    }
}

#[test]
fn the_last_installations_place_is_removed_too() {
    let world = ready().agreeing();
    let made = world.sets_up(vec![], "d1", true);
    assert_eq!(made.removed.unwrap().len(), 1);
    assert_eq!(world.writes(), ["removal of site-live"]);
}

#[test]
fn a_removal_refused_is_its_own_answer() {
    let world = ready().agreeing().refusing("write removal", "HTTP 403: no");
    let made = world.sets_up(vec![], "d1", true);
    assert!(made.standing.is_empty());
    let removed = made.removed.unwrap();
    assert!(matches!(&removed[0].answer, Err(SeamError::Refused(_))));
    assert!(world.places.borrow().contains_key("site-live"));
}

#[test]
fn places_that_cannot_be_read_remove_none_and_stop_those_on_github_alone() {
    let world = ready()
        .holding(&address("docs-live"), &[KEY])
        .on_host("docs/live", &address("docs-live"))
        .refusing("read places", "HTTP 403: no");
    let made = world.sets_up(
        vec![
            installation("docs/live", kind(), &[KEY]),
            installation("site/live", github(), &[KEY]),
        ],
        "local",
        false,
    );
    assert!(made.removed.is_err());
    assert!(made.installations[0].not.is_empty());
    assert_eq!(made.installations[1].not.len(), 1);
    assert_eq!(world.writes(), none());
}

#[test]
fn a_repository_of_no_name_refuses_each_installation_that_needs_one() {
    let world = World::new().holding(&address("site-live"), &[KEY]);
    let why = SeamError::absent(&Source::history("local"), "the repository's name");
    let mut site = installation("site/live", kind(), &[KEY]);
    site.address = Some(address("site-live"));
    let made = set_up(
        &Systems {
            keys: &world,
            forge: Err(why.clone()),
            local: Err(why.clone()),
            prompt: None,
            makes: world.makes(),
        },
        &timber_core::SetupInstallations {
            branch: timber_seams::Branch::new("main"),
            revision: timber_seams::Revision::new("a".repeat(40)),
            secrets: world.secrets.borrow().clone(),
            installations: vec![site, installation("docs/live", kind(), &[])],
        },
        &weir_resident::store::DriveId::new("local").unwrap(),
        false,
    );
    assert_eq!(made.installations[0].not, [why]);
    assert!(made.installations[1].not.is_empty());
    assert_eq!(world.take(), none());
}

/// `docs/live`, which a kind runs and which has all it needs, with GitHub's
/// places unread.
fn unread() -> SetUp {
    let at = address("docs-live");
    let world = World::new()
        .holding(&at, &[KEY])
        .on_host("docs/live", &at)
        .refusing(
            "read places",
            "gh is signed in nowhere:\n  run gh auth login",
        );
    let made = world.sets_up(
        vec![installation("docs/live", kind(), &[KEY])],
        "local",
        false,
    );
    assert_eq!(world.writes(), none());
    made
}

// Requirement: GitHub unread stops no setup that needs nothing of it

#[test]
fn github_unread_is_one_line_and_no_exit_code_where_no_installation_runs_there() {
    let made = unread();
    assert_eq!(made.removed, Ok(vec![]));
    let mut out = Vec::new();
    text(&mut out, &Ok(made.clone())).unwrap();
    let printed = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = printed.lines().filter(|l| l.contains("GitHub")).collect();
    let [line] = lines.as_slice() else {
        panic!("{printed}")
    };
    assert!(
        line.starts_with("GitHub was not read for a place to remove"),
        "{line}"
    );
    assert!(
        line.contains("signed in nowhere: run gh auth login"),
        "{line}"
    );
    let document = document(&Ok(made.clone()));
    assert_eq!(document["value"]["warnings"], serde_json::json!([line]));
    assert_eq!(document["value"]["not"], serde_json::json!([]));
    assert_eq!(code(&Ok(made)), crate::render::OK);
}

#[test]
fn github_unread_counts_where_an_installation_runs_there() {
    let world = ready().refusing("read places", "gh is signed in nowhere");
    let made = sets_up(&world, "local");
    assert_eq!(made.unlooked, None);
    assert!(made.removed.is_err());
    assert_ne!(code(&Ok(made)), crate::render::OK);
}

/// A policy that cannot be read is the whole answer, over the binding's
/// own fakes, and no system of the setup's is reached: a unit test that
/// started `gh` would panic.
#[test]
fn a_policy_that_cannot_be_read_removes_nothing() {
    use crate::commands::command_line::over_an_unreadable_policy;
    let (code, printed) = over_an_unreadable_policy(&["init"]);
    assert_eq!(code, crate::render::UNREADABLE, "{printed}");
    assert!(printed.contains("the policy's own words"), "{printed}");
}
