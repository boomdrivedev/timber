//! A moved repository's history carried between two roots over the fakes,
//! one property over every history the root left holds, and the carry's
//! refusals; and a move read and carried at a publish's start
//! (the-version-is-derived-and-claimed-before-anything-is-packed,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head). A
//! moved repository's first publish carrying its history, and a publish
//! under a root left refused, are the conformance suite's scenarios.

use crate::world::{two_components, World};
use proptest::prelude::*;
use serde_json::json;
use timber_core::carry::{self, ChannelCarried, Marked, Root, Rooted, VersionCarried};
use timber_core::{Landed, Published, ROOT_REF};
use timber_fakes::{DriveStoreOp, FakeDriveStore, FakeStore, PolicyOp, RootsOp, StoreOp};
use timber_seams::{
    channel_name, moved_name, AgentRules, Approvers, Artifact, ArtifactMeta, Audience, ChannelId,
    ChannelName, Claim, ClaimKind, ComponentName, DeclaredInstallation, Digest, DriveStore,
    Ecosystem, EcosystemName, Envelope, Held, IndexMeta, InstallationName, Manifest, Moved,
    MovedTo, Name, Promotion, RepositoryName, Required, Revision, Satisfied, Seam, SeamError,
    SeamResult, Signature, SignerId, Source, Store, Version, Why, IN_TOTO,
};

fn root(owner: &str, name: &str) -> RepositoryName {
    RepositoryName {
        owner: owner.into(),
        name: name.into(),
    }
}

fn app() -> RepositoryName {
    root("acme", "app")
}

fn site() -> RepositoryName {
    root("acme", "site")
}

fn beta() -> ChannelId {
    ChannelId::new(None, ChannelName::new("beta"))
}

fn stable() -> ChannelId {
    ChannelId::new(None, ChannelName::new("stable"))
}

fn sealed(claim: &Claim) -> Envelope {
    Envelope::signed(
        IN_TOTO,
        claim.payload(),
        Signature {
            signer: SignerId::new("gate"),
            keyid: String::new(),
            sig: vec![7],
            material: None,
        },
    )
}

/// The version `v<version>` published into `store`: one artifact with a
/// provenance, the index with an acceptance, named; its index.
fn published(store: &FakeStore, version: &str) -> Digest {
    published_as(store, &name(version), version)
}

/// The version `version` published into `store` and named `named`.
fn published_as(store: &FakeStore, named: &Name, version: &str) -> Digest {
    let meta = ArtifactMeta::new(
        Ecosystem::new("file"),
        EcosystemName::new("site"),
        Version::new(version),
    )
    .unwrap();
    let bytes = store.put_bytes(version.as_bytes()).unwrap().digest;
    let artifact = store
        .put_artifact(&Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![bytes],
        })
        .unwrap()
        .digest;
    let claim = |subject: &Digest, kind| {
        sealed(&Claim {
            subject: subject.clone(),
            kind,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body: json!({ "of": version }),
        })
    };
    store
        .attach(&artifact, &claim(&artifact, ClaimKind::Provenance))
        .unwrap();
    let index = store
        .put_artifact(&Manifest::Index(
            IndexMeta::new(
                ComponentName::new("timber"),
                Version::new(version),
                vec![Artifact {
                    digest: artifact,
                    meta,
                }],
            )
            .unwrap(),
        ))
        .unwrap()
        .digest;
    store
        .attach(&index, &claim(&index, ClaimKind::Acceptance))
        .unwrap();
    store.name(named, &index, None).unwrap();
    index
}

fn name(version: &str) -> Name {
    Name::new(format!("v{version}"))
}

/// `channel` promoted to `version` at `index` in `drive_store` after its head,
/// the promotion attached beside the index in `store` and the channel's
/// name moved there; the promotion's envelope.
fn promoted(
    store: &FakeStore,
    drive_store: &FakeDriveStore,
    channel: &ChannelId,
    version: &str,
    index: &Digest,
) -> Envelope {
    let before = drive_store.chain(channel).ok().map(|c| c.claims);
    let predecessor = before.as_ref().and_then(|c| c.last()).map(Envelope::digest);
    let from = before
        .as_ref()
        .and_then(|c| c.last())
        .and_then(Claim::from_envelope)
        .and_then(|c| Promotion::of(&c))
        .map(|p| p.to);
    let promotion = Promotion {
        channel: channel.name.clone(),
        component: ComponentName::new("timber"),
        to: Moved {
            version: Version::new(version),
            index: index.clone(),
        },
        from: from.clone(),
        predecessor: predecessor.clone(),
        asked_by: Some(SignerId::new("gate")),
        asker: None,
        cause: None,
        executor: None,
        policy: Satisfied {
            revision: Revision::new("4f2a9c1"),
            claims: vec![],
        },
        at: 1_793_000_000,
    };
    let envelope = sealed(&promotion.claim(Revision::new("4f2a9c1")));
    drive_store
        .append(channel, &envelope, predecessor.as_ref())
        .unwrap();
    store.attach(index, &envelope).unwrap();
    store
        .name(
            &channel_name(channel),
            index,
            from.as_ref().map(|m| &m.index),
        )
        .unwrap();
    envelope
}

/// Two roots: `acme/app`, left, holding `v1.1.0` and `v1.2.0`, `beta` at
/// `v1.2.0` and `stable` at `v1.1.0`, and `acme/site`, bound, holding
/// nothing; one drive store over both, as the drive's store reads a moved
/// repository's chains across its roots.
struct Moving {
    left: FakeStore,
    bound: FakeStore,
    drive_store: FakeDriveStore,
    heads: (Envelope, Envelope),
    sources: (Source, Source),
}

impl Moving {
    fn new() -> Self {
        let (left, drive_store) = (FakeStore::new(), FakeDriveStore::new());
        let one = published(&left, "1.1.0");
        let two = published(&left, "1.2.0");
        let beta_head = promoted(&left, &drive_store, &beta(), "1.2.0", &two);
        let stable_head = promoted(&left, &drive_store, &stable(), "1.1.0", &one);
        Moving {
            left,
            bound: FakeStore::new(),
            drive_store,
            heads: (beta_head, stable_head),
            sources: (
                Source::new(Seam::Store, "fake acme/app"),
                Source::new(Seam::Store, "fake acme/site"),
            ),
        }
    }

    fn carry_with(
        &self,
        bound_drive_store: &dyn DriveStore,
        versions: &[&str],
    ) -> SeamResult<carry::Carried> {
        let (app, site) = (app(), site());
        let names: Vec<Name> = versions.iter().map(|v| name(v)).collect();
        carry::history(
            Root {
                repository: &app,
                store: &self.left,
                source: &self.sources.0,
                drive_store: &self.drive_store,
            },
            Root {
                repository: &site,
                store: &self.bound,
                source: &self.sources.1,
                drive_store: bound_drive_store,
            },
            &[app.clone(), site.clone()],
            &names,
            &[beta(), stable()],
        )
    }

    fn carry(&self) -> SeamResult<carry::Carried> {
        self.carry_with(&self.drive_store, &["1.1.0", "1.2.0"])
    }
}

fn mark_digest() -> Digest {
    Digest::of(&MovedTo { to: site() }.to_bytes())
}

/// Every digest `index` reaches in `store`: the index, each artifact it
/// names and each artifact's layers.
fn reached(store: &FakeStore, index: &Digest) -> Vec<Digest> {
    let Ok(Held::Manifest(Manifest::Index(meta))) = store.read(index) else {
        panic!("{index} is no index")
    };
    let mut digests = vec![index.clone()];
    for artifact in meta.artifacts() {
        digests.push(artifact.digest.clone());
        if let Ok(Held::Manifest(Manifest::Artifact { layers, .. })) = store.read(&artifact.digest)
        {
            digests.extend(layers);
        }
    }
    digests
}

proptest! {
    /// Whatever versions and chains the root left holds, a carry marks the
    /// root left with where it went before it writes anything else, copies
    /// each version the record claims that the root left holds with every
    /// object and claim it reaches and passes over one it does not, makes
    /// each channel's name in the bound root at its chain's head's index
    /// and passes over a channel with no chain, writes nothing else into
    /// the bound root, reads nothing of the cache, appends nothing to the
    /// drive store, and, carried again, writes nothing
    /// (each-repository-keeps-its-own-root-in-the-store,
    /// a-root-left-refuses-every-write-of-history,
    /// a-promotion-is-appended-only-after-its-predecessor-is-the-head,
    /// a-name-moves-only-from-the-digest-it-is-expected-at).
    #[test]
    fn a_carry_copies_what_the_root_left_holds_names_each_chains_head_and_again_writes_nothing(
        held in prop::collection::vec(any::<bool>(), 1..4),
        chains in prop::collection::vec(prop::collection::vec(any::<usize>(), 0..3), 0..3),
    ) {
        let (left, drive_store, bound) = (FakeStore::new(), FakeDriveStore::new(), FakeStore::new());
        let versions: Vec<(Name, Option<Digest>)> = held
            .iter()
            .enumerate()
            .map(|(n, held)| {
                let version = format!("1.{n}.0");
                (name(&version), held.then(|| published(&left, &version)))
            })
            .collect();
        let at_left: Vec<(String, Digest)> = versions
            .iter()
            .filter_map(|(name, index)| {
                index.clone().map(|i| (name.as_str().trim_start_matches('v').to_string(), i))
            })
            .collect();
        let mut channels = Vec::new();
        let mut heads = Vec::new();
        for (n, picks) in chains.iter().enumerate() {
            let channel = ChannelId::new(None, ChannelName::new(format!("c{n}")));
            let mut head = None;
            if !at_left.is_empty() {
                for pick in picks {
                    let (version, index) = &at_left[pick % at_left.len()];
                    let envelope = promoted(&left, &drive_store, &channel, version, index);
                    head = Some((envelope.digest(), index.clone()));
                }
            }
            heads.push(head);
            channels.push(channel);
        }
        let entry = left.put_bytes(b"a cache entry").unwrap().digest;
        left.name(&Name::new("cache/b7e1"), &entry, None).unwrap();

        let (app, site) = (app(), site());
        let sources = (
            Source::new(Seam::Store, "fake acme/app"),
            Source::new(Seam::Store, "fake acme/site"),
        );
        let names: Vec<Name> = versions.iter().map(|(name, _)| name.clone()).collect();
        let carry = || {
            carry::history(
                Root { repository: &app, store: &left, source: &sources.0, drive_store: &drive_store },
                Root { repository: &site, store: &bound, source: &sources.1, drive_store: &drive_store },
                &[app.clone(), site.clone()],
                &names,
                &channels,
            )
        };
        let (asked_left, appended) = (left.calls().len(), drive_store.calls().len());
        let carried = carry().unwrap_or_else(|not| panic!("the carry answered {not:?}"));
        let mut asked = left.calls().split_off(asked_left);
        asked.extend(bound.calls());

        prop_assert_eq!((&carried.from, &carried.to), (&app, &site));
        prop_assert_eq!(carried.mark, Marked::Made);
        let first: Vec<(StoreOp, serde_json::Value)> = asked
            .iter()
            .take(2)
            .map(|c| (c.op, c.given["name"].clone()))
            .collect();
        prop_assert_eq!(
            first,
            [(StoreOp::PutBytes, serde_json::Value::Null), (StoreOp::Name, json!("moved"))],
            "the root left was not marked first"
        );
        prop_assert_eq!(left.resolve(&moved_name()), Ok(mark_digest()));

        prop_assert_eq!(carried.versions.len(), versions.len());
        let mut named = vec![];
        for (carried, (name, index)) in carried.versions.iter().zip(&versions) {
            prop_assert_eq!(&carried.name, name);
            match index {
                None => {
                    prop_assert_eq!(carried.carried, VersionCarried::NotHeld);
                    prop_assert!(bound.resolve(name).is_err(), "{} was named", name);
                }
                Some(index) => {
                    prop_assert_eq!(carried.carried, VersionCarried::Copied);
                    prop_assert_eq!(bound.resolve(name), Ok(index.clone()));
                    for digest in reached(&left, index) {
                        prop_assert_eq!(bound.read(&digest), left.read(&digest));
                        prop_assert_eq!(bound.claims_of(&digest), left.claims_of(&digest));
                    }
                    named.push(name.clone());
                }
            }
        }

        let made: Vec<(ChannelId, Digest, Digest)> = channels
            .iter()
            .zip(&heads)
            .filter_map(|(c, head)| head.clone().map(|(h, i)| (c.clone(), h, i)))
            .collect();
        prop_assert_eq!(
            carried
                .channels
                .iter()
                .map(|c| (c.channel.clone(), c.head.clone(), c.index.clone(), c.name))
                .collect::<Vec<_>>(),
            made.iter()
                .map(|(c, h, i)| (c.clone(), h.clone(), i.clone(), ChannelCarried::Made))
                .collect::<Vec<_>>()
        );
        for (channel, _, index) in &made {
            prop_assert_eq!(bound.resolve(&channel_name(channel)), Ok(index.clone()));
            named.push(channel_name(channel));
        }
        named.sort();
        prop_assert_eq!(bound.contents().names.into_keys().collect::<Vec<_>>(), named);

        for call in &asked {
            let (named, at) = (&call.given["name"], &call.given["digest"]);
            prop_assert!(
                named.as_str().is_none_or(|n| !n.starts_with("cache/")) && *at != json!(entry),
                "the cache was asked of: {:?}", call.op
            );
        }
        prop_assert!(
            drive_store.calls()[appended..].iter().all(|c| c.op != DriveStoreOp::Append),
            "the carry appended to the drive store"
        );

        let (at_left, at_bound) = (left.contents(), bound.contents());
        let again = carry().unwrap_or_else(|not| panic!("the carry again answered {not:?}"));
        prop_assert_eq!(again.mark, Marked::HeldAlready);
        for (carried, (_, index)) in again.versions.iter().zip(&versions) {
            prop_assert_eq!(
                carried.carried,
                if index.is_some() { VersionCarried::HeldAlready } else { VersionCarried::NotHeld }
            );
        }
        prop_assert!(again.channels.iter().all(|c| c.name == ChannelCarried::HeldAlready));
        prop_assert_eq!(left.contents(), at_left);
        prop_assert_eq!(bound.contents(), at_bound);
    }
}

#[test]
fn a_carry_of_a_chain_as_last_read_is_unreadable() {
    let moving = Moving::new();
    moving.drive_store.chain(&beta()).unwrap();
    moving.drive_store.unreachable("ref unreadable");
    match moving.carry() {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::DriveStore);
            assert_eq!(u.what, "the chain of beta");
            assert_eq!(u.said.as_deref(), Some("ref unreadable"));
        }
        other => panic!("a chain as last read was carried: {other:?}"),
    }
    assert!(!moving
        .bound
        .contents()
        .names
        .contains_key(&channel_name(&beta())));
}

#[test]
fn a_carry_leaves_a_channel_moved_on_since_where_it_is() {
    let moving = Moving::new();
    moving.carry().unwrap();
    let three = published(&moving.bound, "1.3.0");
    let on = promoted(&moving.bound, &moving.drive_store, &beta(), "1.3.0", &three);

    // The root left's chain, read through a drive store of its own, still has
    // its head where the carry found it.
    let left_drive_store = FakeDriveStore::new();
    for (channel, head) in [(beta(), &moving.heads.0), (stable(), &moving.heads.1)] {
        left_drive_store.append(&channel, head, None).unwrap();
    }
    let (app, site) = (app(), site());
    let again = carry::history(
        Root {
            repository: &app,
            store: &moving.left,
            source: &moving.sources.0,
            drive_store: &left_drive_store,
        },
        Root {
            repository: &site,
            store: &moving.bound,
            source: &moving.sources.1,
            drive_store: &moving.drive_store,
        },
        &[app.clone(), site.clone()],
        &[name("1.1.0"), name("1.2.0")],
        &[beta(), stable()],
    )
    .unwrap();
    assert_eq!(again.channels[0].name, ChannelCarried::MovedOn);
    assert_eq!(again.channels[0].head, moving.heads.0.digest());
    assert_eq!(
        moving.bound.contents().names.get(&channel_name(&beta())),
        Some(&three)
    );
    assert_eq!(
        moving.drive_store.chain(&beta()).unwrap().claims.last(),
        Some(&on)
    );
}

#[test]
fn a_carry_finding_two_heads_is_refused_as_a_fork() {
    let moving = Moving::new();
    let (bound_drive_store, elsewhere) = (FakeDriveStore::new(), published(&moving.bound, "1.3.0"));
    let theirs = promoted(
        &moving.bound,
        &bound_drive_store,
        &beta(),
        "1.3.0",
        &elsewhere,
    );
    match moving.carry_with(&bound_drive_store, &["1.1.0", "1.2.0"]) {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source, moving.sources.1);
            assert_eq!(
                r.why,
                Why::Fork {
                    predecessor: None,
                    claims: vec![moving.heads.0.digest(), theirs.digest()],
                }
            );
        }
        other => panic!("two heads were carried: {other:?}"),
    }
    assert_eq!(
        moving.bound.contents().names.get(&channel_name(&beta())),
        Some(&elsewhere)
    );
}

/// The world's landed head.
fn landed(world: &World) -> Landed {
    Landed::check(&world.fakes.landing, &world.main, &world.head).unwrap()
}

/// What a read of the root wrote of it; the declarations it read are
/// handed back only where it carried.
fn rooted(world: &World) -> SeamResult<Option<Rooted>> {
    let landed = landed(world);
    let seams = world.fakes.seams();
    let read = carry::root(
        &seams,
        &world.history(),
        seams.policy.as_ref(),
        seams.policy.as_ref(),
        &landed,
        &landed.judging(),
    )?;
    assert_eq!(
        read.declared.is_some(),
        matches!(read.rooted, Some(Rooted::Carried(_))),
        "{read:?}"
    );
    Ok(read.rooted)
}

fn record(world: &World) -> Vec<RepositoryName> {
    world.history().roots(&landed(world)).unwrap()
}

fn recorded(world: &World, root: &RepositoryName) {
    world.history().record_root(&landed(world), root).unwrap();
}

fn lib(channel: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new(channel))
}

fn web(channel: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new("web")), ChannelName::new(channel))
}

fn in_force(world: &World, channel: &ChannelId) {
    world.fakes.policy.require(
        Audience::Channel(channel.clone()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
}

/// The world moved from `acme/app` to `acme/site`: the record naming
/// `acme/app`, the roots bound to `acme/site`, and `acme/app` bound with
/// a store holding the world's two tagged versions, `lib/beta` promoted
/// to `lib`'s, and a drive store of its own; the root left's store and drive store.
/// The bound drive store answers `lib/beta`'s chain as the root left's does,
/// as a drive store handed both roots reads it across them.
fn moved(world: &World) -> (FakeStore, FakeDriveStore) {
    recorded(world, &app());
    world.fakes.roots.bind(&site());
    let (left, drive_store) = (FakeStore::new(), FakeDriveStore::new());
    let lib_index = published_as(&left, &Name::new("lib:lib-v0.1.0"), "0.1.0");
    published_as(&left, &Name::new("web:web-v0.1.0"), "0.1.0");
    let head = promoted(&left, &drive_store, &lib("beta"), "0.1.0", &lib_index);
    world
        .fakes
        .drive_store
        .append(&lib("beta"), &head, None)
        .unwrap();
    world.fakes.roots.leave(&app(), &left, &drive_store);
    in_force(world, &lib("beta"));
    (left, drive_store)
}

fn roots_ops(world: &World) -> Vec<RootsOp> {
    world.fakes.roots.calls().iter().map(|c| c.op).collect()
}

#[test]
fn no_root_bound_reads_nothing_and_writes_nothing() {
    let world = World::new();
    assert_eq!(rooted(&world), Ok(None));
    assert!(world.fakes.store.calls().is_empty(), "the store was asked");
    assert!(
        world.fakes.drive_store.calls().is_empty(),
        "the drive store was asked"
    );
    assert_eq!(roots_ops(&world), [RootsOp::Bound]);
    assert_eq!(
        world
            .shared
            .refs()
            .iter()
            .filter(|(name, _)| name == ROOT_REF)
            .count(),
        0,
        "the record was written"
    );
}

#[test]
fn an_empty_record_records_the_bound_root_and_the_same_root_in_another_case_carries_nothing() {
    let world = World::new();
    world.fakes.roots.bind(&root("Acme", "Site"));
    assert_eq!(rooted(&world), Ok(Some(Rooted::Recorded { root: site() })));
    assert_eq!(record(&world), [site()]);
    assert_eq!(rooted(&world), Ok(None));
    assert_eq!(record(&world), [site()]);
    assert_eq!(roots_ops(&world), [RootsOp::Bound, RootsOp::Bound]);
}

#[test]
fn a_carry_refused_leaves_the_record_at_the_root_left() {
    let world = World::new();
    let (left, _) = moved(&world);
    let web_mark = left
        .put_bytes(
            &MovedTo {
                to: root("acme", "web"),
            }
            .to_bytes(),
        )
        .unwrap()
        .digest;
    left.name(&moved_name(), &web_mark, None).unwrap();
    match rooted(&world) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::RootMoved {
                from: app(),
                to: root("acme", "web"),
            }
        ),
        other => panic!("a carry from a root marked elsewhere answered {other:?}"),
    }
    assert_eq!(record(&world), [app()]);
}

#[test]
fn a_carry_lists_every_declared_components_versions_and_every_channel_once() {
    let world = World::new();
    world.repo.tag("lib-v0.9.0", &world.start);
    world.repo.tag("lib-v0.10.0", &world.head);
    let (_, drive_store) = moved(&world);
    for channel in [lib("stable"), web("beta")] {
        in_force(&world, &channel);
    }
    for (name, channel) in [("first", lib("beta")), ("edge", web("edge"))] {
        world.fakes.policy.declares_at(
            &world.head,
            DeclaredInstallation {
                name: InstallationName::new(name),
                channel,
                waits: false,
                approvers: vec![],
                target: None,
                applied_by: None,
                setup: vec![],
                address: None,
                agents: AgentRules::default(),
            },
        );
    }
    let asked = drive_store.calls().len();
    let answer = rooted(&world);
    let Ok(Some(Rooted::Carried(carried))) = answer else {
        panic!("the move was not carried: {answer:?}")
    };
    assert_eq!(
        carried
            .versions
            .iter()
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>(),
        [
            "lib:lib-v0.1.0",
            "lib:lib-v0.9.0",
            "lib:lib-v0.10.0",
            "web:web-v0.1.0"
        ]
    );
    let asked_of: Vec<String> = drive_store.calls()[asked..]
        .iter()
        .filter(|c| c.op == DriveStoreOp::Chain)
        .map(|c| c.given["channel"].to_string())
        .collect();
    let mut once = asked_of.clone();
    once.dedup();
    assert_eq!(asked_of.len(), 4, "{asked_of:?}");
    assert_eq!(once, asked_of, "a channel was asked twice: {asked_of:?}");
}

#[test]
fn a_moved_repositorys_drive_store_is_handed_its_roots_and_the_carry_appends_nothing() {
    let world = World::new();
    moved(&world);
    let before = world.fakes.drive_store.calls().len();
    let answer = rooted(&world);
    assert!(
        matches!(answer, Ok(Some(Rooted::Carried(_)))),
        "the move was not carried: {answer:?}"
    );
    let asked = world.fakes.drive_store.calls()[before..].to_vec();
    assert!(
        asked
            .iter()
            .all(|c| c.op != timber_fakes::DriveStoreOp::Append),
        "the carry appended to the drive store: {asked:?}"
    );
    let handed_at = asked
        .iter()
        .position(|c| c.op == timber_fakes::DriveStoreOp::Across)
        .expect("the drive store was handed no roots");
    assert!(
        asked[..handed_at]
            .iter()
            .all(|c| c.op != timber_fakes::DriveStoreOp::Chain),
        "a chain was read before the drive store was handed its roots: {asked:?}"
    );
    let handed = asked
        .iter()
        .rev()
        .find(|c| c.op == timber_fakes::DriveStoreOp::Across)
        .expect("the drive store was handed no roots");
    assert_eq!(
        handed.given["roots"],
        serde_json::json!([
            { "owner": "acme", "name": "app" },
            { "owner": "acme", "name": "site" }
        ])
    );

    // The next publish's read hands the same roots and carries nothing.
    assert_eq!(rooted(&world), Ok(None));
    let again = world
        .fakes
        .drive_store
        .calls()
        .into_iter()
        .rev()
        .find(|c| c.op == timber_fakes::DriveStoreOp::Across)
        .unwrap();
    assert_eq!(again.given["roots"], handed.given["roots"]);
}

/// A moved repository's first publish, its landing naming a judging
/// revision that declares `lib` alone: the declarations are asked once, at
/// that revision, before anything else of the policy, and what is carried
/// and published is `lib`'s
/// (a-publish-records-its-landings-policy-after-its-root-and-before-its-components).
#[test]
fn a_carry_reads_the_declarations_at_the_judging_revision_before_the_policy() {
    let world = World::new();
    moved(&world);
    let mut lib_alone = two_components();
    lib_alone.components.truncate(1);
    world
        .fakes
        .policy
        .declares_at_revision(&world.start, lib_alone);
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &world.start);

    let publish = world.publish(&world.ask()).unwrap();
    let asked = world.fakes.policy.calls();
    assert_eq!(asked[0].op, PolicyOp::Declarations, "{asked:?}");
    assert_eq!(asked[0].given["revision"], world.start.as_str());
    assert_eq!(
        asked
            .iter()
            .filter(|c| c.op == PolicyOp::Declarations)
            .count(),
        1,
        "the declarations were asked again: {asked:?}"
    );
    let Some(Rooted::Carried(carried)) = &publish.rooted else {
        panic!("the move was not carried: {publish:?}")
    };
    let carried: Vec<&str> = carried.versions.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(carried, ["lib:lib-v0.1.0"]);
    let declarations = publish.declarations.as_ref().unwrap();
    assert_eq!(declarations.revision, world.start);
    assert!(
        matches!(
            &publish.components[..],
            [(lib, Ok(Published::Version { .. }))] if lib.as_str() == "lib"
        ),
        "{publish:?}"
    );
}
