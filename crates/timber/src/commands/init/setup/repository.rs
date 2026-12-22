//! What the setup does to the repository as a whole: its variable
//! `TIMBER_DRIVE`, and the places that no installation needs.

use timber_seams::SeamError;

use super::fakes::{github, installation, kind, World};
use super::{DriveVariable, SetUp};
use crate::profiles::setup::DRIVE_VARIABLE;

const KEY: &str = "CLOUDFLARE_API";
const VAULT: &str = "acme.shop.site.live";

/// `site/live` ready on GitHub, so what is written is the repository's.
fn ready() -> World {
    World::new()
        .vault(VAULT, &[KEY])
        .ready("live", "site/live", VAULT)
}

fn sets_up(world: &World, drive: &str) -> SetUp {
    world.sets_up(
        vec![installation("site/live", github(), &[KEY])],
        drive,
        false,
    )
}

#[test]
fn a_drive_not_named_is_named() {
    let world = ready();
    let made = sets_up(&world, "d1");
    assert_eq!(made.drive_variable, Some(Ok(DriveVariable::Made)));
    assert_eq!(world.writes(), ["variable TIMBER_DRIVE: d1"]);
    let again = sets_up(&world, "d1");
    assert_eq!(again.drive_variable, Some(Ok(DriveVariable::There)));
    assert_eq!(world.writes(), Vec::<String>::new());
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
    assert_eq!(world.writes(), Vec::<String>::new());
}

#[test]
fn the_drive_local_is_never_written() {
    let world = ready();
    let made = sets_up(&world, "local");
    assert_eq!(made.drive_variable, Some(Ok(DriveVariable::NotNamed)));
    assert_eq!(world.writes(), Vec::<String>::new());
}

#[test]
fn with_none_in_github_actions_no_drive_is_named() {
    let world = World::new().vault(VAULT, &[KEY]).on_host(VAULT);
    let made = world.sets_up(vec![installation("site/live", kind(), &[KEY])], "d1", false);
    assert_eq!(made.drive_variable, None);
    assert_eq!(world.writes(), Vec::<String>::new());
}

#[test]
fn a_marked_one_gone_is_removed_and_its_vault_left() {
    let preview = "acme.shop.site.preview";
    let world = ready()
        .vault(preview, &[KEY])
        .ready("preview", "site/preview", preview)
        .place("github-pages", &[], &[]);
    let made = sets_up(&world, "local");
    let removed = made.removed.unwrap();
    assert_eq!(removed.len(), 1);
    assert_eq!(
        (removed[0].name.as_str(), removed[0].mark.as_str()),
        ("preview", "site/preview")
    );
    assert_eq!(world.writes(), ["removal of preview"]);
    assert!(world.vaults.borrow().contains_key(preview));
    assert!(world.places.borrow().contains_key("github-pages"));
}

#[test]
fn the_last_installations_place_is_removed_too() {
    let world = ready();
    let made = world.sets_up(vec![], "d1", false);
    assert_eq!(made.removed.unwrap().len(), 1);
    assert_eq!(world.writes(), ["removal of live"]);
}

#[test]
fn a_removal_refused_is_its_own_answer() {
    let world = ready().refusing("write removal", "HTTP 403: no");
    let made = world.sets_up(vec![], "d1", false);
    let removed = made.removed.unwrap();
    assert!(matches!(&removed[0].answer, Err(SeamError::Refused(_))));
    assert!(world.places.borrow().contains_key("live"));
}
