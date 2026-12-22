//! The order of the setup over the systems in memory: what it reads
//! before it writes, that a second run writes nothing, and that each
//! installation's failure is its own.

use timber_seams::SeamError;

use super::fakes::{ci, github, installation, kind, World, TOKEN, VALUE};
use super::{Reads, SetUp, State};
use crate::profiles::setup::{MARK_VARIABLE, TOKEN_VARIABLE};

const VAULT: &str = "acme.shop.site.live";
const KEY: &str = "CLOUDFLARE_API";
const TOKEN_AT: &str = "onepassword+token://acme.shop.site.live";

/// `site/live` of GitHub Actions, naming one key, set up with no one there.
fn live(world: &World) -> SetUp {
    world.sets_up(
        vec![installation("site/live", github(), &[KEY])],
        "local",
        false,
    )
}

/// The words of the one answer of the `at`th installation that is not one.
fn refused_said(made: &SetUp, at: usize) -> String {
    match made.installations[at].not.as_slice() {
        [SeamError::Refused(r)] => r.said.clone().expect("the words"),
        other => panic!("answered {other:?}, not one refusal"),
    }
}

fn missing(made: &SetUp, at: usize) -> Vec<&str> {
    let missing = made.installations[at].missing.as_ref();
    missing.unwrap().iter().map(|key| key.as_str()).collect()
}

#[test]
fn a_first_run_on_github_makes_each_part_the_account_last() {
    let world = World::new().giving(&[Some(VALUE)]);
    let made = world.sets_up(
        vec![installation("site/live", github(), &[KEY])],
        "local",
        true,
    );
    assert_eq!(
        world.take()[..14],
        [
            "read places",
            "read default branch",
            "read vault acme.shop.site.live",
            "write vault acme.shop.site.live",
            "read keys of site/live",
            "read item secretspec/timber/default/CLOUDFLARE_API",
            "ask CLOUDFLARE_API for site/live:",
            "write key CLOUDFLARE_API of site/live",
            "write place live",
            "write TIMBER_INSTALLATION of live: site/live",
            "write rule of live: main",
            "write account acme.shop.site.live github of acme.shop.site.live",
            "write secret OP_SERVICE_ACCOUNT_TOKEN of live",
            "write SECRETSPEC_PROVIDER of live: onepassword+token://acme.shop.site.live",
        ]
    );
    let site = &made.installations[0];
    assert!(site.not.is_empty(), "{site:?}");
    assert_eq!(site.vault.as_ref().unwrap().state, State::Made);
    assert_eq!(missing(&made, 0), Vec::<&str>::new());
    let put = &world.secrets.borrow()[&("live".to_string(), TOKEN_VARIABLE.to_string())];
    assert_eq!(put, TOKEN.as_bytes());
    let kept = world.vaults.borrow()[VAULT][KEY].clone();
    assert_eq!(kept.as_deref(), Some(VALUE.as_bytes()));
}

#[test]
fn a_second_run_writes_nothing() {
    let world = World::new().giving(&[Some(VALUE)]);
    let all = || {
        vec![
            installation("docs/deneb", kind(), &[KEY]),
            installation("site/github", github(), &[]),
            installation("site/live", github(), &[KEY]),
        ]
    };
    let world = world.vault("acme.shop.docs.deneb", &[KEY]);
    world.sets_up(all(), "d1", true);
    assert!(!world.writes().is_empty());
    let again = world.sets_up(all(), "d1", true);
    assert_eq!(world.writes(), Vec::<String>::new());
    for installed in &again.installations {
        assert!(installed.not.is_empty(), "{installed:?}");
        if let Some(token) = &installed.token {
            assert_eq!(token.state, State::There, "{installed:?}");
        }
    }
}

#[test]
fn a_token_with_no_address_is_put_again_and_then_the_address() {
    let world = World::new().vault(VAULT, &[KEY]).place(
        "live",
        &[(MARK_VARIABLE, "site/live")],
        &[TOKEN_VARIABLE],
    );
    live(&world);
    assert_eq!(
        world.writes(),
        [
            "account acme.shop.site.live github of acme.shop.site.live",
            "secret OP_SERVICE_ACCOUNT_TOKEN of live",
            "SECRETSPEC_PROVIDER of live: onepassword+token://acme.shop.site.live",
        ]
    );
}

#[test]
fn an_address_of_another_vault_gets_a_new_token_first() {
    let world = World::new()
        .vault(VAULT, &[KEY])
        .ready("live", "site/live", "acme.shop.api.live");
    live(&world);
    let writes = world.writes();
    assert_eq!(writes.len(), 3, "{writes:?}");
    assert_eq!(writes[1], "secret OP_SERVICE_ACCOUNT_TOKEN of live");
    assert_eq!(
        writes[2],
        format!("SECRETSPEC_PROVIDER of live: {TOKEN_AT}")
    );
}

#[test]
fn an_address_there_with_no_token_gets_the_token_alone() {
    let address = ("SECRETSPEC_PROVIDER", TOKEN_AT);
    let world = World::new().vault(VAULT, &[KEY]).place(
        "live",
        &[(MARK_VARIABLE, "site/live"), address],
        &[],
    );
    live(&world);
    assert_eq!(
        world.writes(),
        [
            "account acme.shop.site.live github of acme.shop.site.live",
            "secret OP_SERVICE_ACCOUNT_TOKEN of live",
        ]
    );
}

#[test]
fn with_no_terminal_it_asks_nothing_and_does_the_rest() {
    let world = World::new();
    let made = live(&world);
    assert_eq!(missing(&made, 0), [KEY]);
    assert!(!world.calls.borrow().iter().any(|c| c.starts_with("ask")));
    assert!(made.installations[0].token.is_some());
}

#[test]
fn a_cancelled_ask_leaves_its_key_missing_and_goes_on() {
    let world = World::new().giving(&[None, Some(VALUE)]);
    let made = world.sets_up(
        vec![installation(
            "site/live",
            github(),
            &[KEY, "WORKOS_API_KEY"],
        )],
        "local",
        true,
    );
    assert_eq!(missing(&made, 0), [KEY]);
    assert!(made.installations[0].token.is_some());
    let held: Vec<String> = world.vaults.borrow()[VAULT].keys().cloned().collect();
    assert_eq!(held, ["WORKOS_API_KEY"]);
}

#[test]
fn an_item_with_no_value_is_refused_and_no_value_is_asked_for() {
    let world = World::new().vault(VAULT, &[]);
    world
        .vaults
        .borrow_mut()
        .get_mut(VAULT)
        .unwrap()
        .insert(KEY.into(), None);
    let made = world.sets_up(
        vec![installation("site/live", github(), &[KEY])],
        "local",
        true,
    );
    let said = refused_said(&made, 0);
    assert!(
        said.contains("secretspec/timber/default/CLOUDFLARE_API"),
        "{said}"
    );
    assert_eq!(missing(&made, 0), [KEY]);
    assert!(!world.calls.borrow().iter().any(|c| c.starts_with("ask")));
}

#[test]
fn with_no_terminal_an_item_with_no_value_is_refused_and_the_rest_done() {
    let world = World::new().vault(VAULT, &[]);
    world
        .vaults
        .borrow_mut()
        .get_mut(VAULT)
        .unwrap()
        .insert(KEY.into(), None);
    let made = world.sets_up(
        vec![installation(
            "site/live",
            github(),
            &[KEY, "WORKOS_API_KEY"],
        )],
        "local",
        false,
    );
    let said = refused_said(&made, 0);
    assert!(
        said.contains("secretspec/timber/default/CLOUDFLARE_API"),
        "{said}"
    );
    assert!(!said.contains("WORKOS_API_KEY"), "{said}");
    assert_eq!(missing(&made, 0), [KEY, "WORKOS_API_KEY"]);
    assert!(!world.calls.borrow().iter().any(|c| c.starts_with("ask")));
    assert!(made.installations[0].token.is_some());
}

#[test]
fn an_unmarked_one_is_refused_before_a_vault_is_read() {
    let world = World::new().place("Live", &[], &["A_SECRET"]);
    let made = live(&world);
    assert!(refused_said(&made, 0).contains("GitHub holds Live"));
    let calls = world.take();
    assert!(
        !calls
            .iter()
            .any(|c| c.contains("vault") || c.starts_with("write")),
        "{calls:?}"
    );
}

#[test]
fn another_secret_is_named_and_left_and_the_token_put_beside_it() {
    let world = World::new().vault(VAULT, &[KEY]).place(
        "live",
        &[(MARK_VARIABLE, "site/live")],
        &["TIMBER_CREDENTIALS"],
    );
    let made = live(&world);
    assert!(refused_said(&made, 0).contains("TIMBER_CREDENTIALS"));
    assert!(made.installations[0].token.is_some());
    assert_eq!(
        world.places.borrow()["live"].1.secrets,
        ["TIMBER_CREDENTIALS", TOKEN_VARIABLE]
    );
}

#[test]
fn a_put_refused_names_the_account_and_no_token() {
    let world = World::new()
        .vault(VAULT, &[KEY])
        .refusing("write secret", "HTTP 403: no");
    let made = live(&world);
    assert_eq!(refused_said(&made, 0), "HTTP 403: no");
    let stranded = made.installations[0].stranded.as_ref().unwrap();
    assert_eq!(stranded.account, "acme.shop.site.live github");
    assert!(!stranded.token_put);
    assert!(made.installations[0].token.is_none());
    assert!(!format!("{made:?}").contains(TOKEN));
    let writes = world.writes();
    assert!(
        !writes.iter().any(|w| w.starts_with("SECRETSPEC_PROVIDER")),
        "{writes:?}"
    );

    let world = World::new()
        .vault(VAULT, &[KEY])
        .refusing("write SECRETSPEC_PROVIDER", "HTTP 500: no");
    let made = live(&world);
    assert!(made.installations[0].stranded.as_ref().unwrap().token_put);
}

#[test]
fn a_kinds_installation_is_kept_on_this_host_and_not_on_github() {
    let world = World::new().vault(VAULT, &[KEY]);
    for applied_by in [kind(), None] {
        world.tokens.borrow_mut().clear();
        world.named.borrow_mut().clear();
        let made = world.sets_up(
            vec![installation("site/live", applied_by, &[KEY])],
            "d1",
            false,
        );
        assert_eq!(
            world.writes(),
            [
                "account acme.shop.site.live deneb of acme.shop.site.live",
                "token of acme.shop.site.live",
                "entry of acme.shop.site.live",
            ]
        );
        let token = made.installations[0].token.as_ref().unwrap();
        assert_eq!((&token.place, token.state), (&Reads::Host, State::Made));
    }
    assert_eq!(world.tokens.borrow()[VAULT], TOKEN.as_bytes());
    assert!(world.places.borrow().is_empty());
}

#[test]
fn a_link_for_a_file_is_refused_before_an_account_and_a_line_added_by_hand_is_enough() {
    let mut world = World::new().vault(VAULT, &[KEY]);
    world.linked = true;
    let docs = || vec![installation("site/live", kind(), &[KEY])];
    let made = world.sets_up(docs(), "local", false);
    assert!(refused_said(&made, 0).contains("the file is a link"));
    assert_eq!(world.writes(), Vec::<String>::new());

    world.named.borrow_mut().push(VAULT.into());
    let made = world.sets_up(docs(), "local", false);
    assert!(made.installations[0].not.is_empty(), "{made:?}");
    assert_eq!(
        world.writes(),
        [
            "account acme.shop.site.live deneb of acme.shop.site.live",
            "token of acme.shop.site.live",
        ]
    );
}

#[test]
fn another_ci_service_gets_a_vault_and_no_account() {
    let world = World::new();
    let made = world.sets_up(
        vec![installation("site/live", ci("buildkite"), &[KEY])],
        "local",
        false,
    );
    assert!(refused_said(&made, 0).contains("buildkite"));
    assert_eq!(missing(&made, 0), [KEY]);
    assert_eq!(world.writes(), ["vault acme.shop.site.live"]);
}

#[test]
fn an_installation_with_no_key_gets_its_place_alone() {
    let world = World::new();
    let made = world.sets_up(
        vec![
            installation("docs/deneb", kind(), &[]),
            installation("timber/github", github(), &[]),
        ],
        "local",
        false,
    );
    assert_eq!(
        world.writes(),
        [
            "place github",
            "TIMBER_INSTALLATION of github: timber/github",
            "rule of github: main",
        ]
    );
    assert!(made.installations.iter().all(|i| i.not.is_empty()));
}

#[test]
fn a_name_no_key_takes_is_refused_and_nothing_is_read() {
    let world = World::new();
    let made = world.sets_up(
        vec![
            installation("cli.v2/live", kind(), &[KEY]),
            installation("site/live", kind(), &["cloudflare-sites"]),
        ],
        "local",
        false,
    );
    assert!(refused_said(&made, 0).contains("cli.v2"));
    assert!(refused_said(&made, 1).contains("cloudflare-sites"));
    assert_eq!(world.take(), ["read places"]);
}

#[test]
fn one_refused_of_three_leaves_the_others_set_up() {
    let world = World::new().place("staging", &[], &[]);
    let made = world.sets_up(
        vec![
            installation("api/production", github(), &[KEY]),
            installation("api/staging", github(), &[KEY]),
            installation("site/live", github(), &[KEY]),
        ],
        "local",
        false,
    );
    assert!(refused_said(&made, 1).contains("staging"));
    for at in [0, 2] {
        let installed = &made.installations[at];
        assert!(installed.token.is_some() && installed.not.is_empty());
    }
    assert_eq!(made.installations[1].vault, None);
}

#[test]
fn a_target_that_cannot_be_read_is_its_installations_own_answer() {
    let world = World::new();
    let mut unread = installation("api/live", kind(), &[]);
    let why = SeamError::absent(
        &timber_seams::Source::new(timber_seams::Seam::Target, "policy"),
        "target profile nowhere",
    );
    unread.credentials = Err(why.clone());
    let made = world.sets_up(
        vec![unread, installation("site/live", github(), &[KEY])],
        "local",
        false,
    );
    assert_eq!(made.installations[0].not, [why]);
    assert!(made.installations[1].token.is_some());
}

#[test]
fn a_place_of_another_component_of_the_same_name_is_marked_again() {
    let world = World::new()
        .vault("acme.shop.api.live", &[KEY])
        .ready("live", "site/live", VAULT);
    let made = world.sets_up(
        vec![installation("api/live", github(), &[KEY])],
        "local",
        false,
    );
    assert_eq!(made.removed, Ok(vec![]));
    assert_eq!(
        world.writes(),
        [
            "TIMBER_INSTALLATION of live: api/live",
            "account acme.shop.api.live github of acme.shop.api.live",
            "secret OP_SERVICE_ACCOUNT_TOKEN of live",
            "SECRETSPEC_PROVIDER of live: onepassword+token://acme.shop.api.live",
        ]
    );
}
