//! A sign-in that a program pipes to `timber init --sign-in-stdin`.

use std::io::{self, Read};

use timber_core::{SetupInstallation, SetupInstallations};
use timber_seams::{Branch, Revision, SeamError, SeamResult, INSTALLATION_IN_STORE};
use weir_resident::store::DriveId;

use super::fakes::{address, github, installation, kind, World, NAME, SIGN_IN, STORE};
use super::{code, document, put_piped, SetUp, Systems};
use crate::profiles::run::stand_in::at_terminal;
use crate::render;

const KEY: &str = "WORKOS_API_KEY";
const PIPED: &str = "s.the_piped_one";

/// `input` piped for the installation `of` of `installations`.
fn piped(
    world: &World,
    mut installations: Vec<SetupInstallation>,
    of: &str,
    input: &mut dyn Read,
) -> SeamResult<SetUp> {
    let secrets = world.secrets.borrow().clone();
    for it in &mut installations {
        let store = secrets.as_ref().map(|secrets| secrets.store());
        it.address = store.map(|store| store.replace(INSTALLATION_IN_STORE, &it.joined));
    }
    put_piped(
        &Systems {
            keys: world,
            forge: Ok(world),
            local: Ok(world),
            prompt: None,
            makes: world.makes(),
        },
        &SetupInstallations {
            branch: Branch::new("main"),
            revision: Revision::new("a".repeat(40)),
            secrets,
            installations,
        },
        &DriveId::new("local").unwrap(),
        of,
        input,
    )
}

fn both() -> Vec<SetupInstallation> {
    vec![
        installation("api/live", github(), &[KEY]),
        installation("site/live", kind(), &[KEY]),
    ]
}

/// The words that `input` for `of` is refused with, nothing having been read
/// or written but the input, and nothing of it said.
fn refused(world: &World, of: &str, input: &str) -> String {
    let answer = piped(world, both(), of, &mut input.as_bytes());
    let Err(not @ SeamError::Refused(_)) = answer else {
        panic!("{input:?} answered {answer:?}")
    };
    assert_eq!(world.take(), Vec::<String>::new());
    let said = not.to_string();
    let lines = input.lines().filter(|line| !line.trim().is_empty());
    for line in lines {
        assert!(!said.contains(line), "{said}");
    }
    said
}

// Requirement: Init takes a sign-in from standard input

#[test]
fn stdin_line_is_kept_with_the_address_where_the_deploy_runs() {
    for input in [
        PIPED.to_string(),
        format!("{PIPED}\n"),
        format!("{PIPED}\r\n"),
    ] {
        let world = World::new();
        let made = piped(&world, both(), "site/live", &mut input.as_bytes()).unwrap();
        assert_eq!(code(&Ok(made.clone())), render::OK);
        let of = ("site/live".to_string(), NAME.to_string());
        assert_eq!(world.sign_ins.borrow()[&of], PIPED.as_bytes());
        let at = address("site-live");
        assert_eq!(world.addresses.borrow()["site/live"], at);
        assert_eq!(made.installations.len(), 1);
        let document = document(&Ok(made)).to_string();
        assert!(!document.contains(PIPED), "{document}");
        // No key is read or asked for, and nothing of the other is touched.
        let calls = world.take();
        let others = |call: &String| call.contains("api") || call.contains("keys of");
        assert!(!calls.iter().any(others), "{calls:?}");
    }
}

#[test]
fn stdin_sign_in_stands_in_place_of_the_one_there() {
    let world = World::new().on_host("site/live", &address("site-live"));
    piped(&world, both(), "site/live", &mut PIPED.as_bytes()).unwrap();
    let of = ("site/live".to_string(), NAME.to_string());
    assert_eq!(world.sign_ins.borrow()[&of], PIPED.as_bytes());

    let world = World::new().ready("api-live", "api/live", &address("api-live"));
    piped(&world, both(), "api/live", &mut PIPED.as_bytes()).unwrap();
    let put: Vec<Vec<u8>> = world.put.borrow().values().cloned().collect();
    assert_eq!(put, [PIPED.as_bytes()]);
}

#[test]
fn stdin_lines_are_put_by_the_policys_names_in_their_order() {
    let world = World::new().naming(STORE, &["role_id", "secret_id"]);
    piped(
        &world,
        both(),
        "site/live",
        &mut &b"the_role\nthe_secret\n"[..],
    )
    .unwrap();
    let held = world.sign_ins.borrow();
    let held = |name: &str| held[&("site/live".to_string(), name.to_string())].clone();
    assert_eq!(held("role_id"), b"the_role");
    assert_eq!(held("secret_id"), b"the_secret");
}

// Requirement: A standard input that is no sign-in puts nothing

#[test]
fn stdin_of_another_number_of_lines_or_an_empty_one_is_refused() {
    let world = World::new().naming(STORE, &["role_id", "secret_id"]);
    let said = refused(&world, "site/live", "the_role\n");
    for words in ["role_id, secret_id", "2 in all", "1 was given"] {
        assert!(said.contains(words), "{said}");
    }
    assert!(refused(&world, "site/live", "").contains("0 were given"));
    assert!(refused(&world, "site/live", "s.a1\ns.b2\ns.c3\n").contains("3 were given"));
    let said = refused(&world, "site/live", "the_role\n \n");
    assert!(said.contains("secret_id is empty"), "{said}");
}

/// Fails the test where anything reads it.
struct Unread;

impl Read for Unread {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        panic!("standard input was read")
    }
}

#[test]
fn stdin_that_is_a_terminal_is_refused_unread() {
    let world = World::new().on_host("site/live", &address("site-live"));
    let answer = at_terminal(|| piped(&world, both(), "site/live", &mut Unread));
    let said = answer.unwrap_err().to_string();
    assert!(said.contains("pipe the sign-in"), "{said}");
    let of = ("site/live".to_string(), NAME.to_string());
    assert_eq!(world.sign_ins.borrow()[&of], SIGN_IN.as_bytes());
}

#[test]
fn stdin_is_unread_where_nothing_takes_a_sign_in() {
    let said = |world: &World, of: &str| {
        let answer = piped(world, both(), of, &mut Unread);
        answer.unwrap_err().to_string()
    };
    let other = said(&World::new(), "site/other");
    for words in ["site/other", "api/live", "site/live"] {
        assert!(other.contains(words), "{other}");
    }
    let none = said(&World::new().naming("awssm://eu-west-1", &[]), "site/live");
    assert!(none.contains("sign_in"), "{none}");
    let keyless = vec![installation("site/live", kind(), &[])];
    let answer = piped(&World::new(), keyless, "site/live", &mut Unread);
    assert!(answer.unwrap_err().to_string().contains("names no key"));
}
