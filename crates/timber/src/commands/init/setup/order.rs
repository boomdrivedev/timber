//! The order of the setup over the systems in memory: what it reads
//! before it writes, that a second run writes nothing, that no sign-in
//! stands beside another place's address, and that each installation's
//! failure is its own.

use timber_core::SetupInstallation;
use timber_seams::{Seam, SeamError, Source};

use super::fakes::{
    address, ci, github, installation, kind, World, FINGERPRINT, NAME, SIGN_IN, VALUE,
};
use super::{Runs, SetUp, State};
use crate::profiles::setup::{ADDRESS_VARIABLE, FINGERPRINT_KEY, MARK_VARIABLE};

const KEY: &str = "CLOUDFLARE_API";
const SECRET: &str = "TIMBER_SIGN_IN_ACCESS_TOKEN";
const OLD: &str = "vault://old/site-live";

/// `site/live` run by GitHub Actions, naming one key.
fn site() -> Vec<SetupInstallation> {
    vec![installation("site/live", github(), &[KEY])]
}

/// `docs/live` run by a kind, naming one key.
fn docs() -> Vec<SetupInstallation> {
    vec![installation("docs/live", kind(), &[KEY])]
}

/// A world whose place of `site/live` holds its key.
fn held() -> World {
    World::new().holding(&address("site-live"), &[KEY])
}

/// The words of the one answer of the `at`th installation that is not one.
fn refused_said(made: &SetUp, at: usize) -> String {
    match made.installations[at].not.as_slice() {
        [SeamError::Refused(r)] => r.said.clone().expect("the words"),
        other => panic!("answered {other:?}, not one refusal"),
    }
}

/// The keys and then the sign-ins that the `at`th installation lacks.
fn missing(made: &SetUp, at: usize) -> Vec<&str> {
    let installed = &made.installations[at];
    let keys = installed.missing.iter().flatten().map(|key| key.as_str());
    let sign_in = installed.sign_in.iter().flat_map(|s| &s.missing);
    keys.chain(sign_in.map(String::as_str)).collect()
}

fn none() -> Vec<String> {
    Vec::new()
}

#[test]
fn a_first_run_on_github_does_each_part_the_address_last() {
    let world = World::new()
        .empty(&address("site-live"))
        .giving(&[Some(VALUE), Some(SIGN_IN)]);
    let made = world.sets_up(site(), "local", true);
    assert_eq!(
        world.take(),
        [
            "read places",
            "read default branch",
            "read keys of site/live at vault://kv/site-live",
            "ask CLOUDFLARE_API for site/live:",
            "write key CLOUDFLARE_API of site/live",
            "write fingerprint key of site/live",
            "write place site-live",
            "write TIMBER_INSTALLATION of site-live: site/live",
            "write rule of site-live: main",
            "ask the sign-in access_token of vault://kv/site-live:",
            "write secret TIMBER_SIGN_IN_ACCESS_TOKEN of site-live",
            "write SECRETSPEC_PROVIDER of site-live: vault://kv/site-live",
        ]
    );
    let site = &made.installations[0];
    assert!(site.not.is_empty(), "{site:?}");
    assert_eq!(missing(&made, 0), none());
    assert_eq!(site.changed, None);
    assert_eq!(site.place, Some(("site-live".into(), State::Made)));
    let put = &world.put.borrow()[&("site-live".to_string(), SECRET.to_string())];
    assert_eq!(put, SIGN_IN.as_bytes());
    assert_eq!(
        world.held.borrow()[&address("site-live")][KEY],
        VALUE.as_bytes()
    );
}

#[test]
fn a_second_run_asks_nothing_and_writes_nothing() {
    let all = || {
        vec![
            installation("docs/live", kind(), &[KEY]),
            installation("site/github", github(), &[]),
            installation("site/live", github(), &[KEY]),
        ]
    };
    let world = World::new()
        .empty(&address("docs-live"))
        .empty(&address("site-live"))
        .giving(&[Some(VALUE), Some(SIGN_IN), Some(VALUE), Some(SIGN_IN)]);
    world.sets_up(all(), "d1", true);
    assert!(!world.writes().is_empty());
    let keys = world.held.borrow().clone();
    let again = world.sets_up(all(), "d1", true);
    let calls = world.take();
    assert!(calls.iter().all(|c| c.starts_with("read ")), "{calls:?}");
    assert_eq!(*world.held.borrow(), keys);
    for (at, installed) in again.installations.iter().enumerate() {
        assert!(installed.not.is_empty(), "{installed:?}");
        assert_eq!(missing(&again, at), none());
    }
}

#[test]
fn two_places_have_each_a_fingerprint_key_of_its_own() {
    let world = World::new()
        .empty(&address("api-live"))
        .empty(&address("site-live"));
    let both = vec![
        installation("api/live", github(), &[KEY]),
        installation("site/live", github(), &[KEY]),
    ];
    let made = world.sets_up(both, "local", false);
    let held = world.held.borrow();
    let key = |joined| String::from_utf8(held[&address(joined)][FINGERPRINT_KEY].clone()).unwrap();
    assert!(key("api-live").starts_with(FINGERPRINT));
    assert_ne!(key("api-live"), key("site-live"));
    assert!(!format!("{made:?}").contains(FINGERPRINT));
}

#[test]
fn a_changed_address_has_each_sign_in_put_again_and_then_the_address() {
    let world = held()
        .ready("site-live", "site/live", OLD)
        .giving(&[Some(SIGN_IN)]);
    let made = world.sets_up(site(), "local", true);
    assert_eq!(
        world.writes(),
        [
            "secret TIMBER_SIGN_IN_ACCESS_TOKEN of site-live",
            "SECRETSPEC_PROVIDER of site-live: vault://kv/site-live",
        ]
    );
    let changed = made.installations[0].changed.as_ref().unwrap();
    assert_eq!(
        (changed.before.as_str(), changed.now.as_str(), changed.kept),
        (OLD, "vault://kv/site-live", true)
    );
    assert_eq!(missing(&made, 0), none());
}

#[test]
fn a_changed_address_and_a_cancelled_ask_leaves_what_stands_there() {
    let two = |world: World| world.naming(super::fakes::STORE, &["client_id", NAME]);
    let world = two(held())
        .ready("site-live", "site/live", OLD)
        .giving(&[Some("an id"), None]);
    let made = world.sets_up(site(), "local", true);
    assert_eq!(world.writes(), none());
    assert_eq!(missing(&made, 0), ["client_id", NAME]);
    assert!(!made.installations[0].changed.as_ref().unwrap().kept);

    let world = two(World::new().holding(&address("docs-live"), &[KEY]))
        .on_host("docs/live", OLD)
        .giving(&[Some("an id"), None]);
    let made = world.sets_up(docs(), "local", true);
    assert_eq!(world.writes(), none());
    assert_eq!(world.addresses.borrow()["docs/live"], OLD);
    assert_eq!(missing(&made, 0), ["client_id", NAME]);
}

#[test]
fn a_run_cut_short_before_the_address_asks_for_the_sign_in_again() {
    let world = held()
        .place("site-live", &[(MARK_VARIABLE, "site/live")], &[SECRET])
        .giving(&[Some(SIGN_IN)]);
    let made = world.sets_up(site(), "local", true);
    assert_eq!(
        world.writes(),
        [
            "secret TIMBER_SIGN_IN_ACCESS_TOKEN of site-live",
            "SECRETSPEC_PROVIDER of site-live: vault://kv/site-live",
        ]
    );
    assert_eq!(made.installations[0].changed, None);
}

#[test]
fn a_sign_in_put_whose_address_is_not_written_is_missing() {
    let world = held()
        .giving(&[Some(SIGN_IN)])
        .refusing("write SECRETSPEC_PROVIDER", "HTTP 500: no");
    let made = world.sets_up(site(), "local", true);
    assert_eq!(refused_said(&made, 0), "HTTP 500: no");
    assert_eq!(missing(&made, 0), [NAME]);
}

#[test]
fn with_the_address_there_only_the_sign_in_that_is_missing_is_asked_for() {
    let world = held()
        .naming(super::fakes::STORE, &["client_id", NAME])
        .ready("site-live", "site/live", &address("site-live"))
        .giving(&[Some("an id")]);
    let made = world.sets_up(site(), "local", true);
    assert_eq!(
        world.writes(),
        ["secret TIMBER_SIGN_IN_CLIENT_ID of site-live"]
    );
    assert_eq!(missing(&made, 0), none());
}

#[test]
fn a_provider_with_a_session_of_its_own_has_its_address_kept_and_nothing_asked() {
    let world = held()
        .naming(super::fakes::STORE, &[])
        .place(
            "site-live",
            &[(MARK_VARIABLE, "site/live"), (ADDRESS_VARIABLE, OLD)],
            &[],
        )
        .holding(&address("docs-live"), &[KEY]);
    let made = world.sets_up([docs(), site()].concat(), "local", true);
    assert_eq!(
        world.writes(),
        [
            "address of docs/live: vault://kv/docs-live",
            "SECRETSPEC_PROVIDER of site-live: vault://kv/site-live",
        ]
    );
    assert!(made.installations[1].changed.as_ref().unwrap().kept);
    assert_eq!(missing(&made, 1), none());
}

#[test]
fn installations_that_share_a_place_are_asked_once() {
    let one = "awssm://eu-west-1";
    let both = || {
        vec![
            installation("api/live", github(), &[KEY]),
            installation("site/live", kind(), &[KEY]),
        ]
    };
    let world = World::new()
        .naming(one, &[NAME])
        .empty(one)
        .giving(&[Some(VALUE), Some(SIGN_IN)]);
    let made = world.sets_up(both(), "local", true);
    assert_eq!(
        world.asks(),
        [
            "CLOUDFLARE_API for api/live:",
            "the sign-in access_token of awssm://eu-west-1:",
        ]
    );
    let on_github = &world.put.borrow()[&("api-live".to_string(), SECRET.to_string())];
    let on_host = &world.sign_ins.borrow()[&("site/live".to_string(), NAME.to_string())];
    assert_eq!(on_github, SIGN_IN.as_bytes());
    assert_eq!(on_host, SIGN_IN.as_bytes());
    assert_eq!(world.made.get(), 1);
    assert_eq!([missing(&made, 0), missing(&made, 1)], [none(), none()]);

    let world = World::new()
        .naming(one, &[NAME])
        .empty(one)
        .giving(&[None, None]);
    let made = world.sets_up(both(), "local", true);
    assert_eq!(world.asks().len(), 2, "a cancelled ask was asked again");
    assert_eq!(missing(&made, 1), [KEY, NAME]);
}

#[test]
fn with_no_terminal_it_asks_nothing_and_does_the_rest() {
    let world = World::new().empty(&address("site-live"));
    let made = world.sets_up(site(), "local", false);
    assert_eq!(missing(&made, 0), [KEY, NAME]);
    assert!(made.installations[0].not.is_empty());
    assert_eq!(
        world.writes(),
        [
            "fingerprint key of site/live",
            "place site-live",
            "TIMBER_INSTALLATION of site-live: site/live",
            "rule of site-live: main",
        ]
    );
}

#[test]
fn a_cancelled_ask_leaves_its_key_missing_and_goes_on() {
    let world =
        World::new()
            .empty(&address("site-live"))
            .giving(&[None, Some(VALUE), Some(SIGN_IN)]);
    let keys = [KEY, "WORKOS_API_KEY"];
    let made = world.sets_up(
        vec![installation("site/live", github(), &keys)],
        "local",
        true,
    );
    assert_eq!(missing(&made, 0), [KEY]);
    let held = world.held.borrow();
    let held: Vec<&String> = held[&address("site-live")].keys().collect();
    assert_eq!(held, [FINGERPRINT_KEY, "WORKOS_API_KEY"]);
}

#[test]
fn an_unmarked_one_is_refused_before_a_place_is_read_or_a_thing_asked() {
    let world = held().place("Site-Live", &[], &["A_SECRET"]);
    let made = world.sets_up(site(), "local", true);
    assert!(refused_said(&made, 0).contains("GitHub holds Site-Live"));
    assert_eq!(world.take(), ["read places"]);
}

#[test]
fn with_no_secrets_an_installation_with_a_key_is_refused_and_one_with_none_is_not() {
    let world = World::new();
    world.secrets.replace(None);
    let github_release = installation("site/github", github(), &[]);
    let made = world.sets_up([vec![github_release], site()].concat(), "local", true);
    assert!(made.installations[0].not.is_empty(), "{made:?}");
    let said = refused_said(&made, 1);
    for named in ["site/live", "[secrets]", "store", "sign_in"] {
        assert!(said.contains(named), "{said} does not name {named}");
    }
    assert_eq!(
        world.writes(),
        [
            "place site-github",
            "TIMBER_INSTALLATION of site-github: site/github",
            "rule of site-github: main",
        ]
    );
}

#[test]
fn a_place_that_cannot_be_read_is_unreadable_and_nothing_is_asked_or_kept() {
    let world = World::new();
    let made = world.sets_up([docs(), site()].concat(), "local", true);
    for installed in &made.installations {
        let [SeamError::Unreadable(u)] = installed.not.as_slice() else {
            panic!("answered {:?}, not unreadable", installed.not)
        };
        assert!(u.what.contains("vault://kv/"), "{}", u.what);
        assert_eq!(u.said.as_deref(), Some("no such vault"));
    }
    let calls = world.take();
    assert!(calls.iter().all(|c| c.starts_with("read ")), "{calls:?}");
}

#[test]
fn another_secret_is_named_and_left_and_the_sign_in_put_beside_it() {
    let world = held()
        .place(
            "site-live",
            &[(MARK_VARIABLE, "site/live")],
            &["TIMBER_CREDENTIALS"],
        )
        .giving(&[Some(SIGN_IN)]);
    let made = world.sets_up(site(), "local", true);
    assert!(refused_said(&made, 0).contains("TIMBER_CREDENTIALS"));
    assert_eq!(missing(&made, 0), none());
    assert_eq!(
        world.places.borrow()["site-live"].1.secrets,
        ["TIMBER_CREDENTIALS", SECRET]
    );
}

#[test]
fn a_sign_in_the_policy_no_longer_names_is_named() {
    let world = held().place(
        "site-live",
        &[
            (MARK_VARIABLE, "site/live"),
            (ADDRESS_VARIABLE, "vault://kv/site-live"),
        ],
        &["TIMBER_SIGN_IN_TOKEN", SECRET],
    );
    let made = world.sets_up(site(), "local", false);
    let said = refused_said(&made, 0);
    assert!(said.contains("TIMBER_SIGN_IN_TOKEN"), "{said}");
    assert!(!said.contains(SECRET), "{said}");
    assert_eq!(world.writes(), none());
}

#[test]
fn a_kinds_installation_is_kept_on_this_host_and_not_on_github() {
    for applied_by in [kind(), None] {
        let world = held().giving(&[Some(SIGN_IN)]);
        let made = world.sets_up(
            vec![installation("site/live", applied_by, &[KEY])],
            "d1",
            true,
        );
        assert_eq!(
            world.writes(),
            [
                "sign-in access_token of site/live",
                "address of site/live: vault://kv/site-live",
            ]
        );
        let sign_in = made.installations[0].sign_in.as_ref().unwrap();
        assert_eq!(sign_in.at, Runs::Host);
        assert!(world.places.borrow().is_empty());
    }
}

#[test]
fn another_ci_service_has_its_keys_asked_for_and_no_sign_in() {
    let world = World::new()
        .empty(&address("site-live"))
        .giving(&[Some(VALUE)]);
    let made = world.sets_up(
        vec![installation("site/live", ci("buildkite"), &[KEY])],
        "local",
        true,
    );
    assert!(refused_said(&made, 0).contains("buildkite"));
    assert_eq!(missing(&made, 0), none());
    assert_eq!(
        world.writes(),
        [
            "key CLOUDFLARE_API of site/live",
            "fingerprint key of site/live"
        ]
    );
}

#[test]
fn an_installation_with_no_key_gets_its_place_on_github_alone() {
    let world = World::new();
    let made = world.sets_up(
        vec![
            installation("docs/deneb", kind(), &[]),
            installation("timber/github", github(), &[]),
        ],
        "local",
        true,
    );
    assert_eq!(
        world.take(),
        [
            "read places",
            "read default branch",
            "write place timber-github",
            "write TIMBER_INSTALLATION of timber-github: timber/github",
            "write rule of timber-github: main",
        ]
    );
    assert!(made.installations.iter().all(|i| i.not.is_empty()));
}

#[test]
fn a_name_no_place_or_key_takes_is_refused_and_nothing_is_read() {
    let world = World::new();
    let made = world.sets_up(
        vec![
            installation("my cli/live", kind(), &[KEY]),
            installation("site/live", kind(), &["cloudflare-sites"]),
            installation("site/next", kind(), &[FINGERPRINT_KEY]),
        ],
        "local",
        true,
    );
    assert!(refused_said(&made, 0).contains("my cli"));
    assert!(refused_said(&made, 1).contains("cloudflare-sites"));
    assert!(refused_said(&made, 2).contains(FINGERPRINT_KEY));
    assert_eq!(world.take(), ["read places"]);
}

#[test]
fn one_refused_of_three_leaves_the_others_set_up() {
    let world = World::new()
        .holding(&address("api-production"), &[KEY])
        .holding(&address("api-staging"), &[KEY])
        .holding(&address("site-live"), &[KEY])
        .place("api-staging", &[], &[])
        .giving(&[Some(SIGN_IN), Some(SIGN_IN)]);
    let made = world.sets_up(
        vec![
            installation("api/production", github(), &[KEY]),
            installation("api/staging", github(), &[KEY]),
            installation("site/live", github(), &[KEY]),
        ],
        "local",
        true,
    );
    assert!(refused_said(&made, 1).contains("api-staging"));
    assert_eq!(made.installations[1].sign_in, None);
    for at in [0, 2] {
        assert!(made.installations[at].not.is_empty(), "{made:?}");
        assert_eq!(missing(&made, at), none());
    }
}

#[test]
fn a_target_that_cannot_be_read_is_its_installations_own_answer() {
    let world = held();
    let mut unread = installation("api/live", kind(), &[]);
    let why = SeamError::absent(
        &Source::new(Seam::Target, "policy"),
        "target profile nowhere",
    );
    unread.credentials = Err(why.clone());
    let made = world.sets_up([vec![unread], site()].concat(), "local", false);
    assert_eq!(made.installations[0].not, [why]);
    assert!(made.installations[1].not.is_empty());
}

#[test]
fn a_removal_comes_before_an_installation_is_set_up() {
    let world = World::new()
        .holding(&address("a-b-c"), &[KEY])
        .ready("a-b-c", "a/b-c", &address("a-b-c"))
        .giving(&[Some(SIGN_IN)]);
    let made = world.sets_up(vec![installation("a-b/c", github(), &[KEY])], "local", true);
    assert_eq!(
        world.writes(),
        [
            "removal of a-b-c",
            "place a-b-c",
            "TIMBER_INSTALLATION of a-b-c: a-b/c",
            "rule of a-b-c: main",
            "secret TIMBER_SIGN_IN_ACCESS_TOKEN of a-b-c",
            "SECRETSPEC_PROVIDER of a-b-c: vault://kv/a-b-c",
        ]
    );
    assert_eq!(made.removed.unwrap().len(), 1);
    assert_eq!(made.installations[0].changed, None);
}
