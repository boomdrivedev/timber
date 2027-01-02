//! A channel moved by a promotion over the fakes, two versions of `lib`
//! published in the test, each carrying the gate's test and a
//! second signer's rebuild: one property over every run of promotions,
//! one over every report a move's policy counts, and the refusals that
//! keep a move from being appended. A version promoted, a promotion from
//! a version the channel has left, a move back, a bound channel, a
//! promotion found wanting, a forked chain, the store rewritten from the
//! drive store, a channel read from its chain alone and who may ask are the
//! conformance suite's promotion scenarios.

use std::cell::Cell;
use std::rc::Rc;

use crate::computer::{self, Computer};
use crate::world;
use crate::world::{build_of, required_check, version_of, World, E2E, FORGE, TOOLS};
use proptest::prelude::*;
use proptest::test_runner::Config;
use serde_json::json;
use timber_core::{
    answer_json, channel, follow_publish, promote, record_signed, After, Asked, Channel,
    FollowPublish, Followed, Mirrored, PromoteAsk, Promoted, Published, RecordAsk, Reported, To,
};
use timber_fakes::{DriveStoreOp, FakeDriveStore, FakeSigner, FakeStore, SignerOp, StoreOp};
use timber_seams::domain::KeyLine;
use timber_seams::keys::{HeldHead, PrincipalKind, Standing};
use timber_seams::{
    channel_name, utc, Act, Approvers, AskedOf, Asker, Audience, Branch, Cause, Chain, ChannelId,
    ChannelName, Claim, ClaimKind, ComponentName, Digest, DriveStore, Envelope, Held,
    InstallationName, Member, Moved, NamedSigner, Outcome, OutputName, Policy, Promotion, Read,
    Report, Required, RequiredClaim, Revision, Satisfied, Seam, SeamError, SeamResult, Signature,
    Signer, SignerId, Store, UnknownKey, Version, Why,
};
use timber_verify::profiles::signer::host_key::RESULT_NAMESPACE;

/// The identity the host signs promotions as, which the policy names
/// for tests and promotion.
const GATE: &str = "gate";

/// The second signer, whose rebuild the policy for `stable` requires.
const REBUILD: &str = "rebuild";

/// The moment every promotion here is asked at.
pub(crate) const AT: u64 = 1_767_225_600;

fn named(id: &str, kinds: &[ClaimKind]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

fn wanted(kind: ClaimKind, signers: Vec<NamedSigner>) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers,
        asked_of: AskedOf::Every,
    }
}

/// The host's signer, which signs as `gate`, a signer the policy lets
/// claim a promotion.
fn gate() -> NamedSigner {
    named(GATE, &[ClaimKind::Promotion])
}

/// The host, main's CI job, which builds each version in a run on
/// `main`, one of `stable`'s promoters, so a person's move of a channel
/// bound to no other finds the version's build record.
fn builder() -> NamedSigner {
    named(world::HOST, &[ClaimKind::Provenance, ClaimKind::Promotion])
}

/// `stable` requires a rebuild by the second signer, is bound to
/// `promotes_from` where it names one, is promoted by the gate and the host,
/// and is asked for by `casey`, the one member the policy lets claim a
/// promotion.
fn stable_policy(promotes_from: Option<&str>) -> Required {
    Required::Channel {
        claims: vec![wanted(
            ClaimKind::Rebuild,
            vec![named(REBUILD, &[ClaimKind::Rebuild])],
        )],
        promotes_from: promotes_from.map(ChannelName::new),
        promoted_by: vec![gate(), builder()],
        approvers: Approvers::NoneNamed(vec![world::casey()]),
    }
}

/// The channel `name` of `component`, as the world declares components.
fn of(component: &str, name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
}

pub(crate) fn stable() -> ChannelId {
    of("lib", "stable")
}

/// Two published versions of `lib` and their indexes.
pub(crate) struct Two {
    pub(crate) world: World,
    pub(crate) first: Digest,
    pub(crate) second: Digest,
}

/// `lib` published at `start` as 0.1.0 and at the head as 0.2.0, each
/// index carrying the gate's test and the second signer's rebuild,
/// the policy for `stable` requiring both, and the host's signer holding
/// the gate's identity.
pub(crate) fn two() -> Two {
    two_recorded_as(&world::store().profile)
}

/// [`two`], each publish recorded as made into the store `name`, which
/// the fakes open as their bound store, where the bytes went.
fn two_recorded_as(name: &str) -> Two {
    two_recorded_in(name, name)
}

/// [`two`], 0.1.0's publish recorded as made into the store `first` and
/// 0.2.0's into `second`, each of which the fakes open as their bound
/// store, where the bytes went, until a test binds another.
fn two_recorded_in(first: &str, second: &str) -> Two {
    let world = World::new();
    for name in [first, second] {
        world.fakes.stores.bind(name, world.fakes.store.clone());
    }
    let (recorded, recorded_second) = (
        timber_seams::Source::new(Seam::Store, first),
        timber_seams::Source::new(Seam::Store, second),
    );
    world.fakes.landing.land(&world.main, &world.start);
    world.fakes.landing.land(&world.main, &world.head);
    for o in ["lib-pack", "lib-docs"] {
        world.fakes.build.made(
            &world.start,
            &OutputName::new(o),
            Report {
                build: build_of(o, &world.start),
                outcome: Outcome::Pass,
                files: vec![format!("dist/{o}.tar")],
            },
        );
    }
    let at_start = timber_core::Ask {
        revision: world.start.clone(),
        store: recorded.clone(),
        ..world.ask_for("lib")
    };
    let at_head = timber_core::Ask {
        store: recorded_second,
        ..world.ask_for("lib")
    };
    let first = index_of(&world.publish_one(&at_start).unwrap(), "0.1.0");
    let second = index_of(&world.publish_one(&at_head).unwrap(), "0.2.0");
    for index in [&first, &second] {
        world::tested_by(&world, index, GATE);
        world::rebuilt_by(&world, index, REBUILD, true);
    }
    world.fakes.signer.hold(&SignerId::new(GATE));
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_policy(None));
    Two {
        world,
        first,
        second,
    }
}

fn index_of(published: &Published, version: &str) -> Digest {
    let (v, index) = version_of(published);
    assert_eq!(v.as_str(), version);
    index.clone()
}

/// The envelopes on `index` in `store` of `kind`, by their digests.
fn claims_of(store: &FakeStore, index: &Digest, kind: ClaimKind) -> Vec<Digest> {
    store
        .claims_of(index)
        .unwrap()
        .iter()
        .filter(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == kind))
        .map(Envelope::digest)
        .collect()
}

/// A store of its own holding all `store` holds now, every claim in the
/// order attached, and asked nothing yet: each case of a property starts
/// from the same published versions with nothing of the case before.
fn copy_of(store: &FakeStore) -> FakeStore {
    let copy = FakeStore::new();
    let held = store.contents();
    for (digest, what) in &held.held {
        let put = match what {
            Held::Bytes(bytes) => copy.put_bytes(bytes),
            Held::Manifest(manifest) => copy.put_artifact(manifest),
        };
        assert_eq!(&put.unwrap().digest, digest);
    }
    for (subject, envelopes) in &held.attached {
        for envelope in envelopes {
            copy.attach(subject, envelope).unwrap();
        }
    }
    for (name, digest) in &held.names {
        copy.name(name, digest, None).unwrap();
    }
    copy
}

pub(crate) fn ask(to: To) -> PromoteAsk {
    PromoteAsk {
        branch: Branch::new("main"),
        component: Some(ComponentName::new("lib")),
        channel: stable().name,
        to,
        from: None,
        at: AT,
    }
}

pub(crate) fn to(version: &str) -> To {
    To::Version(Version::new(version))
}

/// The person's move `ask` asks, signed by `casey` and recorded.
pub(crate) fn promoted(world: &World, ask: &PromoteAsk) -> SeamResult<Promoted> {
    world.casey_moves(ask)
}

/// The move `ask` asks, as the ask answers it, nothing signed.
pub(crate) fn asked(world: &World, ask: &PromoteAsk) -> SeamResult<Asked> {
    promote(&world.fakes.seams(), &world.history(), ask)
}

/// Every write the store, the drive store and the signer were asked since the
/// counts `before`.
fn writes_since(world: &World, before: (usize, usize, usize)) -> Vec<String> {
    let store = world.fakes.store.calls()[before.0..]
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
        .map(|c| format!("store {:?}", c.op))
        .collect::<Vec<_>>();
    let drive_store = world.fakes.drive_store.calls()[before.1..]
        .iter()
        .filter(|c| c.op == DriveStoreOp::Append)
        .map(|c| format!("drive store {:?}", c.op))
        .collect::<Vec<_>>();
    let signer = world.fakes.signer.calls()[before.2..]
        .iter()
        .filter(|c| c.op == SignerOp::Sign)
        .map(|c| format!("signer {:?}", c.op))
        .collect::<Vec<_>>();
    [store, drive_store, signer].concat()
}

fn counts(world: &World) -> (usize, usize, usize) {
    (
        world.fakes.store.calls().len(),
        world.fakes.drive_store.calls().len(),
        world.fakes.signer.calls().len(),
    )
}

fn moved(answer: SeamResult<Promoted>) -> (Digest, SeamResult<Mirrored>) {
    match answer {
        Ok(Promoted::Moved { claim, store, .. }) => (claim, store),
        other => panic!("the promotion answered {other:?}"),
    }
}

/// The claim's digest of a promotion that moved its channel.
fn claim_of(answer: SeamResult<Promoted>) -> Digest {
    moved(answer).0
}

fn refused(answer: SeamResult<impl std::fmt::Debug>) -> Why {
    match answer {
        Err(SeamError::Refused(r)) => r.why,
        other => panic!("answered {other:?}, not a refusal"),
    }
}

// Requirement: A channel moves only from where it is

/// What one promotion of a run asks for.
#[derive(Clone, Copy, Debug)]
enum Aim {
    First,
    Second,
    /// A version never published.
    Never,
    Back,
}

/// Where one promotion of a run expects the channel.
#[derive(Clone, Copy, Debug)]
enum Expecting {
    Unsaid,
    /// At the version it is at.
    There,
    /// At a version it is not at.
    Elsewhere,
}

fn step() -> impl Strategy<Value = (Aim, Expecting)> {
    (
        prop_oneof![
            3 => Just(Aim::First),
            3 => Just(Aim::Second),
            1 => Just(Aim::Never),
            2 => Just(Aim::Back),
        ],
        prop_oneof![
            3 => Just(Expecting::Unsaid),
            2 => Just(Expecting::There),
            1 => Just(Expecting::Elsewhere),
        ],
    )
}

/// Whatever run of promotions is asked of `stable`, each to 0.1.0,
/// 0.2.0, a version never published or back, each expecting the channel
/// nowhere, where it is or where it is not: a move back with no move to
/// undo, and a version never published, are absent; one expecting the
/// channel where it is not is refused naming where it is, the refusal
/// recorded naming the version; one to where the channel is answers
/// there; none of those signs or appends anything or changes what the
/// store holds. Each other is a move to sign, which `casey`, a member,
/// signs on their own device and which is recorded as made, moving the
/// channel: its claim, signed by casey and by no host, names the version
/// moved to, the one moved from, the head before it as its predecessor, a
/// person as its asker and no one who asked, and the claims that
/// satisfied the policy, none for a version that it held before, the drive store holds it as the chain's head and the
/// store's name follows; and
/// the chain reads back from its chain alone as every move in order,
/// each after the one before
/// (a-channel-moves-only-from-the-version-it-is-at,
/// a-promotion-is-appended-only-after-its-predecessor-is-the-head,
/// a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
/// a-channels-head-is-read-from-its-chain). Each case reads a real
/// history, so fewer cases run than proptest's default.
#[test]
fn a_channel_moves_only_from_its_head_and_its_chain_reads_back_each_move_after_the_one_before() {
    let Two {
        world,
        first,
        second,
    } = two();
    let history = world.history();
    let published = [
        (Version::new("0.1.0"), first, world.start.clone()),
        (Version::new("0.2.0"), second, world.head.clone()),
    ];
    proptest!(Config::with_cases(32), |(steps in prop::collection::vec(step(), 1..7))| {
        let (store, drive_store, signer) = (copy_of(&world.fakes.store), FakeDriveStore::new(), FakeSigner::new());
        signer.hold(&SignerId::new(GATE));
        signer.member(&SignerId::new(world::CASEY), &timber_fakes::person(world::MEMBER), &world::acme());
        let mut seams = world.fakes.seams();
        seams.store = Box::new(store.clone());
        seams.drive_store = Box::new(drive_store.clone());
        seams.signers = vec![Box::new(signer.clone())];
        let mut moves: Vec<(Digest, Moved)> = Vec::new();
        for (aim, expecting) in steps {
            let at = moves.last().map(|(_, to)| to.clone());
            let version = match aim {
                Aim::First => Some(Version::new("0.1.0")),
                Aim::Second => Some(Version::new("0.2.0")),
                Aim::Never => Some(Version::new("0.9.0")),
                Aim::Back => moves.len().checked_sub(2).map(|n| moves[n].1.version.clone()),
            };
            let from = match expecting {
                Expecting::Unsaid => None,
                Expecting::There => at.as_ref().map(|a| a.version.clone()),
                Expecting::Elsewhere => Some(Version::new(
                    if at.as_ref().is_some_and(|a| a.version.as_str() == "0.1.0") { "0.2.0" } else { "0.1.0" },
                )),
            };
            let asked = PromoteAsk {
                from: from.clone(),
                ..ask(match (aim, &version) {
                    (Aim::Back, _) | (_, None) => To::Back,
                    (_, Some(version)) => To::Version(version.clone()),
                })
            };
            let before = (
                store.contents(),
                drive_store.calls().iter().filter(|c| c.op == DriveStoreOp::Append).count(),
                signer.calls().iter().filter(|c| c.op == SignerOp::Sign).count(),
                drive_store.refusals_recorded().len(),
            );

            let answer = match promote(&seams, &history, &asked) {
                Ok(move_ @ Asked::Move { .. }) => record_signed(
                    &seams,
                    &history,
                    &RecordAsk {
                        branch: Branch::new("main"),
                        envelope: world::signed_move(&move_, world::CASEY),
                        at: AT,
                    },
                ),
                Ok(Asked::There { channel, component, at, store, waits, stands, unknown_keys }) => {
                    Ok(Promoted::There { channel, component, at, store, waits, stands, unknown_keys })
                }
                Err(not) => Err(not),
            };

            let target = version
                .as_ref()
                .and_then(|v| published.iter().find(|(p, ..)| p == v));
            let refusals = match (&version, target) {
                (None, _) => {
                    prop_assert!(
                        matches!(&answer, Err(SeamError::Absent(a)) if a.what == "a version lib/stable moved from"),
                        "back with no move to undo answered {:?}", answer
                    );
                    0
                }
                (Some(_), None) => {
                    prop_assert!(
                        matches!(&answer, Err(SeamError::Absent(a)) if a.source.seam == Seam::Store),
                        "a version never published answered {:?}", answer
                    );
                    0
                }
                (Some(v), Some((_, index, revision))) => {
                    let to = Moved { version: v.clone(), index: index.clone() };
                    if from.is_some() && from.as_ref() != at.as_ref().map(|a| &a.version) {
                        prop_assert_eq!(
                            refused(answer),
                            Why::ChannelAt { channel: stable(), at: at.clone() }
                        );
                        let recorded = drive_store.refusals_recorded();
                        let refusal = recorded.last().expect("the refusal recorded");
                        prop_assert_eq!(
                            (refusal.act, &refusal.channel, &refusal.component, &refusal.version),
                            (Act::Promote, &Some(stable().name), &Some(ComponentName::new("lib")), &Some(v.clone()))
                        );
                        1
                    } else if at.as_ref() == Some(&to) {
                        let Ok(Promoted::There { at: there, .. }) = &answer else {
                            panic!("a promotion to where the channel is answered {answer:?}")
                        };
                        prop_assert_eq!(there, &to);
                        0
                    } else {
                        let Ok(Promoted::Moved { claim, to: moved_to, from: moved_from, predecessor, store: mirrored, .. }) = &answer else {
                            panic!("a promotion from where the channel is answered {answer:?}")
                        };
                        let head = moves.last().map(|(digest, _)| digest.clone());
                        prop_assert_eq!((moved_to, moved_from, predecessor), (&to, &at, &head));
                        let envelope = drive_store.chain(&stable()).unwrap().claims.last().cloned().unwrap();
                        prop_assert_eq!(&envelope.digest(), claim);
                        prop_assert_eq!(&envelope.sole().unwrap().signer, &SignerId::new(world::CASEY));
                        let made = Claim::from_envelope(&envelope).unwrap();
                        // A version that the channel held before asks for the
                        // approval alone.
                        let met = match moves.iter().any(|(_, held)| held == &to) {
                            true => vec![],
                            false => claims_of(&store, index, ClaimKind::Rebuild),
                        };
                        prop_assert_eq!(
                            (&made.subject, made.kind, &made.build, &made.revision),
                            (index, ClaimKind::Promotion, &None, revision)
                        );
                        prop_assert_eq!(
                            Promotion::of(&made),
                            Some(Promotion {
                                channel: stable().name,
                                component: ComponentName::new("lib"),
                                to: to.clone(),
                                from: at.clone(),
                                predecessor: head,
                                asker: Asker::Person,
                                cause: None,
                                executor: None,
                                policy: Satisfied {
                                    revision: world.head.clone(),
                                    claims: met,
                                },
                                at: AT,
                            })
                        );
                        prop_assert_eq!(
                            mirrored,
                            &Ok(Mirrored { attached: vec![claim.clone()], name: Some(Followed::Moved { to: index.clone() }), held_back: vec![], refused: None })
                        );
                        prop_assert_eq!(store.resolve(&channel_name(&stable())), Ok(index.clone()));
                        moves.push((claim.clone(), to));
                        continue;
                    }
                }
            };
            let after = (
                store.contents(),
                drive_store.calls().iter().filter(|c| c.op == DriveStoreOp::Append).count(),
                signer.calls().iter().filter(|c| c.op == SignerOp::Sign).count(),
                drive_store.refusals_recorded().len(),
            );
            prop_assert_eq!(after, (before.0, before.1, before.2, before.3 + refusals));
        }

        let read = channel(&drive_store, &stable()).unwrap();
        if moves.is_empty() {
            prop_assert_eq!(read, Channel::Empty { read: Read::Source });
        } else {
            let Channel::At { head, chain, read } = read else {
                panic!("a channel moved reads as {read:?}")
            };
            prop_assert_eq!(read, Read::Source);
            prop_assert_eq!(
                chain.iter().map(|(d, p)| (d.clone(), p.to.clone())).collect::<Vec<_>>(),
                moves.clone()
            );
            for (n, (_, promotion)) in chain.iter().enumerate() {
                let before = n.checked_sub(1).map(|b| &chain[b]);
                prop_assert_eq!(&promotion.predecessor, &before.map(|(d, _)| d.clone()));
                prop_assert_eq!(&promotion.from, &before.map(|(_, p)| p.to.clone()));
            }
            prop_assert_eq!(&head, &chain.last().unwrap().1);
        }
    });
}

// Requirement: A person's move is asked before it is signed; A channel no
// member may move is refused when asked

/// The move `asked` answered, a panic where it answered none.
fn the_move(asked: &SeamResult<Asked>) -> &Promotion {
    match asked {
        Ok(Asked::Move { promotion, .. }) => promotion,
        other => panic!("the ask answered {other:?}, not a move"),
    }
}

#[test]
fn stable_asked_answers_the_move_to_sign_and_writes_nothing() {
    let Two {
        world,
        first,
        second,
    } = two();
    let one = claim_of(promoted(&world, &ask(to("0.1.0"))));
    let before = counts(&world);
    let answer = asked(&world, &ask(to("0.2.0")));
    let Ok(Asked::Move {
        channel,
        to,
        from,
        predecessor,
        policy,
        promotion,
        statement,
        ..
    }) = &answer
    else {
        panic!("stable asked answered {answer:?}")
    };
    assert_eq!(channel, &ChannelName::new("stable"));
    assert_eq!(to.index, second);
    assert_eq!(from.as_ref().map(|m| &m.index), Some(&first));
    assert_eq!(predecessor.as_ref(), Some(&one));
    assert_eq!(policy.revision, world.head);
    assert_eq!(
        policy.claims,
        claims_of(&world.fakes.store, &second, ClaimKind::Rebuild)
    );
    assert_eq!((promotion.asker, &promotion.cause), (Asker::Person, &None));
    assert_eq!(statement.payload_type, timber_seams::IN_TOTO);
    assert_eq!(
        statement.payload.as_bytes(),
        promotion
            .claim(world.head.clone())
            .naming(
                &timber_seams::Origin {
                    address: Some(timber_fakes::address()),
                    branch: Some(world.main.clone()),
                },
                None
            )
            .payload(),
        "the statement is not the promotion claim's"
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert_eq!(
        world.fakes.store.resolve(&channel_name(&stable())),
        Ok(first),
        "stable's name moved"
    );
}

#[test]
fn stable_asked_twice_names_one_move_but_for_its_moment() {
    let Two { world, .. } = two();
    let once = asked(&world, &ask(to("0.2.0")));
    let twice = asked(
        &world,
        &PromoteAsk {
            at: AT + 60,
            ..ask(to("0.2.0"))
        },
    );
    assert_eq!(
        Promotion {
            at: AT,
            ..the_move(&twice).clone()
        },
        the_move(&once).clone()
    );
    assert!(matches!(
        world.fakes.drive_store.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
}

/// Two worlds alike but that one's policy answers `stable` with
/// `production` as the installation its followers see, each asked a
/// person's move of `stable` to 0.2.0 at the same moment, answer byte for
/// byte the same move to sign: nothing of a move reads what a channel's
/// followers see (a-follow-carries-where-the-publisher-runs-each-version).
#[test]
fn a_channel_whose_followers_see_an_installation_asks_the_same_move() {
    let plain = two();
    let seen = two();
    let production = [InstallationName::new("production")];
    seen.world
        .fakes
        .policy
        .followers_see_at(&seen.world.head, &stable(), &production);
    let listed = seen
        .world
        .fakes
        .policy
        .channels(&seen.world.head)
        .unwrap()
        .in_force;
    assert_eq!(
        listed
            .iter()
            .find(|c| c.channel == stable())
            .map(|c| c.followers_see.as_slice()),
        Some(production.as_slice()),
        "the policy does not answer stable's followers seeing production: {listed:?}"
    );
    let unseen = asked(&plain.world, &ask(to("0.2.0")));
    let answered = asked(&seen.world, &ask(to("0.2.0")));
    the_move(&answered);
    assert_eq!(
        serde_json::to_vec(&answered.clone().unwrap()).unwrap(),
        serde_json::to_vec(&unseen.clone().unwrap()).unwrap(),
        "the move asked differs where stable's followers see production"
    );
    assert_eq!(answered, unseen);
}

#[test]
fn a_channel_no_member_may_move_is_refused_before_the_version_is_read() {
    let Two { world, .. } = two();
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![named("main", &[ClaimKind::Promotion])],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
    let before = world.fakes.store.calls().len();
    let answer = asked(&world, &ask(to("0.2.0")));
    let words = answer.as_ref().unwrap_err().to_string();
    assert_eq!(refused(answer), Why::NoMember { channel: stable() });
    assert!(
        words.contains("no member may sign a person's move of lib/stable"),
        "{words}"
    );
    assert_eq!(
        world::resolved_since(&world.fakes.store, before),
        Vec::<String>::new(),
        "the version was read"
    );
    let refusals = world.fakes.drive_store.refusals_recorded();
    assert_eq!(refusals.last().map(|r| r.act), Some(Act::Promote));
}

// Requirement: A signed move is recorded as its member made it; A signed
// move is judged at the landed head when it is recorded

/// `envelope`, a member's signed move, recorded on `main`.
fn record(world: &World, envelope: &Envelope) -> SeamResult<Promoted> {
    record_signed(
        &world.fakes.seams(),
        &world.history(),
        &RecordAsk {
            branch: Branch::new("main"),
            envelope: envelope.clone(),
            at: AT,
        },
    )
}

/// The move `asked` answered, its promotion changed by `change` before
/// `casey` signs it on their own device.
fn signed_changed(asked: &Asked, change: impl Fn(&mut Promotion)) -> Envelope {
    let mut promotion = match asked {
        Asked::Move { promotion, .. } => promotion.clone(),
        other => panic!("the ask answered {other:?}, not a move"),
    };
    change(&mut promotion);
    let device = caseys_device();
    let revision = Claim::from_envelope(&world::signed_move(asked, world::CASEY))
        .unwrap()
        .revision;
    device
        .sign(&promotion.claim(revision), &SignerId::new(world::CASEY))
        .unwrap()
}

#[test]
fn a_signed_move_changed_after_signing_is_refused_through_the_approvers() {
    let Two { world, .. } = two();
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CASEY);
    let mut claim = Claim::from_envelope(&signed).unwrap();
    claim.body["at"] = json!(timber_seams::utc(AT + 1));
    let signed = signed.changed(|held| held.payload = claim.payload());
    let before = counts(&world);
    assert_eq!(
        refused(record(&world, &signed)),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new(world::CASEY),
            approvers: vec![SignerId::new(world::CASEY)],
            waits: None,
        }
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

#[test]
fn a_signed_move_is_judged_at_the_landed_head_when_it_is_recorded() {
    let Two { world, .. } = two();
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CASEY);
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![wanted(
                ClaimKind::Review,
                vec![named("reviewer", &[ClaimKind::Review])],
            )],
            promotes_from: None,
            promoted_by: vec![gate(), builder()],
            approvers: Approvers::NoneNamed(vec![world::casey()]),
        },
    );
    let before = counts(&world);
    assert_eq!(
        refused(record(&world, &signed)),
        Why::Wanting {
            kind: ClaimKind::Review,
            check: None,
            installation: None,
            signers: vec![SignerId::new("reviewer")],
            suite: None,
            soak_time: None,
            ran: None,
        }
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

#[test]
fn a_signed_move_judges_the_index_it_names_and_resolves_no_name() {
    let Two { world, .. } = two();
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CASEY);
    let before = world.fakes.store.calls().len();
    claim_of(record(&world, &signed));
    assert_eq!(
        world::resolved_since(&world.fakes.store, before)
            .iter()
            .filter(|name| name.starts_with('v') || name.contains("-v"))
            .count(),
        0,
        "the record resolved a version's name"
    );
}

#[test]
fn a_signed_move_that_is_no_persons_is_refused_naming_its_kind() {
    let Two { world, .. } = two();
    let move_ = asked(&world, &ask(to("0.2.0"))).unwrap();
    let signed = signed_changed(&move_, |p| p.asker = Asker::Ci);
    let before = counts(&world);
    let answer = record(&world, &signed);
    let words = answer.as_ref().unwrap_err().to_string();
    let asker = Asker::Ci;
    assert_eq!(refused(answer), Why::NotAPersonsMove { asker });
    assert!(
        words.contains("a signed move recorded is a person's"),
        "{words}"
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

// Requirement: A signed person's move that names a cause is refused

#[test]
fn a_members_move_that_names_a_cause_is_refused_naming_it() {
    let Two { world, .. } = two();
    let move_ = asked(&world, &ask(to("0.2.0"))).unwrap();
    let cause = Cause::Reports(vec![Digest::of(b"a report")]);
    let signed = signed_changed(&move_, |p| p.cause = Some(cause.clone()));
    let before = counts(&world);
    let answer = record(&world, &signed);
    let words = answer.as_ref().unwrap_err().to_string();
    assert_eq!(refused(answer), Why::PersonsMoveFilled { cause });
    assert!(
        words.contains("as its cause; a person's move names none"),
        "{words}"
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert!(matches!(
        world.fakes.drive_store.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
}

#[test]
fn a_signed_move_of_a_channel_the_policy_no_longer_lists_is_absent() {
    let Two { world, .. } = two();
    let move_ = asked(&world, &ask(to("0.2.0"))).unwrap();
    let signed = signed_changed(&move_, |p| p.channel = ChannelName::new("edge"));
    let before = counts(&world);
    match record(&world, &signed) {
        Err(SeamError::Absent(a)) => {
            assert!(a.what.contains("edge") && a.what.contains("lib"), "{a:?}")
        }
        other => panic!("a move of a channel no longer listed answered {other:?}"),
    }
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

// Requirement: A promotion is a person's move

/// `stable` as the policy gives it with no line written: promoted by the
/// gate and the host, the policy's move's promoters, and moved by a
/// person through `casey`, the one member the policy lets claim a
/// promotion, as no approver is named (offering-is-never-trusting); with
/// `line` where one is.
fn given_stable(line: Vec<RequiredClaim>) -> Required {
    Required::Channel {
        claims: line,
        promotes_from: None,
        promoted_by: vec![gate(), builder()],
        approvers: Approvers::NoneNamed(vec![world::casey()]),
    }
}

#[test]
fn a_lines_promotion_signer_is_refused_and_nothing_is_appended() {
    let Two { world, .. } = two();
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), given_stable(vec![]));
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), "laptop");
    let laptop = named("laptop", &[ClaimKind::Promotion]);
    world.fakes.policy.require(
        Audience::Channel(stable()),
        given_stable(vec![wanted(ClaimKind::Promotion, vec![laptop])]),
    );
    let before = counts(&world);
    let answer = record_signed(
        &world.fakes.seams(),
        &world.history(),
        &RecordAsk {
            branch: Branch::new("main"),
            envelope: signed,
            at: AT,
        },
    );
    assert_eq!(
        refused(answer),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new("laptop"),
            approvers: vec![SignerId::new(world::CASEY)],
            waits: None,
        }
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert!(matches!(
        world.fakes.drive_store.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
}

// Requirement: A channel is its component and its name

#[test]
fn a_channel_of_another_component_is_absent_naming_both_and_nothing_is_read_of_the_version() {
    let Two { world, .. } = two();
    world
        .fakes
        .policy
        .require(Audience::Channel(of("web", "edge")), given_stable(vec![]));
    let before = counts(&world);
    let resolved = world
        .fakes
        .store
        .calls()
        .iter()
        .filter(|c| c.op == StoreOp::Resolve)
        .count();
    let answer = promoted(
        &world,
        &PromoteAsk {
            channel: ChannelName::new("edge"),
            ..ask(to("0.2.0"))
        },
    );
    let Err(SeamError::Absent(a)) = answer else {
        panic!("a channel of another component answered {answer:?}")
    };
    assert_eq!(a.source.seam, Seam::Policy);
    assert!(
        a.what.contains("edge") && a.what.contains("lib"),
        "{}",
        a.what
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert_eq!(
        world
            .fakes
            .store
            .calls()
            .iter()
            .filter(|c| c.op == StoreOp::Resolve)
            .count(),
        resolved,
        "the version's name was resolved"
    );
}

// Requirement: A promotion is appended only after its predecessor is the head

/// A drive store that, the first time the chain is read, has another
/// promotion appended at its head, as a second gate's would be, and
/// counts the appends the core asks.
struct Raced {
    inner: FakeDriveStore,
    rival: Envelope,
    read: Cell<bool>,
    appends: Rc<Cell<usize>>,
}

impl DriveStore for Raced {
    fn append(&self, c: &ChannelId, p: &Envelope, d: Option<&Digest>) -> SeamResult<Digest> {
        self.appends.set(self.appends.get() + 1);
        self.inner.append(c, p, d)
    }
    fn chain(&self, c: &ChannelId) -> SeamResult<Chain> {
        let answer = self.inner.chain(c);
        if !self.read.replace(true) {
            let head = answer.as_ref().ok().and_then(|ch| ch.claims.last());
            self.inner
                .append(c, &self.rival, head.map(Envelope::digest).as_ref())
                .unwrap();
        }
        answer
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

/// An envelope in another form than a claim's, holding `words`.
fn sealed(words: &[u8]) -> Envelope {
    Envelope::signed(
        "application/vnd.their-own+json",
        words.to_vec(),
        Signature {
            signer: SignerId::new(GATE),
            keyid: String::new(),
            sig: vec![1],
            material: None,
        },
    )
}

#[test]
fn another_promotion_got_there_first_and_the_drive_stores_refusal_is_the_answer() {
    let Two { world, .. } = two();
    claim_of(promoted(&world, &ask(to("0.1.0"))));
    let rival = sealed(b"a second gate's promotion");
    let appends = Rc::new(Cell::new(0));
    let mut seams = world.fakes.seams();
    seams.drive_store = Box::new(Raced {
        inner: world.fakes.drive_store.clone(),
        rival: rival.clone(),
        read: Cell::new(false),
        appends: appends.clone(),
    });
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CASEY);
    let promotion = signed.digest();
    let before = world.fakes.store.calls().len();
    assert_eq!(
        refused(record_signed(
            &seams,
            &world.history(),
            &RecordAsk {
                branch: Branch::new("main"),
                envelope: signed,
                at: AT,
            },
        )),
        Why::NotHead {
            head: Some(rival.digest()),
            promotion,
        }
    );
    assert_eq!(appends.get(), 1, "the append was retried");
    assert!(
        !world.fakes.store.calls()[before..]
            .iter()
            .any(|c| matches!(c.op, StoreOp::Attach | StoreOp::Name)),
        "the store was written"
    );
    let recorded = world.fakes.drive_store.refusals_recorded();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0].act, Act::Promote);
    assert_eq!(recorded[0].source.seam, Seam::DriveStore);
    assert!(
        recorded[0].words.contains(&rival.digest().to_string()),
        "{:?}",
        recorded[0].words
    );
}

// Requirement: Nothing acts on a chain read as last read

#[test]
fn the_channels_own_chain_read_as_last_read_is_unreadable_with_its_words() {
    let Two { world, .. } = two();
    claim_of(promoted(&world, &ask(to("0.1.0"))));
    world.fakes.drive_store.chain(&stable()).unwrap();
    world.fakes.drive_store.unreachable("ref unreadable");
    let before = counts(&world);
    match promoted(&world, &ask(to("0.2.0"))) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.what, "the chain of lib/stable");
            assert_eq!(u.said.as_deref(), Some("ref unreadable"));
        }
        other => panic!("a chain read as last read answered {other:?}"),
    }
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

// Requirement: A channel read as last read says when

#[test]
fn a_channel_read_as_last_read_says_when_with_the_drive_stores_words_in_the_form_its_readers_read()
{
    let drive_store = FakeDriveStore::new();
    assert_eq!(
        channel(&drive_store, &stable()),
        Ok(Channel::Empty { read: Read::Source })
    );
    drive_store.unreachable("fatal: unable to access");
    let answer = channel(&drive_store, &stable());
    let Ok(Channel::Empty {
        read: Read::Kept { at, said },
    }) = &answer
    else {
        panic!("an empty channel as last read answered {answer:?}")
    };
    assert_eq!(said, "fatal: unable to access");
    assert_eq!(
        serde_json::to_value(answer.as_ref().unwrap()).unwrap(),
        json!({ "state": "empty", "read": { "kept": { "read_at": utc(*at), "said": said } } })
    );
    assert_eq!(
        serde_json::to_value(Channel::Empty { read: Read::Source }).unwrap(),
        json!({ "state": "empty", "read": "source" })
    );

    let Two { world, .. } = two();
    claim_of(promoted(&world, &ask(to("0.1.0"))));
    let head = claim_of(promoted(&world, &ask(to("0.2.0"))));
    channel(&world.fakes.drive_store, &stable()).unwrap();
    world.fakes.drive_store.unreachable("ref unreadable");
    let Ok(Channel::At { read, chain, .. }) = channel(&world.fakes.drive_store, &stable()) else {
        panic!("stable read as last read is not at a version")
    };
    assert!(matches!(read, Read::Kept { said, .. } if said == "ref unreadable"));
    assert_eq!(chain.last().map(|(d, _)| d.clone()), Some(head));
    let json = serde_json::to_value(channel(&world.fakes.drive_store, &stable()).unwrap()).unwrap();
    assert_eq!(json["state"], "at", "{json}");
    assert_eq!(json["head"]["to"]["version"], "0.2.0", "{json}");
    assert!(json["read"]["kept"]["read_at"].is_string(), "{json}");
}

#[test]
fn a_chain_whose_claim_is_no_promotion_is_unreadable_naming_it() {
    let drive_store = FakeDriveStore::new();
    let theirs = sealed(b"not a promotion");
    drive_store.append(&stable(), &theirs, None).unwrap();
    match channel(&drive_store, &stable()) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.what.contains(theirs.digest().as_str()), "{u:?}")
        }
        other => panic!("answered {other:?}"),
    }
}

#[test]
fn the_answers_render_in_the_one_form() {
    let Two { world, .. } = two();
    let answer = promoted(&world, &ask(to("0.2.0")));
    let json = answer_json(&answer);
    assert_eq!(json["answer"], "ok", "{json}");
    assert_eq!(json["value"]["promoted"], "moved", "{json}");
    assert_eq!(json["value"]["channel"], "stable", "{json}");
    assert_eq!(json["value"]["to"]["version"], "0.2.0", "{json}");
    assert_eq!(json["value"]["from"], serde_json::Value::Null, "{json}");
    assert_eq!(json["value"]["store"]["answer"], "ok", "{json}");
    assert_eq!(
        json["value"]["store"]["value"]["name"]["followed"], "moved",
        "{json}"
    );
}

// Requirement: A report counts only through a signer the policy lets
// claim one

/// The deployer, which the policy lets claim a report.
const DEPLOYER: &str = "deployer";

/// A report of `installation` on `index`, as the host that applied it
/// observed it, signed by `signer` and attached to the index in `store`;
/// its envelope's digest.
fn report_on(
    store: &FakeStore,
    revision: &Revision,
    index: &Digest,
    signer: &str,
    installation: &str,
) -> Digest {
    let theirs = FakeSigner::new();
    let id = SignerId::new(signer);
    theirs.hold(&id);
    let claim = Reported {
        installation: InstallationName::new(installation),
        component: ComponentName::new("lib"),
        channel: ChannelName::new("stable"),
        version: Version::new("0.2.0"),
        index: index.clone(),
        runs: index.clone(),
        converged_at: "2026-11-05T09:00:00Z".into(),
        at: AT,
        credentials: Default::default(),
    }
    .claim(revision.clone());
    let envelope = theirs.sign(&claim, &id).unwrap();
    store.attach(index, &envelope).unwrap();
    envelope.digest()
}

/// A policy requiring a test by `desk`, which may claim tests alone,
/// and a report of `first` by `reporters`.
fn after_first(reporters: Vec<NamedSigner>) -> Required {
    Required::Channel {
        claims: vec![
            wanted(ClaimKind::Test, vec![named("desk", &[ClaimKind::Test])]),
            RequiredClaim {
                kind: ClaimKind::Report,
                check: None,
                installation: Some(InstallationName::new("first")),
                suite: None,
                soak_time: None,
                signers: reporters,
                asked_of: AskedOf::Every,
            },
        ],
        promotes_from: Some(ChannelName::new("stable")),
        promoted_by: vec![gate(), builder()],
        approvers: Approvers::NoneNamed(vec![world::casey()]),
    }
}

/// The one check of a move judging `required` of 0.2.0 at `index` over
/// `store`, bound and opened for the store the world's record names, as
/// read from a chain, with no name resolved: the claims that satisfied it.
fn judged_at(
    world: &World,
    store: &FakeStore,
    required: &Required,
    index: &Digest,
) -> SeamResult<Vec<Digest>> {
    let mut seams = world.fakes.seams();
    seams.store = Box::new(store.clone());
    let stores = timber_fakes::FakeStores::new(store.clone());
    stores.bind(&crate::world::store().profile, store.clone());
    seams.stores = Box::new(stores);
    let history = world.history();
    let at_head = timber_core::Landed::check(seams.landing.as_ref(), &world.main, &world.head)?;
    let component = world
        .declared
        .components
        .iter()
        .find(|c| c.name.as_str() == "lib")
        .cloned()
        .expect("lib is declared");
    let subject = timber_core::check::Subject::At(Moved {
        version: Version::new("0.2.0"),
        index: index.clone(),
    });
    timber_core::check::judge(
        &seams,
        &history,
        &timber_core::check::Asked {
            branch: &world.main,
            at_head: &at_head,
            component: &component,
            subject: &subject,
            counted: None,
            at: timber_fakes::NOW,
            acted: false,
        },
        (&stable(), required),
    )?
    .1
    .counted(&stable())
}

/// Whatever reports are attached, each by the deployer or by `desk`, of
/// `first` or of another installation, on the index judged or another,
/// and whichever of the deployer, which may claim a report, and `desk`,
/// which may claim tests alone, the policy lists for the report of
/// `first`: the requirement is satisfied only by a report of `first` on
/// the index judged by a signer listed that may claim one, and is
/// otherwise refused naming the installation and the signers listed; no
/// other report counts; and every report stays attached
/// (a-claim-counts-only-through-a-signer-the-policy-names,
/// an-after-channel-moves-only-to-what-every-environment-last-reported).
/// Each case reads a real history, so fewer cases run than proptest's
/// default.
#[test]
fn a_report_counts_only_of_the_installation_required_on_the_index_judged_by_a_listed_reporter() {
    let Two {
        world,
        first,
        second,
    } = two();
    world::tested_by(&world, &second, "desk");
    proptest!(Config::with_cases(32), |(
        attached in prop::collection::vec((any::<bool>(), any::<bool>(), any::<bool>()), 0..4),
        (deployer_listed, desk_listed) in (any::<bool>(), any::<bool>()),
    )| {
        let store = copy_of(&world.fakes.store);
        let (mut counting, mut others) = (Vec::new(), Vec::new());
        for (by_deployer, of_first, on_judged) in attached {
            let index = if on_judged { &second } else { &first };
            let signer = if by_deployer { DEPLOYER } else { "desk" };
            let installation = if of_first { "first" } else { "second" };
            let report = report_on(&store, &world.head, index, signer, installation);
            if by_deployer && of_first && on_judged && deployer_listed {
                counting.push(report);
            } else {
                others.push(report);
            }
        }
        let mut reporters = Vec::new();
        if deployer_listed {
            reporters.push(named(DEPLOYER, &[ClaimKind::Report]));
        }
        if desk_listed {
            reporters.push(named("desk", &[ClaimKind::Test]));
        }

        let answer = judged_at(&world, &store, &after_first(reporters.clone()), &second);

        if counting.is_empty() {
            prop_assert_eq!(
                refused(answer),
                Why::Wanting {
                    kind: ClaimKind::Report,
                    check: None,
                    installation: Some(InstallationName::new("first")),
                    signers: reporters.iter().map(|s| s.id.clone()).collect(),
                    suite: None,
                    soak_time: None,
                    ran: None,
                }
            );
        } else {
            let satisfied = answer.unwrap_or_else(|not| panic!("judged {not:?}"));
            prop_assert!(satisfied.iter().any(|d| counting.contains(d)), "{:?}", satisfied);
            prop_assert!(!satisfied.iter().any(|d| others.contains(d)), "{:?}", satisfied);
        }
        let mut held = claims_of(&store, &first, ClaimKind::Report);
        held.extend(claims_of(&store, &second, ClaimKind::Report));
        for report in counting.iter().chain(&others) {
            prop_assert!(held.contains(report), "{} is no longer attached", report);
        }
    });
}

// Requirement: A move brings a chain the store lacks before its first append

/// `stable`'s promotion to `to` from `from`, after `predecessor`, of
/// `asker`'s kind, signed by `signer` holding
/// `as`, as a gate before the drive's store made it.
fn attached_promotion(
    world: &World,
    signer: &FakeSigner,
    (as_, asker): (&str, Asker),
    to: (&str, &Digest),
    from: Option<(&str, &Digest)>,
    predecessor: Option<Digest>,
) -> Envelope {
    let moved = |(version, index): (&str, &Digest)| Moved {
        version: Version::new(version),
        index: index.clone(),
    };
    let promotion = Promotion {
        channel: stable().name,
        component: ComponentName::new("lib"),
        to: moved(to),
        from: from.map(moved),
        predecessor,
        asker,
        cause: None,
        executor: None,
        policy: Satisfied {
            revision: world.head.clone(),
            claims: vec![],
        },
        at: AT - 100,
    };
    signer
        .sign(&promotion.claim(world.start.clone()), &SignerId::new(as_))
        .unwrap()
}

#[test]
fn a_chain_from_before_the_drives_store_is_brought_before_a_moves_first_append() {
    let Two {
        world,
        first,
        second,
    } = two();
    let attached = attached_promotion(
        &world,
        &caseys_device(),
        (world::CASEY, Asker::Person),
        ("0.1.0", &first),
        None,
        None,
    );
    world.fakes.store.attach(&first, &attached).unwrap();
    world
        .fakes
        .store
        .name(&channel_name(&stable()), &first, None)
        .unwrap();
    assert!(matches!(
        world.fakes.drive_store.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
    let claim = claim_of(promoted(&world, &ask(to("0.2.0"))));
    let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
    assert_eq!(chain.len(), 2, "{chain:?}");
    assert_eq!(
        chain[0], attached,
        "the attached claim was not brought as signed"
    );
    assert_eq!(chain[1].digest(), claim);
    let head = Promotion::of(&Claim::from_envelope(&chain[1]).unwrap()).unwrap();
    assert_eq!(head.predecessor, Some(attached.digest()));
    assert_eq!(head.from.map(|m| m.index), Some(first));
    assert_eq!(head.to.index, second);
}

#[test]
fn an_attached_claim_no_signer_of_its_kind_made_refuses_the_promotion_naming_it_and_appends_nothing(
) {
    let Two { world, first, .. } = two();
    let laptop = FakeSigner::new();
    laptop.hold(&SignerId::new("laptop"));
    let attached = attached_promotion(
        &world,
        &laptop,
        ("laptop", Asker::Person),
        ("0.1.0", &first),
        None,
        None,
    );
    world.fakes.store.attach(&first, &attached).unwrap();
    world
        .fakes
        .store
        .name(&channel_name(&stable()), &first, None)
        .unwrap();
    match promoted(&world, &ask(to("0.2.0"))) {
        Err(SeamError::Refused(r)) => {
            let Why::NotApprover { channel, asker, .. } = &r.why else {
                panic!("refused for {:?}", r.why)
            };
            assert_eq!(*channel, stable());
            assert_eq!(*asker, SignerId::new("laptop"));
            assert!(
                r.said
                    .as_deref()
                    .is_some_and(|s| s.contains(attached.digest().as_str())),
                "{:?}",
                r.said
            );
        }
        other => panic!("the promotion answered {other:?}"),
    }
    assert!(
        !world
            .fakes
            .drive_store
            .calls()
            .iter()
            .any(|c| c.op == DriveStoreOp::Append),
        "the drive store was appended to"
    );
}

#[test]
fn an_attached_persons_move_a_key_signed_refuses_the_walk_as_no_members_and_appends_nothing() {
    let Two { world, first, .. } = two();
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![gate(), builder()],
            approvers: Approvers::NoneNamed(vec![
                world::casey(),
                NamedSigner {
                    verified_by: "ssh-ed25519 AAAA desk@laptop".into(),
                    ..named("desk", &[ClaimKind::Promotion])
                },
            ]),
        },
    );
    let desk = FakeSigner::new();
    desk.hold(&SignerId::new("desk"));
    let attached = attached_promotion(
        &world,
        &desk,
        ("desk", Asker::Person),
        ("0.1.0", &first),
        None,
        None,
    );
    world.fakes.store.attach(&first, &attached).unwrap();
    world
        .fakes
        .store
        .name(&channel_name(&stable()), &first, None)
        .unwrap();
    match asked(&world, &ask(to("0.2.0"))) {
        Err(SeamError::Refused(r)) => {
            assert_eq!(
                r.why,
                Why::NotAMember {
                    channel: stable(),
                    signer: SignerId::new("desk"),
                }
            );
            assert!(
                r.said
                    .as_deref()
                    .is_some_and(|s| s.contains(attached.digest().as_str())),
                "{:?}",
                r.said
            );
        }
        other => panic!("the ask answered {other:?}"),
    }
    assert_eq!(appended(&world), 0, "the drive store was appended to");
    assert!(matches!(
        world.fakes.drive_store.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
}

#[test]
fn a_fork_among_the_attached_claims_refuses_the_promotion_naming_both() {
    let Two {
        world,
        first,
        second,
    } = two();
    let root = attached_promotion(
        &world,
        &world.fakes.signer,
        (GATE, Asker::Person),
        ("0.1.0", &first),
        None,
        None,
    );
    world.fakes.store.attach(&first, &root).unwrap();
    let [a, b] = [AT - 50, AT - 40].map(|at| {
        let promotion = Promotion {
            at,
            ..Promotion::of(
                &Claim::from_envelope(&attached_promotion(
                    &world,
                    &world.fakes.signer,
                    (GATE, Asker::Person),
                    ("0.2.0", &second),
                    Some(("0.1.0", &first)),
                    Some(root.digest()),
                ))
                .unwrap(),
            )
            .unwrap()
        };
        world
            .fakes
            .signer
            .sign(&promotion.claim(world.start.clone()), &SignerId::new(GATE))
            .unwrap()
    });
    for claim in [&a, &b] {
        world.fakes.store.attach(&second, claim).unwrap();
    }
    world
        .fakes
        .store
        .name(&channel_name(&stable()), &second, None)
        .unwrap();
    match refused(promoted(&world, &ask(to("0.2.0")))) {
        Why::Fork { claims, .. } => {
            assert!(
                claims.contains(&a.digest()) && claims.contains(&b.digest()),
                "{claims:?}"
            );
        }
        why => panic!("refused for {why:?}"),
    }
    assert!(!world
        .fakes
        .drive_store
        .calls()
        .iter()
        .any(|c| c.op == DriveStoreOp::Append));
}

/// `stable`'s name in the store at `first`, which carries the gate's
/// promotion to 0.1.0 as attached before the drive's store, the drive store
/// holding none of `stable`: that promotion.
fn attached_at_first(world: &World, first: &Digest) -> Envelope {
    let attached = attached_promotion(
        world,
        &caseys_device(),
        (world::CASEY, Asker::Person),
        ("0.1.0", first),
        None,
        None,
    );
    world.fakes.store.attach(first, &attached).unwrap();
    world
        .fakes
        .store
        .name(&channel_name(&stable()), first, None)
        .unwrap();
    attached
}

fn appended(world: &World) -> usize {
    world
        .fakes
        .drive_store
        .calls()
        .iter()
        .filter(|c| c.op == DriveStoreOp::Append)
        .count()
}

#[test]
fn a_promotion_refused_or_absent_after_the_walk_brings_nothing_into_the_drive_store() {
    let Two { world, first, .. } = two();
    attached_at_first(&world, &first);

    let stale = PromoteAsk {
        from: Some(Version::new("0.3.0")),
        ..ask(to("0.2.0"))
    };
    assert!(
        matches!(refused(promoted(&world, &stale)), Why::ChannelAt { .. }),
        "a stale start was not refused naming where stable is"
    );
    assert!(
        matches!(
            promoted(&world, &ask(to("0.9.0"))),
            Err(SeamError::Absent(_))
        ),
        "a version never published was not answered absent"
    );
    assert_eq!(appended(&world), 0, "the drive store was appended to");
    assert!(matches!(
        world.fakes.drive_store.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
}

// Requirement: A walked move is held to the checks that its channel required

/// `stable`'s name in the store at 0.1.0, which the attached claims moved it
/// to, the first counting `counted`, then to 0.2.0 and then back, the two
/// counting nothing; the drive store holds none of them.
fn attached_back_at_first(
    world: &World,
    (first, second): (&Digest, &Digest),
    counted: &Digest,
) -> Vec<Envelope> {
    let chuck = (world::CHUCK, Asker::Person);
    let (one, two) = (("0.1.0", first), ("0.2.0", second));
    let mut claims: Vec<Envelope> = Vec::new();
    for (to, from) in [(one, None), (two, Some(one)), (one, Some(two))] {
        let last = claims.last().map(Envelope::digest);
        let mut claim = attached_promotion(world, &chucks_device(), chuck, to, from, last);
        if claims.is_empty() {
            let mut moved = Promotion::of(&Claim::from_envelope(&claim).unwrap()).unwrap();
            moved.policy.claims = vec![counted.clone()];
            claim = chucks_device()
                .sign(
                    &moved.claim(world.start.clone()),
                    &SignerId::new(world::CHUCK),
                )
                .unwrap();
        }
        world.fakes.store.attach(to.1, &claim).unwrap();
        claims.push(claim);
    }
    let name = channel_name(&stable());
    world.fakes.store.name(&name, first, None).unwrap();
    claims
}

/// A walked move whose version lacks a check, or failed it, refuses the move
/// that walked, and the refusal names the claim and the check.
#[test]
fn a_walked_move_whose_version_wants_a_check_refuses_the_move_and_brings_nothing() {
    for (failed, stands) in [
        (false, "check cli:test-tools missing (counted from forge)"),
        (true, "check cli:test-tools failed by forge"),
    ] {
        let Two { world, first, .. } = two();
        stable_requires_checks(&world, &[TOOLS]);
        world.checked(&world.head, TOOLS, Outcome::Pass, FORGE);
        if failed {
            world.checked(&world.start, TOOLS, Outcome::Fail, FORGE);
        }
        let attached = attached_at_first(&world, &first);
        let Err(SeamError::Refused(r)) = promoted(&world, &ask(to("0.2.0"))) else {
            panic!("a walked move that wants a check was counted")
        };
        let Why::ChecksWanting {
            version, checks, ..
        } = &r.why
        else {
            panic!("{:?}", r.why)
        };
        assert_eq!(version, &Version::new("0.1.0"));
        let each: Vec<String> = checks.iter().map(ToString::to_string).collect();
        assert_eq!(each, [stands]);
        let said = r.said.unwrap_or_default();
        assert!(said.contains(attached.digest().as_str()), "{said}");
        assert_eq!(appended(&world), 0, "the drive store was appended to");
    }
}

#[test]
fn a_walked_move_whose_version_passed_each_check_is_brought() {
    let Two { world, first, .. } = two();
    stable_requires_checks(&world, &[TOOLS]);
    for revision in [&world.start, &world.head] {
        world.checked(revision, TOOLS, Outcome::Pass, FORGE);
    }
    let attached = attached_at_first(&world, &first);
    let claim = claim_of(promoted(&world, &ask(to("0.2.0"))));
    let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
    let held: Vec<Digest> = chain.iter().map(Envelope::digest).collect();
    assert_eq!(held, [attached.digest(), claim]);
}

/// The walked move names the policy at the head, so a check that a later
/// policy requires asks nothing of it.
#[test]
fn a_walked_move_is_asked_no_check_that_the_policy_it_names_did_not_require() {
    let Two { world, first, .. } = two();
    stable_requires_checks(&world, &[]);
    let attached = attached_at_first(&world, &first);
    let later = world.next("feat: lib grows again");
    world.fakes.landing.land(&world.main, &later);
    let Required::Channel {
        promotes_from,
        promoted_by,
        approvers,
        ..
    } = stable_policy(None)
    else {
        unreachable!("stable's policy is a channel's")
    };
    let of = Audience::Channel(stable());
    let required = Required::Channel {
        claims: vec![required_check(TOOLS)],
        promotes_from,
        promoted_by,
        approvers,
    };
    world.fakes.policy.require_at(&later, of, required);
    world.checked(&world.head, TOOLS, Outcome::Pass, FORGE);
    claim_of(promoted(&world, &ask(to("0.2.0"))));
    let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
    assert_eq!(chain.first(), Some(&attached));
}

/// 0.1.0 passed by a result that the first move counted and failed since: the
/// move back to it is walked on its approval alone.
#[test]
fn a_walked_move_back_is_asked_no_check_again() {
    let Two {
        world,
        first,
        second,
    } = two();
    stable_requires_checks(&world, &[TOOLS]);
    let counted = world.checked(&world.start, TOOLS, Outcome::Pass, FORGE);
    world.checked(&world.head, TOOLS, Outcome::Pass, FORGE);
    world.checked(&world.start, TOOLS, Outcome::Fail, FORGE);
    let walked = attached_back_at_first(&world, (&first, &second), &counted);
    claim_of(promoted(&world, &ask(to("0.2.0"))));
    let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
    assert_eq!(chain[..walked.len()], walked[..]);
}

// Requirement: A move is told before it is appended

/// What `stable`'s refused promotion to 0.2.0 left: nothing appended,
/// attached or moved, and one refusal of the act `promote` recorded.
fn nothing_appended(world: &World, before: (usize, usize, usize), refusals: usize) {
    assert_eq!(writes_since(world, before), Vec::<String>::new());
    assert!(
        world.fakes.drive_store.chain(&stable()).is_err(),
        "stable's chain holds a refused move"
    );
    assert!(world.fakes.store.resolve(&channel_name(&stable())).is_err());
    let recorded = world.fakes.drive_store.refusals_recorded()[refusals..].to_vec();
    let [recorded] = <[_; 1]>::try_from(recorded).unwrap();
    assert_eq!(recorded.act, Act::Promote);
    assert_eq!(recorded.channel, Some(ChannelName::new("stable")));
}

/// The move `ask` asks, signed as `casey` on `device`, and recorded.
fn recorded_from(world: &World, ask: &PromoteAsk, device: &FakeSigner) -> SeamResult<Promoted> {
    let signed = world::signed_on(&asked(world, ask).unwrap(), device, world::CASEY);
    record_signed(
        &world.fakes.seams(),
        &world.history(),
        &RecordAsk {
            branch: Branch::new("main"),
            envelope: signed,
            at: AT,
        },
    )
}

/// A device holding `casey`.
fn caseys_device() -> FakeSigner {
    let device = FakeSigner::new();
    device.hold(&SignerId::new(world::CASEY));
    device
}

#[test]
fn a_move_signed_with_a_key_the_members_listing_does_not_name_appends_nothing() {
    let Two { world, .. } = two();
    let device = caseys_device();
    device.stray(&SignerId::new(world::CASEY));
    let (before, refusals) = (
        counts(&world),
        world.fakes.drive_store.refusals_recorded().len(),
    );
    assert_eq!(
        refused(recorded_from(&world, &ask(to("0.2.0")), &device)),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new(world::CASEY),
            approvers: vec![SignerId::new(world::CASEY)],
            waits: None,
        }
    );
    nothing_appended(&world, before, refusals);
}

#[test]
fn a_persons_move_signed_in_a_ci_jobs_run_appends_nothing() {
    let Two { world, .. } = two();
    let dev = Branch::new("dev");
    let device = caseys_device();
    device.in_run(&SignerId::new(world::CASEY), Some(&dev));
    let (before, refusals) = (
        counts(&world),
        world.fakes.drive_store.refusals_recorded().len(),
    );
    let Why::PersonInRun { signer, ran } =
        refused(recorded_from(&world, &ask(to("0.2.0")), &device))
    else {
        panic!("a person's move signed in a run was refused for another reason")
    };
    assert_eq!(
        (signer, ran.branch),
        (SignerId::new(world::CASEY), Some(dev))
    );
    nothing_appended(&world, before, refusals);
}

// Requirement: A move's appends stop at the first the drive store refuses;
// An append the drive store refuses is the answer, never retried

/// `lib` published once more, a feature after the head, as 0.3.0 by the
/// host's identity, its index carrying the gate's test and the
/// second signer's rebuild as the other two do, and the gate's identity
/// held again: its index.
fn third(world: &World) -> Digest {
    let later = world.next("feat: lib grows again");
    world.fakes.signer.hold(&SignerId::new(world::HOST));
    let third = index_of(
        &world
            .publish_one(&timber_core::Ask {
                revision: later,
                ..world.ask_for("lib")
            })
            .unwrap(),
        "0.3.0",
    );
    world::tested_by(world, &third, GATE);
    world::rebuilt_by(world, &third, REBUILD, true);
    world.fakes.signer.hold(&SignerId::new(GATE));
    third
}

/// Every envelope the fake drive store was given to append, in order.
fn appends_given(world: &World) -> Vec<Envelope> {
    world
        .fakes
        .drive_store
        .calls()
        .iter()
        .filter(|c| c.op == DriveStoreOp::Append)
        .map(|c| c.given["promotion"].as_str().unwrap().parse().unwrap())
        .collect()
}

/// Whether the store was asked to attach a claim or move a name since
/// `before` calls.
fn store_written(world: &World, before: usize) -> bool {
    world.fakes.store.calls()[before..]
        .iter()
        .any(|c| matches!(c.op, StoreOp::Attach | StoreOp::Name))
}

#[test]
fn a_walk_refused_part_way_answers_the_refusal_naming_the_walked_claim_and_the_head() {
    let Two {
        world,
        first,
        second,
    } = two();
    let third = third(&world);
    let to_first = attached_promotion(
        &world,
        &caseys_device(),
        (world::CASEY, Asker::Person),
        ("0.1.0", &first),
        None,
        None,
    );
    world.fakes.store.attach(&first, &to_first).unwrap();
    let to_second = attached_promotion(
        &world,
        &caseys_device(),
        (world::CASEY, Asker::Person),
        ("0.2.0", &second),
        Some(("0.1.0", &first)),
        Some(to_first.digest()),
    );
    world.fakes.store.attach(&second, &to_second).unwrap();
    world
        .fakes
        .store
        .name(&channel_name(&stable()), &second, None)
        .unwrap();
    assert!(matches!(
        world.fakes.drive_store.chain(&stable()),
        Err(SeamError::Absent(_))
    ));

    let signed = world::signed_move(&asked(&world, &ask(to("0.3.0"))).unwrap(), world::CASEY);
    let theirs = sealed(b"another host's promotion of stable");
    world.fakes.drive_store.interpose(&stable(), &theirs, 2);
    let before = world.fakes.store.calls().len();
    assert_eq!(
        refused(record(&world, &signed)),
        Why::NotHead {
            head: Some(theirs.digest()),
            promotion: to_second.digest(),
        }
    );
    assert_eq!(
        world.fakes.drive_store.chain(&stable()).unwrap().claims,
        [to_first.clone(), theirs],
        "stable's chain does not hold the claim to 0.1.0 and the other host's after it"
    );
    assert_eq!(
        appends_given(&world),
        [to_first, to_second],
        "the move appended other than its walk up to the refused claim"
    );
    assert!(!store_written(&world, before), "the store was written");
    assert_eq!(
        Claim::from_envelope(&signed)
            .and_then(|c| Promotion::of(&c))
            .map(|p| p.to.index),
        Some(third)
    );
}

#[test]
fn a_moves_own_append_refused_after_its_walk_answers_naming_it_and_the_walk_stands() {
    let Two { world, first, .. } = two();
    let to_first = attached_at_first(&world, &first);
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CASEY);
    let theirs = sealed(b"another host's promotion of stable");
    world.fakes.drive_store.interpose(&stable(), &theirs, 2);
    let before = world.fakes.store.calls().len();
    assert_eq!(
        refused(record(&world, &signed)),
        Why::NotHead {
            head: Some(theirs.digest()),
            promotion: signed.digest(),
        }
    );
    assert_eq!(
        world.fakes.drive_store.chain(&stable()).unwrap().claims,
        [to_first.clone(), theirs],
        "stable's chain does not still hold the walked claim"
    );
    assert_eq!(
        appends_given(&world),
        [to_first, signed],
        "the move's appends were other than its walk and its own, once"
    );
    assert!(!store_written(&world, before), "the store was written");
}

#[test]
fn a_recorded_move_refused_as_not_after_the_head_answers_naming_it_and_the_refusal_is_recorded() {
    let Two { world, .. } = two();
    let held = claim_of(promoted(&world, &ask(to("0.1.0"))));
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CASEY);
    let theirs = sealed(b"another host's promotion of stable");
    world.fakes.drive_store.interpose(&stable(), &theirs, 1);
    let (before, refusals) = (
        world.fakes.store.calls().len(),
        world.fakes.drive_store.refusals_recorded().len(),
    );
    assert_eq!(
        refused(record(&world, &signed)),
        Why::NotHead {
            head: Some(theirs.digest()),
            promotion: signed.digest(),
        }
    );
    assert_eq!(
        world
            .fakes
            .drive_store
            .chain(&stable())
            .unwrap()
            .claims
            .iter()
            .map(Envelope::digest)
            .collect::<Vec<_>>(),
        [held, theirs.digest()],
        "the refused move was held, or retried"
    );
    assert!(!store_written(&world, before), "the store was written");
    let recorded = &world.fakes.drive_store.refusals_recorded()[refusals..];
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0].act, Act::Promote);
    assert_eq!(recorded[0].source.seam, Seam::DriveStore);
    for named in [theirs.digest(), signed.digest()] {
        assert!(
            recorded[0].words.contains(named.as_str()),
            "the refusal recorded does not name {named}: {:?}",
            recorded[0].words
        );
    }
}

// Requirement: A person's move is asked and recorded through the counted
// approvers

/// `stable`'s counted approver `casey`, and the head adding `alice` with
/// no signed policy over it.
fn alice_waits(world: &World) {
    world.approvers_change(&stable(), &stable_policy(None));
}

/// That `answer` refused `alice`'s move naming `casey` as who may sign and
/// the head's revision as the change that waits.
fn refused_waiting(world: &World, answer: SeamResult<impl std::fmt::Debug>) {
    assert_eq!(
        refused(answer),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new(world::ALICE),
            approvers: vec![SignerId::new(world::CASEY)],
            waits: Some(world.head.clone()),
        }
    );
}

/// The ask of a move of `stable` while the change waits answers the move
/// for a member to sign, naming the change: the head, `alice` added and
/// `casey` as who may sign it.
#[test]
fn a_persons_move_asked_while_a_change_waits_names_it() {
    let Two { world, .. } = two();
    alice_waits(&world);
    let Ok(Asked::Move {
        waits: Some(waits), ..
    }) = asked(&world, &ask(to("0.2.0")))
    else {
        panic!("the ask named no change that waits")
    };
    assert_eq!(waits.revision, world.head);
    assert_eq!(waits.adds, [world::ALICE]);
    assert_eq!(waits.may_sign, [SignerId::new(world::CASEY)]);
    let json = serde_json::to_value(asked(&world, &ask(to("0.2.0"))).unwrap()).unwrap();
    assert_eq!(json["waits"]["revision"], world.head.as_str(), "{json}");
}

/// The move `alice`, an approver at the head alone, signed is refused at
/// its record naming her, `casey` and the change that waits, and nothing
/// is appended; once the drive store holds `casey`'s signed policy over the
/// head, the same move is recorded and names no change that waits.
#[test]
fn a_persons_move_by_an_approver_of_the_head_alone_counts_once_the_change_is_signed() {
    let Two { world, .. } = two();
    alice_waits(&world);
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::ALICE);
    let (before, refusals) = (
        counts(&world),
        world.fakes.drive_store.refusals_recorded().len(),
    );
    refused_waiting(&world, record(&world, &signed));
    nothing_appended(&world, before, refusals);

    world
        .fakes
        .drive_store
        .record(&timber_seams::Record::SignedPolicy(
            world.policy_signed(&world.head, world::CASEY),
        ))
        .unwrap();
    match record(&world, &signed) {
        Ok(Promoted::Moved { waits, to, .. }) => {
            assert_eq!(waits, None, "a change still waits");
            assert_eq!(to.version, Version::new("0.2.0"));
        }
        other => panic!("alice's move answered {other:?}"),
    }
    assert_eq!(
        world.fakes.drive_store.chain(&stable()).unwrap().claims,
        [signed],
        "stable's head is not the move alice signed"
    );
}

/// The drive store lacks `stable`'s chain, and the claim attached to the index
/// its name names is a person's move `alice` signed: the walk counts it
/// for nothing, naming her and the change that waits, and nothing is
/// appended.
#[test]
fn an_attached_move_by_an_approver_of_the_head_alone_counts_for_nothing() {
    let Two { world, first, .. } = two();
    alice_waits(&world);
    let device = FakeSigner::new();
    device.hold(&SignerId::new(world::ALICE));
    let attached = attached_promotion(
        &world,
        &device,
        (world::ALICE, Asker::Person),
        ("0.1.0", &first),
        None,
        None,
    );
    world.fakes.store.attach(&first, &attached).unwrap();
    world
        .fakes
        .store
        .name(&channel_name(&stable()), &first, None)
        .unwrap();
    let answer = asked(&world, &ask(to("0.2.0")));
    if let Err(SeamError::Refused(r)) = &answer {
        assert!(
            r.said
                .as_deref()
                .is_some_and(|s| s.contains(attached.digest().as_str())),
            "{:?}",
            r.said
        );
    }
    refused_waiting(&world, answer);
    assert_eq!(appended(&world), 0, "the drive store was appended to");
}

/// `stable` moved on the publish of `version` by the policy, the drive
/// store holding none of its chain and the store holding `casey`'s move of
/// it to 0.1.0, counted under the first policy, since the head's change of
/// the approvers waits; the first policy holds `aprovers` where
/// `misspelled`. The promotion, the answer's JSON and the keys left out.
fn moved_by_the_policy(
    version: &str,
    misspelled: bool,
) -> (Promoted, serde_json::Value, Vec<UnknownKey>) {
    let Two { world, first, .. } = two();
    alice_waits(&world);
    world.fakes.policy.auto(&stable(), false);
    let gate = SignerId::new(GATE);
    world.fakes.signer.in_run(&gate, Some(&world.main));
    let keys = if misspelled {
        world::misspelled(&world.fakes.policy, &world.start)
    } else {
        vec![]
    };
    let attached = attached_at_first(&world, &first);
    let answer = follow_publish(
        &world.fakes.seams(),
        &world.history(),
        &FollowPublish {
            branch: world.main.clone(),
            component: Some(ComponentName::new("lib")),
            version: Version::new(version),
            signer: gate,
            at: AT,
        },
    )
    .unwrap();
    let json = serde_json::to_value(&answer).unwrap();
    let [(channel, Ok(After::Promoted(promoted)))] = &answer.channels[..] else {
        panic!("the policy's move answered {answer:?}")
    };
    assert_eq!(*channel, stable());
    let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
    assert_eq!(chain[0], attached, "the attached move was not brought");
    (promoted.clone(), json, keys)
}

/// The policy's move that counts an attached person's move under an earlier
/// policy with `aprovers` names the key, where it moves the channel and
/// where the channel is there already.
#[test]
fn unknown_key_in_the_counted_policy_is_named_by_the_policys_move() {
    let (promoted, json, keys) = moved_by_the_policy("0.2.0", true);
    let Promoted::Moved { unknown_keys, .. } = &promoted else {
        panic!("stable was not moved: {promoted:?}")
    };
    assert_eq!(*unknown_keys, keys);
    let told = &json["channels"][0]["value"]["unknown_keys"];
    assert_eq!(*told, json!(keys), "{json}");

    let (promoted, json, keys) = moved_by_the_policy("0.1.0", true);
    let Promoted::There { unknown_keys, .. } = &promoted else {
        panic!("stable was not there already: {promoted:?}")
    };
    assert_eq!(*unknown_keys, keys);
    let told = &json["channels"][0]["value"]["unknown_keys"];
    assert_eq!(*told, json!(keys), "{json}");
}

/// A person's move asked to a version whose judging revision's policy holds
/// `aprovers`, and one asked to where the channel is: each answer names the
/// key once.
#[test]
fn unknown_key_at_the_judging_revision_is_named_by_a_persons_move() {
    let Two { world, .. } = two();
    let landing = &world.fakes.landing;
    landing.land_judged(&world.main, &world.head, &world.start);
    let keys = world::misspelled(&world.fakes.policy, &world.start);
    match asked(&world, &ask(to("0.2.0"))) {
        Ok(Asked::Move { unknown_keys, .. }) => assert_eq!(unknown_keys, keys),
        other => panic!("the ask answered {other:?}"),
    }
    match world.casey_moves(&ask(to("0.2.0"))) {
        Ok(Promoted::Moved { unknown_keys, .. }) => assert_eq!(unknown_keys, keys),
        other => panic!("the move answered {other:?}"),
    }
    match asked(&world, &ask(to("0.2.0"))) {
        Ok(Asked::There { unknown_keys, .. }) => assert_eq!(unknown_keys, keys),
        other => panic!("the ask answered {other:?}"),
    }
}

/// The same moves under an earlier policy with no such key: neither answer
/// holds the field.
#[test]
fn unknown_key_in_no_counted_policy_leaves_the_policys_move_without_the_field() {
    for (version, promoted) in [("0.2.0", "moved"), ("0.1.0", "there")] {
        let (_, json, _) = moved_by_the_policy(version, false);
        let value = &json["channels"][0]["value"];
        assert_eq!(value["promoted"], promoted, "{json}");
        assert_eq!(value.get("unknown_keys"), None, "{json}");
    }
}

// Requirement: A promotion finds its channel and its version's record first
// Requirement: A recorded store that no longer serves the version refuses it

/// The fakes as one binding whose bound store is `second`, a store of its
/// own holding nothing, the record's store opened as `stores` opens it.
fn bound_to_second(world: &World, second: &FakeStore) -> timber_seams::Seams {
    let mut seams = world.fakes.seams();
    seams.store = Box::new(second.clone());
    seams
}

/// Whether `store` was asked to read anything of a version since
/// `before`: its index or its claims, or a version's name resolved.
fn read_a_version(store: &FakeStore, before: usize) -> bool {
    store.calls()[before..].iter().any(|c| match c.op {
        StoreOp::Read | StoreOp::BytesOf | StoreOp::ClaimsOf => true,
        StoreOp::Resolve => c.given["name"]
            .as_str()
            .is_some_and(|name| name.contains("-v")),
        _ => false,
    })
}

/// The digests whose claims `store` was asked for since `before`.
fn claims_asked(store: &FakeStore, before: usize) -> Vec<Digest> {
    store.calls()[before..]
        .iter()
        .filter(|c| c.op == StoreOp::ClaimsOf)
        .map(|c| serde_json::from_value(c.given["digest"].clone()).unwrap())
        .collect()
}

#[test]
fn a_persons_move_to_a_version_recorded_in_first_reads_its_claims_in_first_alone() {
    let Two { world, first, .. } = two_recorded_as("first");
    let second = FakeStore::named("second");
    let seams = bound_to_second(&world, &second);
    let before = world.fakes.store.calls().len();
    let answer = world::person_moves(&seams, &world.history(), &ask(to("0.1.0")), world::CASEY);
    claim_of(answer);
    assert!(
        claims_asked(&world.fakes.store, before).contains(&first),
        "0.1.0's claims were not read in first"
    );
    assert!(
        !read_a_version(&second, 0),
        "second was asked of 0.1.0: {:?}",
        second.calls()
    );
}

#[test]
fn a_signed_move_judges_its_index_in_the_store_the_indexs_record_names() {
    let Two { world, second, .. } = two_recorded_as("first");
    let asked_move = asked(&world, &ask(to("0.2.0"))).unwrap();
    let signed = world::signed_move(&asked_move, world::CASEY);
    let bound = FakeStore::named("second");
    let before = world.fakes.store.calls().len();
    claim_of(record_signed(
        &bound_to_second(&world, &bound),
        &world.history(),
        &RecordAsk {
            branch: Branch::new("main"),
            envelope: signed,
            at: AT,
        },
    ));
    assert!(
        claims_asked(&world.fakes.store, before).contains(&second),
        "the signed move's index was not judged in first"
    );
    assert!(!read_a_version(&bound, 0), "{:?}", bound.calls());
}

#[test]
fn a_move_whose_recorded_store_serves_no_index_is_refused_naming_both_and_recorded() {
    let Two { world, second, .. } = two_recorded_as("first");
    let emptied = FakeStore::named("first");
    let mut seams = world.fakes.seams();
    let stores = timber_fakes::FakeStores::new(world.fakes.store.clone());
    stores.bind("first", emptied.clone());
    seams.stores = Box::new(stores);
    let (before, refusals) = (
        counts(&world),
        world.fakes.drive_store.refusals_recorded().len(),
    );
    let answer = world::person_moves(&seams, &world.history(), &ask(to("0.2.0")), world::CASEY);
    let words = answer.as_ref().map(drop).unwrap_err().to_string();
    assert_eq!(
        refused(answer),
        Why::Unserved {
            store: "first".into(),
            index: second.clone(),
        }
    );
    assert!(words.contains("first"), "{words}");
    assert!(words.contains(&second.to_string()), "{words}");
    nothing_appended(&world, before, refusals);
}

// Requirement: A later claim is attached only in its version's store
// Requirement: A channel's name is moved in the store of its version
// Requirement: The channel's name in the store is moved after the append

/// The promotion claims `store` holds beside `index`.
fn promotions_on(store: &FakeStore, index: &Digest) -> Vec<Digest> {
    match store.claims_of(index) {
        Ok(_) => claims_of(store, index, ClaimKind::Promotion),
        Err(_) => vec![],
    }
}

#[test]
fn a_promotions_claim_is_attached_in_its_versions_store_and_no_other() {
    let Two { world, first, .. } = two_recorded_as("first");
    let second = FakeStore::named("second");
    let seams = bound_to_second(&world, &second);
    let answer = world::person_moves(&seams, &world.history(), &ask(to("0.1.0")), world::CASEY);
    let (claim, mirrored) = moved(answer);
    let mirrored = mirrored.unwrap_or_else(|not| panic!("the mirror answered {not}"));
    assert_eq!(mirrored.attached, vec![claim.clone()]);
    assert_eq!(promotions_on(&world.fakes.store, &first), vec![claim]);
    assert!(
        second.contents().attached.is_empty(),
        "second holds a claim: {:?}",
        second.contents().attached
    );
    assert!(second.contents().names.is_empty());
}

#[test]
fn a_channel_moved_across_two_stores_is_named_in_each_versions_own() {
    let Two {
        world,
        first,
        second,
    } = two_recorded_in("first", "second");
    let other = copy_of(&world.fakes.store);
    world.fakes.stores.bind("second", other.clone());
    let bound = FakeStore::named("bound");
    let seams = bound_to_second(&world, &bound);
    let history = world.history();
    let one = claim_of(world::person_moves(
        &seams,
        &history,
        &ask(to("0.1.0")),
        world::CASEY,
    ));
    let (two, mirrored) = moved(world::person_moves(
        &seams,
        &history,
        &ask(to("0.2.0")),
        world::CASEY,
    ));
    let mirrored = mirrored.unwrap_or_else(|not| panic!("the mirror answered {not}"));
    assert_eq!(mirrored.attached, vec![two.clone()]);
    let name = channel_name(&stable());
    assert_eq!(other.resolve(&name), Ok(second.clone()));
    assert_eq!(world.fakes.store.resolve(&name), Ok(first.clone()));
    assert_eq!(promotions_on(&world.fakes.store, &first), vec![one]);
    assert_eq!(promotions_on(&other, &second), vec![two]);
    assert!(promotions_on(&world.fakes.store, &second).is_empty());
    assert!(bound.contents().names.is_empty());
    assert!(bound.contents().attached.is_empty());
}

#[test]
fn a_recorded_store_that_takes_no_write_leaves_the_promotion_in_the_chain_with_its_refusal() {
    let Two { world, first, .. } = two_recorded_as("first");
    for op in [StoreOp::Attach, StoreOp::Name] {
        world.fakes.store.fault(
            op,
            timber_fakes::Fault::Refused("the store is read-only".into()),
            timber_fakes::Times::UntilHealed,
        );
    }
    let second = FakeStore::named("second");
    let seams = bound_to_second(&world, &second);
    let answer = world::person_moves(&seams, &world.history(), &ask(to("0.1.0")), world::CASEY);
    let (claim, mirrored) = moved(answer);
    match mirrored {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.said.as_deref(), Some("the store is read-only"), "{r:?}");
        }
        other => panic!("the mirror answered {other:?}"),
    }
    let chain = world.fakes.drive_store.chain(&stable()).unwrap();
    assert_eq!(
        chain
            .claims
            .iter()
            .map(Envelope::digest)
            .collect::<Vec<_>>(),
        vec![claim]
    );
    assert!(second.contents().attached.is_empty());
    world.fakes.store.heal(StoreOp::Attach);
    assert!(promotions_on(&world.fakes.store, &first).is_empty());
}

// Requirement: An earlier move's refused claim holds back no other store

/// The store of an earlier move's version, a registry that the account left,
/// takes no write: the later version's own store follows the move all the
/// same, and the answer names the refusal.
#[test]
fn a_store_left_that_takes_no_write_holds_back_no_other_store() {
    let Two {
        world,
        first,
        second,
    } = two_recorded_in("first", "second");
    let other = copy_of(&world.fakes.store);
    world.fakes.stores.bind("second", other.clone());
    for op in [StoreOp::Attach, StoreOp::Name] {
        world.fakes.store.fault(
            op,
            timber_fakes::Fault::Refused("the account names another registry".into()),
            timber_fakes::Times::UntilHealed,
        );
    }
    let bound = FakeStore::named("bound");
    let seams = bound_to_second(&world, &bound);
    let moves = |version: &str| {
        let ask = ask(to(version));
        moved(world::person_moves(
            &seams,
            &world.history(),
            &ask,
            world::CASEY,
        ))
    };
    moves("0.1.0").1.unwrap_err();
    let (claim, mirrored) = moves("0.2.0");
    let mirrored = mirrored.unwrap();
    assert_eq!(mirrored.attached, vec![claim.clone()]);
    match &mirrored.refused {
        Some(SeamError::Refused(r)) => {
            let said = r.said.as_deref();
            assert_eq!(said, Some("the account names another registry"), "{r:?}");
        }
        other => panic!("the store left answered {other:?}"),
    }
    assert_eq!(other.resolve(&channel_name(&stable())), Ok(second.clone()));
    assert_eq!(promotions_on(&other, &second), vec![claim]);
    assert!(promotions_on(&world.fakes.store, &first).is_empty());
    assert!(bound.contents().attached.is_empty());
}

#[test]
fn an_accounts_drive_with_no_chain_and_an_unbound_store_walks_nothing() {
    let Two { world, first, .. } = two_recorded_as("first");
    let unbound = FakeStore::named("unbound");
    let seams = bound_to_second(&world, &unbound);
    let answer = world::person_moves(&seams, &world.history(), &ask(to("0.1.0")), world::CASEY);
    let (claim, mirrored) = moved(answer);
    assert!(mirrored.is_ok(), "{mirrored:?}");
    let chain = world.fakes.drive_store.chain(&stable()).unwrap();
    assert_eq!(
        chain
            .claims
            .iter()
            .map(Envelope::digest)
            .collect::<Vec<_>>(),
        vec![claim.clone()]
    );
    assert!(
        unbound.calls().iter().all(|c| c.op == StoreOp::Resolve),
        "the unbound store was asked other than the channel's name: {:?}",
        unbound.calls()
    );
    assert_eq!(promotions_on(&world.fakes.store, &first), vec![claim]);
}

// Requirement: Promote names each check that a version lacks; a move
// names the results it counted

/// `stable` requiring each of `checks` from `forge`, and nothing else.
fn stable_requires_checks(world: &World, checks: &[&str]) {
    let Required::Channel {
        promotes_from,
        promoted_by,
        approvers,
        ..
    } = stable_policy(None)
    else {
        unreachable!("stable's policy is a channel's")
    };
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: checks.iter().map(|c| required_check(c)).collect(),
            promotes_from,
            promoted_by,
            approvers,
        },
    );
}

/// That `answer` is refused naming [`TOOLS`] missing and [`E2E`] failed by
/// `forge` of 0.2.0, with the command that asks for what is missing, and
/// is the one refused promotion recorded, nothing appended.
fn refused_for_both(world: &World, answer: SeamResult<impl std::fmt::Debug>) {
    let words = answer.as_ref().unwrap_err().to_string();
    let why = refused(answer);
    let Why::ChecksWanting {
        channel,
        version,
        revision,
        checks,
    } = &why
    else {
        panic!("{why:?}")
    };
    assert_eq!(
        (channel, version, revision),
        (&stable(), &Version::new("0.2.0"), &world.head)
    );
    let each: Vec<String> = checks.iter().map(ToString::to_string).collect();
    assert_eq!(
        each,
        [
            "check cli:test-tools missing (counted from forge)",
            "check cli:test-e2e failed by forge"
        ]
    );
    assert!(
        words.contains("timber qualify 0.2.0 --for stable --component lib"),
        "{words}"
    );
    let refusals = world.fakes.drive_store.refusals_recorded();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert_eq!(refusals[0].act, Act::Promote);
    assert_eq!(refusals[0].channel, Some(stable().name));
    assert_eq!(refusals[0].version, Some(Version::new("0.2.0")));
    assert_eq!(refusals[0].words, words);
    assert_eq!(appended(world), 0, "stable moved");
}

#[test]
fn a_move_wanting_checks_is_refused_at_the_ask_naming_each() {
    let Two { world, .. } = two();
    stable_requires_checks(&world, &[TOOLS, E2E]);
    world.checked(&world.head, E2E, Outcome::Fail, FORGE);
    let answer = asked(&world, &ask(to("0.2.0")));
    refused_for_both(&world, answer);
}

/// A move signed before the policy required the checks is judged again
/// once it is recorded, and refused naming each.
#[test]
fn a_move_wanting_checks_is_refused_as_signed_naming_each() {
    let Two { world, .. } = two();
    stable_requires_checks(&world, &[]);
    let move_asked = asked(&world, &ask(to("0.2.0"))).unwrap();
    let envelope = world::signed_move(&move_asked, world::CASEY);
    stable_requires_checks(&world, &[TOOLS, E2E]);
    world.checked(&world.head, E2E, Outcome::Fail, FORGE);
    let answer = record(&world, &envelope);
    refused_for_both(&world, answer);
}

/// A version that meets both moves the channel, its promotion naming each
/// signed result in the policy's order, whichever was recorded first.
#[test]
fn a_move_wanting_checks_that_all_passed_names_each_result_in_the_policys_order() {
    let Two { world, .. } = two();
    stable_requires_checks(&world, &[TOOLS, E2E]);
    let e2e = world.checked(&world.head, E2E, Outcome::Pass, FORGE);
    let tools = world.checked(&world.head, TOOLS, Outcome::Pass, FORGE);
    match promoted(&world, &ask(to("0.2.0"))) {
        Ok(Promoted::Moved { policy, .. }) => assert_eq!(policy.claims, [tools, e2e]),
        other => panic!("{other:?}"),
    }
    assert_eq!(appended(&world), 1);
}

// Requirement: A refusal names each pass of a missing check that did not
// count

/// The refusal of `stable`'s move to 0.2.0, the real host key half bound:
/// the checks it names, and the words beside them.
fn refused_wanting_tools(world: &World) -> (Vec<String>, Option<String>) {
    stable_requires_checks(world, &[TOOLS]);
    let seams = computer::seams(&world.fakes);
    match promote(&seams, &world.history(), &ask(to("0.2.0"))) {
        Err(SeamError::Refused(r)) => match r.why {
            Why::ChecksWanting { checks, .. } => {
                (checks.iter().map(ToString::to_string).collect(), r.said)
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

const TOOLS_MISSING: &str = "check cli:test-tools missing (counted from forge)";

#[test]
fn uncounted_pass_by_a_key_not_listed_is_named_with_its_lines() {
    let Two { world, .. } = two();
    let studio = Computer::new();
    let pass = studio.pass(RESULT_NAMESPACE, &world.head, TOOLS, "aarch64-darwin");
    world.fakes.landing.check(&world.head, pass);
    let (checks, said) = refused_wanting_tools(&world);
    assert_eq!(checks, [TOOLS_MISSING]);
    let expected = format!(
        "a result recorded under the name studio does not count: the policy at {} lists no key \
         that made it. It was made with {}: compare it on that computer first. \
         To name it, write under [signers.studio]: ssh = \"{}\", kinds = [\"verdict\"], \
         checks = [\"{TOOLS}\"]; and under [channels.lib.stable]: \
         {{ kind = \"check\", check = \"{TOOLS}\", signers = [\"{FORGE}\", \"studio\"] }}. \
         It counts for the landings after the one that writes it",
        world.head,
        studio.fingerprint(),
        studio.ssh()
    );
    assert_eq!(said, Some(expected));
}

#[test]
fn uncounted_pass_of_none_leaves_the_words_as_they_were() {
    let Two { world, .. } = two();
    let (checks, said) = refused_wanting_tools(&world);
    assert_eq!(checks, [TOOLS_MISSING]);
    assert_eq!(said, None);
}

/// The predicate type and the moment of each promotion of `stable`'s chain,
/// oldest first.
fn types_and_moments_of_the_chain(world: &World) -> Vec<(String, String)> {
    let chain = world.fakes.drive_store.chain(&stable()).unwrap();
    chain
        .claims
        .iter()
        .map(|envelope| {
            let statement: serde_json::Value = serde_json::from_slice(&envelope.payload).unwrap();
            let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
            let moment = text(&statement["predicate"]["at"]);
            (text(&statement["predicateType"]), moment)
        })
        .collect()
}

/// `stable` moved by a person, by the policy on a publish, and back: every move
/// is signed under timber's own type with its moment as text, the chain reads
/// whole, and each move is after the one before it.
#[test]
fn names_lasting_moves_follow_and_go_back_under_timbers_own_type() {
    let Two {
        world,
        first,
        second,
    } = two();
    world.fakes.policy.auto(&stable(), false);
    let gate = SignerId::new(GATE);
    world.fakes.signer.in_run(&gate, Some(&world.main));

    claim_of(promoted(&world, &ask(to("0.1.0"))));
    let followed = follow_publish(
        &world.fakes.seams(),
        &world.history(),
        &FollowPublish {
            branch: world.main.clone(),
            component: Some(ComponentName::new("lib")),
            version: Version::new("0.2.0"),
            signer: gate,
            at: AT + 1,
        },
    )
    .unwrap();
    assert!(
        matches!(
            &followed.channels[..],
            [(_, Ok(After::Promoted(Promoted::Moved { .. })))]
        ),
        "{followed:?}"
    );
    let undo = PromoteAsk {
        at: AT + 2,
        ..ask(To::Back)
    };
    claim_of(promoted(&world, &undo));

    let signed = [AT, AT + 1, AT + 2].map(|at| {
        let named = "https://timber.dev/claim/promotion/v1".to_string();
        (named, timber_seams::utc(at))
    });
    assert_eq!(types_and_moments_of_the_chain(&world), signed);
    let Channel::At { head, chain, .. } = channel(&world.fakes.drive_store, &stable()).unwrap()
    else {
        panic!("a channel moved is empty")
    };
    assert_eq!(head.to.index, first);
    let moves: Vec<(&Digest, u64)> = chain.iter().map(|(_, p)| (&p.to.index, p.at)).collect();
    assert_eq!(moves, [(&first, AT), (&second, AT + 1), (&first, AT + 2)]);
    for pair in chain.windows(2) {
        assert_eq!(pair[1].1.predecessor.as_ref(), Some(&pair[0].0));
    }
}

// Requirement: A person's move is recorded where its key stands; The store
// follows a person's move once it counts for good; A signed move given
// again is answered, not refused; A move that counts for nothing is signed
// again

/// `casey`'s move of `stable` to `version`, signed and not recorded, which
/// stands as `standing` whenever a ledger is asked.
fn signed_standing(world: &World, version: &str, standing: Standing) -> Envelope {
    let envelope = world::signed_move(&asked(world, &ask(to(version))).unwrap(), world::CASEY);
    world.fakes.keys.stands(&envelope.digest(), standing);
    envelope
}

/// The digests of `stable`'s chain, in order.
fn chain_of(world: &World) -> Vec<Digest> {
    let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
    chain.iter().map(Envelope::digest).collect()
}

/// Where `stable`'s name is in the store.
fn stable_at(world: &World) -> SeamResult<Digest> {
    world.fakes.store.resolve(&channel_name(&stable()))
}

/// A move whose key stands is recorded and waits: it is the chain's head,
/// its claim is attached nowhere, `stable`'s name is not moved, and the
/// answer says why. Once a head that holds it entered the ledger, the ask
/// of the same version brings the store to it, nothing signed or appended.
#[test]
fn a_move_that_waits_is_recorded_and_the_store_follows_it_once_for_good() {
    let Two { world, second, .. } = two();
    let envelope = signed_standing(&world, "0.2.0", Standing::Waits);
    let act = envelope.digest();
    let Ok(Promoted::Moved { store, stands, .. }) = record(&world, &envelope) else {
        panic!("the move was not recorded")
    };
    assert_eq!(chain_of(&world), std::slice::from_ref(&act));
    assert_eq!(stands.map(|s| s.standing), Some(Standing::Waits));
    let store = store.unwrap();
    assert_eq!((&store.attached, &store.name), (&vec![], &None));
    assert_eq!(store.held_back.len(), 1);
    assert_eq!(store.held_back[0].claim, act);
    assert!(
        matches!(&store.held_back[0].why, SeamError::Refused(r)
            if matches!(r.why, Why::ActWaits { .. })),
        "{store:?}"
    );
    assert!(matches!(stable_at(&world), Err(SeamError::Absent(_))));
    assert_eq!(
        claims_of(&world.fakes.store, &second, ClaimKind::Promotion),
        vec![]
    );

    world
        .fakes
        .keys
        .stands(&act, Standing::ForGood { entry: 31 });
    let before = counts(&world);
    let Ok(Asked::There { store, stands, .. }) = asked(&world, &ask(to("0.2.0"))) else {
        panic!("the ask of the version stable is at answered a move to sign")
    };
    assert_eq!(
        stands.map(|s| s.standing),
        Some(Standing::ForGood { entry: 31 })
    );
    assert_eq!(
        store,
        Ok(Mirrored {
            attached: vec![act.clone()],
            name: Some(Followed::Moved { to: second.clone() }),
            held_back: vec![],
            refused: None,
        })
    );
    assert_eq!(
        writes_since(&world, before),
        ["store Attach", "store Name"],
        "more than the store was written"
    );
    assert_eq!(stable_at(&world), Ok(second));
    assert_eq!(chain_of(&world), [act]);
}

/// A move whose key was revoked at entry 35, and one whose key the ledger
/// never held: refused naming the fingerprint and why, the chain unchanged.
#[test]
fn a_move_of_a_revoked_key_or_one_never_held_appends_nothing() {
    let signer = SignerId::new(world::CASEY);
    let key = timber_core::domain::fingerprint(&timber_fakes::person(world::MEMBER).key);
    for (standing, expected) in [
        (
            Standing::Revoked { entry: 35 },
            Why::KeyRevoked {
                signer: signer.clone(),
                key: key.clone(),
                entry: 35,
            },
        ),
        (
            Standing::NeverHeld,
            Why::KeyNeverHeld {
                signer: signer.clone(),
                key: key.clone(),
            },
        ),
    ] {
        let Two { world, .. } = two();
        let envelope = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CASEY);
        // An act not yet recorded has no place, so its key answers for it.
        let member = timber_fakes::person(world::MEMBER);
        let domain = world::acme().domain;
        match standing {
            Standing::Revoked { entry } => world.fakes.keys.revokes(&domain, &member.key, entry),
            _ => {
                let mut another = member.clone();
                another.principal = Digest::of(b"another principal");
                world.fakes.keys.holds(&domain, &another, 12);
            }
        }
        let (before, refusals) = (
            counts(&world),
            world.fakes.drive_store.refusals_recorded().len(),
        );
        assert_eq!(refused(record(&world, &envelope)), expected);
        nothing_appended(&world, before, refusals);
    }
}

/// The signed move given again while it is the chain's head: nothing is
/// appended, how it stands is named, and the store follows it once it
/// counts for good; and one further back is refused as a move whose
/// predecessor is no longer the head.
#[test]
fn a_signed_move_given_again_is_answered_and_one_further_back_is_refused() {
    let Two { world, second, .. } = two();
    let envelope = signed_standing(&world, "0.2.0", Standing::Waits);
    let act = envelope.digest();
    record(&world, &envelope).unwrap();
    for (standing, name) in [
        (Standing::Waits, None),
        (
            Standing::ForGood { entry: 31 },
            Some(Followed::Moved { to: second.clone() }),
        ),
    ] {
        world.fakes.keys.stands(&act, standing);
        let Ok(Promoted::There {
            at, store, stands, ..
        }) = record(&world, &envelope)
        else {
            panic!("the move given again was not answered as recorded")
        };
        assert_eq!(at.index, second);
        assert_eq!(stands.map(|s| s.standing), Some(standing));
        assert_eq!(store.unwrap().name, name);
        assert_eq!(chain_of(&world), std::slice::from_ref(&act));
    }
    assert_eq!(stable_at(&world), Ok(second));

    let next = claim_of(promoted(&world, &ask(to("0.1.0"))));
    assert!(matches!(
        refused(record(&world, &envelope)),
        Why::NotHead { .. }
    ));
    assert_eq!(chain_of(&world), [act, next]);
}

/// `stable` at 0.1.0 by a move that counts, and its head `casey`'s move to
/// 0.2.0, which stands as `standing`.
fn head_standing(world: &World, standing: Standing) -> (Digest, Digest) {
    let first = claim_of(promoted(world, &ask(to("0.1.0"))));
    let envelope = signed_standing(world, "0.2.0", Standing::Waits);
    record(world, &envelope).unwrap();
    world.fakes.keys.stands(&envelope.digest(), standing);
    (first, envelope.digest())
}

/// The head a move whose key was revoked before any head held it: the ask of
/// its own version answers a move to sign after it, `stable`'s name staying
/// at the version before; and once that move, signed by another approver,
/// counts for good, the name moves, the revoked one attached nowhere and the
/// chain holding all three.
#[test]
fn a_head_that_counts_for_nothing_is_signed_again_to_its_own_version() {
    let Two {
        world,
        first,
        second,
    } = two();
    let dana = NamedSigner {
        id: SignerId::new("dana"),
        ..world::casey()
    };
    let danas = timber_fakes::person(Digest::of(b"dana's first registration").as_str());
    world.fakes.member(&dana.id, &danas, &world::acme());
    world.fakes.policy.require(
        Audience::Channel(stable()),
        world::naming(&stable_policy(None), vec![world::casey(), dana.clone()]),
    );
    let (before, revoked) = head_standing(&world, Standing::Revoked { entry: 28 });
    let move_ = asked(&world, &ask(to("0.2.0")));
    let promotion = the_move(&move_);
    assert_eq!(promotion.predecessor, Some(revoked.clone()));
    assert_eq!(promotion.to.index, second);
    assert_eq!(stable_at(&world), Ok(first));

    let danas_move = world::signed_move(&move_.unwrap(), "dana");
    let (act, store) = moved(record(&world, &danas_move));
    assert_eq!(
        store,
        Ok(Mirrored {
            attached: vec![act.clone()],
            name: Some(Followed::Moved { to: second.clone() }),
            held_back: vec![],
            refused: None,
        })
    );
    assert_eq!(stable_at(&world), Ok(second.clone()));
    assert_eq!(chain_of(&world), [before, revoked, act.clone()]);
    assert_eq!(
        claims_of(&world.fakes.store, &second, ClaimKind::Promotion),
        [act]
    );
}

/// A person's move that waits below a later head: the name moves to that
/// head's version, the claim that waits is held back and said, and attached
/// by the ask after it counts for good. So also where the later head is the
/// policy's move, on a host that reads no ledger.
#[test]
fn a_move_that_waits_below_a_later_head_is_attached_only_once_for_good() {
    let Two {
        world,
        first,
        second,
    } = two();
    let (_, waits) = head_standing(&world, Standing::Waits);
    let run = FakeSigner::new();
    let host = SignerId::new(world::HOST);
    run.hold(&host);
    run.in_run(&host, Some(&world.main));
    let head = attached_promotion(
        &world,
        &run,
        (world::HOST, Asker::Ci),
        ("0.1.0", &first),
        Some(("0.2.0", &second)),
        Some(waits.clone()),
    );
    let mut made = Promotion::of(&Claim::from_envelope(&head).unwrap()).unwrap();
    made.cause = Some(Cause::Publish {
        revision: world.start.clone(),
        index: first.clone(),
    });
    let head = run.sign(&made.claim(world.start.clone()), &host).unwrap();
    world
        .fakes
        .drive_store
        .append(&stable(), &head, Some(&waits))
        .unwrap();
    let mirrored = |world: &World| {
        let history = world.history();
        let seams = world.fakes.seams();
        let at_head = history.head(&world.main).unwrap();
        let at_head =
            timber_core::Landed::check(seams.landing.as_ref(), &world.main, &at_head).unwrap();
        let listed = crate::check::declared("stable", timber_seams::PromotionPolicy::Auto, None);
        timber_core::promotion::mirror(&seams, &history, &at_head, &listed, &stable_policy(None))
            .unwrap()
    };
    world.fakes.keys.fault(
        timber_fakes::KeysOp::Standing,
        timber_fakes::Fault::Unreadable("this host holds no ledger".into()),
        timber_fakes::Times::Once,
    );
    for unread in [true, false] {
        let store = mirrored(&world);
        assert!(store.name.is_some(), "the policy's move moved no name");
        assert_eq!(store.held_back.len(), 1, "{store:?}");
        assert_eq!(store.held_back[0].claim, waits);
        assert_eq!(
            matches!(store.held_back[0].why, SeamError::Unreadable(_)),
            unread
        );
        assert_eq!(stable_at(&world), Ok(first.clone()));
    }
    world
        .fakes
        .keys
        .stands(&waits, Standing::ForGood { entry: 31 });
    let store = mirrored(&world);
    assert_eq!((store.attached, store.held_back), (vec![waits], vec![]));
    assert_eq!(stable_at(&world), Ok(first));
}

/// The statement of a person's move states no executor: the person that
/// signs it made it, and no executor did.
#[test]
fn a_persons_move_states_no_executor() {
    let Two { world, .. } = two();
    let answer = asked(&world, &ask(to("0.2.0")));
    assert_eq!(the_move(&answer).executor, None);
    let Ok(Asked::Move { statement, .. }) = &answer else {
        panic!("stable asked answered {answer:?}")
    };
    let words = String::from_utf8(statement.payload.as_bytes().to_vec()).unwrap();
    assert!(!words.contains("executor"), "{words}");
}

// Requirement: The policy's move is signed by a key that still stands
// (move-checks); A move the policy has made already appends nothing
// (policy-moves)

/// `gate` a computer, or a key service's key, that the policy lists by its
/// key, which `acme`'s domain, pinned, holds for a machine from its entry
/// 12: an SSH key, which its signature gives, or a key whose public half its
/// listing gives. `stable` follows each publish.
fn gate_by_its_key(world: &World, ssh: bool) -> Member {
    let id = SignerId::new(GATE);
    let machine = timber_fakes::person(Digest::of(b"the machine gate").as_str());
    world.fakes.signer.by_key(&id);
    let held = if ssh {
        world.fakes.signer.lists(&id, machine.key.as_str());
        machine
    } else {
        Member {
            key: KeyLine::new(format!("the key of {GATE}")),
            ..machine
        }
    };
    let domain = world::acme().domain;
    world.fakes.policy.pins("acme", domain.clone());
    let kind = PrincipalKind::Machine;
    world.fakes.keys.holds_as(&domain, &held, kind, 12);
    world.fakes.policy.auto(&stable(), false);
    held
}

/// `stable`'s answer of the policy's move to 0.2.0 that `signer` makes.
fn follows_the_second(world: &World, signer: &str) -> SeamResult<After> {
    let signer = SignerId::new(signer);
    world.fakes.signer.hold(&signer);
    let answer = follow_publish(
        &world.fakes.seams(),
        &world.history(),
        &FollowPublish {
            branch: world.main.clone(),
            component: Some(ComponentName::new("lib")),
            version: Version::new("0.2.0"),
            signer,
            at: AT,
        },
    )
    .unwrap();
    let [(channel, answer)] = <[_; 1]>::try_from(answer.channels).unwrap();
    assert_eq!(channel, stable());
    answer
}

fn moved_anew(answer: &SeamResult<After>) {
    assert!(
        matches!(answer, Ok(After::Promoted(Promoted::Moved { .. }))),
        "stable was not moved: {answer:?}"
    );
}

/// Refused as a move by `gate`'s key, revoked at the entry 28.
fn revoked_at_28<T: std::fmt::Debug>(answer: SeamResult<T>) {
    match refused(answer) {
        Why::KeyRevoked { signer, entry, .. } => {
            assert_eq!((signer, entry), (SignerId::new(GATE), 28));
        }
        other => panic!("refused for {other:?}"),
    }
}

#[test]
fn a_key_that_a_pinned_domain_holds_as_revoked_signs_no_new_move() {
    for ssh in [true, false] {
        let Two { world, .. } = two();
        let held = gate_by_its_key(&world, ssh);
        world
            .fakes
            .keys
            .revokes(&world::acme().domain, &held.key, 28);
        revoked_at_28(follows_the_second(&world, GATE));
        assert_eq!(appended(&world), 0, "the drive store was appended to");

        let Two { world, .. } = two();
        gate_by_its_key(&world, ssh);
        moved_anew(&follows_the_second(&world, GATE));
    }
}

#[test]
fn a_signer_whose_listing_has_ended_signs_no_new_move() {
    for ssh in [true, false] {
        let Two { world, .. } = two();
        gate_by_its_key(&world, ssh);
        world.fakes.signer.expire(&SignerId::new(GATE));
        match follows_the_second(&world, GATE) {
            Err(SeamError::Refused(r)) => {
                let said = r.said.unwrap_or_default();
                assert!(
                    said.contains("the listing [signers.gate] has ended"),
                    "{said}"
                );
            }
            other => panic!("the move answered {other:?}"),
        }
        assert_eq!(appended(&world), 0, "the drive store was appended to");
    }
}

/// The policy alone says who signs where the pinned domain holds no such
/// key, and where this host holds no ledger of it: there the answer warns
/// that a revocation can't be seen.
#[test]
fn a_key_that_no_ledger_here_holds_counts_by_the_policy_alone() {
    for copied in [true, false] {
        let Two { world, .. } = two();
        gate_by_its_key(&world, true);
        let another = Digest::of(b"another domain's first entry");
        world.fakes.policy.pins("acme", another.clone());
        if copied {
            world.fakes.keys.domain(&another);
        }
        world.fakes.signer.hold(&SignerId::new(GATE));
        let seams = world.fakes.seams();
        let answer = follow_publish(
            &seams,
            &world.history(),
            &FollowPublish {
                branch: world.main.clone(),
                component: Some(ComponentName::new("lib")),
                version: Version::new("0.2.0"),
                signer: SignerId::new(GATE),
                at: AT,
            },
        )
        .unwrap();
        moved_anew(&answer.channels[0].1);
        let warned = seams.heads.warnings();
        let unseen = warned.iter().any(|w| {
            w.contains("a revocation of the key that [signers.gate] lists can't be seen")
                && w.contains(another.as_str())
        });
        assert_eq!(unseen, !copied, "{warned:?}");
    }
}

/// A head by a key revoked since, which no head of the ledger holds before
/// the revocation, is not there already: another promoter moves the channel
/// anew, to the same version. Where a head of the store's own tree holds it
/// before, the channel is there.
#[test]
fn a_head_that_counts_for_nothing_is_moved_from_anew_to_the_same_version() {
    for held_before in [false, true] {
        let Two { world, second, .. } = two();
        let held = gate_by_its_key(&world, true);
        moved_anew(&follows_the_second(&world, GATE));
        let first_move = chain_of(&world);
        let domain = world::acme().domain;
        world.fakes.keys.revokes(&domain, &held.key, 28);
        if held_before {
            let tree = world.fakes.drive_store.tree().unwrap();
            let head = HeldHead {
                entry: 20,
                size: tree.size,
                root: tree.root,
                unlisted: None,
            };
            world.fakes.keys.holds_heads(&domain, vec![head]);
        }
        let answer = follows_the_second(&world, world::HOST);
        if held_before {
            assert!(
                matches!(answer, Ok(After::Promoted(Promoted::There { .. }))),
                "{answer:?}"
            );
            assert_eq!(chain_of(&world), first_move);
            continue;
        }
        moved_anew(&answer);
        let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
        assert_eq!(chain.len(), 2, "{chain:?}");
        let anew = Promotion::of(&Claim::from_envelope(&chain[1]).unwrap()).unwrap();
        assert_eq!(anew.to.index, second);
        assert_eq!(chain[1].sole().unwrap().signer.as_str(), world::HOST);
        assert_eq!(anew.predecessor.as_ref(), first_move.last());
    }
}

/// The store's own chain, which the drive store lacks, moved by `gate`'s
/// key: once the key is revoked nothing proves that the move came before, so
/// a move after it is refused and nothing is brought.
#[test]
fn an_attached_move_by_a_revoked_key_is_brought_into_no_chain() {
    for revoked in [true, false] {
        let Two { world, first, .. } = two();
        let held = gate_by_its_key(&world, true);
        let promotion = Promotion {
            channel: stable().name,
            component: ComponentName::new("lib"),
            to: Moved {
                version: Version::new("0.1.0"),
                index: first.clone(),
            },
            from: None,
            predecessor: None,
            asker: Asker::Ci,
            cause: Some(Cause::Publish {
                revision: world.start.clone(),
                index: first.clone(),
            }),
            executor: None,
            policy: Satisfied {
                revision: world.head.clone(),
                claims: vec![],
            },
            at: AT - 100,
        };
        let device = FakeSigner::new();
        device.hold(&SignerId::new(GATE));
        let attached = device
            .sign(&promotion.claim(world.start.clone()), &SignerId::new(GATE))
            .unwrap();
        world.fakes.store.attach(&first, &attached).unwrap();
        world
            .fakes
            .store
            .name(&channel_name(&stable()), &first, None)
            .unwrap();
        if revoked {
            world
                .fakes
                .keys
                .revokes(&world::acme().domain, &held.key, 28);
            revoked_at_28(asked(&world, &ask(to("0.2.0"))));
        } else {
            let answer = asked(&world, &ask(to("0.2.0")));
            assert!(matches!(answer, Ok(Asked::Move { .. })), "{answer:?}");
        }
        assert_eq!(appended(&world), 0, "the drive store was appended to");
    }
}

// Requirement: Each claim that timber signs names its repository

/// The envelope at the head of `stable`'s chain, and its claim.
fn head_of_stable(world: &World) -> (Envelope, Claim) {
    let chain = world.fakes.drive_store.chain(&stable()).unwrap().claims;
    let head = chain.last().unwrap().clone();
    let claim = Claim::from_envelope(&head).unwrap();
    (head, claim)
}

fn at_app() -> timber_seams::NamedRepository {
    timber_seams::NamedRepository::At(timber_seams::Address::parse(world::APP).unwrap())
}

#[test]
fn names_of_the_policys_move_hold_the_address() {
    let Two { world, .. } = two();
    world.fakes.policy.auto(&stable(), false);
    let gate = SignerId::new(GATE);
    world.fakes.signer.in_run(&gate, Some(&world.main));
    world.fakes.signer.hold(&gate);
    follow_publish(
        &world.fakes.seams(),
        &world.history(),
        &FollowPublish {
            branch: world.main.clone(),
            component: Some(ComponentName::new("lib")),
            version: Version::new("0.2.0"),
            signer: gate,
            at: AT,
        },
    )
    .unwrap();
    let (_, claim) = head_of_stable(&world);
    assert_eq!(claim.names(), at_app());
    assert_eq!(claim.names_component(), Some(ComponentName::new("lib")));
}

/// The statement holds the address, so what the person's key signs names it.
/// A signed move that says it has none, or for another project, is refused at its record
/// and appends nothing.
#[test]
fn names_of_a_persons_move_are_in_its_statement_and_asked_at_its_record() {
    let Two { world, .. } = two();
    let answer = asked(&world, &ask(to("0.2.0"))).unwrap();
    let Asked::Move { statement, .. } = &answer else {
        panic!("stable asked answered {answer:?}")
    };
    let words: serde_json::Value = serde_json::from_str(&statement.payload).unwrap();
    assert_eq!(words["predicate"]["repository"], world::APP);

    let promotion = the_move(&Ok(answer.clone())).clone();
    let signed_by = |device: &FakeSigner| {
        let casey = SignerId::new(world::CASEY);
        device.hold(&casey);
        let claim = promotion.claim(world.head.clone());
        device.sign(&claim, &casey).unwrap()
    };
    let nowhere = FakeSigner::new();
    nowhere.at(None);
    let refused = world::misnamed(record(&world, &signed_by(&nowhere)));
    assert_eq!(refused.kind, ClaimKind::Promotion);
    let why = timber_seams::Misnamed::NoAddress {
        read_for: world::APP.into(),
    };
    assert_eq!(refused.why, why);
    let words = refused.to_string();
    assert!(words.contains("ask for the statement again"), "{words}");

    let site = FakeSigner::new();
    site.at(timber_seams::Address::parse(world::SITE));
    let refused = world::misnamed(record(&world, &signed_by(&site)));
    assert_eq!(refused.why, world::of_site());
    assert_eq!(appended(&world), 0, "a refused move was appended");

    claim_of(record(&world, &world::signed_move(&answer, world::CASEY)));
    assert_eq!(head_of_stable(&world).1.names(), at_app());
}

/// A statement that a person signed before the repository had a new address is
/// recorded no more after it: the move would be made now, and names the
/// address before.
#[test]
fn names_of_a_statement_signed_before_a_new_address_are_refused() {
    let Two { world, .. } = two();
    let answer = timber_core::promote(
        &world.fakes.seams(),
        &world.history(),
        &ask(To::Version(Version::new("0.2.0"))),
    )
    .unwrap();
    let signed = world::signed_move(&answer, world::CASEY);
    let roots = ["app", "site"].map(|name| timber_seams::RepositoryName {
        owner: "acme".into(),
        name: name.into(),
    });
    world.fakes.drive_store.across(&roots);
    world.is_at(Some(world::SITE));
    let not = record(&world, &signed);
    let words = not.as_ref().unwrap_err().to_string();
    let refused = world::misnamed(not);
    let why = timber_seams::Misnamed::Repository {
        named: timber_seams::Address::parse(world::APP).unwrap(),
        read_for: world::SITE.into(),
    };
    assert_eq!(refused.why, why);
    assert!(words.contains("ask for the statement again"), "{words}");
    assert_eq!(appended(&world), 0, "a refused move was appended");
}

/// A chain attached before the drive's store whose move names another project
/// is not brought, and the move after it is refused.
#[test]
fn names_of_an_attached_chain_of_another_project_stop_the_first_append() {
    let Two { world, first, .. } = two();
    let device = caseys_device();
    device.at(timber_seams::Address::parse(world::SITE));
    let attached = attached_promotion(
        &world,
        &device,
        (world::CASEY, Asker::Person),
        ("0.1.0", &first),
        None,
        None,
    );
    world.fakes.store.attach(&first, &attached).unwrap();
    world
        .fakes
        .store
        .name(&channel_name(&stable()), &first, None)
        .unwrap();
    let answer = promoted(&world, &ask(to("0.2.0")));
    assert_eq!(world::misnamed(answer).why, world::of_site());
    assert_eq!(appended(&world), 0, "the drive store was appended to");
}
