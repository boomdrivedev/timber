//! What the setup makes by a definition that timber ships, over a provider of
//! places, Coffer, and one of keys, Skyline, that only these tests know: the
//! code under test names neither, nor any other.

use timber_core::SetupInstallation;
use timber_seams::{sign_in_variable, SeamError, FINGERPRINT_KEY};

use super::fakes::{
    github, installation, kind, World, COMPUTER, FINGERPRINT, MADE_KEY, MADE_SIGN_IN, NAME,
    SIGN_IN, VALUE,
};
use super::plan::By;
use super::{code, document, text, SetUp};
use crate::profiles::setup::making::session::Begun;
use crate::profiles::setup::plain_file::PlainFile;
use crate::render;

const KEY: &str = "SKYLINE_KEY";
const COFFER: &str = "coffer+token://acme-{installation}";
const ADDRESS: &str = "coffer+token://acme-site-live";
const PLACE: &str = "acme-site-live";
const OURS: &str = "made by timber init for acme/shop";

/// `site/live`, which this computer runs and which needs one key.
fn site() -> Vec<SetupInstallation> {
    vec![installation("site/live", kind(), &[KEY])]
}

/// A person with one account at each provider, who says yes, and nothing of
/// `site/live` anywhere.
fn nothing() -> World {
    World::new()
        .naming(COFFER, &[NAME])
        .with_accounts("Coffer", &[("A1", "acme.coffer.example")])
        .with_accounts("Skyline", &[("S1", "Acme")])
        .deploying("site/live", KEY, By::Timber)
        .agreeing()
        .reaching(&["S1"])
}

/// The same, whose place stands with `words` and holds `keys`.
fn standing(words: &str, keys: &[&str]) -> World {
    nothing().strongbox("A1", PLACE, words, keys)
}

fn run(world: &World) -> SetUp {
    world.sets_up(site(), "local", true)
}

fn printed(made: &SetUp) -> String {
    let mut out = Vec::new();
    text(&mut out, &Ok(made.clone())).unwrap();
    String::from_utf8(out).unwrap()
}

fn exit(made: &SetUp) -> i32 {
    code(&Ok(made.clone()))
}

fn shown(world: &World) -> String {
    world.shown.borrow().join("\n")
}

/// Every word that a run showed, printed and answered holds no value.
fn holds_no_value(world: &World, made: &SetUp) {
    let answered = document(&Ok(made.clone())).to_string();
    let calls = world.calls.borrow().join("\n");
    for words in [
        shown(world),
        printed(made),
        answered,
        calls,
        format!("{made:?}"),
    ] {
        for value in [VALUE, SIGN_IN, FINGERPRINT, MADE_KEY, MADE_SIGN_IN] {
            assert!(!words.contains(value), "{words}");
        }
    }
}

/// What `made` says is not done for its first installation.
fn not(made: &SetUp) -> String {
    let words = made.installations[0].not.iter().map(ToString::to_string);
    words.collect::<Vec<_>>().join("\n")
}

/// The value that the place holds under [`KEY`].
fn stored(world: &World) -> Option<Vec<u8>> {
    let held = world.held.borrow();
    held.get(&format!("A1/{PLACE}"))?.get(KEY).cloned()
}

fn sign_in(world: &World) -> Option<Vec<u8>> {
    let of = ("site/live".to_string(), NAME.to_string());
    world.sign_ins.borrow().get(&of).cloned()
}

/// Each question asked, but those of a value.
fn questions(calls: &[String]) -> Vec<&str> {
    calls
        .iter()
        .filter_map(|call| call.strip_prefix("ask "))
        .collect()
}

/// Each thing that a provider was made to make.
fn made_of(calls: &[String]) -> Vec<&str> {
    calls
        .iter()
        .filter_map(|call| call.strip_prefix("provider made "))
        .collect()
}

// Requirement: The setup lists what it will make and asks once

#[test]
fn list_names_each_thing_with_its_provider_and_asks_once() {
    let world = nothing();
    let made = run(&world);
    holds_no_value(&world, &made);
    assert_eq!(
        world.shown.borrow()[..4],
        [
            "site/live lacks:",
            "  the strongbox acme-site-live, in Coffer, account acme.coffer.example",
            "  SKYLINE_KEY, a key of Skyline's, into the strongbox acme-site-live: Sites Write, on one account",
            "  a sign-in for this computer, which reads that strongbox alone",
        ]
    );
    let calls = world.take();
    assert_eq!(questions(&calls), ["make them?"]);
    // Nothing is made before the yes.
    let yes = calls
        .iter()
        .position(|call| call == "ask make them?")
        .unwrap();
    assert!(made_of(&calls[..yes]).is_empty());
    assert!(!calls[..yes].iter().any(|call| call.starts_with("write ")));
    assert_eq!(exit(&made), render::OK, "{}", printed(&made));
    assert_eq!(stored(&world).unwrap(), MADE_KEY.as_bytes());
    assert_eq!(sign_in(&world).unwrap(), MADE_SIGN_IN.as_bytes());
    assert_eq!(world.addresses.borrow()["site/live"], ADDRESS);
    assert_eq!(world.made.get(), 1);
}

#[test]
fn list_answered_no_makes_nothing_and_leads_to_the_asks() {
    let world = standing(OURS, &[]).giving(&[Some(VALUE), Some(SIGN_IN)]);
    world.yes.set(false);
    let made = run(&world);
    holds_no_value(&world, &made);
    let calls = world.take();
    assert!(made_of(&calls).is_empty(), "{calls:?}");
    assert_eq!(
        questions(&calls),
        [
            "make them?",
            "SKYLINE_KEY for site/live:",
            &format!("the sign-in {NAME} of {ADDRESS}:"),
        ]
    );
    let shown = shown(&world);
    assert!(shown.contains("Sites Write, on one account"), "{shown}");
    assert!(
        shown.contains("https://keys.skyline.example/new?name=timber%20"),
        "{shown}"
    );
    assert_eq!(stored(&world).unwrap(), VALUE.as_bytes());
    assert_eq!(exit(&made), render::OK);
}

#[test]
fn list_holds_each_installation_and_a_shared_place_once() {
    let world =
        nothing()
            .naming("coffer+token://acme", &[NAME])
            .deploying("api/live", KEY, By::Timber);
    let both = vec![
        installation("api/live", github(), &[KEY]),
        installation("site/live", kind(), &[KEY]),
    ];
    let made = world.sets_up(both, "local", true);
    let calls = world.take();
    assert_eq!(questions(&calls), ["make them?"]);
    assert_eq!(
        made_of(&calls),
        [
            "place acme in A1",
            "key timber acme/shop api/live SKYLINE_KEY in S1",
            "sign-in timber acme/shop api/live on GitHub to acme",
            "sign-in timber acme/shop site/live on delta to acme",
        ]
    );
    let shown = shown(&world);
    assert_eq!(
        shown.matches("the strongbox acme, in Coffer").count(),
        1,
        "{shown}"
    );
    assert_eq!(exit(&made), render::OK, "{}", printed(&made));
}

// Requirement: The setup makes a thing only by a definition that timber ships

#[test]
fn list_holds_no_key_of_a_definition_that_timber_did_not_write() {
    for by in [By::Repository, By::Host] {
        let world = standing(OURS, &[])
            .deploying("site/live", KEY, by)
            .giving(&[Some(VALUE)]);
        run(&world);
        let calls = world.take();
        assert_eq!(made_of(&calls).len(), 1, "{calls:?}");
        assert!(made_of(&calls)[0].starts_with("sign-in"));
        assert!(questions(&calls).contains(&"SKYLINE_KEY for site/live:"));
    }
}

/// `site/live` over a place at `store`, which no definition takes and which
/// holds nothing, its target's key one that timber can make.
fn elsewhere(store: &str) -> World {
    let address = store.replace("{installation}", "site-live");
    nothing()
        .naming(store, &[NAME])
        .empty(&address)
        .on_host("site/live", &address)
        .giving(&[Some(VALUE)])
}

/// The repository chose the address, so a key that a yes made could land in a
/// file of its own or at another's.
#[test]
fn list_is_none_at_an_address_that_no_definition_takes() {
    let world = elsewhere("vault://their-host/kv/{installation}");
    let made = run(&world);
    let calls = world.take();
    assert!(made_of(&calls).is_empty(), "{calls:?}");
    assert_eq!(questions(&calls), ["SKYLINE_KEY for site/live:"]);
    let shown = shown(&world);
    assert!(
        shown.starts_with("SKYLINE_KEY for site/live goes into vault://their-host/kv/site-live\n"),
        "{shown}"
    );
    for words in [
        "Sites Write, on one account",
        "https://keys.skyline.example/",
    ] {
        assert!(shown.contains(words), "{words}: {shown}");
    }
    assert_eq!(exit(&made), render::OK, "{}", printed(&made));
}

// Requirement: A key goes to no file that git could commit

#[test]
fn ask_for_a_key_that_a_file_will_hold_says_so() {
    let world = elsewhere("dotenv://site/keys.env");
    let file = PlainFile {
        path: "site/keys.env".into(),
        refused: None,
    };
    let mut files = world.plain_files.borrow_mut();
    files.insert("dotenv://site/keys.env".into(), file);
    drop(files);
    let made = run(&world);
    let shown = shown(&world);
    assert!(
        shown.starts_with("SKYLINE_KEY for site/live goes into dotenv://site/keys.env. It will stand in plain text in site/keys.env\n"),
        "{shown}"
    );
    assert!(made_of(&world.take()).is_empty());
    assert_eq!(exit(&made), render::OK, "{}", printed(&made));
}

#[test]
fn ask_is_none_for_a_key_that_git_could_commit() {
    for (lacks, attended) in [(&[KEY][..], true), (&[][..], false)] {
        let world = elsewhere("dotenv://site/keys.env");
        if lacks.is_empty() {
            // Its fingerprint key alone is missing, which no person gives.
            let mut held = world.held.borrow_mut();
            let place = held.get_mut("dotenv://site/keys.env").unwrap();
            place.insert(KEY.into(), VALUE.as_bytes().to_vec());
        }
        let file = PlainFile {
            path: "site/keys.env".into(),
            refused: Some("git tracks it".into()),
        };
        let mut files = world.plain_files.borrow_mut();
        files.insert("dotenv://site/keys.env".into(), file);
        drop(files);
        let made = world.sets_up(site(), "local", attended);
        let calls = world.take();
        assert!(questions(&calls).is_empty(), "{calls:?}");
        assert!(
            calls.iter().all(|call| call.starts_with("read ")),
            "{calls:?}"
        );
        let said = not(&made);
        for words in ["site/keys.env", "git tracks it", "plain text"] {
            assert!(said.contains(words), "{words}: {said}");
        }
        assert_eq!(exit(&made), render::REFUSED);
    }
}

// Requirement: The setup lists what it will make and asks once

#[test]
fn list_says_whose_the_place_is_that_a_key_goes_into() {
    let at = "into the strongbox acme-site-live, in Coffer, account acme.coffer.example";
    for (words, whose) in [
        (OURS, ""),
        ("our keys", ", which timber did not make"),
        (
            "made by timber init for acme/blog",
            ", which timber made for acme/blog",
        ),
        (
            "made by timber init for \u{202e}",
            ", which timber did not make",
        ),
    ] {
        let world = standing(words, &[]).on_host("site/live", ADDRESS);
        run(&world);
        let line =
            format!("  SKYLINE_KEY, a key of Skyline's, {at}{whose}: Sites Write, on one account");
        let shown = shown(&world);
        assert!(shown.lines().any(|it| it == line), "{line}: {shown}");
        assert_eq!(stored(&world).unwrap(), MADE_KEY.as_bytes());
    }
}

/// Where the place is not found, nobody can say whose it is.
#[test]
fn list_holds_no_key_for_a_place_that_was_not_looked_at() {
    let world = standing(OURS, &[])
        .on_host("site/live", ADDRESS)
        .refusing("provider list of", "no answer")
        .giving(&[Some(VALUE)]);
    run(&world);
    let calls = world.take();
    assert!(made_of(&calls).is_empty(), "{calls:?}");
    assert_eq!(questions(&calls), ["SKYLINE_KEY for site/live:"]);
    assert!(shown(&world).contains("no answer"), "{}", shown(&world));
}

// Requirement: The person picks the account

#[test]
fn account_is_picked_once_by_its_name_before_the_list() {
    let world = nothing()
        .with_accounts("Coffer", &[("A1", "one.example"), ("A2", "two.example")])
        .naming(COFFER, &[NAME])
        .deploying("api/live", KEY, By::Timber);
    world.picks.set(Some(1));
    let both = vec![
        installation("api/live", kind(), &[KEY]),
        installation("site/live", kind(), &[KEY]),
    ];
    let made = world.sets_up(both, "local", true);
    let calls = world.take();
    assert_eq!(
        questions(&calls),
        ["which account of Coffer's:", "make them?"]
    );
    assert!(shown(&world).contains("in Coffer, account two.example"));
    let boxes = world.strongboxes.borrow().clone();
    assert!(boxes.iter().all(|it| it.account == "A2"), "{boxes:?}");
    // The keys are stored in the account that was picked, and read there by
    // the next run, which asks nothing.
    assert!(world.held.borrow()[&format!("A2/{PLACE}")].contains_key(KEY));
    assert_eq!(exit(&made), render::OK, "{}", printed(&made));
    assert_eq!(exit(&run(&world)), render::OK);
    assert!(questions(&world.take()).is_empty());
}

#[test]
fn account_that_the_address_names_is_used_and_none_is_listed() {
    let world = nothing()
        .with_accounts("Coffer", &[("A1", "one.example"), ("A2", "two.example")])
        .naming("coffer://A2@acme-{installation}", &[NAME]);
    let made = run(&world);
    let calls = world.take();
    assert_eq!(questions(&calls), ["make them?"]);
    assert!(!calls.contains(&"provider accounts at Coffer".to_string()));
    assert_eq!(world.strongboxes.borrow()[0].account, "A2");
    assert_eq!(exit(&made), render::OK, "{}", printed(&made));
}

#[test]
fn account_that_there_is_none_of_makes_nothing_and_says_so() {
    let world = nothing().with_accounts("Coffer", &[]);
    let made = run(&world);
    let calls = world.take();
    assert!(made_of(&calls).is_empty(), "{calls:?}");
    assert!(
        not(&made).contains("Coffer names no account of yours"),
        "{}",
        not(&made)
    );
    let world = nothing().with_accounts("Coffer", &[("A1", "one"), ("A2", "two")]);
    let made = run(&world);
    assert!(made_of(&world.take()).is_empty());
    assert!(
        not(&made).contains("no account of Coffer's was picked"),
        "{}",
        not(&made)
    );
}

// Requirement: A place is made only where the account has none of its name

#[test]
fn place_is_made_with_this_repositorys_mark() {
    let world = nothing();
    run(&world);
    let boxes = world.strongboxes.borrow();
    assert_eq!(
        (boxes.len(), boxes[0].name.as_str(), boxes[0].words.as_str()),
        (1, PLACE, OURS)
    );
}

#[test]
fn place_that_stands_is_left_and_its_keys_read() {
    let world = standing("a person's words", &[KEY]).on_host("site/live", ADDRESS);
    let before = world.strongboxes.borrow().clone();
    let made = run(&world);
    assert_eq!(*world.strongboxes.borrow(), before);
    assert_eq!(made.installations[0].missing, Some(vec![]));
    let calls = world.take();
    assert!(
        !calls.iter().any(|call| call.starts_with("provider ")),
        "{calls:?}"
    );
}

#[test]
fn place_of_two_of_one_name_is_refused_naming_it_and_the_account() {
    let world = standing(OURS, &[]).strongbox("A1", PLACE, OURS, &[]);
    let made = run(&world);
    let calls = world.take();
    assert!(
        made_of(&calls).is_empty() && questions(&calls).is_empty(),
        "{calls:?}"
    );
    assert!(matches!(
        made.installations[0].not.as_slice(),
        [SeamError::Refused(_)]
    ));
    for words in [PLACE, "acme.coffer.example"] {
        assert!(not(&made).contains(words), "{}", not(&made));
    }
    assert_eq!(exit(&made), render::REFUSED);
}

#[test]
fn place_that_the_provider_refuses_is_unreadable_and_nothing_is_made_for_it() {
    let world = nothing().refusing("provider made place", "you may make none");
    let made = run(&world);
    let calls = world.take();
    assert_eq!(made_of(&calls), ["place acme-site-live in A1"]);
    assert!(not(&made).contains("you may make none"), "{}", not(&made));
    assert!(made.made.is_empty());
    assert_eq!(world.addresses.borrow().len(), 0);
    assert_eq!(exit(&made), render::UNREADABLE);
}

// Requirement: No program is given a value as an argument

/// SecretSpec would change an item that stands by a run with the value among
/// its arguments.
#[test]
fn key_whose_item_stands_with_no_value_is_neither_made_nor_asked_for() {
    for (key, held) in [(KEY, &[][..]), (FINGERPRINT_KEY, &[KEY][..])] {
        let world = standing(OURS, held).on_host("site/live", ADDRESS);
        if key == FINGERPRINT_KEY {
            let mut places = world.held.borrow_mut();
            let place = places.get_mut(&format!("A1/{PLACE}")).unwrap();
            place.remove(FINGERPRINT_KEY);
        }
        let item = format!("secretspec/timber/default/{key}");
        world.blank.borrow_mut().push(item.clone());
        let made = run(&world);
        let calls = world.take();
        assert!(made_of(&calls).is_empty(), "{calls:?}");
        assert!(questions(&calls).is_empty(), "{calls:?}");
        assert!(!calls.iter().any(|call| call.starts_with("write ")));
        let said = not(&made);
        for words in [item.as_str(), PLACE, "Delete that item"] {
            assert!(said.contains(words), "{words}: {said}");
        }
        assert_eq!(exit(&made), render::REFUSED);
        // Once it is deleted, the next run goes on.
        world.blank.take();
        assert_eq!(exit(&run(&world)), render::OK);
    }
}

#[test]
fn key_whose_items_cannot_be_read_is_not_stored() {
    let world = standing(OURS, &[])
        .on_host("site/live", ADDRESS)
        .refusing("read items", "no answer");
    let made = run(&world);
    assert!(questions(&world.take()).is_empty());
    assert!(not(&made).contains("no answer"), "{}", not(&made));
    assert_eq!(stored(&world), None);

    // SecretSpec reads this address as Coffer's, and timber has no form for it.
    let address = "coffer://acme-site-live/";
    let world = nothing()
        .naming(address, &[NAME])
        .empty(address)
        .on_host("site/live", address);
    let made = run(&world);
    assert!(questions(&world.take()).is_empty());
    for words in [address, "coffer://{{account}}@{{place}}"] {
        assert!(not(&made).contains(words), "{words}: {}", not(&made));
    }
}

// Requirement: A key is tried at its provider before it is kept

#[test]
fn key_is_made_in_one_session_tried_and_stored() {
    let world = standing(OURS, &[])
        .deploying("api/live", KEY, By::Timber)
        .strongbox("A1", "acme-api-live", OURS, &[]);
    let both = vec![
        installation("api/live", kind(), &[KEY]),
        installation("site/live", kind(), &[KEY]),
    ];
    world.sets_up(both, "local", true);
    let calls = world.take();
    let from = calls
        .iter()
        .position(|call| call == "provider session at Skyline")
        .unwrap();
    let to = calls
        .iter()
        .position(|call| call == "provider session closed at Skyline")
        .unwrap();
    assert_eq!(
        calls[from..=to],
        [
            "provider session at Skyline",
            "provider accounts at Skyline",
            "provider made key timber acme/shop api/live SKYLINE_KEY in S1",
            "provider try of a made key on S1",
            "write key SKYLINE_KEY of api/live",
            "provider made key timber acme/shop site/live SKYLINE_KEY in S1",
            "provider try of a made key on S1",
            "write key SKYLINE_KEY of site/live",
            "provider session closed at Skyline",
        ]
    );
    assert!(shown(&world).contains("your browser opens Skyline: allow it there"));
}

#[test]
fn key_that_the_provider_refuses_is_asked_for_with_its_words() {
    for call in [
        "provider session at",
        "provider made key",
        "provider accounts at Skyline",
    ] {
        let world = standing(OURS, &[])
            .refusing(call, "your role may make none")
            .giving(&[Some(VALUE)]);
        let made = run(&world);
        holds_no_value(&world, &made);
        assert!(
            shown(&world).contains("your role may make none"),
            "{}",
            shown(&world)
        );
        assert_eq!(stored(&world).unwrap(), VALUE.as_bytes());
        assert!(world.sessions.borrow().is_empty());
        let calls = world.take();
        let closed = calls
            .iter()
            .position(|call| call == "provider session closed at Skyline");
        let asked = calls
            .iter()
            .position(|call| call == "ask SKYLINE_KEY for site/live:");
        assert!(closed < asked, "{calls:?}");
    }
}

#[test]
fn key_that_its_first_use_refuses_is_not_stored_and_is_asked_for() {
    let world = standing(OURS, &[]).giving(&[Some(VALUE)]);
    world.unknown.borrow_mut().push(MADE_KEY);
    let made = run(&world);
    holds_no_value(&world, &made);
    assert_eq!(stored(&world).unwrap(), VALUE.as_bytes());
    assert_eq!(world.keys_made.get(), 1);
    // The one that was made still stands at its provider.
    assert!(
        not(&made).contains("timber acme/shop site/live SKYLINE_KEY"),
        "{}",
        not(&made)
    );
}

/// A session that does not close is named, and the exit is no 0.
#[test]
fn key_whose_session_does_not_close_is_kept_and_the_session_named() {
    let world = standing(OURS, &[]).refusing("provider session closed", "no answer");
    let made = run(&world);
    assert_eq!(stored(&world).unwrap(), MADE_KEY.as_bytes());
    assert!(printed(&made).contains("the session at Skyline is still open"));
    assert_ne!(exit(&made), render::OK);
}

// Requirement: A pasted key's account is the one that it reaches

/// A place that stands, for which a person pastes `values`, saying no first.
fn pasting(values: &[Option<&'static str>]) -> World {
    let world = standing(OURS, &[])
        .on_host("site/live", ADDRESS)
        .giving(values);
    world.yes.set(false);
    world
}

#[test]
fn pasted_key_is_tried_on_the_one_account_that_it_reaches() {
    let world = pasting(&[Some(VALUE)]).reaching(&["S9"]);
    let made = run(&world);
    let calls = world.take();
    assert!(
        calls.contains(&"provider try of a pasted key on S9".to_string()),
        "{calls:?}"
    );
    assert_eq!(
        questions(&calls),
        ["make them?", "SKYLINE_KEY for site/live:"]
    );
    assert_eq!(stored(&world).unwrap(), VALUE.as_bytes());
    assert_eq!(exit(&made), render::OK);
}

#[test]
fn pasted_key_that_names_no_account_is_tried_on_the_one_that_is_typed() {
    for ids in [&[][..], &["S8", "S9"]] {
        let world = pasting(&[Some(VALUE)]).reaching(ids);
        world.types.set(Some("S7"));
        run(&world);
        let calls = world.take();
        assert!(
            calls.contains(&"provider try of a pasted key on S7".to_string()),
            "{calls:?}"
        );
        let ids = questions(&calls);
        let ids = ids
            .iter()
            .filter(|asked| asked.starts_with("the id of the account"));
        assert_eq!(ids.count(), 1);
    }
}

#[test]
fn pasted_key_that_is_refused_is_not_stored_and_is_asked_for_again() {
    let world = pasting(&[Some("sk_wrong"), Some(VALUE)]).reaching(&["S9"]);
    world.unknown.borrow_mut().push("sk_wrong");
    let made = run(&world);
    holds_no_value(&world, &made);
    let shown = shown(&world);
    assert!(
        shown.contains("unknown key") && !shown.contains("sk_wrong"),
        "{shown}"
    );
    let writes = world.writes();
    assert_eq!(
        writes
            .iter()
            .filter(|write| write.starts_with("key "))
            .count(),
        1
    );
    assert_eq!(stored(&world).unwrap(), VALUE.as_bytes());

    let world = pasting(&[Some("sk_wrong"), None]).reaching(&["S9"]);
    world.unknown.borrow_mut().push("sk_wrong");
    let made = run(&world);
    assert_eq!(stored(&world), None);
    assert_eq!(exit(&made), render::REFUSED);
}

/// A computer that cannot have the program that tries a key keeps no person
/// from storing one.
#[test]
fn pasted_key_that_no_program_can_try_is_stored_and_said_to_be_untried() {
    let world = pasting(&[Some(VALUE)]).refusing("provider accounts of", "none: no npm");
    run(&world);
    assert_eq!(stored(&world).unwrap(), VALUE.as_bytes());
    assert!(
        shown(&world).contains("stored untried"),
        "{}",
        shown(&world)
    );
}

// Requirement: A sign-in is made only for a place with this repository's mark

#[test]
fn sign_in_is_made_for_a_place_of_this_repositorys_and_named_for_this_computer() {
    let world = standing("made by timber init for Acme/Shop", &[KEY]);
    let made = run(&world);
    let name = format!("sign-in timber acme/shop site/live on {COMPUTER} to {PLACE}");
    assert_eq!(made_of(&world.take()), [name]);
    assert_eq!(sign_in(&world).unwrap(), MADE_SIGN_IN.as_bytes());
    assert_eq!(made.made.len(), 1);
    assert!(shown(&world).contains("which reads the strongbox acme-site-live alone, in Coffer"));
}

#[test]
fn sign_in_to_any_other_place_is_asked_for_with_the_reason() {
    for (words, reason) in [
        ("", "timber did not make the strongbox acme-site-live"),
        (
            "our keys",
            "timber did not make the strongbox acme-site-live",
        ),
        ("made by timber init for acme/blog", "for acme/blog"),
    ] {
        let world = standing(words, &[KEY]).giving(&[Some(SIGN_IN)]);
        let made = run(&world);
        let calls = world.take();
        assert!(made_of(&calls).is_empty(), "{calls:?}");
        assert!(shown(&world).contains(reason), "{}", shown(&world));
        assert_eq!(sign_in(&world).unwrap(), SIGN_IN.as_bytes());
        assert_eq!(exit(&made), render::OK);
    }
}

#[test]
fn sign_in_of_a_name_that_the_definition_does_not_give_is_asked_for() {
    let world = standing(OURS, &[KEY])
        .naming(COFFER, &["role_id"])
        .giving(&[Some(SIGN_IN)]);
    run(&world);
    assert!(made_of(&world.take()).is_empty());
}

// Requirement: What was made and not kept is named

#[test]
fn not_kept_key_is_named_with_its_account_and_made_once() {
    let world = standing(OURS, &[]).refusing("write key", "the strongbox is full");
    let made = run(&world);
    holds_no_value(&world, &made);
    assert!(made.cut_off.is_empty() && world.begun.borrow().is_empty());
    let said = not(&made);
    for words in [
        "timber acme/shop site/live SKYLINE_KEY",
        "Acme",
        "delete it there",
        "is full",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
    let calls = world.take();
    assert_eq!(
        made_of(&calls)
            .iter()
            .filter(|it| it.starts_with("key"))
            .count(),
        1
    );
    assert!(!questions(&calls).contains(&"SKYLINE_KEY for site/live:"));
    assert_eq!(made.installations[0].missing.as_ref().unwrap().len(), 1);
    assert_eq!(exit(&made), render::REFUSED);
}

#[test]
fn not_kept_sign_in_is_named_with_its_account_and_made_once() {
    let world = standing(OURS, &[KEY]).refusing("write sign-in", "the store is locked");
    let made = run(&world);
    holds_no_value(&world, &made);
    let said = not(&made);
    let name = format!("timber acme/shop site/live on {COMPUTER}");
    for words in [
        name.as_str(),
        "acme.coffer.example",
        "delete it there",
        "is locked",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
    assert_eq!(world.sign_ins_made.get(), 1);
    assert!(made.made.is_empty());
    assert_ne!(exit(&made), render::OK);
}

/// `api/live` and `site/live`, both in GitHub Actions at one address, whose
/// one sign-in GitHub refuses to keep for each of `refused`.
fn sharing(refused: &[&str]) -> (World, SetUp) {
    let mut world = nothing()
        .naming("coffer+token://acme", &[NAME])
        .deploying("api/live", KEY, By::Timber)
        .strongbox("A1", "acme", OURS, &[KEY]);
    for place in refused {
        let put = format!("write secret {} of {place}", sign_in_variable(NAME));
        world = world.refusing(&put, "the store is locked");
    }
    let both = vec![
        installation("api/live", github(), &[KEY]),
        installation("site/live", github(), &[KEY]),
    ];
    let made = world.sets_up(both, "local", true);
    holds_no_value(&world, &made);
    assert_eq!(
        made_of(&world.take()),
        ["sign-in timber acme/shop api/live on GitHub to acme"]
    );
    (world, made)
}

/// Its name as the provider lists it holds the installation that it was made
/// for, whichever keeps it, and one that is in use is not to be deleted.
#[test]
fn not_kept_shared_sign_in_that_one_installation_keeps_is_not_to_be_deleted() {
    for (refused, fails, keeps) in [("site-live", 1, 0), ("api-live", 0, 1)] {
        let (world, made) = sharing(&[refused]);
        let printed = printed(&made);
        assert!(!printed.contains("delete it there"), "{printed}");
        let said = made.installations[fails].not.iter();
        let said: Vec<String> = said.map(ToString::to_string).collect();
        assert!(
            said.len() == 1 && said[0].contains("the store is locked"),
            "{said:?}"
        );
        assert!(made.installations[keeps].not.is_empty(), "{printed}");
        let [sign_in] = made.made.as_slice() else {
            panic!("{:?}", made.made)
        };
        assert_eq!(sign_in.name, "timber acme/shop api/live on GitHub");
        assert_eq!(sign_in.installation, made.installations[keeps].installation);
        assert_eq!(world.put.borrow().len(), 1);
        assert_ne!(exit(&made), render::OK);
    }
}

#[test]
fn not_kept_shared_sign_in_that_no_installation_keeps_is_named_once_as_it_is_listed() {
    let (_, made) = sharing(&["api-live", "site-live"]);
    let said = not(&made);
    for words in [
        "\"timber acme/shop api/live on GitHub\"",
        "acme.coffer.example",
        "delete it there",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
    let printed = printed(&made);
    assert_eq!(printed.matches("delete it there").count(), 1, "{printed}");
    assert!(!printed.contains("site/live on GitHub"), "{printed}");
    assert!(made.made.is_empty());
}

/// A making whose answer was not read may have made the thing.
#[test]
fn not_kept_is_what_a_provider_made_and_did_not_answer_with() {
    let world = standing(OURS, &[])
        .refusing("provider made key", "left: it had not ended")
        .giving(&[None]);
    let said = not(&run(&world));
    assert!(
        said.contains("delete it there") && said.contains("SKYLINE_KEY"),
        "{said}"
    );
}

// Requirement: A second run makes and asks nothing that stands

#[test]
fn again_with_all_there_no_making_program_starts_and_nothing_is_asked() {
    let world = nothing();
    run(&world);
    world.take();
    world.shown.take();
    let made = run(&world);
    let calls = world.take();
    assert!(
        !calls.iter().any(|call| call.starts_with("provider ")),
        "{calls:?}"
    );
    assert!(
        calls.iter().all(|call| call.starts_with("read ")),
        "{calls:?}"
    );
    assert_eq!(shown(&world), "");
    assert!(made.made.is_empty());
    assert_eq!(exit(&made), render::OK);
}

/// A run cut off at each of its calls in turn is finished by the next, which
/// makes no second place, leaves no session, and names each key and each
/// sign-in that the provider made and no place holds: a signal ends timber, and
/// the provider's program goes on to its end.
#[test]
fn again_after_a_run_cut_off_at_each_step_all_is_there() {
    let whole = nothing();
    run(&whole);
    let steps = whole.calls.borrow().len();
    assert!(steps > 15, "{steps}");
    let cuts = [false, true].map(|after| (1..=steps).map(move |cut| (cut, after)));
    let mut orphans = 0;
    for (cut, after) in cuts.into_iter().flatten() {
        let world = nothing();
        world.cut.set(Some(cut));
        world.cuts_after.set(after);
        let first = std::panic::AssertUnwindSafe(|| run(&world));
        let first = std::panic::catch_unwind(first);
        let calls = world.take();
        world.cut.set(None);
        let made = run(&world);
        assert_eq!(exit(&made), render::OK, "cut at {cut}: {}", printed(&made));
        assert_eq!(world.strongboxes.borrow().len(), 1, "cut at {cut}");
        assert!(world.sessions.borrow().is_empty(), "cut at {cut}");
        assert_eq!(stored(&world).unwrap(), MADE_KEY.as_bytes());
        assert!(sign_in(&world).is_some());
        assert_eq!(world.addresses.borrow()["site/live"], ADDRESS);
        if first.is_err() && calls.iter().any(|call| call.starts_with("write key ")) {
            let again = made_of(&world.take()).len();
            assert!(again <= 2, "cut at {cut}: {again} were made again");
        }
        let warned = made.cut_off.join("\n");
        let sign_in = format!("the sign-in \"timber acme/shop site/live on {COMPUTER}\" in Coffer, account acme.coffer.example");
        for (count, named) in [
            (
                world.keys_made.get(),
                "the key \"timber acme/shop site/live SKYLINE_KEY\" in Skyline, account Acme",
            ),
            (world.sign_ins_made.get(), &sign_in),
        ] {
            // One is in use, and each other stands at its provider alone.
            orphans += count - 1;
            assert!(
                count == 1 || warned.contains(named),
                "cut at {cut}, {after}: {warned}"
            );
        }
        assert!(printed(&made).contains(&warned));
        let answered = document(&Ok(made.clone()));
        let warnings = answered["value"]["warnings"].as_array().unwrap();
        assert_eq!(warnings.len(), made.cut_off.len());
        // It was said to a person, so the next run says it no more.
        assert!(world.begun.borrow().is_empty(), "cut at {cut}");
    }
    assert!(orphans >= 2, "no cut left a thing at its provider");
}

/// A run that a program reads leaves the word for the person's own.
#[test]
fn again_with_no_person_there_what_a_cut_run_left_is_named_and_not_forgotten() {
    let world = standing(OURS, &[KEY]).on_host("site/live", ADDRESS);
    let begun = Begun {
        what: "key".into(),
        name: "timber acme/shop site/live SKYLINE_KEY".into(),
        provider: "Skyline".into(),
        account: Some("Acme".into()),
    };
    world.begun.borrow_mut().insert("one".into(), begun);
    for (attended, named) in [(false, 1), (false, 1), (true, 1), (true, 0)] {
        let made = world.sets_up(site(), "local", attended);
        assert_eq!(made.cut_off.len(), named, "{attended}");
        assert_eq!(exit(&made), render::OK);
    }
}

#[test]
fn again_after_the_place_the_key_and_the_sign_in_alone_are_listed() {
    let world = standing(OURS, &[]);
    run(&world);
    let shown = shown(&world);
    assert!(!shown.contains("  the strongbox"), "{shown}");
    assert!(shown.contains("  SKYLINE_KEY, a key") && shown.contains("  a sign-in for"));
    assert_eq!(made_of(&world.take()).len(), 2);
}

/// With no person there the place is not looked at by its provider's program,
/// and all that is missing is named.
#[test]
fn again_with_no_person_there_nothing_is_made() {
    let world = nothing();
    let made = world.sets_up(site(), "local", false);
    let calls = world.take();
    assert!(
        !calls.iter().any(|call| call.starts_with("provider ")),
        "{calls:?}"
    );
    assert!(
        calls.iter().all(|call| call.starts_with("read ")),
        "{calls:?}"
    );
    let printed = printed(&made);
    for words in [
        "the strongbox acme-site-live does not stand yet",
        "SKYLINE_KEY for site/live is missing",
        "the sign-in access_token for site/live is missing",
    ] {
        assert!(printed.contains(words), "{words}: {printed}");
    }
    assert_eq!(exit(&made), render::UNREADABLE);
}

// Requirement: A marked place that no installation needs is removed

/// One list and one yes hold what is made and what is removed, and nothing is
/// made for an installation whose name a place still has.
#[test]
fn list_names_what_is_removed_beside_what_is_made() {
    let taken = |world: World| {
        world.deploying("site/live", KEY, By::Timber).ready(
            "site-live",
            "site-live/old",
            "vault://old",
        )
    };
    let site = || vec![installation("site/live", github(), &[KEY])];
    let question = "make them, and remove what is named to be removed?";

    let world = taken(nothing());
    world.sets_up(site(), "local", true);
    let calls = world.take();
    assert_eq!(questions(&calls), [question]);
    let shown = shown(&world);
    assert!(
        shown.contains("made for site-live/old, is to be removed"),
        "{shown}"
    );
    let removed = calls
        .iter()
        .position(|it| it == "write removal of site-live");
    let made = calls.iter().position(|it| it.starts_with("provider made"));
    assert!(removed.unwrap() < made.unwrap(), "{calls:?}");

    let world = taken(nothing()).refusing("write removal", "HTTP 403: no");
    let answered = world.sets_up(site(), "local", true);
    let calls = world.take();
    assert!(made_of(&calls).is_empty(), "{calls:?}");
    assert!(
        not(&answered).contains("site-live/old"),
        "{}",
        not(&answered)
    );

    let world = taken(nothing());
    world.yes.set(false);
    world.sets_up(site(), "local", true);
    let calls = world.take();
    assert!(
        !calls.iter().any(|it| it.starts_with("write ")),
        "{calls:?}"
    );
    assert!(made_of(&calls).is_empty(), "{calls:?}");
}
