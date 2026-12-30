//! The setup's answer, as text and as JSON, and its exit, the worst of
//! its parts.

use timber_seams::{Seam, SeamError, Source};

use super::fakes::{address, github, installation, kind, World, FINGERPRINT, NAME, SIGN_IN, VALUE};
use super::plan::{By, Made, Target};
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
        .deploying("control-plane/production", "WORKOS_API_KEY", By::Repository)
        .agreeing()
        .giving(&[Some(VALUE), None, Some(SIGN_IN)]);
    let mut made = world.sets_up(
        vec![
            installation("control-plane/staging", github(), &KEYS),
            installation("control-plane/production", github(), &KEYS),
            installation("docs/live", kind(), &["DASH0"]),
        ],
        "d1",
        true,
    );
    // No definition takes the store of these three, so what one made is put
    // here by hand.
    made.made.push(Made {
        what: "place",
        name: "docs-live".into(),
        words: "the strongbox docs-live".into(),
        provider: "Coffer".into(),
        account: Some("acme.coffer.example".into()),
        installation: "docs/live".into(),
    });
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

// Requirement: An ask says what a key must be allowed and where it comes from

/// The page of the key that these tests' provider makes, its name filled in.
const PAGE: &str =
    "https://keys.skyline.example/new?name=timber%20acme%2Fshop%20site%2Flive%20CLOUDFLARE_API";

/// `site/live` lacking its key, whose target's definition `by` wrote, set up
/// with a person there who cancels each ask, or with none: what was shown,
/// printed and answered.
fn lacking(world: World, attended: bool) -> (String, String, serde_json::Value) {
    let at = address("site-live");
    let world = world.empty(&at).on_host("site/live", &at).giving(&[None]);
    let installations = vec![installation("site/live", kind(), &["CLOUDFLARE_API"])];
    // No stand-in is there for a browser or for any program, and a unit test
    // that starts one panics.
    let made = world.sets_up(installations, "local", attended);
    let shown = world.shown.borrow().join("\n");
    let mut answered = document(&Ok(made.clone()));
    let needs = answered["value"]["installations"][0]["needs"].take();
    (shown, printed(made), needs)
}

#[test]
fn ask_names_the_provider_the_rights_and_the_page_whole_with_its_host() {
    let world = || World::new().deploying("site/live", "CLOUDFLARE_API", By::Timber);
    let (shown, printed, needs) = lacking(world(), true);
    let line = format!(
        "CLOUDFLARE_API for site/live: a key of Skyline's, which must be allowed: Sites Write, on one account; make one on keys.skyline.example: {PAGE}"
    );
    assert!(shown.lines().any(|l| l == line), "{shown}");
    assert!(printed.contains(PAGE), "{printed}");
    assert_eq!(
        needs,
        serde_json::json!([{
            "key": "CLOUDFLARE_API",
            "target": "skyline",
            "provider": "Skyline",
            "rights": "Sites Write, on one account",
            "page": PAGE,
            "host": "keys.skyline.example",
            "named_by": null,
        }])
    );
    let (shown, printed, unattended) = lacking(world(), false);
    assert_eq!((shown.as_str(), unattended), ("", needs));
    assert!(printed.contains(PAGE), "{printed}");
}

// Requirement: A page is shown whole and never opened

#[test]
fn ask_begins_with_whose_words_they_are_where_they_are_not_timbers() {
    for (by, whose, named) in [
        (By::Host, "this host's definition of skyline", "host"),
        (
            By::Repository,
            "the repository's definition of skyline",
            "repository",
        ),
    ] {
        for page in [Some(PAGE), None] {
            let world = World::new().deploying("site/live", "CLOUDFLARE_API", by);
            if page.is_none() {
                let mut targets = world.targets.borrow_mut();
                let target = targets.get_mut("site/live").unwrap();
                let making = &mut target.definition.as_mut().unwrap().making;
                making.keys.get_mut("SKYLINE_TOKEN").unwrap().words.page = None;
            }
            let (shown, printed, needs) = lacking(world, true);
            let begins = format!("CLOUDFLARE_API for site/live: {whose} says: a key of Skyline's");
            assert!(shown.contains(&begins), "{shown}");
            let begins = format!("is missing: {whose} says: a key of Skyline's");
            assert!(printed.contains(&begins), "{printed}");
            assert_eq!(shown.contains(PAGE), page.is_some(), "{shown}");
            assert_eq!(needs[0]["named_by"], named);
        }
    }
}

#[test]
fn ask_names_the_target_where_nothing_says_what_the_key_is() {
    let world = World::new();
    let target = Target {
        adapter: "fly".into(),
        by: By::Repository,
        definition: None,
        variables: Default::default(),
    };
    world
        .targets
        .borrow_mut()
        .insert("site/live".into(), target);
    let (shown, printed, needs) = lacking(world, true);
    assert_eq!(
        shown,
        "CLOUDFLARE_API for site/live goes into vault://kv/site-live\nCLOUDFLARE_API for site/live: the target fly needs it"
    );
    assert!(!printed.contains("https://"), "{printed}");
    assert_eq!(needs[0]["target"], "fly");
    assert_eq!(needs[0]["page"], serde_json::Value::Null);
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
