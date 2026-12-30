//! What caused a version, through a publish over the fakes
//! (each-version-carries-the-path-of-what-caused-it).

use std::path::Path;
use std::sync::Arc;

use timber_core::{
    last_version, publish, Ask, Brought, History, Landed, Last, Published, Said, Takers, Unsaid,
    VersionsOf, Visibility,
};
use timber_fakes::{
    FakeSharedHistory, FakeStore, FakeStores, FakeTreeMerge, Fault, StoreOp, Times,
};
use timber_seams::cause::Cause;
use timber_seams::{
    Branch, Bump, Caused, Claim, ComponentName, Digest, Held, IndexMeta, Link, Manifest, Mark,
    Name, PushedRef, RepositoryName, Revision, Seam, SeamError, SeamResult, SharedHistory,
    SignerId, Source, Store, Takes, Version, Why,
};

use crate::world::{version_of, World, HOST};

/// `lib`'s last version before the landed `revision`.
fn last(world: &World, revision: &Revision) -> Option<Last> {
    let landed = Landed::check(&world.fakes.landing, &world.main, revision).unwrap();
    let lib = &world.declared.components[0];
    let of = VersionsOf::Default;
    last_version(&world.fakes.seams(), &world.history(), &landed, &of, lib).unwrap()
}

/// The ask of `component` at `revision`.
fn asked(world: &World, component: &str, revision: &Revision) -> Ask {
    Ask {
        revision: revision.clone(),
        ..world.ask_for(component)
    }
}

/// `lib` published at `revision`: its tag and its index.
fn published_at(world: &World, revision: &Revision) -> (String, Digest) {
    let published = world.publish_one(&asked(world, "lib", revision)).unwrap();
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

/// A bolt's version on the commit that `main` then takes is none that `main`'s
/// next one comes after, so that one names every change since `main`'s last.
#[test]
fn a_bolts_version_on_mains_line_is_not_mains_last_version() {
    let world = World::new();
    let release = published_at(&world, &world.head);
    let feat = world.next("feat: of the bolt");
    let bolt = Branch::new("bolt/x");
    world.fakes.landing.land(&bolt, &feat);
    let host = SignerId::new(HOST);
    world.fakes.signer.in_run(&host, Some(&bolt));
    let on_the_bolt = Ask {
        branch: bolt,
        ..asked(&world, "lib", &feat)
    };
    let published = world.publish_one(&on_the_bolt).unwrap();
    assert_eq!(version_of(&published).0.as_str(), "0.3.0-bolt.x.1");
    world.fakes.signer.in_run(&host, Some(&world.main));
    let next = world.next("fix: mend");
    assert_eq!(named(last(&world, &next)), Some(release));
    assert_eq!(published_at(&world, &next).0, "lib-v0.3.0");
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

/// A version published: its number, its index's digest, what the index
/// says, and what the publish says of its causes.
struct Made {
    version: String,
    index: Digest,
    meta: IndexMeta,
    said: Said,
}

impl Made {
    fn mark(&self) -> &Mark {
        self.meta.mark().expect("the index names a mark")
    }

    /// The cause this version is itself.
    fn itself(&self) -> Cause {
        cause(&self.version, &[self.mark()])
    }
}

fn index_at(store: &FakeStore, index: &Digest) -> IndexMeta {
    match store.read(index) {
        Ok(Held::Manifest(Manifest::Index(meta))) => meta,
        other => panic!("{index} is no index: {other:?}"),
    }
}

/// What `answer` published into `world`'s store; the publish's causes are
/// the index's.
fn made(world: &World, answer: SeamResult<Published>) -> Made {
    let answer = answer.unwrap();
    let (version, index) = version_of(&answer);
    let Published::Version { caused, .. } = &answer else {
        panic!("no version was taken: {answer:?}")
    };
    let meta = index_at(&world.fakes.store, index);
    assert_eq!(caused.causes, meta.causes());
    Made {
        version: version.to_string(),
        index: index.clone(),
        meta,
        said: caused.clone(),
    }
}

/// `component` published at `revision`.
fn publishes(world: &World, component: &str, revision: &Revision) -> Made {
    made(world, world.publish_one(&asked(world, component, revision)))
}

/// The message of a bump that took `takes` and made `tree`.
fn bumping(takes: &[Takes], tree: &str) -> String {
    let bump = Bump {
        takes: takes.to_vec(),
        tree: tree.to_string(),
    };
    format!("fix(deps): take what is new\n\n{}", bump.trailers())
}

/// A bump that took `takes`, writing `files`, landed on `main`.
fn bumped(world: &World, takes: &[Takes], files: &[(&str, &str)]) -> Revision {
    let tree = world.repo.tree_with(files);
    let bump = world.repo.commit_tree(&bumping(takes, &tree), &tree, None);
    world.landed(&bump);
    bump
}

/// `lib`'s lock file, which a bump writes.
const LOCK: &str = "crates/lib/lock";

/// A tool whose `0.1.0` is pinned and whose `0.2.0` is a fix of its own:
/// what a bump to it takes, and the cause it brings.
fn tool_moved(world: &World) -> (Tool, Takes, Cause) {
    let tool = Tool::new(&world.fakes.stores, "tool");
    let first = tool.version("0.1.0", None, &[cause("0.1.0", &[&mark(1)])]);
    let fix = cause("0.2.0", &[&mark(1)]);
    let index = tool.version("0.2.0", Some(&first), std::slice::from_ref(&fix));
    let takes = tool.takes("0.2.0", &index, "0.1.0");
    (tool, takes, fix)
}

/// `cause` carried on by the component whose mark is `through`.
fn on(cause: &Cause, through: &Mark) -> Cause {
    let path = cause.path().iter().chain([through]).cloned().collect();
    Cause::new(cause.version().clone(), path).unwrap()
}

#[test]
fn a_first_version_names_itself_by_its_own_mark() {
    let world = World::new();
    let first = publishes(&world, "lib", &world.head);
    assert_eq!(first.meta.causes(), [first.itself()]);
    assert_eq!(first.meta.previous(), None);
    assert!(first.meta.private().is_empty());
    assert_eq!(first.said.own, Some(true));
    assert_eq!(first.said.takes, []);
    let both = world.next_touching("feat: both", &["crates/lib", "site"]);
    let web = publishes(&world, "web", &both);
    assert_ne!(web.mark(), first.mark(), "two components share a mark");
    let next = publishes(&world, "lib", &both);
    assert_eq!(next.mark(), first.mark());
    assert_eq!(next.meta.previous(), Some(&first.index));
    assert_eq!(next.meta.causes(), [next.itself()]);
}

#[test]
fn a_bump_alone_carries_the_causes_on() {
    let world = World::new();
    let first = publishes(&world, "lib", &world.head);
    let (_, takes, fix) = tool_moved(&world);
    let bump = bumped(
        &world,
        std::slice::from_ref(&takes),
        &[(LOCK, "tool 0.2.0")],
    );
    let made = publishes(&world, "lib", &bump);
    assert_eq!(made.meta.causes(), [on(&fix, made.mark())]);
    assert_eq!(made.meta.previous(), Some(&first.index));
    assert_eq!(made.said.own, Some(false));
    let [taken] = &made.said.takes[..] else {
        panic!("{:?}", made.said)
    };
    assert_eq!((&taken.takes, &taken.unread), (&takes, &None));
}

#[test]
fn a_bump_and_a_fix_name_both() {
    let world = World::new();
    publishes(&world, "lib", &world.head);
    let (tool, takes, fix) = tool_moved(&world);
    bumped(&world, &[takes], &[(LOCK, "tool 0.2.0")]);
    let made = publishes(&world, "lib", &world.next("fix: mend"));
    let both = [on(&fix, made.mark()), made.itself()];
    let mut named = made.meta.causes().to_vec();
    named.sort_by_key(|cause| cause != &both[0]);
    assert_eq!(named, both);
    assert_eq!(made.said.own, Some(true));

    // A version taken that cannot be read is a change of the new one's
    // own, said with the store's words.
    let index = tool.version("0.3.0", None, &[cause("0.3.0", &[&mark(1)])]);
    let takes = tool.takes("0.3.0", &index, "0.2.0");
    let bump = bumped(&world, &[takes], &[(LOCK, "tool 0.3.0")]);
    let refused = Fault::Unreadable("connection refused".into());
    tool.store.fault(StoreOp::Resolve, refused, Times::Once);
    let made = publishes(&world, "lib", &bump);
    assert_eq!(made.meta.causes(), [made.itself()]);
    match &made.said.takes[0].unread {
        Some(SeamError::Unreadable(u)) => assert_eq!(u.said.as_deref(), Some("connection refused")),
        other => panic!("a store that did not answer gave {other:?}"),
    }
    let said = serde_json::to_value(&made.said).unwrap();
    let error = &said["takes"][0]["unread"]["error"];
    assert_eq!(error["kind"], "unreadable", "{said}");
    assert_eq!(error["said"], "connection refused", "{said}");
}

#[test]
fn a_bump_outside_a_components_paths_gives_it_no_cause() {
    let world = World::new();
    let start = world.next_touching("feat: both", &["crates/lib", "site"]);
    publishes(&world, "lib", &start);
    publishes(&world, "web", &start);
    let (_, takes, fix) = tool_moved(&world);
    bumped(&world, &[takes], &[("site/lock", "tool 0.2.0")]);
    let head = world.next("fix: mend");
    let lib = publishes(&world, "lib", &head);
    assert_eq!(lib.meta.causes(), [lib.itself()]);
    assert_eq!(lib.said.takes, []);
    let web = publishes(&world, "web", &head);
    assert_eq!(web.meta.causes(), [on(&fix, web.mark())]);
}

/// A shared history that refuses the ref of `lib`'s mark.
struct RefusesLibs;

impl SharedHistory for RefusesLibs {
    fn list(
        &self,
        at: &Path,
        remote: &str,
        pattern: &str,
        what: &str,
    ) -> SeamResult<Vec<(String, String)>> {
        FakeSharedHistory.list(at, remote, pattern, what)
    }

    fn push(
        &self,
        at: &Path,
        remote: &str,
        from: &str,
        to: &str,
        what: &str,
    ) -> SeamResult<PushedRef> {
        if to == timber_core::mark_ref(&ComponentName::new("lib")) {
            return Ok(PushedRef::Rejected("this ref may not be made".into()));
        }
        FakeSharedHistory.push(at, remote, from, to, what)
    }

    fn fetch(&self, at: &Path, remote: &str, name: &str, what: &str) -> SeamResult<()> {
        FakeSharedHistory.fetch(at, remote, name, what)
    }
}

#[test]
fn a_mark_that_is_refused_stops_its_component_alone() {
    let world = World::new();
    let both = world.next_touching("feat: both", &["crates/lib", "site"]);
    let ask = Ask {
        component: None,
        ..asked(&world, "lib", &both)
    };
    let merges = Arc::new(FakeTreeMerge::default());
    let history = History::reaching(&world.repo.path, Arc::new(RefusesLibs), merges).unwrap();
    let mut answers = publish(&world.fakes.seams(), &history, &ask)
        .unwrap()
        .components
        .into_iter();
    match answers.next().unwrap().1 {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.said.as_deref(), Some("this ref may not be made"))
        }
        other => panic!("lib went on without its mark: {other:?}"),
    }
    made(&world, answers.next().unwrap().1);
    let indexes = world.fakes.store.calls();
    let indexes = indexes.iter().filter(|call| {
        let put: Result<Manifest, _> = serde_json::from_value(call.given["manifest"].clone());
        call.op == StoreOp::PutArtifact && matches!(put, Ok(Manifest::Index(_)))
    });
    assert_eq!(indexes.count(), 1, "an index of lib's was put");
}

#[test]
fn a_repeat_publish_answers_the_indexs_causes_and_reads_no_version_taken() {
    let world = World::new();
    publishes(&world, "lib", &world.head);
    let (tool, takes, _) = tool_moved(&world);
    let bump = bumped(&world, &[takes], &[(LOCK, "tool 0.2.0")]);
    let first = publishes(&world, "lib", &bump);
    let before = tool.store.calls().len();
    let gone = Fault::Unreadable("connection refused".into());
    tool.store.fault(StoreOp::Resolve, gone, Times::UntilHealed);
    let again = publishes(&world, "lib", &bump);
    assert_eq!(again.index, first.index);
    assert_eq!(again.said.causes, first.said.causes);
    assert_eq!(again.said.own, Some(false));
    assert_eq!(again.said.takes, []);
    assert_eq!(
        tool.store.calls().len(),
        before,
        "the version taken was read"
    );
}

#[test]
fn the_link_names_the_index_that_holds_the_causes() {
    let world = World::new();
    let made = publishes(&world, "lib", &world.head);
    let links: Vec<Link> = world
        .fakes
        .store
        .claims_of(&made.index)
        .unwrap()
        .iter()
        .filter_map(Claim::from_envelope)
        .filter_map(|claim| Link::of(&claim))
        .collect();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].index, made.index);
    let changed = made.meta.clone().caused(Caused {
        mark: made.meta.mark().cloned(),
        causes: vec![cause(&made.version, &[&mark(9)])],
        ..Default::default()
    });
    let put = |meta| world.fakes.store.put_artifact(&Manifest::Index(meta));
    assert_ne!(put(changed).unwrap().digest, made.index);
    assert_eq!(put(made.meta).unwrap().digest, made.index);
}

/// The first silent case: a person's file inside a bump's commit.
#[test]
fn a_commit_that_changes_more_than_the_version_it_takes_is_a_cause_too() {
    for more in [&[][..], &[("crates/lib/more", "a person's")]] {
        let world = World::new();
        publishes(&world, "lib", &world.head);
        let (_, takes, fix) = tool_moved(&world);
        let mut files = vec![(LOCK, "tool 0.2.0")];
        let message = bumping(&[takes], &world.repo.tree_with(&files));
        files.extend(more);
        let tree = world.repo.tree_with(&files);
        let landed = world.repo.commit_tree(&message, &tree, None);
        world.landed(&landed);
        let made = publishes(&world, "lib", &landed);
        assert!(made.meta.causes().contains(&on(&fix, made.mark())));
        assert_eq!(made.meta.causes().len(), 1 + more.len());
        assert_eq!(
            made.meta.causes().contains(&made.itself()),
            !more.is_empty()
        );
        assert_eq!(made.said.own, Some(!more.is_empty()));
    }
}

/// A lock file of two pins far enough apart to merge.
fn pins(tool: &str, other: &str) -> String {
    format!("tool {tool}\n2\n3\n4\n5\n6\nother {other}\n")
}

/// A bump on the branch `bump` to `tool`'s `0.2.0` beside a change of
/// `main`'s that writes the lock file as `main`, `lib` published at it:
/// the bump, what it took and the cause that brings; `main` checked out.
fn bump_beside(world: &World, main: &str) -> (Revision, Takes, Cause) {
    world
        .repo
        .commit("feat: pin", &[(LOCK, &pins("0.1.0", "1"))]);
    world.repo.branch("bump", None);
    let (_, takes, fix) = tool_moved(world);
    let tree = world.repo.tree_with(&[(LOCK, &pins("0.2.0", "1"))]);
    let message = bumping(std::slice::from_ref(&takes), &tree);
    let bump = world.repo.commit_tree(&message, &tree, None);
    world.repo.checkout("main");
    let base = world.repo.commit("fix: main moves on", &[(LOCK, main)]);
    world.landed(&base);
    publishes(world, "lib", &base);
    (bump, takes, fix)
}

/// The second: a landing's merge, whose message says what sluice's does.
#[test]
fn a_merge_made_by_sluice_is_no_cause() {
    let world = World::new();
    let (bump, _, fix) = bump_beside(&world, &pins("0.1.0", "2"));
    let tree = world.repo.tree_merging(&bump, &[]);
    let message = "chore(merge): land bump\n\nSluice-Unit: bump\nSluice-Candidate: 4f2a9c1\n";
    let landing = world.repo.commit_tree(message, &tree, Some(&bump));
    world.landed(&landing);
    assert_eq!(
        world.repo.blob(&format!("HEAD:{LOCK}")).trim_end(),
        pins("0.2.0", "2").trim_end()
    );
    let made = publishes(&world, "lib", &landing);
    assert_eq!(made.meta.causes(), [on(&fix, made.mark())]);
    assert_eq!(made.said.own, Some(false));
}

/// The third: the merge in which a bump's script writes a lock file again.
#[test]
fn a_merge_the_bumps_script_makes_after_a_conflict_is_part_of_its_bump() {
    for by_script in [true, false] {
        let world = World::new();
        let (bump, takes, fix) = bump_beside(&world, &pins("0.1.5", "1"));
        let tree = world
            .repo
            .tree_merging(&bump, &[(LOCK, &pins("0.2.0 again", "1"))]);
        let message = match by_script {
            true => bumping(&[takes], &tree),
            false => "chore: merge main".to_string(),
        };
        let merge = world.repo.commit_tree(&message, &tree, Some(&bump));
        world.landed(&merge);
        let made = publishes(&world, "lib", &merge);
        assert!(made.meta.causes().contains(&on(&fix, made.mark())));
        assert_eq!(made.meta.causes().len(), if by_script { 1 } else { 2 });
        assert_eq!(made.said.own, Some(!by_script));
    }
}

/// The fourth: a pin that moves over three versions at once.
#[test]
fn several_versions_taken_in_one_step_give_each_ones_causes() {
    let world = World::new();
    publishes(&world, "lib", &world.head);
    let tool = Tool::new(&world.fakes.stores, "tool");
    let (own, core) = (mark(1), mark(2));
    let mut index = tool.version("0.1.0", None, &[cause("0.1.0", &[&own])]);
    for (version, cause) in [
        ("0.2.0", cause("0.2.0", &[&own])),
        ("0.3.0", cause("2.0.0", &[&core, &own])),
        ("0.4.0", cause("0.4.0", &[&own])),
    ] {
        index = tool.version(version, Some(&index), &[cause]);
    }
    let takes = tool.takes("0.4.0", &index, "0.1.0");
    let bump = bumped(&world, &[takes], &[(LOCK, "tool 0.4.0")]);
    let made = publishes(&world, "lib", &bump);
    let lib = made.mark();
    assert_eq!(
        made.meta.causes(),
        [
            cause("0.2.0", &[&own, lib]),
            cause("0.4.0", &[&own, lib]),
            cause("2.0.0", &[&core, &own, lib]),
        ]
    );
}

/// A repository of a circle: its world, its name, the random digits its
/// marks are made of, and whether anyone can read it.
struct Side {
    world: World,
    name: &'static str,
    fresh: u8,
    visibility: Visibility,
}

impl Side {
    fn new(name: &'static str, fresh: u8, visibility: Visibility) -> Side {
        Side {
            world: World::new(),
            name,
            fresh,
            visibility,
        }
    }

    fn repository(&self) -> RepositoryName {
        RepositoryName {
            owner: "acme".into(),
            name: self.name.into(),
        }
    }

    /// This side's versions readable to `other`.
    fn read_by(&self, other: &Side) {
        other.world.fakes.stores.bind_for(
            &format!("registry {REGISTRY}"),
            &self.repository(),
            self.world.fakes.store.clone(),
        );
    }

    fn publishes(&self, revision: &Revision) -> Made {
        let ask = Ask {
            drive: None,
            fresh_mark: mark(self.fresh),
            visibility: Ok(self.visibility),
            ..asked(&self.world, "lib", revision)
        };
        made(&self.world, self.world.publish_one(&ask))
    }

    /// Whether `other` holds something new to the component whose mark is
    /// `mine`: a cause that did not come through it.
    fn wants(mine: &Mark, other: &Made) -> bool {
        let causes = other.meta.causes();
        causes.is_empty() || causes.iter().any(|cause| !cause.path().contains(mine))
    }

    /// The version published once a bump takes `made` of `from`, whose
    /// pin was at `after`.
    fn takes(&self, from: &Side, made: &Made, after: &Made) -> Made {
        let takes = Takes {
            registry: REGISTRY.into(),
            repository: from.repository(),
            name: Name::new(format!("lib:lib-v{}", made.version)),
            index: made.index.clone(),
            after: Version::new(&after.version),
        };
        let lock = format!("{} {}", from.name, made.version);
        self.publishes(&bumped(&self.world, &[takes], &[(LOCK, &lock)]))
    }
}

#[test]
fn a_change_goes_around_two_repositories_once() {
    let a = Side::new("a", 1, Visibility::Public);
    let b = Side::new("b", 2, Visibility::Public);
    a.read_by(&b);
    b.read_by(&a);
    let (a_start, b_start) = (a.publishes(&a.world.head), b.publishes(&b.world.head));

    // A fix goes around and stops.
    let fix = a.publishes(&a.world.next("fix: mend"));
    assert!(Side::wants(b_start.mark(), &fix));
    let taken = b.takes(&a, &fix, &a_start);
    assert_eq!(taken.meta.causes(), [on(&fix.itself(), taken.mark())]);
    assert!(!Side::wants(fix.mark(), &taken), "the fix came back as new");

    // Something of the other's comes along.
    let both = b.publishes(&b.world.next("fix: mend b"));
    assert!(Side::wants(fix.mark(), &both));
    let back = a.takes(&b, &both, &b_start);
    assert_eq!(back.meta.causes().len(), 2, "{:?}", back.meta.causes());
    assert_eq!(back.said.own, Some(false));
    assert!(
        !Side::wants(both.mark(), &back),
        "the change went on around"
    );
}

#[test]
fn a_circle_through_a_private_repository_stops_at_the_public_one() {
    let site = Side::new("site", 1, Visibility::Public);
    let app = Side::new("app", 2, Visibility::Private);
    site.read_by(&app);
    app.read_by(&site);
    let (site_start, app_start) = (
        site.publishes(&site.world.head),
        app.publishes(&app.world.head),
    );
    assert_eq!(app_start.meta.private(), [app_start.mark().clone()]);

    // A change that began in the private one is the public one's own.
    let fix = app.publishes(&app.world.next("fix: mend"));
    assert!(Side::wants(site_start.mark(), &fix));
    let taken = site.takes(&app, &fix, &app_start);
    assert_eq!(taken.meta.causes(), [taken.itself()]);

    let back = app.takes(&site, &taken, &site_start);
    assert_eq!(back.meta.causes(), [on(&taken.itself(), back.mark())]);
    assert!(
        !Side::wants(taken.mark(), &back),
        "the change went on around"
    );

    for made in [&site_start, &taken] {
        let written = serde_json::to_string(&made.meta).unwrap();
        assert!(!written.contains(fix.mark().as_str()), "{written}");
        assert!(made.meta.private().is_empty());
    }
}

#[test]
fn a_version_of_a_repository_not_known_public_names_no_cause_and_says_why() {
    let world = World::new();
    let not = SeamError::unreadable(
        &Source::new(Seam::History, "origin"),
        "whether anyone can read it",
        Some("503".into()),
    );
    let ask = Ask {
        visibility: Err(not.clone()),
        ..world.ask_for("lib")
    };
    let made = made(&world, world.publish_one(&ask));
    assert!(made.meta.causes().is_empty() && made.meta.mark().is_some());
    assert_eq!(made.said.unsaid, Some(Unsaid::Visibility(not)));
}
