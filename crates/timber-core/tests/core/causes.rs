//! What caused a version, through a publish over the fakes
//! (each-version-carries-the-path-of-what-caused-it).

use timber_core::{last_version, Landed, Last, Published};
use timber_seams::{Digest, Revision};

use crate::world::{version_of, World};

/// `lib`'s last version before the landed `revision`.
fn last(world: &World, revision: &Revision) -> Option<Last> {
    let landed = Landed::check(&world.fakes.landing, &world.main, revision).unwrap();
    let lib = &world.declared.components[0];
    last_version(&world.fakes.seams(), &world.history(), &landed, lib).unwrap()
}

/// `lib` published at `revision`: its tag and its index.
fn published_at(world: &World, revision: &Revision) -> (String, Digest) {
    let ask = timber_core::Ask {
        revision: revision.clone(),
        ..world.ask_for("lib")
    };
    let published = world.publish_one(&ask).unwrap();
    let Published::Version { tag, .. } = &published else {
        panic!("lib took no version: {published:?}")
    };
    (tag.clone(), version_of(&published).1.clone())
}

fn named(last: Option<Last>) -> Option<(String, Digest)> {
    last.map(|last| (last.tag.name, last.index))
}

#[test]
fn the_last_version_is_the_nearest_published_one_on_the_line() {
    let world = World::new();
    assert_eq!(
        last(&world, &world.head),
        None,
        "no tag's version is published"
    );
    let release = published_at(&world, &world.head);
    let chore = world.next("chore: tidy");
    assert_eq!(named(last(&world, &chore)), Some(release));
    let prerelease = published_at(&world, &chore);
    assert!(prerelease.0.contains('-'), "{prerelease:?}");
    let fix = world.next("fix: mend");
    assert_eq!(named(last(&world, &fix)), Some(prerelease));
}

#[test]
fn a_merged_branchs_version_is_not_the_last_version() {
    let world = World::new();
    let release = published_at(&world, &world.head);
    world.repo.branch("side", None);
    let side = world.next("feat: aside");
    let aside = published_at(&world, &side);
    world.repo.checkout("main");
    world.next_touching("fix: site", &["site"]);
    let tree = world.repo.tree_merging(&side, &[]);
    let merge = world
        .repo
        .commit_tree("chore: land side", &tree, Some(&side));
    world.landed(&merge);
    let found = named(last(&world, &merge));
    assert_ne!(found, Some(aside));
    assert_eq!(found, Some(release));
}

#[test]
fn a_tag_whose_publish_stopped_is_passed_over() {
    let world = World::new();
    let release = published_at(&world, &world.head);
    let stopped = world.next("fix: mend");
    world.repo.tag("lib-v0.2.1", &stopped);
    let after = world.next("fix: mend again");
    assert_eq!(named(last(&world, &after)), Some(release));
}
