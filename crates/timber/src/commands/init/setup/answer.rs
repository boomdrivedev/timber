//! The setup's answer, as text and as JSON, and its exit, the worst of
//! its parts.

use timber_seams::{Seam, SeamError, Source};

use super::fakes::{github, installation, kind, World, TOKEN, VALUE};
use super::{code, document, text, SetUp};
use crate::profiles::setup::MARK_VARIABLE;
use crate::render;

const STAGING: &str = "acme.shop.control-plane.staging";
const DOCS: &str = "acme.shop.docs.live";
const KEYS: [&str; 2] = ["CLOUDFLARE_API", "WORKOS_API_KEY"];

/// `control-plane/staging`, which has all it needs; `control-plane/production`,
/// with no vault, whose person gives one of its two keys; and `docs/live`,
/// which a kind runs.
fn three() -> (World, SetUp) {
    let world = World::new()
        .vault(STAGING, &KEYS)
        .ready("staging", "control-plane/staging", STAGING)
        .place("preview", &[(MARK_VARIABLE, "site/preview")], &[])
        .vault(DOCS, &["DASH0"])
        .on_host(DOCS)
        .giving(&[Some(VALUE), None]);
    let made = world.sets_up(
        vec![
            installation("control-plane/staging", github(), &KEYS),
            installation("control-plane/production", github(), &KEYS),
            installation("docs/live", kind(), &["DASH0"]),
        ],
        "d1",
        true,
    );
    (world, made)
}

fn printed(made: SetUp) -> String {
    let mut out = Vec::new();
    text(&mut out, &Ok(made)).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn three_installations_as_text() {
    let (_, made) = three();
    let printed = printed(made);
    assert!(!printed.contains(TOKEN) && !printed.contains(VALUE));
    insta::assert_snapshot!(printed);
}

#[test]
fn three_installations_as_json() {
    let (_, made) = three();
    let document = serde_json::to_string_pretty(&document(&Ok(made))).unwrap();
    assert!(!document.contains(TOKEN) && !document.contains(VALUE));
    insta::assert_snapshot!(document);
}

#[test]
fn a_refused_put_prints_githubs_words_and_the_account() {
    let world = World::new()
        .vault(STAGING, &KEYS)
        .refusing("write secret", "HTTP 403: no");
    let printed = printed(world.sets_up(
        vec![installation("control-plane/staging", github(), &KEYS)],
        "local",
        false,
    ));
    for line in [
        "HTTP 403: no",
        "  the token of the service account acme.shop.control-plane.staging github is in no place: delete the account in 1Password",
    ] {
        assert!(printed.lines().any(|l| l == line), "{printed}");
    }
    assert!(!printed.contains(TOKEN), "{printed}");
}

/// What a world makes of `site/live`, whose vault holds its key.
fn exit_of(world: World, drive: &str) -> i32 {
    let world = world.vault("acme.shop.site.live", &["CLOUDFLARE_API"]);
    code(&Ok(world.sets_up(
        vec![installation("site/live", github(), &["CLOUDFLARE_API"])],
        drive,
        false,
    )))
}

fn unreadable() -> SeamError {
    SeamError::unreadable(&Source::new(Seam::Host, "1Password"), "a vault", None)
}

fn absent() -> SeamError {
    SeamError::absent(&Source::new(Seam::Target, "policy"), "target profile")
}

#[test]
fn nothing_missing_exits_0() {
    assert_eq!(exit_of(World::new(), "d1"), render::OK);
    assert_eq!(exit_of(World::new(), "local"), render::OK);
}

#[test]
fn a_key_missing_exits_1() {
    let (_, made) = three();
    assert_eq!(code(&Ok(made)), render::REFUSED);
}

#[test]
fn a_refusal_exits_1_and_the_repositorys_drive_counts() {
    let refusing = World::new().refusing("write place", "no");
    assert_eq!(exit_of(refusing, "local"), render::REFUSED);
    let world = World::new();
    world
        .variables
        .borrow_mut()
        .insert("TIMBER_DRIVE".into(), "d2".into());
    assert_eq!(exit_of(world, "d1"), render::REFUSED);
}

#[test]
fn the_worst_of_the_parts_is_the_exit() {
    let (_, mut made) = three();
    made.installations[1].missing = Some(vec![]);
    made.installations[0].not = vec![absent()];
    assert_eq!(code(&Ok(made.clone())), render::ABSENT);
    made.installations[2].missing = Some(vec![timber_seams::CredentialName::new("DASH0")]);
    assert_eq!(code(&Ok(made.clone())), render::REFUSED);
    made.removed = Err(unreadable());
    assert_eq!(code(&Ok(made)), render::UNREADABLE);
    assert_eq!(code(&Err(absent())), render::ABSENT);
}

#[test]
fn no_installation_says_so_and_exits_0() {
    let made = World::new().sets_up(vec![], "local", false);
    assert_eq!(code(&Ok(made.clone())), render::OK);
    let printed = printed(made);
    assert!(
        printed.ends_with("the policy declares no installation\n"),
        "{printed}"
    );
}
