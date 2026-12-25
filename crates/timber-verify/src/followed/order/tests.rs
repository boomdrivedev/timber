//! The followed-moves requirements on the order of the moves, and on a
//! move given that is none of the channel's.

use timber_seams::{ChannelName, ComponentName};

use super::super::world::{revision, why, Published, World, POLICY};
use super::*;

/// Three moves of `beta`, each after the one before, and where each moved.
fn three() -> (World, [Digest; 3], [Published; 3]) {
    let mut world = World::under(POLICY);
    let a = world.accepted("0.1.0", 1);
    let b = world.accepted("0.2.0", 2);
    let c = world.accepted("0.3.0", 3);
    let first = world.moved("beta", &a, None);
    let second = world.moved("beta", &b, Some((&first, &a)));
    let third = world.moved("beta", &c, Some((&second, &b)));
    (world, [first, second, third], [a, b, c])
}

fn told(world: &World) -> Vec<Digest> {
    let moves = world.followed().unwrap().moves;
    moves.into_iter().map(|told| told.claim).collect()
}

#[test]
fn moves_are_answered_oldest_first_in_whatever_order_they_are_given() {
    let (mut world, moves, _) = three();
    let answer = world.followed().unwrap();
    assert_eq!(told(&world), moves);
    assert!(answer.moves.iter().all(|told| told.answer.is_ok()));
    world.records.moves.rotate_left(1);
    world.records.claims.reverse();
    assert_eq!(world.followed().unwrap(), answer);
    world.records.moves.reverse();
    assert_eq!(world.followed().unwrap(), answer);
}

/// A move given twice is one move.
#[test]
fn a_move_given_twice_is_answered_once() {
    let (mut world, moves, _) = three();
    let again = world.records.moves[1].clone();
    world.records.moves.push(again);
    assert_eq!(told(&world), moves);
}

#[test]
fn a_move_left_out_refuses_the_one_after_it_alone() {
    let (mut world, [first, second, third], _) = three();
    world.records.moves.remove(1);
    assert_eq!(told(&world), [first.clone(), third.clone()]);
    assert!(world.answer(&first).is_ok());
    assert_eq!(
        why(world.answer(&third)),
        Why::NoPredecessor {
            of: third,
            missing: second,
        }
    );
}

#[test]
fn two_moves_after_one_refuse_the_whole_check_naming_both() {
    let (mut world, [first, second, _], [a, _, c]) = three();
    let other = world.moved("beta", &c, Some((&first, &a)));
    let mut two = [second, other];
    two.sort();
    assert_eq!(
        why(world.followed()),
        Why::Fork {
            predecessor: Some(first),
            claims: two.to_vec(),
        }
    );
}

#[test]
fn another_channels_move_is_refused_naming_both_and_is_in_no_chain() {
    let (mut world, moves, [a, ..]) = three();
    let without = world.followed().unwrap();
    let edge = world.moved("edge", &a, None);
    let with = world.followed().unwrap();
    assert_eq!(with.moves[..3], without.moves);
    assert_eq!(
        told(&world),
        [moves.as_slice(), std::slice::from_ref(&edge)].concat()
    );
    let channel =
        |name: &str| ChannelId::new(Some(ComponentName::new("shop")), ChannelName::new(name));
    assert_eq!(
        why(world.answer(&edge)),
        Why::OtherChannel {
            claim: edge,
            names: channel("edge"),
            asked: channel("beta"),
        }
    );
}

#[test]
fn another_components_move_is_none_of_the_channels() {
    let (mut world, _, [a, ..]) = three();
    let mut promotion = world.promotion("beta", &a, None);
    promotion.component = ComponentName::new("site");
    let other = world.moves(&promotion, &revision(1), "main");
    assert!(matches!(
        why(world.answer(&other)),
        Why::OtherChannel { claim, .. } if claim == other
    ));
}

#[test]
fn an_envelope_of_no_promotion_is_unreadable_naming_its_digest() {
    let (mut world, _, _) = three();
    let provenance = world.records.claims[0].clone();
    let digest = provenance.digest();
    world.records.moves.push(provenance);
    match world.answer(&digest) {
        Err(SeamError::Unreadable(unreadable)) => {
            assert!(unreadable.what.contains(digest.as_str()), "{unreadable:?}");
        }
        other => panic!("answered {other:?}"),
    }
    assert_eq!(world.followed().unwrap().moves[3].version, None);
}
