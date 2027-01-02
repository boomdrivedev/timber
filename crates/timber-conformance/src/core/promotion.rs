//! Promotion's group: a race lost on a channel's name repaired from the
//! promotion chain (a-store-profile-declares-whether-its-names-take-a-condition),
//! and below the marker promotion, the drive store and bound channels, and a
//! version published before a move promoted after it
//! (a-channel-moves-only-from-the-version-it-is-at,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head).

use std::cell::Cell;
use std::rc::Rc;

use timber_core::landed::listed;
use timber_core::{
    channel, mirror, policy_at, Channel, Followed, Landed, Mirrored, PromoteAsk, Promoted,
    Published, To,
};
use timber_fakes::{DriveStoreOp, FakeDriveStore, FakeStore, Fault, StoreOp, Times};
use timber_seams::keys::Standing;
use timber_seams::{
    channel_name, Approvers, Audience, Chain, ChannelId, ChannelName, Claim, ClaimKind,
    ComponentName, Digest, DriveStore, Envelope, IndexMeta, Manifest, Moved, Read, SeamError,
    SeamResult, Seams, Signature, SignerId, Store, Version, Why, IN_TOTO,
};

use crate::core::publish::{one, passing};
use crate::world::{FakeWorld, Write, CHUCK, GATE, REBUILDER, STABLE, WHEN};
use crate::{ok, Scenario};
use timber_seams::Required;

pub const GROUP: &str = "promotion";

pub fn scenarios() -> Vec<Scenario<FakeWorld>> {
    vec![
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "a race lost on a channel's name",
            plays: None,
            cites: &[109],
            run: a_race_lost_on_a_channels_name,
        },
        Scenario {
            name: "two moves of one channel at once",
            plays: None,
            cites: &[109],
            run: two_moves_of_one_channel_at_once,
        },
        Scenario {
            name: "a move that waits, recorded while another's name moves",
            plays: None,
            cites: &[109, 143],
            run: a_move_that_waits_recorded_while_anothers_name_moves,
        },
        Scenario {
            name: "S6 a version promoted to stable",
            plays: Some("S6"),
            cites: &[33, 39, 101],
            run: s6_a_version_promoted_to_stable,
        },
        Scenario {
            name: "S7 a promotion from a version the channel has left",
            plays: Some("S7"),
            cites: &[35, 105],
            run: s7_a_promotion_from_a_version_the_channel_has_left,
        },
        Scenario {
            name: "S8 stable moved back",
            plays: Some("S8"),
            cites: &[34, 38],
            run: s8_stable_moved_back,
        },
        Scenario {
            name: "a bound channel takes what its bound channel held",
            plays: None,
            cites: &[37, 83],
            run: a_bound_channel_takes_what_its_bound_channel_held,
        },
        Scenario {
            name: "a promotion found wanting",
            plays: None,
            cites: &[9, 31, 32, 58],
            run: a_promotion_found_wanting,
        },
        Scenario {
            name: "a forked chain refuses a promotion",
            plays: None,
            cites: &[105],
            run: a_forked_chain_refuses_a_promotion,
        },
        Scenario {
            name: "the store rewritten from the promotion chain",
            plays: None,
            cites: &[106, 109],
            run: the_store_rewritten_from_the_promotion_chain,
        },
        Scenario {
            name: "a channel read from its chain alone",
            plays: None,
            cites: &[60, 101],
            run: a_channel_read_from_its_chain_alone,
        },
        Scenario {
            name: "who may promote a given stable",
            plays: None,
            cites: &[32, 9, 125],
            run: stable_promoted_by_the_gates_signer,
        },
        Scenario {
            name: "an asker the policy does not let sign",
            plays: None,
            cites: &[32, 33],
            run: an_asker_the_policy_does_not_let_sign,
        },
        Scenario {
            name: "a person's move of a channel that names a team",
            plays: None,
            cites: &[32, 33],
            run: a_persons_move_of_a_channel_that_names_a_team,
        },
        Scenario {
            name: "a version published before a move is promoted after it",
            plays: None,
            cites: &[35, 105],
            run: a_version_published_before_a_move_is_promoted_after_it,
        },
        Scenario {
            name: "a key's person's move recorded",
            plays: None,
            cites: &[9, 32],
            run: a_keys_persons_move_recorded,
        },
        Scenario {
            name: "a person's move asked, signed and recorded",
            plays: None,
            cites: &[33, 39, 101],
            run: a_persons_move_asked_signed_and_recorded,
        },
        Scenario {
            name: "a signed move recorded after another move",
            plays: None,
            cites: &[35, 105],
            run: a_signed_move_recorded_after_another_move,
        },
        Scenario {
            name: "a counted approver's move while a change waits",
            plays: None,
            cites: &[9, 143],
            run: a_counted_approvers_move_while_a_change_waits,
        },
        Scenario {
            name: "the change signed, then the move recorded",
            plays: None,
            cites: &[9, 143],
            run: the_change_signed_then_the_move_recorded,
        },
        Scenario {
            name: "a signed policy by an approver of the head alone",
            plays: None,
            cites: &[9, 143],
            run: a_signed_policy_by_an_approver_of_the_head_alone,
        },
        Scenario {
            name: "a person's move that waits, and then counts for good",
            plays: None,
            cites: &[33, 101, 143],
            run: a_persons_move_that_waits_and_then_counts_for_good,
        },
        Scenario {
            name: "a move whose key was revoked first, signed again",
            plays: None,
            cites: &[9, 105, 143],
            run: a_move_whose_key_was_revoked_first_signed_again,
        },
        Scenario {
            name: "a signed policy passed over for its key's revocation",
            plays: None,
            cites: &[9, 143],
            run: a_signed_policy_passed_over_for_its_keys_revocation,
        },
    ]
}

/// The head published in the world, its index; and an index of another
/// version, put beside it.
fn two_indexes(world: &FakeWorld) -> (Version, Digest, Digest) {
    passing(world, &world.head);
    let published = ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let Published::Version { version, index, .. } = published else {
        panic!("the head was not published: {published:?}")
    };
    let other = IndexMeta::new(
        ComponentName::new("repository"),
        Version::new("0.3.0"),
        vec![],
    )
    .expect("an index of no artifact");
    let other = ok(
        world.fakes.store.put_artifact(&Manifest::Index(other)),
        "the other index's put",
    )
    .digest;
    (version, index, other)
}

/// The store brought to `stable`'s chain through `seams`, as a move of it
/// brings it.
fn brought_to_stables_chain(world: &FakeWorld, seams: &Seams) -> Mirrored {
    let (history, policy) = (world.history(), seams.policy.as_ref());
    let head = ok(history.head(&world.main), "main's head");
    let at_head = ok(
        Landed::check(seams.landing.as_ref(), &world.main, &head),
        "main's landed head",
    );
    let channel = stable();
    let listed = ok(
        listed(policy, &at_head, &channel.name, &channel.component_name()),
        "stable as the policy lists it",
    );
    let required = ok(
        policy_at(policy, &at_head, &Audience::Channel(channel)),
        "stable's policy",
    );
    ok(
        mirror(seams, &history, &at_head, &listed, &required),
        "the move from the promotion chain",
    )
}

/// `stable` moved to 0.1.0 and then to 0.2.0, the second recorded after the
/// first mover read the chain: the name ends at the second's index, whether
/// or not the second mover's name was in the store first, and the first mover
/// is told of the race that it lost.
fn two_moves_of_one_channel_at_once(world: &FakeWorld) {
    for named_first in [true, false] {
        let world = if named_first {
            world
        } else {
            &FakeWorld::new()
        };
        let (_, second) = two_versions(world);
        world.promote_fake_by_person(STABLE, "0.1.0");
        world.promote_fake_by_person(STABLE, "0.2.0");
        let name = channel_name(&stable());
        let store: &dyn Store = &world.fakes.store;
        if named_first {
            ok(store.name(&name, &second, None), "the second mover's name");
        }
        let written = world.writes().len();
        let mut seams = world.seams();
        seams.drive_store = Box::new(Watching {
            inner: world.fakes.drive_store.clone(),
            store: world.fakes.store.clone(),
            at: Rc::default(),
            behind: Cell::new(true),
        });
        let answer = brought_to_stables_chain(world, &seams);
        let expected = if named_first {
            Followed::LostRace {
                found: Some(second.clone()),
                to: second.clone(),
            }
        } else {
            Followed::Moved { to: second.clone() }
        };
        assert_eq!(answer.name, Some(expected), "the first mover's answer");
        assert_eq!(
            ok(store.resolve(&name), "resolve"),
            second,
            "the first move's name stands over the second's"
        );
        let moves = world.writes().split_off(written);
        let from_second = moves.iter().any(
            |write| matches!(write, Write::Name { expected: Some(from), .. } if *from == second),
        );
        assert!(!from_second, "the second's name was moved away: {moves:?}");
    }
}

/// `stable` moved to 0.1.0 and then to 0.2.0 by a move that waits for a head
/// of the ledger, recorded after the first mover read the chain: the first's
/// name moves, or stays where another writer put it, and the second is held
/// back and never followed
/// (a-release-moves-only-on-a-yes-that-counts-for-good).
fn a_move_that_waits_recorded_while_anothers_name_moves(world: &FakeWorld) {
    for raced in [false, true] {
        let world = if raced { &FakeWorld::new() } else { world };
        let (first, second) = two_versions(world);
        world.promote_fake_by_person(STABLE, "0.1.0");
        world.promote_fake_by_person(STABLE, "0.2.0");
        let chain = ok(world.fakes.drive_store.chain(&stable()), "the chain").claims;
        let waits = chain.last().expect("stable was moved").digest();
        world.fakes.keys.stands(&waits, Standing::Waits);
        let name = channel_name(&stable());
        let store: &dyn Store = &world.fakes.store;
        if raced {
            ok(store.name(&name, &second, None), "another writer's name");
        }
        let mut seams = world.seams();
        seams.drive_store = Box::new(Watching {
            inner: world.fakes.drive_store.clone(),
            store: world.fakes.store.clone(),
            at: Rc::default(),
            behind: Cell::new(true),
        });
        let answer = brought_to_stables_chain(world, &seams);
        let (moved, there) = if raced {
            (None, second)
        } else {
            (Some(Followed::Moved { to: first.clone() }), first)
        };
        assert_eq!(answer.name, moved, "the first mover's answer");
        assert_eq!(ok(store.resolve(&name), "resolve"), there);
        let held: Vec<&Digest> = answer.held_back.iter().map(|held| &held.claim).collect();
        assert_eq!(held, [&waits], "the move that waits is not said");
        assert!(!answer.attached.contains(&waits), "it was attached");
    }
}

fn a_race_lost_on_a_channels_name(world: &FakeWorld) {
    let (version, index, other) = two_indexes(world);
    world.channel_policy(STABLE, false, None);
    world.promote_fake_by_person(STABLE, version.as_str());

    let name = channel_name(&stable());
    let store: &dyn Store = &world.fakes.store;
    ok(store.name(&name, &other, None), "another writer's move");
    let written = world.writes().len();
    let appended = world.fakes.drive_store.calls().len();

    let answer = brought_to_stables_chain(world, &world.seams());
    assert_eq!(
        answer.name,
        Some(Followed::LostRace {
            found: Some(other.clone()),
            to: index.clone()
        }),
        "the lost race was not reported naming the other writer's index"
    );
    assert_eq!(
        ok(store.resolve(&name), "resolve"),
        index,
        "the name is not where the chain's head says"
    );
    let mut moves: Vec<Write> = world.writes().split_off(written);
    moves.retain(|write| matches!(write, Write::Name { .. }));
    assert_eq!(
        moves,
        [
            Write::Name {
                name: name.clone(),
                to: index.clone(),
                expected: None,
            },
            Write::Name {
                name,
                to: index,
                expected: Some(other),
            },
        ],
        "the store was not asked the caller's move and one repair"
    );
    assert!(
        !world.fakes.drive_store.calls()[appended..]
            .iter()
            .any(|call| call.op == DriveStoreOp::Append),
        "the repair appended to the drive store"
    );
}

const BETA: &str = "beta";

fn stable() -> ChannelId {
    ChannelId::new(None, ChannelName::new(STABLE))
}

fn to(version: &str) -> To {
    To::Version(Version::new(version))
}

/// The two versions of the world's one component, `start` published as
/// 0.1.0 and `head` as 0.2.0, each index carrying the gate's acceptance
/// and the rebuild signer's matching rebuild, and `stable`'s policy
/// requiring both; their indexes.
fn two_versions(world: &FakeWorld) -> (Digest, Digest) {
    let mut indexes = Vec::new();
    for revision in [&world.start, &world.head] {
        passing(world, revision);
        let published = ok(one(world.publish(&world.ask(revision))), "the publish");
        let Published::Version { index, .. } = published else {
            panic!("{revision} was not published: {published:?}")
        };
        world.attach_rebuild(REBUILDER, &index, revision, true);
        indexes.push(index);
    }
    world.channel_policy(STABLE, true, None);
    (indexes[0].clone(), indexes[1].clone())
}

/// The claim's digest of a promotion that moved its channel.
fn moved(answer: SeamResult<Promoted>, asked: &str) -> (Digest, SeamResult<Mirrored>) {
    match answer {
        Ok(Promoted::Moved { claim, store, .. }) => (claim, store),
        other => panic!("{asked} answered {other:?}, not a move"),
    }
}

/// The claim's digest of a promotion that moved its channel.
fn claim_of(answer: SeamResult<Promoted>, asked: &str) -> Digest {
    moved(answer, asked).0
}

fn refused<T: std::fmt::Debug>(answer: SeamResult<T>, asked: &str) -> Why {
    match answer {
        Err(SeamError::Refused(r)) => r.why,
        other => panic!("{asked} answered {other:?}, not a refusal"),
    }
}

/// How many writes the store, appends the drive store and signatures every
/// signer the world bound were asked ([`FakeWorld::signs`]).
fn written(world: &FakeWorld) -> (usize, usize, usize) {
    (
        world.writes().len(),
        world
            .drive_store_calls()
            .iter()
            .filter(|op| **op == DriveStoreOp::Append)
            .count(),
        world.signs(),
    )
}

/// The promotions of `channel`'s chain, in order, each with who asked it.
fn chain_of(world: &FakeWorld, channel: &ChannelId) -> Vec<timber_core::AskedMove> {
    match ok(
        timber_core::channel(&world.fakes.drive_store, channel),
        "the chain",
    ) {
        Channel::Empty { .. } => vec![],
        Channel::At { chain, .. } => chain.into_iter().map(|(_, made)| made).collect(),
    }
}

/// A drive store that records, when it is asked to append, how many writes the
/// store had been asked by then, the world's own among them; and, where it is
/// `behind`, answers its first read of a chain without the last claim, as a
/// read made just before that claim was appended.
struct Watching {
    inner: FakeDriveStore,
    store: FakeStore,
    at: Rc<Cell<Option<usize>>>,
    behind: Cell<bool>,
}

impl DriveStore for Watching {
    fn append(&self, c: &ChannelId, p: &Envelope, d: Option<&Digest>) -> SeamResult<Digest> {
        let writes = self
            .store
            .calls()
            .iter()
            .filter(|c| {
                matches!(
                    c.op,
                    StoreOp::PutBytes
                        | StoreOp::PutArtifact
                        | StoreOp::PutCopy
                        | StoreOp::Attach
                        | StoreOp::Name
                )
            })
            .count();
        self.at.set(Some(writes));
        self.inner.append(c, p, d)
    }
    fn chain(&self, c: &ChannelId) -> SeamResult<Chain> {
        let mut chain = self.inner.chain(c)?;
        if self.behind.take() {
            chain.claims.pop();
        }
        Ok(chain)
    }
    fn record(&self, r: &timber_seams::Record) -> SeamResult<()> {
        self.inner.record(r)
    }
    fn published(
        &self,
        c: Option<&timber_seams::ComponentName>,
    ) -> SeamResult<Vec<timber_seams::Publish>> {
        self.inner.published(c)
    }
    fn reports(
        &self,
        e: &timber_seams::InstallationName,
        c: &timber_seams::ComponentName,
    ) -> SeamResult<timber_seams::HeldReports> {
        self.inner.reports(e, c)
    }
    fn refusals(&self) -> SeamResult<Vec<timber_seams::ActRefused>> {
        self.inner.refusals()
    }
    fn policies(&self) -> SeamResult<Vec<timber_seams::DeclaredPolicy>> {
        self.inner.policies()
    }
    fn signed_policies(&self) -> SeamResult<timber_seams::HeldSignedPolicies> {
        self.inner.signed_policies()
    }
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        self.inner.sync()
    }
    fn tree(&self) -> SeamResult<timber_seams::domain::Tree> {
        self.inner.tree()
    }

    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<timber_seams::domain::Root>>> {
        self.inner.roots(sizes)
    }

    fn place(&self, envelope: &Digest) -> SeamResult<timber_seams::Placed> {
        self.inner.place(envelope)
    }
    fn read(&self) -> SeamResult<timber_seams::Read> {
        self.inner.read()
    }
}

fn s6_a_version_promoted_to_stable(world: &FakeWorld) {
    let (_, index) = two_versions(world);
    let named = |id: &str| timber_seams::NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    world.fakes.policy.require(
        timber_seams::Audience::Channel(stable()),
        timber_seams::Required::Channel {
            claims: vec![timber_seams::RequiredClaim {
                kind: ClaimKind::Rebuild,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: vec![timber_seams::NamedSigner {
                    kinds: vec![ClaimKind::Rebuild],
                    ..named(crate::world::REBUILDER)
                }],
                asked_of: timber_seams::AskedOf::Every,
            }],
            promotes_from: None,
            promoted_by: vec![named(GATE), crate::world::builder()],
            approvers: Approvers::NoneNamed(vec![crate::world::chuck()]),
        },
    );
    let asked = ok(
        world.ask_move(&world.promote_ask(STABLE, to("0.2.0"))),
        "the ask of stable to 0.2.0",
    );
    let signed = world.signed_as(&asked, CHUCK);
    let before = world.writes().len();
    let signs = world.signs();
    let at = Rc::new(Cell::new(None));
    let mut seams = world.seams();
    seams.drive_store = Box::new(Watching {
        inner: world.fakes.drive_store.clone(),
        store: world.fakes.store.clone(),
        at: at.clone(),
        behind: Cell::new(false),
    });
    let answer = timber_core::record_signed(
        &seams,
        &world.history(),
        &timber_core::RecordAsk {
            branch: world.main.clone(),
            envelope: signed.clone(),
            at: WHEN,
        },
    );
    let Ok(Promoted::Moved {
        claim,
        policy,
        store,
        ..
    }) = answer
    else {
        panic!("an approver's promotion answered {answer:?}")
    };
    let at = at.get().expect("the drive store was asked to append");
    assert_eq!(
        at,
        before + world.seeded(),
        "the store was written before the drive store held the move"
    );
    let writes = world.writes().split_off(before);
    let Some(Write::Attach { subject, envelope }) = writes.first() else {
        panic!("the store's first write after the append was not the claim's attach: {writes:?}")
    };
    assert_eq!((subject, envelope.digest()), (&index, claim.clone()));
    assert!(
        matches!(writes.last(), Some(Write::Name { name, to, .. }) if *name == channel_name(&stable()) && *to == index),
        "stable's name was not moved last, to the index: {writes:?}"
    );
    assert_eq!(policy.claims.len(), 1, "the rebuild did not satisfy it");
    assert_eq!(
        store,
        Ok(Mirrored {
            attached: vec![claim.clone()],
            name: Some(Followed::Moved { to: index.clone() }),
            held_back: vec![],
            refused: None,
        })
    );
    assert_eq!(
        ok(
            world.fakes.store.resolve(&channel_name(&stable())),
            "resolve stable"
        ),
        index,
        "stable's name does not resolve to the version promoted"
    );
    let head = chain_of(world, &stable())
        .pop()
        .expect("the chain holds the promotion");
    assert_eq!(
        (
            head.to.version.as_str(),
            &head.to.index,
            &head.asked_by,
            head.asker,
            &head.cause,
            head.at
        ),
        (
            "0.2.0",
            &index,
            &Some(SignerId::new(CHUCK)),
            timber_seams::Asker::Person,
            &None,
            WHEN
        )
    );
    let held = ok(world.fakes.drive_store.chain(&stable()), "stable's chain").claims;
    assert_eq!(
        held.last(),
        Some(&signed),
        "the chain's head is not the envelope chuck signed, as made"
    );
    assert_eq!(
        world.signs(),
        signs,
        "a signer the world bound signed the move"
    );
}

fn s7_a_promotion_from_a_version_the_channel_has_left(world: &FakeWorld) {
    let (_, second) = two_versions(world);
    claim_of(
        world.promote(&world.promote_ask(STABLE, to("0.1.0"))),
        "the first promotion",
    );
    claim_of(
        world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
        "the second promotion",
    );
    let before = written(world);
    let stale = PromoteAsk {
        from: Some(Version::new("0.1.0")),
        ..world.promote_ask(STABLE, to("0.1.0"))
    };
    assert_eq!(
        refused(world.promote(&stale), "a promotion from 0.1.0"),
        Why::ChannelAt {
            channel: stable(),
            at: Some(Moved {
                version: Version::new("0.2.0"),
                index: second,
            }),
        },
        "the refusal does not name where stable is"
    );
    assert_eq!(written(world), before, "a stale promotion wrote or signed");
}

fn s8_stable_moved_back(world: &FakeWorld) {
    let (first, second) = two_versions(world);
    claim_of(
        world.promote(&world.promote_ask(STABLE, to("0.1.0"))),
        "the first promotion",
    );
    let (left, _) = moved(
        world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
        "the second",
    );
    claim_of(
        world.promote(&world.promote_ask(STABLE, To::Back)),
        "the promotion back",
    );
    let chain = chain_of(world, &stable());
    assert_eq!(
        chain.iter().map(|p| &p.to.index).collect::<Vec<_>>(),
        [&first, &second, &first],
        "the drive store does not hold both moves and the move back"
    );
    assert_eq!(
        chain[2].from.as_ref().map(|f| &f.version),
        Some(&Version::new("0.2.0"))
    );
    assert_eq!(
        ok(
            world.fakes.store.resolve(&channel_name(&stable())),
            "resolve stable"
        ),
        first,
        "stable is not back at 0.1.0"
    );
    ok(
        world.fakes.store.read(&second),
        "0.2.0's index read by digest",
    );
    let held = ok(world.fakes.store.claims_of(&second), "0.2.0's claims");
    assert!(
        held.iter().any(|e| e.digest() == left),
        "0.2.0's promotion claim is gone from its index"
    );
    assert!(
        held.iter()
            .filter_map(Claim::from_envelope)
            .any(|c| c.kind == ClaimKind::Rebuild),
        "0.2.0's rebuild is gone from its index"
    );
}

fn a_bound_channel_takes_what_its_bound_channel_held(world: &FakeWorld) {
    let (first, _) = two_versions(world);
    world.channel_policy(BETA, false, None);
    world.channel_policy(STABLE, true, Some(BETA));
    let to_beta = |version| world.promote_ask(BETA, to(version));
    claim_of(world.promote(&to_beta("0.2.0")), "beta to 0.2.0");
    let before = written(world);
    assert_eq!(
        refused(
            world.promote(&world.promote_ask(STABLE, to("0.1.0"))),
            "stable to 0.1.0"
        ),
        Why::NeverHeld {
            channel: stable(),
            promotes_from: ChannelId::new(None, ChannelName::new(BETA)),
        },
        "a version beta never held reached stable"
    );
    assert_eq!(
        written(world),
        before,
        "a refused promotion wrote or signed"
    );
    claim_of(world.promote(&to_beta("0.1.0")), "beta to 0.1.0");
    claim_of(world.promote(&to_beta("0.2.0")), "beta back to 0.2.0");
    let Ok(Promoted::Moved { to, .. }) = world.promote(&world.promote_ask(STABLE, to("0.1.0")))
    else {
        panic!("a version beta held and left did not reach stable")
    };
    assert_eq!(to.index, first);
}

fn a_promotion_found_wanting(world: &FakeWorld) {
    two_versions(world);
    let named = |id: &str, kinds: &[ClaimKind]| timber_seams::NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    let required = |kind, signers| timber_seams::RequiredClaim {
        kind,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers,
        asked_of: timber_seams::AskedOf::Every,
    };
    let chuck = vec![crate::world::chuck()];
    let review = required(
        ClaimKind::Review,
        vec![named("reviewer", &[ClaimKind::Review])],
    );
    let wanting = |kind, signer: &str| Why::Wanting {
        kind,
        check: None,
        installation: None,
        signers: vec![SignerId::new(signer)],
        suite: None,
        soak_time: None,
        ran: None,
    };
    // A claim each version requires wanting; a claim the channel requires
    // wanting; and a signer the policy does not let move the channel.
    let cases = [
        (
            vec![review],
            vec![],
            chuck.clone(),
            wanting(ClaimKind::Review, "reviewer"),
        ),
        (
            vec![],
            vec![required(
                ClaimKind::Rebuild,
                vec![named("verifier", &[ClaimKind::Rebuild])],
            )],
            chuck.clone(),
            wanting(ClaimKind::Rebuild, "verifier"),
        ),
        (
            vec![],
            vec![],
            vec![named("approver", &[ClaimKind::Promotion])],
            Why::NotApprover {
                channel: stable(),
                asker: SignerId::new(CHUCK),
                approvers: vec![SignerId::new("approver")],
                waits: None,
            },
        ),
    ];
    let asked = cases.len();
    for (each_version, claims, approvers, why) in cases {
        world.fakes.policy.require(
            timber_seams::Audience::Acceptance,
            timber_seams::Required::Acceptance {
                claims: each_version,
            },
        );
        world.fakes.policy.require(
            timber_seams::Audience::Channel(stable()),
            timber_seams::Required::Channel {
                claims,
                promotes_from: None,
                approvers: timber_seams::Approvers::NoneNamed(approvers),
                promoted_by: vec![
                    named(GATE, &[ClaimKind::Promotion]),
                    crate::world::builder(),
                ],
            },
        );
        let before = written(world);
        assert_eq!(
            refused(
                world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
                "a promotion"
            ),
            why,
            "the promotion was not refused naming what it wants"
        );
        assert_eq!(
            written(world),
            before,
            "a promotion found wanting wrote or signed"
        );
    }
    // Each refusal is recorded naming the one component the promotion
    // resolved, though the ask names none, and the revision of the policy.
    let refusals = world.fakes.drive_store.refusals_recorded();
    assert_eq!(refusals.len(), asked, "{refusals:?}");
    let head = world.history().head(&world.main).expect("main's head");
    for refusal in &refusals {
        assert_eq!(refusal.act, timber_seams::Act::Promote);
        assert_eq!(
            refusal.channel,
            Some(ChannelName::new(STABLE)),
            "a refusal does not name stable"
        );
        assert_eq!(
            refusal.component,
            Some(timber_seams::ComponentName::new("repository")),
            "a refusal does not name the component the promotion resolved"
        );
        assert_eq!(refusal.revision.as_ref(), Some(&head));
        assert_eq!(refusal.branch.as_ref(), Some(&world.main));
    }
}

fn a_forked_chain_refuses_a_promotion(world: &FakeWorld) {
    two_versions(world);
    claim_of(
        world.promote(&world.promote_ask(STABLE, to("0.1.0"))),
        "the first promotion",
    );
    let root = ok(world.fakes.drive_store.chain(&stable()), "the chain").claims[0].digest();
    let sealed = |words: &[u8]| {
        Envelope::signed(
            IN_TOTO,
            words.to_vec(),
            Signature {
                signer: SignerId::new(GATE),
                keyid: String::new(),
                sig: vec![1],
                material: None,
            },
        )
    };
    let (a, b) = (sealed(b"one side"), sealed(b"the other side"));
    world.fakes.drive_store.fork(&stable(), &a, &b);
    let before = written(world);
    assert_eq!(
        refused(
            world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
            "a promotion"
        ),
        Why::Fork {
            predecessor: Some(root),
            claims: vec![a.digest(), b.digest()],
        },
        "the fork was not reported naming both claims"
    );
    assert_eq!(
        written(world),
        before,
        "a promotion on a fork wrote or signed"
    );
}

fn the_store_rewritten_from_the_promotion_chain(world: &FakeWorld) {
    let (first, second) = two_versions(world);
    world.fakes.store.fault(
        StoreOp::Attach,
        Fault::Unreadable("the store is away".into()),
        Times::Once,
    );
    let (missed, store) = moved(
        world.promote(&world.promote_ask(STABLE, to("0.1.0"))),
        "the first",
    );
    assert!(
        store.is_err(),
        "the store answered {store:?} with its attach failing"
    );
    let (_, appends, signed) = written(world);
    let (claim, store) = moved(
        world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
        "the second",
    );
    assert_eq!(
        written(world).2,
        signed,
        "a signer the world bound signed the member's move"
    );
    assert_eq!(
        store,
        Ok(Mirrored {
            attached: vec![missed.clone(), claim.clone()],
            name: Some(Followed::LostRace {
                found: None,
                to: second.clone(),
            }),
            held_back: vec![],
            refused: None,
        }),
        "the claim the store missed was not attached from the promotion chain"
    );
    assert_eq!(
        written(world).1 - appends,
        1,
        "the drive store was written but for the promotion"
    );
    let on = |index: &Digest| {
        ok(world.fakes.store.claims_of(index), "claims-of")
            .iter()
            .map(Envelope::digest)
            .collect::<Vec<_>>()
    };
    assert!(on(&first).contains(&missed));

    let elsewhere = IndexMeta::new(
        ComponentName::new("repository"),
        Version::new("0.3.0"),
        vec![],
    )
    .expect("an index of no artifact");
    let elsewhere = ok(
        world.fakes.store.put_artifact(&Manifest::Index(elsewhere)),
        "another writer's index",
    )
    .digest;
    ok(
        world
            .fakes
            .store
            .name(&channel_name(&stable()), &elsewhere, Some(&second)),
        "another writer's move",
    );
    let appends = written(world).1;
    let Ok(timber_core::Asked::There { store, .. }) =
        world.ask_move(&world.promote_ask(STABLE, to("0.2.0")))
    else {
        panic!("a move to where stable is moved it")
    };
    assert_eq!(
        ok(store, "the store brought to the chain"),
        Mirrored {
            attached: vec![],
            name: Some(Followed::LostRace {
                found: Some(elsewhere),
                to: second.clone(),
            }),
            held_back: vec![],
            refused: None,
        },
        "the store was not rewritten from the promotion chain"
    );
    assert_eq!(
        ok(
            world.fakes.store.resolve(&channel_name(&stable())),
            "resolve stable"
        ),
        second
    );
    assert_eq!(
        written(world).1,
        appends,
        "the mirror wrote to the drive store"
    );
}

fn a_channel_read_from_its_chain_alone(world: &FakeWorld) {
    assert_eq!(
        ok(
            channel(&world.fakes.drive_store, &stable()),
            "an empty channel"
        ),
        Channel::Empty { read: Read::Source }
    );
    let (first, second) = two_versions(world);
    let (one, _) = moved(
        world.promote(&world.promote_ask(STABLE, to("0.1.0"))),
        "the first",
    );
    let (two, _) = moved(
        world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
        "the second",
    );
    let asked = world.store_calls().len();
    let read = ok(channel(&world.fakes.drive_store, &stable()), "stable");
    let Channel::At { head, chain, read } = read else {
        panic!("stable read as {read:?}")
    };
    assert_eq!(read, timber_seams::Read::Source);
    assert_eq!(
        (&head.to.index, head.from.as_ref().map(|f| &f.index)),
        (&second, Some(&first))
    );
    assert_eq!(
        chain
            .iter()
            .map(|(d, p)| (d, &p.to.index))
            .collect::<Vec<_>>(),
        [(&one, &first), (&two, &second)]
    );
    assert_eq!(
        world.store_calls().len(),
        asked,
        "reading a channel asked the store"
    );
}

/// `stable` whose policy names the gate, which may claim acceptance
/// alone, as its one promoter, as the policy gives `stable` with no
/// line written, bound to `beta`; and the version `beta` held
/// (offering-is-never-trusting,
/// a-claim-counts-only-through-a-signer-the-policy-names,
/// a-channel-is-its-component-and-its-name).
fn given_stable(world: &FakeWorld) {
    two_versions(world);
    world.channel_policy(BETA, false, None);
    let gate = timber_seams::NamedSigner {
        id: SignerId::new(GATE),
        verified_by: format!("{GATE}'s key"),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    world.fakes.policy.require(
        timber_seams::Audience::Channel(stable()),
        timber_seams::Required::Channel {
            claims: vec![],
            promotes_from: Some(ChannelName::new(BETA)),
            promoted_by: vec![gate],
            approvers: Approvers::NoneNamed(vec![crate::world::chuck()]),
        },
    );
    claim_of(
        world.promote(&world.promote_ask(BETA, to("0.2.0"))),
        "beta to 0.2.0",
    );
}

fn stable_promoted_by_the_gates_signer(world: &FakeWorld) {
    given_stable(world);
    claim_of(
        world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
        "stable to 0.2.0 by chuck",
    );
    let chain = chain_of(world, &stable());
    assert_eq!(chain.len(), 1, "stable's chain holds other than the move");
    assert_eq!(chain[0].asked_by, Some(SignerId::new(CHUCK)));
    assert_eq!(chain[0].asker, timber_seams::Asker::Person);

    let other = FakeWorld::new();
    given_stable(&other);
    let before = written(&other);
    assert_eq!(
        refused(
            other.moved_by(&other.promote_ask(STABLE, to("0.2.0")), "laptop"),
            "stable to 0.2.0 by laptop"
        ),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new("laptop"),
            approvers: vec![SignerId::new(CHUCK)],
            waits: None,
        },
        "a signer the policy does not let claim a promotion moved stable"
    );
    assert_eq!(
        written(&other),
        before,
        "a refused promotion wrote or signed"
    );

    // A member the policy does not let claim a promotion, and the host's
    // own key, which is no member: each refused naming its signer and
    // chuck, the one member that may sign a person's move of stable.
    dana_a_member(&other, "dana");
    for signer in ["dana", "desk"] {
        let before = written(&other);
        assert_eq!(
            refused(
                other.moved_by(&other.promote_ask(STABLE, to("0.2.0")), signer),
                &format!("stable to 0.2.0 signed by {signer}")
            ),
            Why::NotApprover {
                channel: stable(),
                asker: SignerId::new(signer),
                approvers: vec![SignerId::new(CHUCK)],
                waits: None,
            },
            "{signer} moved stable"
        );
        assert_eq!(written(&other), before, "{signer}'s refused move wrote");
    }
    assert!(
        matches!(
            other.fakes.drive_store.chain(&stable()),
            Err(SeamError::Absent(_))
        ),
        "stable's chain was appended to"
    );
}

/// Stable, given and promoted by the gate's signer, naming no approvers
/// and letting `members` alone sign a person's move of it, `chuck` where
/// none is given; the host's signer asks
/// (offering-is-never-trusting,
/// a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved).
fn stable_asked_by(world: &FakeWorld, members: &[&str]) {
    let named = |id: &str, kinds: Vec<ClaimKind>| timber_seams::NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds,
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    let member = |id: &str| match id {
        CHUCK => crate::world::chuck(),
        id => dana_a_member(world, id),
    };
    let gate = named(GATE, vec![ClaimKind::Promotion]);
    world.fakes.policy.require(
        timber_seams::Audience::Channel(stable()),
        timber_seams::Required::Channel {
            claims: vec![],
            promotes_from: Some(ChannelName::new(BETA)),
            promoted_by: vec![gate],
            approvers: timber_seams::Approvers::NoneNamed(if members.is_empty() {
                vec![crate::world::chuck()]
            } else {
                members.iter().map(|a| member(a)).collect()
            }),
        },
    );
}

/// `id` scripted as the member `sha256:9b4e…` under the world's root, and its
/// listing.
fn dana_a_member(world: &FakeWorld, id: &str) -> timber_seams::NamedSigner {
    let (member, root) = (
        timber_fakes::person(
            "sha256:9b4e1dd64a21ffe94214bc6d17deeb43873a5cf2f0a71b4b5caa9a5c81b6967d",
        ),
        crate::fakes::root(crate::world::ACME),
    );
    world.fakes.member(&SignerId::new(id), &member, &root);
    crate::fakes::member(&SignerId::new(id), &member, &root)
}

fn an_asker_the_policy_does_not_let_sign(world: &FakeWorld) {
    given_stable(world);
    stable_asked_by(world, &["dana"]);
    let before = written(world);
    assert_eq!(
        refused(
            world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
            "stable to 0.2.0 signed by chuck"
        ),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new(CHUCK),
            approvers: vec![SignerId::new("dana")],
            waits: None,
        },
        "an asker the policy does not let sign moved stable"
    );
    assert_eq!(written(world), before, "a refused asking wrote or signed");
    assert!(
        matches!(
            world.fakes.drive_store.chain(&stable()),
            Err(SeamError::Absent(_))
        ),
        "stable's chain was appended to"
    );

    stable_asked_by(world, &["dana", CHUCK]);
    claim_of(
        world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
        "stable to 0.2.0 asked by a member the policy lets sign",
    );
    let chain = chain_of(world, &stable());
    assert_eq!(chain.len(), 1, "stable's chain holds other than the move");
    assert_eq!(chain[0].asked_by, Some(SignerId::new(CHUCK)));
}

/// A channel whose approvers are a team counts no member's signature,
/// since timber reads no team's members: chuck's move of it is refused
/// naming the team, and nothing is written
/// (a-gate-counts-an-approval-only-from-its-teams).
fn a_persons_move_of_a_channel_that_names_a_team(world: &FakeWorld) {
    given_stable(world);
    let release = timber_seams::Team::new("@release");
    world.fakes.policy.require(
        timber_seams::Audience::Channel(stable()),
        timber_seams::Required::Channel {
            claims: vec![],
            promotes_from: Some(ChannelName::new(BETA)),
            promoted_by: vec![timber_seams::NamedSigner {
                id: SignerId::new(GATE),
                verified_by: format!("{GATE}'s key"),
                kinds: vec![ClaimKind::Promotion],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            }],
            approvers: timber_seams::Approvers::Named(vec![release.clone()]),
        },
    );
    let before = written(world);
    assert_eq!(
        refused(
            world.promote(&world.promote_ask(STABLE, to("0.2.0"))),
            "stable to 0.2.0 signed by chuck"
        ),
        Why::NoTeamMember {
            channel: stable(),
            teams: vec![release],
        },
        "a member's move of a channel that names a team counted"
    );
    assert_eq!(written(world), before, "a refused move wrote or signed");
    assert!(
        matches!(
            world.fakes.drive_store.chain(&stable()),
            Err(SeamError::Absent(_))
        ),
        "stable's chain was appended to"
    );
}

fn a_version_published_before_a_move_is_promoted_after_it(world: &FakeWorld) {
    let carried = crate::core::publish::carried(world);
    let (moved, indexes) = (&carried.moved, &carried.indexes);
    let left_chain = ok(
        moved.left_drive_store.chain(&stable()),
        "the chain at acme/app",
    )
    .claims;

    let answer = world.promote(&world.promote_ask(STABLE, to("0.2.0")));
    let Ok(Promoted::Moved {
        from,
        predecessor,
        claim,
        ..
    }) = answer
    else {
        panic!("0.2.0's promotion after the move answered {answer:?}")
    };
    assert_eq!(
        predecessor,
        Some(carried.head_left.clone()),
        "the promotion does not follow the head stable had under acme/app"
    );
    assert_eq!(
        from.map(|m| m.version),
        Some(Version::new("0.1.0")),
        "stable did not move from where it was under acme/app"
    );
    let chain = ok(moved.drive_store.chain(&stable()), "the chain at acme/site").claims;
    assert_eq!(
        chain.iter().map(Envelope::digest).collect::<Vec<_>>(),
        [carried.head_left.clone(), claim],
        "the chain at acme/site does not go on from the head left"
    );
    assert_eq!(
        ok(
            moved.store.resolve(&channel_name(&stable())),
            "stable at acme/site"
        ),
        indexes.1
    );
    assert_eq!(
        ok(
            moved.left.resolve(&channel_name(&stable())),
            "stable at acme/app"
        ),
        indexes.0,
        "stable moved at the root left"
    );
    assert_eq!(
        ok(
            moved.left_drive_store.chain(&stable()),
            "the chain at acme/app"
        )
        .claims,
        left_chain,
        "the chain at the root left was appended to"
    );
}

/// `desk`, listed by a host key as `stable`'s one approver, which the fake
/// signer tells as no member: a policy declared by hand that names a key
/// where a member belongs.
pub(crate) fn desk_approves_stable(world: &FakeWorld) {
    let named = |id: &str| timber_seams::NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("ssh-ed25519 AAAA {id}@laptop"),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    let rebuild = timber_seams::RequiredClaim {
        kind: ClaimKind::Rebuild,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![timber_seams::NamedSigner {
            kinds: vec![ClaimKind::Rebuild],
            ..named(REBUILDER)
        }],
        asked_of: timber_seams::AskedOf::Every,
    };
    world.fakes.policy.require(
        timber_seams::Audience::Channel(stable()),
        timber_seams::Required::Channel {
            claims: vec![rebuild],
            promotes_from: None,
            promoted_by: vec![named(GATE), crate::world::builder()],
            approvers: Approvers::NoneNamed(vec![named("desk")]),
        },
    );
}

fn a_keys_persons_move_recorded(world: &FakeWorld) {
    two_versions(world);
    desk_approves_stable(world);
    let asked = ok(
        world.ask_move(&world.promote_ask(STABLE, to("0.2.0"))),
        "the ask of stable to 0.2.0",
    );
    let signed = world.signed_as(&asked, "desk");
    let before = written(world);
    let answer = world.record_move(&signed);
    let words = answer
        .as_ref()
        .err()
        .map(ToString::to_string)
        .unwrap_or_default();
    assert_eq!(
        refused(answer, "the record of stable's move desk signed"),
        Why::NotAMember {
            channel: stable(),
            signer: SignerId::new("desk"),
        },
        "a key's person's move was not refused as no member's"
    );
    assert!(
        words.contains("a person's move is signed by a member"),
        "the refusal does not say a person's move is signed by a member: {words}"
    );
    assert_eq!(
        written(world),
        before,
        "a refused record wrote, appended or signed"
    );
    assert!(
        matches!(
            world.fakes.drive_store.chain(&stable()),
            Err(SeamError::Absent(_))
        ),
        "stable's chain was appended to"
    );
}

fn a_persons_move_asked_signed_and_recorded(world: &FakeWorld) {
    two_versions(world);
    let before = written(world);
    let asked = ok(
        world.ask_move(&world.promote_ask(STABLE, to("0.2.0"))),
        "the ask of stable to 0.2.0",
    );
    assert_eq!(
        written(world),
        before,
        "the ask wrote to the store, appended to the drive store or signed"
    );
    assert!(
        matches!(
            world.fakes.drive_store.chain(&stable()),
            Err(SeamError::Absent(_))
        ),
        "the ask appended to stable's chain"
    );
    let signed = world.signed_as(&asked, CHUCK);
    let (claim, store) = moved(world.record_move(&signed), "the record of chuck's move");
    assert!(store.is_ok(), "the store did not follow: {store:?}");
    assert_eq!(
        claim,
        signed.digest(),
        "the claim is not the one chuck signed"
    );
    let head = ok(world.fakes.drive_store.chain(&stable()), "stable's chain").claims;
    assert_eq!(
        head,
        [signed],
        "the chain's head is not chuck's envelope, as made"
    );
    assert_eq!(
        written(world).2,
        before.2,
        "a signer the world bound signed"
    );
}

fn a_signed_move_recorded_after_another_move(world: &FakeWorld) {
    two_versions(world);
    claim_of(
        world.promote(&world.promote_ask(STABLE, to("0.1.0"))),
        "stable to 0.1.0",
    );
    let dana = dana_a_member(world, "dana");
    let Required::Channel {
        claims,
        promotes_from,
        promoted_by,
        ..
    } = ok(
        timber_seams::Policy::policy_for(
            &world.fakes.policy,
            &world.head,
            &timber_seams::Audience::Channel(stable()),
        ),
        "stable's policy",
    )
    else {
        panic!("stable's policy is no channel's")
    };
    world.fakes.policy.require(
        timber_seams::Audience::Channel(stable()),
        Required::Channel {
            claims,
            promotes_from,
            promoted_by,
            approvers: Approvers::NoneNamed(vec![crate::world::chuck(), dana]),
        },
    );
    let asked = ok(
        world.ask_move(&world.promote_ask(STABLE, to("0.2.0"))),
        "the ask of stable to 0.2.0",
    );
    let (danas, chucks) = (
        world.signed_as(&asked, "dana"),
        world.signed_as(&asked, CHUCK),
    );
    let first = claim_of(world.record_move(&danas), "dana's move");
    let before = written(world);
    assert_eq!(
        refused(world.record_move(&chucks), "chuck's move after dana's"),
        Why::NotHead {
            head: Some(first),
            promotion: chucks.digest(),
        },
        "the move recorded second was not refused naming the first as the head and itself"
    );
    assert_eq!(
        written(world),
        before,
        "the move recorded second wrote or appended"
    );
}

/// The change of `stable`'s approvers that waits, adding `alice` at the
/// head, and the move to 0.2.0 asked under it; the ask's answer and the
/// change it names.
fn asked_while_alice_waits(world: &FakeWorld) -> (timber_core::Asked, timber_core::Waits) {
    two_versions(world);
    world.approvers_change(STABLE);
    let asked = ok(
        world.ask_move(&world.promote_ask(STABLE, to("0.2.0"))),
        "the ask of stable to 0.2.0",
    );
    let timber_core::Asked::Move {
        waits: Some(waits), ..
    } = &asked
    else {
        panic!("the ask named no change that waits: {asked:?}")
    };
    let waits = waits.clone();
    (asked, waits)
}

/// `chuck`, `stable`'s counted approver, moves it while `alice`'s addition
/// waits: the move is recorded, and both the ask's answer and the
/// record's name the change, `chuck` as who may sign it
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
fn a_counted_approvers_move_while_a_change_waits(world: &FakeWorld) {
    let (asked, waits) = asked_while_alice_waits(world);
    assert_eq!(waits.revision, world.head, "the change is not the head's");
    assert_eq!(
        waits.may_sign,
        [SignerId::new(CHUCK)],
        "another than chuck may sign the change"
    );
    match world.record_move(&world.signed_as(&asked, CHUCK)) {
        Ok(Promoted::Moved {
            waits: Some(named), ..
        }) => assert_eq!(
            named.revision, world.head,
            "the record named another change"
        ),
        other => panic!("chuck's move answered {other:?}"),
    }
}

/// `chuck` signs the statement of the change that waits and it is
/// recorded: the drive store holds it, and the move `alice` signed then moves
/// `stable`, naming no change that waits
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
fn the_change_signed_then_the_move_recorded(world: &FakeWorld) {
    let (_, waits) = asked_while_alice_waits(world);
    let held = ok(
        world.record_signed_policy(&world.sign_statement(&waits.statement, CHUCK)),
        "chuck's signed policy",
    );
    assert_eq!(
        held.channels,
        [stable()],
        "the signed policy counts for another channel"
    );
    let recorded = world.fakes.drive_store.signed_recorded();
    let moved: Vec<_> = recorded.iter().map(|signed| &signed.channels[..]).collect();
    assert_eq!(
        moved,
        [&[stable()][..]],
        "the drive store does not hold the one signed policy with the channel it moves"
    );
    match world.moved_by(&world.promote_ask(STABLE, to("0.2.0")), crate::world::ALICE) {
        Ok(Promoted::Moved { waits: None, .. }) => {}
        other => panic!("alice's move answered {other:?}"),
    }
    assert_eq!(
        chain_of(world, &stable()).len(),
        1,
        "stable's chain holds other than alice's move"
    );
}

/// `alice`, an approver of the head alone, signs the statement and it is
/// recorded: refused naming her and `chuck`, the fake drive store holds no
/// signed policy, and it holds a refusal of the act `policy`
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
fn a_signed_policy_by_an_approver_of_the_head_alone(world: &FakeWorld) {
    let (_, waits) = asked_while_alice_waits(world);
    let signed = world.sign_statement(&waits.statement, crate::world::ALICE);
    assert_eq!(
        refused(world.record_signed_policy(&signed), "alice's signed policy"),
        Why::CountsForNoChannel {
            signer: SignerId::new(crate::world::ALICE),
            waiting: vec![timber_seams::Waiting {
                channel: stable(),
                installation: None,
                may_sign: vec![SignerId::new(CHUCK)],
            }],
        },
        "alice's signed policy was refused for another reason"
    );
    assert_eq!(
        world.fakes.drive_store.signed_recorded(),
        vec![],
        "the drive store holds alice's signed policy"
    );
    assert_eq!(
        world
            .fakes
            .drive_store
            .refusals_recorded()
            .last()
            .map(|r| r.act),
        Some(timber_seams::Act::Policy),
        "no refusal of the act policy was recorded"
    );
}

/// The version `stable`'s name is at in the fake store, none where the
/// store names none.
fn stable_named(world: &FakeWorld) -> Option<Digest> {
    world.fakes.store.resolve(&channel_name(&stable())).ok()
}

/// `chuck`'s move of `stable` to 0.2.0, which the fake keys answer waiting:
/// recorded, and `stable` named nowhere; and once they answer it for good,
/// the ask of the same version moves the name, nothing signed or appended
/// (a-release-moves-only-on-a-yes-that-counts-for-good).
fn a_persons_move_that_waits_and_then_counts_for_good(world: &FakeWorld) {
    let (_, second) = two_versions(world);
    let ask = world.promote_ask(STABLE, to("0.2.0"));
    let signed = world.signed_as(&ok(world.ask_move(&ask), "the ask"), CHUCK);
    let act = signed.digest();
    world.fakes.keys.stands(&act, Standing::Waits);
    match world.record_move(&signed) {
        Ok(Promoted::Moved {
            stands: Some(stands),
            ..
        }) => assert_eq!(stands.standing, Standing::Waits),
        other => panic!("chuck's move answered {other:?}"),
    }
    assert_eq!(chain_of(world, &stable()).len(), 1, "the move is not held");
    assert_eq!(
        stable_named(world),
        None,
        "a move that waits moved the name"
    );
    match world.ask_move(&ask) {
        Ok(timber_core::Asked::There { .. }) => {}
        other => panic!("the ask while the move waits answered {other:?}"),
    }
    assert_eq!(stable_named(world), None, "the first ask moved the name");

    world
        .fakes
        .keys
        .stands(&act, Standing::ForGood { entry: 31 });
    let (appends, signs) = (written(world).1, written(world).2);
    match world.ask_move(&ask) {
        Ok(timber_core::Asked::There {
            stands: Some(stands),
            ..
        }) => assert_eq!(stands.standing, Standing::ForGood { entry: 31 }),
        other => panic!("the ask once the move counts for good answered {other:?}"),
    }
    assert_eq!(
        stable_named(world),
        Some(second),
        "the name did not follow the move that counts for good"
    );
    assert_eq!(
        (written(world).1, written(world).2),
        (appends, signs),
        "the ask appended or signed"
    );
}

/// The head of `stable`'s chain `chuck`'s move to 0.2.0, whose key was
/// revoked before any head held it: the ask of 0.2.0 answers a move after
/// it, and `dana`'s, which counts for good, moves the name, both in the
/// chain (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
fn a_move_whose_key_was_revoked_first_signed_again(world: &FakeWorld) {
    let (_, second) = two_versions(world);
    world.channel_policy(BETA, false, None);
    ok(
        world.promote(&world.promote_ask(BETA, to("0.2.0"))),
        "beta to 0.2.0",
    );
    stable_asked_by(world, &[CHUCK, "dana"]);
    let ask = world.promote_ask(STABLE, to("0.2.0"));
    let signed = world.signed_as(&ok(world.ask_move(&ask), "the ask"), CHUCK);
    let act = signed.digest();
    world.fakes.keys.stands(&act, Standing::Waits);
    ok(world.record_move(&signed), "chuck's move");
    world
        .fakes
        .keys
        .stands(&act, Standing::Revoked { entry: 28 });
    let again = ok(world.ask_move(&ask), "the ask over a move of a revoked key");
    let timber_core::Asked::Move { predecessor, .. } = &again else {
        panic!("a head that counts for nothing answered {again:?}")
    };
    assert_eq!(
        *predecessor,
        Some(act.clone()),
        "the move asked is not after the head"
    );
    let danas = world.signed_as(&again, "dana");
    let claim = claim_of(world.record_move(&danas), "dana's move");
    let chain = ok(world.fakes.drive_store.chain(&stable()), "the chain").claims;
    assert_eq!(
        chain.iter().map(Envelope::digest).collect::<Vec<_>>(),
        [act, claim],
        "the chain does not hold both moves"
    );
    assert_eq!(stable_named(world), Some(second), "stable was not moved");
}

/// `chuck`'s signed policy adding `alice`, held, whose key was then revoked
/// before any head held it: it is passed over, and `alice`'s move is
/// refused naming `chuck` and the change that waits
/// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
fn a_signed_policy_passed_over_for_its_keys_revocation(world: &FakeWorld) {
    let (asked, waits) = asked_while_alice_waits(world);
    let policy = world.sign_statement(&waits.statement, CHUCK);
    ok(world.record_signed_policy(&policy), "chuck's signed policy");
    world
        .fakes
        .keys
        .stands(&policy.digest(), Standing::Revoked { entry: 28 });
    let alice = SignerId::new(crate::world::ALICE);
    assert_eq!(
        refused(
            world.record_move(&world.signed_as(&asked, crate::world::ALICE)),
            "alice's move"
        ),
        Why::NotApprover {
            channel: stable(),
            asker: alice,
            approvers: vec![SignerId::new(CHUCK)],
            waits: Some(world.head.clone()),
        },
        "a signed policy that counts for nothing counted"
    );
}
