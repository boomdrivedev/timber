//! The policy at the revision a command is asked for, over the fakes and a
//! real git history: the one in force at the branch's head and where that
//! head cannot be read, and an older revision's below it
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).

use crate::world::{misspelled, World};
use timber_core::{declared, AskedPolicy, Landed};
use timber_seams::{Branch, SeamError};

/// The branch's head read as in force: a key that timber does not know
/// makes it unreadable, and it names no key it was read without.
#[test]
fn unknown_key_landed_at_the_head_makes_the_policy_unreadable() {
    let world = World::new();
    misspelled(&world.fakes.policy, &world.head);
    let seams = world.fakes.seams();
    let landed = Landed::check(seams.landing.as_ref(), &world.main, &world.head).unwrap();
    let asked = AskedPolicy::of(&seams, &world.history(), &landed);
    assert!(!asked.is_older());
    match declared(asked.policy(), &landed) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.said.is_some_and(|s| s.contains("aprovers")))
        }
        other => panic!("the head answered {other:?}"),
    }
    assert_eq!(asked.unknown_keys(), Ok(vec![]));
}

/// A revision below the head is read without the key, and names it.
#[test]
fn unknown_key_landed_below_the_head_is_left_out_and_named() {
    let world = World::new();
    let keys = misspelled(&world.fakes.policy, &world.head);
    world.next("fix: the key");
    let seams = world.fakes.seams();
    let landed = Landed::check(seams.landing.as_ref(), &world.main, &world.head).unwrap();
    let asked = AskedPolicy::of(&seams, &world.history(), &landed);
    assert!(asked.is_older());
    assert_eq!(
        declared(asked.policy(), &landed),
        Ok(world.declared.clone())
    );
    assert_eq!(asked.unknown_keys(), Ok(keys));
}

/// A branch whose head the host's history does not hold: the revision is
/// read as in force.
#[test]
fn unknown_key_landed_on_a_branch_with_no_head_makes_the_policy_unreadable() {
    let world = World::new();
    let gone = Branch::new("gone");
    world.fakes.landing.land(&gone, &world.start);
    misspelled(&world.fakes.policy, &world.start);
    let seams = world.fakes.seams();
    let landed = Landed::check(seams.landing.as_ref(), &gone, &world.start).unwrap();
    let asked = AskedPolicy::of(&seams, &world.history(), &landed);
    assert!(!asked.is_older());
    assert!(matches!(
        declared(asked.policy(), &landed),
        Err(SeamError::Unreadable(_))
    ));
}
