//! The setup's answer, as text and as JSON, and its exit, the worst of
//! its parts.

use timber_seams::{Seam, SeamError, Source};

use super::fakes::{address, github, installation, kind, World, FINGERPRINT, NAME, SIGN_IN, VALUE};
use super::{code, document, text, SetUp};
use crate::profiles::setup::MARK_VARIABLE;
use crate::render;

const KEYS: [&str; 2] = ["CLOUDFLARE_API", "WORKOS_API_KEY"];

/// `control-plane/staging`, which has all it needs; `control-plane/production`,
/// whose person gives one of its two keys and its sign-in; and `docs/live`,
/// which a kind runs.
fn three() -> (World, SetUp) {
    let (staging, docs) = (address("control-plane-staging"), address("docs-live"));
    let world = World::new()
        .holding(&staging, &KEYS)
        .ready("control-plane-staging", "control-plane/staging", &staging)
        .empty(&address("control-plane-production"))
        .place("site-preview", &[(MARK_VARIABLE, "site/preview")], &[])
        .holding(&docs, &["DASH0"])
        .on_host("docs/live", &docs)
        .giving(&[Some(VALUE), None, Some(SIGN_IN)]);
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

fn holds_no_value(printed: &str) {
    for value in [VALUE, SIGN_IN, FINGERPRINT] {
        assert!(!printed.contains(value), "{printed}");
    }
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
    holds_no_value(&printed);
    insta::assert_snapshot!(printed);
}

#[test]
fn three_installations_as_json() {
    let (_, made) = three();
    let document = serde_json::to_string_pretty(&document(&Ok(made))).unwrap();
    holds_no_value(&document);
    insta::assert_snapshot!(document);
}

#[test]
fn a_refused_put_prints_githubs_words_and_the_sign_in_as_missing() {
    let world = World::new()
        .holding(&address("site-live"), &["CLOUDFLARE_API"])
        .giving(&[Some(SIGN_IN)])
        .refusing("write secret", "HTTP 403: no");
    let made = world.sets_up(
        vec![installation("site/live", github(), &["CLOUDFLARE_API"])],
        "local",
        true,
    );
    assert_eq!(code(&Ok(made.clone())), render::REFUSED);
    let printed = printed(made);
    holds_no_value(&printed);
    for line in [
        "HTTP 403: no",
        "the sign-in access_token for site/live is missing",
    ] {
        assert!(printed.lines().any(|l| l == line), "{printed}");
    }
}

/// `site/live`, for which `vault://a.acme.dev/kv` was kept and the policy
/// gives `vault://b.acme.dev/kv`, its person giving `gives`.
fn moved(gives: Option<&'static str>) -> SetUp {
    let now = "vault://b.acme.dev/kv";
    World::new()
        .naming(now, &[NAME])
        .holding(now, &["CLOUDFLARE_API"])
        .ready("site-live", "site/live", "vault://a.acme.dev/kv")
        .giving(&[gives])
        .sets_up(
            vec![installation("site/live", github(), &["CLOUDFLARE_API"])],
            "local",
            true,
        )
}

#[test]
fn a_changed_address_is_named_with_the_one_before() {
    let made = moved(Some(SIGN_IN));
    assert_eq!(code(&Ok(made.clone())), render::OK);
    let as_json = document(&Ok(made.clone()));
    assert_eq!(
        as_json["value"]["installations"][0]["changed"],
        serde_json::json!({
            "before": "vault://a.acme.dev/kv",
            "now": "vault://b.acme.dev/kv",
            "kept": true,
        })
    );
    let line = "the address kept for site/live is now vault://b.acme.dev/kv, and was vault://a.acme.dev/kv";
    let printed = printed(made);
    assert!(printed.lines().any(|l| l == line), "{printed}");
}

#[test]
fn a_changed_address_not_kept_says_so_and_exits_1() {
    let made = moved(None);
    assert_eq!(code(&Ok(made.clone())), render::REFUSED);
    let line = "the address kept for site/live is still vault://a.acme.dev/kv, and the policy gives vault://b.acme.dev/kv";
    let printed = printed(made);
    assert!(printed.lines().any(|l| l == line), "{printed}");
}

#[test]
fn a_place_that_opens_with_no_sign_in_says_so() {
    let world = World::new()
        .naming("awssm://eu-west-1", &[])
        .holding("awssm://eu-west-1", &["DASH0"]);
    let made = world.sets_up(
        vec![installation("docs/live", kind(), &["DASH0"])],
        "local",
        false,
    );
    assert_eq!(code(&Ok(made.clone())), render::OK);
    let printed = printed(made);
    let line = "docs/live is run by the kind timber/apply: its place holds 1 of 1 key, it needs no sign-in, and its address is in this host's weir store";
    assert!(!printed.contains("missing"), "{printed}");
    assert!(printed.lines().any(|l| l == line), "{printed}");
}

/// What a world makes of `site/live`, whose place holds its key and which
/// is ready but for what the world lacks.
fn exit_of(world: World, drive: &str) -> i32 {
    let at = address("site-live");
    let world = world.holding(&at, &["CLOUDFLARE_API"]);
    code(&Ok(world.sets_up(
        vec![installation("site/live", github(), &["CLOUDFLARE_API"])],
        drive,
        false,
    )))
}

/// A world whose place on GitHub is `site/live`'s, ready.
fn ready() -> World {
    World::new().ready("site-live", "site/live", &address("site-live"))
}

fn unreadable() -> SeamError {
    SeamError::unreadable(&Source::new(Seam::Host, "SecretSpec"), "a place", None)
}

fn absent() -> SeamError {
    SeamError::absent(&Source::new(Seam::Target, "policy"), "target profile")
}

#[test]
fn nothing_missing_exits_0() {
    assert_eq!(exit_of(ready(), "d1"), render::OK);
    assert_eq!(exit_of(ready(), "local"), render::OK);
}

#[test]
fn a_key_or_a_sign_in_missing_exits_1() {
    let (_, made) = three();
    assert_eq!(code(&Ok(made)), render::REFUSED);
    assert_eq!(exit_of(World::new(), "local"), render::REFUSED);
}

#[test]
fn a_refusal_exits_1_and_the_repositorys_drive_counts() {
    let unmarked = World::new().place("site-live", &[], &[]);
    assert_eq!(exit_of(unmarked, "local"), render::REFUSED);
    let world = ready();
    world
        .variables
        .borrow_mut()
        .insert("TIMBER_DRIVE".into(), "d2".into());
    assert_eq!(exit_of(world, "d1"), render::REFUSED);
}

#[test]
fn a_refusal_and_a_place_that_cannot_be_read_exit_3() {
    let world = World::new()
        .holding(&address("api-live"), &["DASH0"])
        .place("api-live", &[], &[]);
    let made = world.sets_up(
        vec![
            installation("api/live", github(), &["DASH0"]),
            installation("site/live", github(), &["DASH0"]),
        ],
        "local",
        false,
    );
    assert_eq!(code(&Ok(made)), render::UNREADABLE);
}

#[test]
fn the_worst_of_the_parts_is_the_exit() {
    let (_, mut made) = three();
    made.installations[1].missing = Some(vec![]);
    made.installations[0].not = vec![absent()];
    assert_eq!(code(&Ok(made.clone())), render::ABSENT);
    made.installations[2].missing = Some(vec![timber_seams::CredentialName::of("DASH0").unwrap()]);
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
