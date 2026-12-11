//! A moved repository's history carried between two roots over the fakes,
//! and a move read and carried at a publish's start
//! (the-version-is-derived-and-claimed-before-anything-is-packed,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head).

use crate::world::World;
use serde_json::json;
use timber_core::carry::{self, ChannelCarried, Marked, Root, Rooted, VersionCarried};
use timber_core::{Landed, ROOT_REF};
use timber_fakes::{FakeLedger, FakeStore, LedgerOp, RootsOp, StoreOp};
use timber_seams::{
    channel_name, moved_name, Approvers, Artifact, ArtifactMeta, Audience, ChannelId, ChannelName,
    Claim, ClaimKind, ComponentName, DeclaredInstallation, Digest, Ecosystem, EcosystemName,
    Envelope, Held, IndexMeta, InstallationName, Ledger, Manifest, Moved, MovedTo, Name, Promotion,
    RepositoryName, Required, Revision, Satisfied, Seam, SeamError, SeamResult, Signature,
    SignerId, Source, Store, Version, Why, IN_TOTO,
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

/// `channel` promoted to `version` at `index` in `ledger` after its head,
/// the promotion attached beside the index in `store` and the channel's
/// name moved there; the promotion's envelope.
fn promoted(
    store: &FakeStore,
    ledger: &FakeLedger,
    channel: &ChannelId,
    version: &str,
    index: &Digest,
) -> Envelope {
    let before = ledger.chain(channel).ok().map(|c| c.claims);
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
        asked_by: SignerId::new("gate"),
        asker: None,
        cause: None,
        policy: Satisfied {
            revision: Revision::new("4f2a9c1"),
            claims: vec![],
        },
        at: 1_793_000_000,
    };
    let envelope = sealed(&promotion.claim(Revision::new("4f2a9c1")));
    ledger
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
/// nothing; one ledger over both, as the drive's store reads a moved
/// repository's chains across its roots.
struct Moving {
    left: FakeStore,
    bound: FakeStore,
    ledger: FakeLedger,
    indexes: (Digest, Digest),
    heads: (Envelope, Envelope),
    sources: (Source, Source),
}

impl Moving {
    fn new() -> Self {
        let (left, ledger) = (FakeStore::new(), FakeLedger::new());
        let one = published(&left, "1.1.0");
        let two = published(&left, "1.2.0");
        let beta_head = promoted(&left, &ledger, &beta(), "1.2.0", &two);
        let stable_head = promoted(&left, &ledger, &stable(), "1.1.0", &one);
        Moving {
            left,
            bound: FakeStore::new(),
            ledger,
            indexes: (one, two),
            heads: (beta_head, stable_head),
            sources: (
                Source::new(Seam::Store, "fake acme/app"),
                Source::new(Seam::Store, "fake acme/site"),
            ),
        }
    }

    fn carry_with(
        &self,
        bound_ledger: &dyn Ledger,
        versions: &[&str],
    ) -> SeamResult<carry::Carried> {
        let (app, site) = (app(), site());
        let names: Vec<Name> = versions.iter().map(|v| name(v)).collect();
        carry::history(
            Root {
                repository: &app,
                store: &self.left,
                source: &self.sources.0,
                ledger: &self.ledger,
            },
            Root {
                repository: &site,
                store: &self.bound,
                source: &self.sources.1,
                ledger: bound_ledger,
            },
            &[app.clone(), site.clone()],
            &names,
            &[beta(), stable()],
        )
    }

    fn carry(&self) -> SeamResult<carry::Carried> {
        self.carry_with(&self.ledger, &["1.1.0", "1.2.0"])
    }
}

/// The bound keeper as the host's bindings bind it, with no roots: it
/// reads `acme/site`'s chains alone, `bound`, until it is handed roots
/// that hold `acme/app`, then each chain across them, `left`'s claims
/// first, as the drive's keeper reads a moved repository's chains; and it
/// appends under `acme/site` alone.
struct BoundAlone<'a> {
    left: &'a FakeLedger,
    bound: FakeLedger,
    roots: std::cell::RefCell<Vec<RepositoryName>>,
}

impl<'a> BoundAlone<'a> {
    fn new(left: &'a FakeLedger) -> Self {
        BoundAlone {
            left,
            bound: FakeLedger::new(),
            roots: std::cell::RefCell::new(Vec::new()),
        }
    }
}

impl Ledger for BoundAlone<'_> {
    fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest> {
        self.bound.append(channel, promotion, predecessor)
    }
    fn chain(&self, channel: &ChannelId) -> SeamResult<timber_seams::Chain> {
        if !self.roots.borrow().contains(&app()) {
            return self.bound.chain(channel);
        }
        let mut claims = match self.left.chain(channel) {
            Ok(chain) => chain.claims,
            Err(SeamError::Absent(_)) => Vec::new(),
            Err(not) => return Err(not),
        };
        match self.bound.chain(channel) {
            Ok(chain) => claims.extend(chain.claims),
            Err(SeamError::Absent(_)) => {}
            Err(not) => return Err(not),
        }
        if claims.is_empty() {
            return Err(SeamError::absent(
                &Source::new(Seam::Ledger, "bound alone"),
                format!("chain of {channel}"),
            ));
        }
        Ok(timber_seams::Chain {
            claims,
            read: timber_seams::Read::Source,
        })
    }
    fn record(&self, record: &timber_seams::Record) -> SeamResult<()> {
        self.bound.record(record)
    }
    fn published(&self, c: Option<&ComponentName>) -> SeamResult<Vec<timber_seams::Publish>> {
        self.bound.published(c)
    }
    fn reports(
        &self,
        e: &InstallationName,
        c: &ComponentName,
    ) -> SeamResult<timber_seams::HeldReports> {
        self.bound.reports(e, c)
    }
    fn refusals(&self) -> SeamResult<Vec<timber_seams::ActRefused>> {
        self.bound.refusals()
    }
    fn policies(&self) -> SeamResult<Vec<timber_seams::DeclaredPolicy>> {
        self.bound.policies()
    }
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        self.bound.sync()
    }
    fn read(&self) -> SeamResult<timber_seams::Read> {
        self.bound.read()
    }
    fn across(&self, roots: &[RepositoryName]) {
        *self.roots.borrow_mut() = roots.to_vec();
    }
}

#[test]
fn a_carry_through_a_keeper_bound_with_no_roots_reads_the_head_left_and_appends_nothing() {
    let moving = Moving::new();
    let bound = BoundAlone::new(&moving.ledger);
    let carried = moving
        .carry_with(&bound, &["1.1.0", "1.2.0"])
        .unwrap_or_else(|not| panic!("the carry answered {not:?}"));
    assert_eq!(
        carried
            .channels
            .iter()
            .map(|c| (c.channel.clone(), c.name))
            .collect::<Vec<_>>(),
        [
            (beta(), ChannelCarried::Made),
            (stable(), ChannelCarried::Made)
        ]
    );
    assert_eq!(*bound.roots.borrow(), [app(), site()]);
    assert!(
        bound.bound.calls().iter().all(|c| c.op != LedgerOp::Append),
        "the carry appended to the ledger"
    );
    assert_eq!(
        bound.chain(&beta()).unwrap().claims,
        std::slice::from_ref(&moving.heads.0)
    );
}

fn mark_digest() -> Digest {
    Digest::of(&MovedTo { to: site() }.to_bytes())
}

#[test]
fn a_carry_marks_the_root_left_before_it_copies_anything() {
    let moving = Moving::new();
    let asked = moving.left.calls().len();
    let carried = moving.carry().unwrap();
    assert_eq!(carried.mark, Marked::Made);
    let calls = moving.left.calls();
    let ops: Vec<StoreOp> = calls[asked..].iter().map(|c| c.op).collect();
    assert_eq!(
        &ops[..3],
        [StoreOp::PutBytes, StoreOp::Name, StoreOp::Resolve]
    );
    assert_eq!(calls[asked + 1].given["name"], "moved");
    assert_eq!(
        moving.left.contents().names.get(&moved_name()),
        Some(&mark_digest())
    );
    assert_eq!(
        moving.left.contents().held.get(&mark_digest()),
        Some(&Held::Bytes(br#"{"moved_to":"acme/site"}"#.to_vec()))
    );
    assert!(
        !moving.bound.contents().names.contains_key(&moved_name()),
        "the bound root was marked"
    );
}

#[test]
fn a_carry_copies_each_version_with_every_claim_on_it() {
    let moving = Moving::new();
    let carried = moving.carry().unwrap();
    assert_eq!(
        carried
            .versions
            .iter()
            .map(|v| (v.name.as_str(), v.carried))
            .collect::<Vec<_>>(),
        [
            ("v1.1.0", VersionCarried::Copied),
            ("v1.2.0", VersionCarried::Copied)
        ]
    );
    let (left, bound) = (moving.left.contents(), moving.bound.contents());
    for (version, index) in [("1.1.0", &moving.indexes.0), ("1.2.0", &moving.indexes.1)] {
        assert_eq!(bound.names.get(&name(version)), Some(index));
        assert_eq!(bound.attached.get(index), left.attached.get(index));
    }
    let claims = bound.attached.get(&moving.indexes.1).unwrap();
    assert!(claims.contains(&moving.heads.0), "the promotion was left");
    assert_eq!(claims.len(), 2);
    assert_eq!((carried.from, carried.to), (app(), site()));
}

#[test]
fn a_carry_passes_over_a_version_the_root_left_does_not_hold() {
    let moving = Moving::new();
    let carried = moving
        .carry_with(&moving.ledger, &["1.0.0", "1.1.0", "1.2.0"])
        .unwrap();
    assert_eq!(carried.versions[0].name, name("1.0.0"));
    assert_eq!(carried.versions[0].carried, VersionCarried::NotHeld);
    assert_eq!(carried.versions[1].carried, VersionCarried::Copied);
    assert!(!moving.bound.contents().names.contains_key(&name("1.0.0")));
}

#[test]
fn a_carry_makes_each_channels_name_at_its_heads_index() {
    let moving = Moving::new();
    let carried = moving.carry().unwrap();
    assert_eq!(carried.channels.len(), 2);
    for (carried, (channel, head, index)) in carried.channels.iter().zip([
        (beta(), &moving.heads.0, &moving.indexes.1),
        (stable(), &moving.heads.1, &moving.indexes.0),
    ]) {
        assert_eq!(carried.channel, channel);
        assert_eq!(carried.head, head.digest());
        assert_eq!(&carried.index, index);
        assert_eq!(carried.name, ChannelCarried::Made);
        assert_eq!(
            moving.bound.contents().names.get(&channel_name(&channel)),
            Some(index)
        );
    }
}

#[test]
fn a_carry_passes_over_a_channel_with_no_chain() {
    let moving = Moving::new();
    let (app, site) = (app(), site());
    let nightly = ChannelId::new(None, ChannelName::new("nightly"));
    let carried = carry::history(
        Root {
            repository: &app,
            store: &moving.left,
            source: &moving.sources.0,
            ledger: &moving.ledger,
        },
        Root {
            repository: &site,
            store: &moving.bound,
            source: &moving.sources.1,
            ledger: &moving.ledger,
        },
        &[app.clone(), site.clone()],
        &[name("1.2.0")],
        &[nightly.clone(), beta()],
    )
    .unwrap();
    assert_eq!(
        carried
            .channels
            .iter()
            .map(|c| c.channel.clone())
            .collect::<Vec<_>>(),
        [beta()]
    );
    assert!(!moving
        .bound
        .contents()
        .names
        .contains_key(&channel_name(&nightly)));
}

#[test]
fn a_carry_of_a_chain_as_last_read_is_unreadable() {
    let moving = Moving::new();
    moving.ledger.chain(&beta()).unwrap();
    moving.ledger.unreachable("ref unreadable");
    match moving.carry() {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Ledger);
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
fn a_carry_again_writes_nothing() {
    let moving = Moving::new();
    moving.carry().unwrap();
    let (left, bound) = (moving.left.contents(), moving.bound.contents());
    let again = moving.carry().unwrap();
    assert_eq!(again.mark, Marked::HeldAlready);
    assert!(again
        .versions
        .iter()
        .all(|v| v.carried == VersionCarried::HeldAlready));
    assert!(again
        .channels
        .iter()
        .all(|c| c.name == ChannelCarried::HeldAlready));
    assert_eq!(moving.left.contents(), left);
    assert_eq!(moving.bound.contents(), bound);
}

#[test]
fn a_carry_leaves_a_channel_moved_on_since_where_it_is() {
    let moving = Moving::new();
    moving.carry().unwrap();
    let three = published(&moving.bound, "1.3.0");
    let on = promoted(&moving.bound, &moving.ledger, &beta(), "1.3.0", &three);

    // The root left's chain, read through a ledger of its own, still has
    // its head where the carry found it.
    let left_ledger = FakeLedger::new();
    for (channel, head) in [(beta(), &moving.heads.0), (stable(), &moving.heads.1)] {
        left_ledger.append(&channel, head, None).unwrap();
    }
    let (app, site) = (app(), site());
    let again = carry::history(
        Root {
            repository: &app,
            store: &moving.left,
            source: &moving.sources.0,
            ledger: &left_ledger,
        },
        Root {
            repository: &site,
            store: &moving.bound,
            source: &moving.sources.1,
            ledger: &moving.ledger,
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
        moving.ledger.chain(&beta()).unwrap().claims.last(),
        Some(&on)
    );
}

#[test]
fn a_carry_finding_two_heads_is_refused_as_a_fork() {
    let moving = Moving::new();
    let (bound_ledger, elsewhere) = (FakeLedger::new(), published(&moving.bound, "1.3.0"));
    let theirs = promoted(&moving.bound, &bound_ledger, &beta(), "1.3.0", &elsewhere);
    match moving.carry_with(&bound_ledger, &["1.1.0", "1.2.0"]) {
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

#[test]
fn a_bound_chain_that_does_not_go_on_from_the_head_left_is_a_fork_where_the_name_is_made_now() {
    // The bound ledger holds a chain of its own, and the bound store no
    // name of the channel, as a ledger whose chain moves apart from the
    // store leaves it.
    let moving = Moving::new();
    let (bound_ledger, apart) = (FakeLedger::new(), FakeStore::new());
    let elsewhere = published(&apart, "1.3.0");
    let theirs = promoted(&apart, &bound_ledger, &beta(), "1.3.0", &elsewhere);
    match moving.carry_with(&bound_ledger, &["1.1.0", "1.2.0"]) {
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
        other => panic!("a parted chain was carried: {other:?}"),
    }
}

#[test]
fn a_carry_finding_a_mark_naming_another_root_is_refused_naming_it() {
    let moving = Moving::new();
    let web = moving
        .left
        .put_bytes(
            &MovedTo {
                to: root("acme", "web"),
            }
            .to_bytes(),
        )
        .unwrap()
        .digest;
    moving.left.name(&moved_name(), &web, None).unwrap();
    assert_eq!(
        moving.carry().map(|_| ()),
        Err(SeamError::refused(
            &moving.sources.0,
            Why::RootMoved {
                from: app(),
                to: root("acme", "web"),
            },
            None
        ))
    );
    assert!(
        moving.bound.calls().is_empty(),
        "the bound root was written"
    );
}

#[test]
fn a_carry_reads_and_writes_nothing_of_the_cache() {
    let moving = Moving::new();
    let entry = moving.left.put_bytes(b"a cache entry").unwrap().digest;
    let cache = Name::new("cache/b7e1");
    moving.left.name(&cache, &entry, None).unwrap();
    let asked = moving.left.calls().len();
    moving.carry().unwrap();
    for call in &moving.left.calls()[asked..] {
        let given = call.given.to_string();
        assert!(
            !given.contains("cache/") && !given.contains(entry.as_str()),
            "the cache was read: {given}"
        );
    }
    for call in moving.bound.calls() {
        assert!(!call.given.to_string().contains("cache/"));
    }
    assert!(!moving.bound.contents().names.contains_key(&cache));
    assert!(!moving.bound.contents().held.contains_key(&entry));
}

/// The world's landed head and what its policy declares there.
fn landed(world: &World) -> (Landed, timber_seams::Declarations) {
    let landed = Landed::check(&world.fakes.landing, &world.main, &world.head).unwrap();
    (landed, world.declared.clone())
}

fn rooted(world: &World) -> SeamResult<Option<Rooted>> {
    let (landed, declared) = landed(world);
    carry::root(&world.fakes.seams(), &world.history(), &landed, &declared)
}

fn record(world: &World) -> Vec<RepositoryName> {
    world.history().roots(&landed(world).0).unwrap()
}

fn recorded(world: &World, root: &RepositoryName) {
    world.history().record_root(&landed(world).0, root).unwrap();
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
/// to `lib`'s, and a ledger of its own; the root left's store and ledger.
/// The bound keeper answers `lib/beta`'s chain as the root left's does,
/// as a keeper handed both roots reads it across them.
fn moved(world: &World) -> (FakeStore, FakeLedger) {
    recorded(world, &app());
    world.fakes.roots.bind(&site());
    let (left, ledger) = (FakeStore::new(), FakeLedger::new());
    let lib_index = published_as(&left, &Name::new("lib:lib-v0.1.0"), "0.1.0");
    published_as(&left, &Name::new("web:web-v0.1.0"), "0.1.0");
    let head = promoted(&left, &ledger, &lib("beta"), "0.1.0", &lib_index);
    world
        .fakes
        .ledger
        .append(&lib("beta"), &head, None)
        .unwrap();
    world.fakes.roots.leave(&app(), &left, &ledger);
    in_force(world, &lib("beta"));
    (left, ledger)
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
        world.fakes.ledger.calls().is_empty(),
        "the ledger was asked"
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
fn an_empty_record_records_the_bound_root() {
    let world = World::new();
    world.fakes.roots.bind(&root("Acme", "Site"));
    assert_eq!(rooted(&world), Ok(Some(Rooted::Recorded { root: site() })));
    assert_eq!(record(&world), [site()]);
    assert_eq!(roots_ops(&world), [RootsOp::Bound]);
    assert!(world
        .fakes
        .store
        .calls()
        .iter()
        .all(|c| c.op == StoreOp::Resolve));
}

#[test]
fn the_same_root_in_another_case_carries_nothing() {
    let world = World::new();
    recorded(&world, &site());
    world.fakes.roots.bind(&root("Acme", "Site"));
    assert_eq!(rooted(&world), Ok(None));
    assert_eq!(record(&world), [site()]);
    assert_eq!(roots_ops(&world), [RootsOp::Bound]);
}

#[test]
fn a_moved_repository_is_carried_and_its_root_recorded_last() {
    let world = World::new();
    let (left, _) = moved(&world);
    let answer = rooted(&world);
    let Ok(Some(Rooted::Carried(carried))) = answer else {
        panic!("the move was not carried: {answer:?}")
    };
    assert_eq!((carried.from.clone(), carried.to.clone()), (app(), site()));
    assert_eq!(carried.mark, Marked::Made);
    assert_eq!(
        carried
            .versions
            .iter()
            .map(|v| (v.name.as_str(), v.carried))
            .collect::<Vec<_>>(),
        [
            ("lib:lib-v0.1.0", VersionCarried::Copied),
            ("web:web-v0.1.0", VersionCarried::Copied)
        ]
    );
    assert_eq!(carried.channels.len(), 1);
    assert_eq!(carried.channels[0].channel, lib("beta"));
    assert_eq!(carried.channels[0].name, ChannelCarried::Made);
    assert_eq!(roots_ops(&world), [RootsOp::Bound, RootsOp::Left]);
    assert_eq!(world.fakes.roots.calls()[1].given["from"]["name"], "app");
    assert_eq!(record(&world), [app(), site()]);
    assert_eq!(
        left.contents().names.get(&moved_name()),
        Some(&mark_digest())
    );
    let bound = world.fakes.store.contents();
    assert!(bound.names.contains_key(&Name::new("lib:lib-v0.1.0")));
    assert_eq!(
        bound.names.get(&channel_name(&lib("beta"))),
        bound.names.get(&Name::new("lib:lib-v0.1.0"))
    );

    // Carried and recorded, the next publish's read carries nothing.
    assert_eq!(rooted(&world), Ok(None));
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
fn a_bound_root_holding_a_mark_is_refused_naming_where_it_went() {
    let world = World::new();
    recorded(&world, &app());
    world.fakes.roots.bind(&site());
    let store = &world.fakes.store;
    let web_mark = store
        .put_bytes(
            &MovedTo {
                to: root("acme", "web"),
            }
            .to_bytes(),
        )
        .unwrap()
        .digest;
    store.name(&moved_name(), &web_mark, None).unwrap();
    assert_eq!(
        rooted(&world),
        Err(SeamError::refused(
            &Source::new(Seam::Store, "bound"),
            Why::RootMoved {
                from: site(),
                to: root("acme", "web"),
            },
            None
        ))
    );
    assert_eq!(roots_ops(&world), [RootsOp::Bound]);
    assert_eq!(record(&world), [app()]);
}

#[test]
fn a_carry_lists_every_declared_components_versions_and_every_channel_once() {
    let world = World::new();
    world.repo.tag("lib-v0.9.0", &world.start);
    world.repo.tag("lib-v0.10.0", &world.head);
    let (_, ledger) = moved(&world);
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
                address: None,
            },
        );
    }
    let asked = ledger.calls().len();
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
    let asked_of: Vec<String> = ledger.calls()[asked..]
        .iter()
        .filter(|c| c.op == LedgerOp::Chain)
        .map(|c| c.given["channel"].to_string())
        .collect();
    let mut once = asked_of.clone();
    once.dedup();
    assert_eq!(asked_of.len(), 4, "{asked_of:?}");
    assert_eq!(once, asked_of, "a channel was asked twice: {asked_of:?}");
}

#[test]
fn a_moved_repositorys_keeper_is_handed_its_roots_and_the_carry_appends_nothing() {
    let world = World::new();
    moved(&world);
    let before = world.fakes.ledger.calls().len();
    let answer = rooted(&world);
    assert!(
        matches!(answer, Ok(Some(Rooted::Carried(_)))),
        "the move was not carried: {answer:?}"
    );
    let asked = world.fakes.ledger.calls()[before..].to_vec();
    assert!(
        asked.iter().all(|c| c.op != timber_fakes::LedgerOp::Append),
        "the carry appended to the ledger: {asked:?}"
    );
    let handed_at = asked
        .iter()
        .position(|c| c.op == timber_fakes::LedgerOp::Across)
        .expect("the keeper was handed no roots");
    assert!(
        asked[..handed_at]
            .iter()
            .all(|c| c.op != timber_fakes::LedgerOp::Chain),
        "a chain was read before the keeper was handed its roots: {asked:?}"
    );
    let handed = asked
        .iter()
        .rev()
        .find(|c| c.op == timber_fakes::LedgerOp::Across)
        .expect("the keeper was handed no roots");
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
        .ledger
        .calls()
        .into_iter()
        .rev()
        .find(|c| c.op == timber_fakes::LedgerOp::Across)
        .unwrap();
    assert_eq!(again.given["roots"], handed.given["roots"]);
}
