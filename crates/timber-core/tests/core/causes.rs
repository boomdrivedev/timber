//! What caused a version, through a publish over the fakes
//! (each-version-carries-the-path-of-what-caused-it).

use timber_core::{last_version, Brought, Landed, Last, Published, Takers};
use timber_fakes::{FakeStore, FakeStores, Fault, StoreOp, Times};
use timber_seams::cause::Cause;
use timber_seams::{
    Caused, ComponentName, Digest, IndexMeta, Manifest, Mark, Name, RepositoryName, Revision,
    SeamError, Store, Takes, Version, Why,
};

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

/// The registry and root every version taken is in.
const REGISTRY: &str = "registry.example.com/acme";

fn mark(n: u8) -> Mark {
    Mark::of([n; 16])
}

fn cause(version: &str, path: &[&Mark]) -> Cause {
    let path = path.iter().map(|mark| (*mark).clone()).collect();
    Cause::new(Version::new(version), path).unwrap()
}

/// A component of `acme/<name>` whose versions another repository takes,
/// in a store of its own.
struct Tool {
    name: &'static str,
    store: FakeStore,
}

impl Tool {
    /// The component, its store opened by `stores` for its repository.
    fn new(stores: &FakeStores, name: &'static str) -> Tool {
        let tool = Tool {
            name,
            store: FakeStore::new(),
        };
        stores.bind_for(
            &format!("registry {REGISTRY}"),
            &tool.repository(),
            tool.store.clone(),
        );
        tool
    }

    fn repository(&self) -> RepositoryName {
        RepositoryName {
            owner: "acme".into(),
            name: self.name.into(),
        }
    }

    fn named(&self, version: &str) -> Name {
        Name::new(format!("{0}:{0}-v{version}", self.name))
    }

    /// `version` published after the one whose index is `previous`, by
    /// `causes`: its index.
    fn version(&self, version: &str, previous: Option<&Digest>, causes: &[Cause]) -> Digest {
        let index = IndexMeta::new(ComponentName::new(self.name), Version::new(version), vec![]);
        let index = index.unwrap().caused(Caused {
            previous: previous.cloned(),
            causes: causes.to_vec(),
            ..Default::default()
        });
        let index = self
            .store
            .put_artifact(&Manifest::Index(index))
            .unwrap()
            .digest;
        self.store.name(&self.named(version), &index, None).unwrap();
        index
    }

    /// What the trailer of a bump from `after` to `version` says.
    fn takes(&self, version: &str, index: &Digest, after: &str) -> Takes {
        Takes {
            registry: REGISTRY.into(),
            repository: self.repository(),
            name: self.named(version),
            index: index.clone(),
            after: Version::new(after),
        }
    }

    /// How many indexes the store was asked for.
    fn reads(&self) -> usize {
        let calls = self.store.calls();
        calls.iter().filter(|c| c.op == StoreOp::Read).count()
    }
}

#[test]
fn a_take_gives_the_causes_of_each_version_since_the_pin() {
    let world = World::new();
    let tool = Tool::new(&world.fakes.stores, "tool");
    let (own, core) = (mark(1), mark(2));
    let mut index = tool.version("0.1.0", None, &[cause("0.1.0", &[&own])]);
    let mut causes = Vec::new();
    let mut second = None;
    for (version, cause) in [
        ("0.2.0", cause("0.2.0", &[&own])),
        ("0.3.0", cause("2.0.0", &[&core, &own])),
        ("0.4.0", cause("0.4.0", &[&own])),
    ] {
        index = tool.version(version, Some(&index), std::slice::from_ref(&cause));
        second.get_or_insert(index.clone());
        causes.insert(0, cause);
    }

    let mut takers = Takers::new(&world.fakes.stores);
    let takes = tool.takes("0.4.0", &index, "0.1.0");
    let brought = Brought {
        causes: causes.clone(),
        private: Default::default(),
    };
    assert_eq!(takers.brought(&takes), Ok(brought.clone()));
    assert_eq!(tool.reads(), 4);

    // Another component's bumps to the same versions read no index again.
    assert_eq!(takers.brought(&takes), Ok(brought));
    let earlier = tool.takes("0.2.0", &second.unwrap(), "0.1.0");
    assert_eq!(takers.brought(&earlier).unwrap().causes, causes[2..]);
    assert_eq!(tool.reads(), 4);
}

#[test]
fn a_take_that_cannot_be_read_whole_gives_a_reason_and_no_cause() {
    let world = World::new();
    let tool = Tool::new(&world.fakes.stores, "tool");
    let own = mark(1);
    let said = |takes: &Takes| match Takers::new(&world.fakes.stores).brought(takes) {
        Err(SeamError::Unreadable(u)) => u.said.unwrap(),
        other => panic!("{takes} answered {other:?}"),
    };
    let before = tool.version("0.1.0", None, &[]);
    let first = tool.version("0.2.0", Some(&before), &[cause("0.2.0", &[&own])]);
    let second = tool.version("0.3.0", Some(&first), &[cause("0.3.0", &[&own])]);

    let at_first = tool.takes("0.3.0", &first, "0.1.0");
    match Takers::new(&world.fakes.stores).brought(&at_first) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NameAt {
                at: Some(second.clone())
            }
        ),
        other => panic!("a name at another digest answered {other:?}"),
    }

    let never = tool.takes("0.3.0", &second, "0.0.9");
    assert!(
        said(&never).contains("0.1.0 names no cause"),
        "{}",
        said(&never)
    );
    let founded = tool.version("1.0.0", None, &[cause("1.0.0", &[&own])]);
    let never = tool.takes("1.0.0", &founded, "0.3.0");
    assert!(said(&never).contains("no version before it is 0.3.0"));

    let takes = tool.takes("0.3.0", &second, "0.1.0");
    tool.store.fault(
        StoreOp::Resolve,
        Fault::Unreadable("connection refused".into()),
        Times::Once,
    );
    assert_eq!(said(&takes), "connection refused");
    assert!(Takers::new(&world.fakes.stores).brought(&takes).is_ok());

    let mut index = tool.version("2.0.0", None, &[cause("2.0.0", &[&own])]);
    let mut hundredth = None;
    for n in 1..=101 {
        let version = format!("2.0.{n}");
        index = tool.version(&version, Some(&index), &[cause(&version, &[&own])]);
        if n == 100 {
            hundredth = Some(index.clone());
        }
    }
    let far = tool.takes("2.0.101", &index, "2.0.0");
    assert!(said(&far).contains("too many versions"), "{}", said(&far));
    let near = tool.takes("2.0.100", &hundredth.unwrap(), "2.0.0");
    let brought = Takers::new(&world.fakes.stores).brought(&near).unwrap();
    assert_eq!(brought.causes.len(), 100);
}
