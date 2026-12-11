//! A channel moved by a promotion over the fakes, two versions of `lib`
//! published in the test, each carrying the gate's acceptance and a
//! second signer's rebuild.

use crate::world;
use std::cell::Cell;
use std::rc::Rc;

use crate::world::{build_of, version_of, World};
use serde_json::json;
use timber_core::{
    answer_json, channel, mirror, promote, record_signed, Asked, Channel, Followed, Mirrored,
    PromoteAsk, Promoted, Published, RecordAsk, Reported, To,
};
use timber_fakes::{FakeLedger, FakeSigner, FakeStore, Fault, LedgerOp, SignerOp, StoreOp, Times};
use timber_seams::{
    channel_name, Act, Approvers, AskedOf, Asker, Audience, Branch, Cause, Chain, ChannelId,
    ChannelName, Claim, ClaimKind, ComponentName, Digest, Envelope, EnvironmentName, Ledger, Moved,
    NamedSigner, Outcome, OutputName, Promotion, Read, Report, Required, RequiredClaim, Satisfied,
    Seam, SeamError, SeamResult, Seams, Signature, Signer, SignerId, Store, Version, Why,
};

/// The identity the host signs promotions as, which the policy names
/// for acceptance and promotion.
const GATE: &str = "gate";

/// The second signer, whose rebuild the policy for `stable` requires.
const REBUILD: &str = "rebuild";

/// The moment every promotion here is asked at.
const AT: u64 = 1_767_225_600;

fn named(id: &str, kinds: &[ClaimKind]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: vec![],
        root: None,
    }
}

fn wanted(kind: ClaimKind, signers: Vec<NamedSigner>) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: None,
        environment: None,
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
/// `bound_to` where it names one, is promoted by the gate and the host,
/// and is asked for by `chuck`, the one member the policy lets claim a
/// promotion.
fn stable_policy(bound_to: Option<&str>) -> Required {
    Required::Channel {
        claims: vec![wanted(
            ClaimKind::Rebuild,
            vec![named(REBUILD, &[ClaimKind::Rebuild])],
        )],
        bound_to: bound_to.map(ChannelName::new),
        promoted_by: vec![gate(), builder()],
        approvers: Approvers::NoneNamed(vec![world::chuck()]),
    }
}

/// The channel `name` of `component`, as the world declares components.
fn of(component: &str, name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
}

fn stable() -> ChannelId {
    of("lib", "stable")
}

fn beta() -> ChannelId {
    of("lib", "beta")
}

/// Two published versions of `lib` and their indexes.
struct Two {
    world: World,
    first: Digest,
    second: Digest,
}

/// `lib` published at `start` as 0.1.0 and at the head as 0.2.0, each
/// index carrying the gate's acceptance and the second signer's rebuild,
/// the policy for `stable` requiring both, and the host's signer holding
/// the gate's identity.
fn two() -> Two {
    let world = World::new();
    world.fakes.landing.land(&world.main, &world.start);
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
        ..world.ask_for("lib")
    };
    let first = index_of(&world.publish_one(&at_start).unwrap(), "0.1.0");
    let second = index_of(&world.publish_one(&world.ask_for("lib")).unwrap(), "0.2.0");
    for index in [&first, &second] {
        attach(&world, index, GATE, ClaimKind::Acceptance, json!({}));
        attach(
            &world,
            index,
            REBUILD,
            ClaimKind::Rebuild,
            json!({ "matched": true }),
        );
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

/// A claim of `kind` about `index` by `signer`, for the revision the
/// index names, attached to it.
fn attach(world: &World, index: &Digest, signer: &str, kind: ClaimKind, body: serde_json::Value) {
    let theirs = FakeSigner::new();
    let id = SignerId::new(signer);
    theirs.hold(&id);
    let revision = match world.fakes.store.read(index) {
        Ok(timber_seams::Held::Manifest(timber_seams::Manifest::Index(meta))) => meta
            .revision()
            .cloned()
            .unwrap_or_else(|| world.head.clone()),
        _ => world.head.clone(),
    };
    let claim = Claim {
        subject: index.clone(),
        kind,
        revision,
        build: None,
        body,
    };
    let envelope = theirs.sign(&claim, &id).unwrap();
    world.fakes.store.attach(index, &envelope).unwrap();
}

/// The envelopes on `index` of `kind`, by their digests.
fn claims_of(world: &World, index: &Digest, kind: ClaimKind) -> Vec<Digest> {
    world
        .fakes
        .store
        .claims_of(index)
        .unwrap()
        .iter()
        .filter(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == kind))
        .map(Envelope::digest)
        .collect()
}

fn ask(to: To) -> PromoteAsk {
    PromoteAsk {
        branch: Branch::new("main"),
        component: Some(ComponentName::new("lib")),
        channel: stable().name,
        to,
        from: None,
        at: AT,
    }
}

fn to(version: &str) -> To {
    To::Version(Version::new(version))
}

/// The person's move `ask` asks, signed by `chuck` and recorded.
fn promoted(world: &World, ask: &PromoteAsk) -> SeamResult<Promoted> {
    world.chuck_moves(ask)
}

/// [`promoted`] over `seams`.
fn promoted_over(world: &World, seams: &Seams, ask: &PromoteAsk) -> SeamResult<Promoted> {
    world::person_moves(seams, &world.history(), ask, world::CHUCK)
}

/// The move `ask` asks, as the ask answers it, nothing signed.
fn asked(world: &World, ask: &PromoteAsk) -> SeamResult<Asked> {
    promote(&world.fakes.seams(), &world.history(), ask)
}

/// Every write the store, the ledger and the signer were asked since the
/// counts `before`.
fn writes_since(world: &World, before: (usize, usize, usize)) -> Vec<String> {
    let store = world.fakes.store.calls()[before.0..]
        .iter()
        .filter(|c| {
            matches!(
                c.op,
                StoreOp::PutBytes | StoreOp::PutArtifact | StoreOp::Attach | StoreOp::Name
            )
        })
        .map(|c| format!("store {:?}", c.op))
        .collect::<Vec<_>>();
    let ledger = world.fakes.ledger.calls()[before.1..]
        .iter()
        .filter(|c| c.op == LedgerOp::Append)
        .map(|c| format!("ledger {:?}", c.op))
        .collect::<Vec<_>>();
    let signer = world.fakes.signer.calls()[before.2..]
        .iter()
        .filter(|c| c.op == SignerOp::Sign)
        .map(|c| format!("signer {:?}", c.op))
        .collect::<Vec<_>>();
    [store, ledger, signer].concat()
}

fn counts(world: &World) -> (usize, usize, usize) {
    (
        world.fakes.store.calls().len(),
        world.fakes.ledger.calls().len(),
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

/// The promotions of `stable`'s chain, in order.
fn chain_of(world: &World, channel: &ChannelId) -> Vec<Promotion> {
    world
        .fakes
        .ledger
        .chain(channel)
        .unwrap()
        .claims
        .iter()
        .map(|e| Promotion::of(&Claim::from_envelope(e).unwrap()).unwrap())
        .collect()
}

// Requirement: A promotion moves a channel to an accepted version

#[test]
fn a_version_with_every_claim_the_channel_requires_moves_it_naming_the_claims_that_satisfied_it() {
    let Two { world, second, .. } = two();
    let answer = promoted(&world, &ask(to("0.2.0")));
    let Ok(Promoted::Moved {
        claim,
        policy,
        store,
        from,
        predecessor,
        ..
    }) = answer
    else {
        panic!("the promotion answered {answer:?}")
    };
    let satisfied = claims_of(&world, &second, ClaimKind::Rebuild);
    assert_eq!(policy.claims, satisfied, "the claims that satisfied it");
    assert_eq!(policy.revision, world.head);
    assert_eq!((from, predecessor), (None, None), "stable's first move");
    assert_eq!(
        store,
        Ok(Mirrored {
            attached: vec![claim.clone()],
            name: Followed::Moved { to: second.clone() },
        })
    );
    assert_eq!(chain_of(&world, &stable()).len(), 1);
    assert_eq!(
        world.fakes.store.resolve(&channel_name(&stable())),
        Ok(second.clone())
    );
    assert_eq!(claims_of(&world, &second, ClaimKind::Promotion), [claim]);
}

#[test]
fn a_declared_components_version_is_promoted_by_its_component_and_tag() {
    let Two { world, second, .. } = two();
    let before = world.fakes.store.calls().len();
    let (_, store) = moved(promoted(&world, &ask(to("0.2.0"))));
    assert!(store.is_ok(), "{store:?}");
    // The channel's name, where the keeper holds none of its chain, then
    // the version's (timbers-gate-brings-a-channels-attached-chain-before-its-first-append).
    assert_eq!(
        world::resolved_since(&world.fakes.store, before)[..2],
        ["channel/lib/stable", "lib:lib-v0.2.0"]
    );
    assert_eq!(
        world.fakes.store.resolve(&channel_name(&stable())),
        Ok(second)
    );
}

#[test]
fn an_undeclared_components_version_is_promoted_by_its_bare_tag() {
    let world = World::with_policy(world::UNDECLARED);
    let published = world.publish_one(&world.ask()).unwrap();
    let index = index_of(&published, "0.1.0");
    attach(&world, &index, GATE, ClaimKind::Acceptance, json!({}));
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    world.fakes.policy.follows(&stable, false);
    world.fakes.policy.require(
        Audience::Channel(stable.clone()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![gate(), builder()],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
    world.fakes.signer.hold(&SignerId::new(GATE));
    let before = world.fakes.store.calls().len();
    let answer = promoted(
        &world,
        &PromoteAsk {
            component: None,
            ..ask(to("0.1.0"))
        },
    );
    let (_, store) = moved(answer);
    assert!(store.is_ok(), "{store:?}");
    assert_eq!(
        world::resolved_since(&world.fakes.store, before)[..2],
        ["channel/stable", "v0.1.0"]
    );
    assert_eq!(world.fakes.store.resolve(&channel_name(&stable)), Ok(index));
}

#[test]
fn the_ledgers_append_comes_before_every_store_write() {
    let Two { world, .. } = two();
    let before = world.fakes.store.calls().len();
    let at = Rc::new(Cell::new(None));
    struct Seen(FakeLedger, FakeStore, Rc<Cell<Option<usize>>>);
    impl Ledger for Seen {
        fn append(&self, c: &ChannelId, p: &Envelope, d: Option<&Digest>) -> SeamResult<Digest> {
            self.2.set(Some(self.1.calls().len()));
            self.0.append(c, p, d)
        }
        fn chain(&self, c: &ChannelId) -> SeamResult<Chain> {
            self.0.chain(c)
        }
        fn record(&self, r: &timber_seams::Record) -> SeamResult<()> {
            self.0.record(r)
        }
        fn published(
            &self,
            c: Option<&timber_seams::ComponentName>,
        ) -> SeamResult<Vec<timber_seams::Publish>> {
            self.0.published(c)
        }
        fn reports(
            &self,
            e: &timber_seams::EnvironmentName,
            c: &timber_seams::ComponentName,
        ) -> SeamResult<timber_seams::HeldReports> {
            self.0.reports(e, c)
        }
        fn refusals(&self) -> SeamResult<Vec<timber_seams::ActRefused>> {
            self.0.refusals()
        }
        fn policies(&self) -> SeamResult<Vec<timber_seams::DeclaredPolicy>> {
            self.0.policies()
        }
        fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
            self.0.sync()
        }

        fn read(&self) -> SeamResult<timber_seams::Read> {
            self.0.read()
        }
    }
    let mut seams = world.fakes.seams();
    seams.ledger = Box::new(Seen(
        world.fakes.ledger.clone(),
        world.fakes.store.clone(),
        at.clone(),
    ));
    claim_of(promoted_over(&world, &seams, &ask(to("0.2.0"))));
    let at = at.get().expect("the ledger was asked to append");
    let calls = world.fakes.store.calls();
    let writes = |range: &[timber_fakes::Call<StoreOp>]| {
        range
            .iter()
            .filter(|c| matches!(c.op, StoreOp::Attach | StoreOp::Name | StoreOp::PutBytes))
            .map(|c| c.op)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        writes(&calls[before..at]),
        [],
        "the store was written first"
    );
    assert_eq!(writes(&calls[at..]), [StoreOp::Attach, StoreOp::Name]);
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
        claims_of(&world, &second, ClaimKind::Rebuild)
    );
    assert_eq!(
        (promotion.asker, &promotion.cause, &promotion.asked_by),
        (Some(Asker::Person), &None, &None)
    );
    assert_eq!(statement.payload_type, timber_seams::IN_TOTO);
    assert_eq!(
        statement.payload.as_bytes(),
        promotion.claim(world.head.clone()).payload(),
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
        world.fakes.ledger.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
}

#[test]
fn a_channel_no_member_may_move_is_refused_before_the_version_is_read() {
    let Two { world, .. } = two();
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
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
    let refusals = world.fakes.ledger.refusals_recorded();
    assert_eq!(refusals.last().map(|r| r.act), Some(Act::Promote));
}

// Requirement: A signed move is recorded as its member made it; A signed
// move whose predecessor is no longer the head is refused; A signed move
// is judged at the landed head when it is recorded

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
/// `chuck` signs it on their own device.
fn signed_changed(asked: &Asked, change: impl Fn(&mut Promotion)) -> Envelope {
    let mut promotion = match asked {
        Asked::Move { promotion, .. } => promotion.clone(),
        other => panic!("the ask answered {other:?}, not a move"),
    };
    change(&mut promotion);
    let device = chucks_device();
    let revision = Claim::from_envelope(&world::signed_move(asked, world::CHUCK))
        .unwrap()
        .revision;
    device
        .sign(&promotion.claim(revision), &SignerId::new(world::CHUCK))
        .unwrap()
}

#[test]
fn chucks_yes_is_recorded_as_made_and_nothing_countersigns_it() {
    let Two { world, second, .. } = two();
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CHUCK);
    let before = counts(&world);
    let (claim, _) = moved(record(&world, &signed));
    let chain = world.fakes.ledger.chain(&stable()).unwrap().claims;
    assert_eq!(
        chain.last(),
        Some(&signed),
        "the head is not the envelope as made"
    );
    assert_eq!(claim, signed.digest());
    assert_eq!(
        world.fakes.store.resolve(&channel_name(&stable())),
        Ok(second)
    );
    assert!(
        !writes_since(&world, before)
            .iter()
            .any(|w| w.starts_with("signer")),
        "the host's signer signed"
    );
}

#[test]
fn a_signed_move_changed_after_signing_is_refused_through_the_approvers() {
    let Two { world, .. } = two();
    let mut signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CHUCK);
    let mut claim = Claim::from_envelope(&signed).unwrap();
    claim.body["at"] = json!(AT + 1);
    signed.payload = claim.payload();
    let before = counts(&world);
    assert_eq!(
        refused(record(&world, &signed)),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new(world::CHUCK),
            approvers: vec![SignerId::new(world::CHUCK)],
        }
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

#[test]
fn a_signed_move_after_another_move_is_refused_naming_the_head() {
    let Two { world, second, .. } = two();
    claim_of(promoted(&world, &ask(to("0.1.0"))));
    stable_asked_by(&world, &[]);
    let move_ = asked(&world, &ask(to("0.2.0"))).unwrap();
    let chucks = world::signed_move(&move_, world::CHUCK);
    let danas = world::signed_move(&move_, "dana");
    let (first_recorded, _) = moved(record(&world, &danas));
    let appends = appended(&world);
    let answer = record(&world, &chucks);
    assert_eq!(
        refused(answer),
        Why::NotHead {
            head: Some(first_recorded)
        }
    );
    assert_eq!(appended(&world), appends, "the ledger was asked to append");
    assert_eq!(
        world.fakes.store.resolve(&channel_name(&stable())),
        Ok(second)
    );
    let refusals = world.fakes.ledger.refusals_recorded();
    assert_eq!(refusals.last().map(|r| r.act), Some(Act::Promote));
}

#[test]
fn a_signed_move_is_judged_at_the_landed_head_when_it_is_recorded() {
    let Two { world, .. } = two();
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CHUCK);
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![wanted(
                ClaimKind::Review,
                vec![named("reviewer", &[ClaimKind::Review])],
            )],
            bound_to: None,
            promoted_by: vec![gate(), builder()],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
    let before = counts(&world);
    assert_eq!(
        refused(record(&world, &signed)),
        Why::Wanting {
            kind: ClaimKind::Review,
            check: None,
            environment: None,
            signers: vec![SignerId::new("reviewer")],
        }
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

#[test]
fn a_signed_move_judges_the_index_it_names_and_resolves_no_name() {
    let Two { world, .. } = two();
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CHUCK);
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
    for asker in [Some(Asker::Ci), None] {
        let signed = signed_changed(&move_, |p| p.asker = asker);
        let before = counts(&world);
        let answer = record(&world, &signed);
        let words = answer.as_ref().unwrap_err().to_string();
        assert_eq!(refused(answer), Why::NotAPersonsMove { asker });
        assert!(
            words.contains("a signed move recorded is a person's"),
            "{words}"
        );
        assert_eq!(writes_since(&world, before), Vec::<String>::new());
    }
}

// Requirement: A signed move whose body names its asker is refused

#[test]
fn a_members_move_whose_body_names_who_asked_or_a_cause_is_refused_naming_each() {
    let Two { world, .. } = two();
    let move_ = asked(&world, &ask(to("0.2.0"))).unwrap();
    let reports = Cause::Reports(vec![Digest::of(b"a report")]);
    for (cause, asked_by) in [
        (None, Some(SignerId::new(world::CHUCK))),
        (Some(reports.clone()), None),
        (Some(reports), Some(SignerId::new(world::CHUCK))),
    ] {
        let signed = signed_changed(&move_, |p| {
            p.cause = cause.clone();
            p.asked_by = asked_by.clone();
        });
        let before = counts(&world);
        let answer = record(&world, &signed);
        let words = answer.as_ref().unwrap_err().to_string();
        assert_eq!(
            refused(answer),
            Why::PersonsMoveFilled {
                cause: cause.clone(),
                asked_by: asked_by.clone()
            }
        );
        assert!(
            words.contains("a person's move names no cause and no one who asked"),
            "{words}"
        );
        if asked_by.is_some() {
            assert!(words.contains("chuck as who asked"), "{words}");
        }
        if cause.is_some() {
            assert!(words.contains("as its cause"), "{words}");
        }
        assert_eq!(writes_since(&world, before), Vec::<String>::new());
        assert!(matches!(
            world.fakes.ledger.chain(&stable()),
            Err(SeamError::Absent(_))
        ));
    }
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

// Requirement: The promotion claim records the move

#[test]
fn the_claim_read_back_names_every_field_of_the_move() {
    let Two {
        world,
        first,
        second,
    } = two();
    let (one, _) = moved(promoted(&world, &ask(to("0.1.0"))));
    let (two, _) = moved(promoted(
        &world,
        &PromoteAsk {
            from: Some(Version::new("0.1.0")),
            ..ask(to("0.2.0"))
        },
    ));
    let chain = world.fakes.ledger.chain(&stable()).unwrap();
    assert_eq!(chain.read, Read::Source);
    let head = chain.claims.last().unwrap();
    assert_eq!(head.digest(), two);
    let claim = Claim::from_envelope(head).unwrap();
    assert_eq!(claim.subject, second);
    assert_eq!(claim.kind, ClaimKind::Promotion);
    assert_eq!(
        claim.build, None,
        "a promotion names no build (rule core.9)"
    );
    assert_eq!(claim.revision, world.head, "the revision lib-v0.2.0 names");
    let satisfied = claims_of(&world, &second, ClaimKind::Rebuild);
    assert_eq!(
        Promotion::of(&claim),
        Some(Promotion {
            channel: ChannelName::new("stable"),
            component: ComponentName::new("lib"),
            to: Moved {
                version: Version::new("0.2.0"),
                index: second.clone(),
            },
            from: Some(Moved {
                version: Version::new("0.1.0"),
                index: first.clone(),
            }),
            predecessor: Some(one),
            asked_by: None,
            asker: Some(timber_seams::Asker::Person),
            cause: None,
            policy: Satisfied {
                revision: world.head.clone(),
                claims: satisfied,
            },
            at: AT,
        })
    );
    assert_eq!(head.sole().unwrap().signer, SignerId::new(world::CHUCK));
}

#[test]
fn an_acceptance_attached_counts_for_no_claim_and_stays_attached() {
    let world = World::new();
    let index = index_of(&world.publish_one(&world.ask_for("lib")).unwrap(), "0.2.0");
    attach(&world, &index, GATE, ClaimKind::Acceptance, json!({}));
    world.fakes.signer.hold(&SignerId::new(GATE));
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![wanted(
                ClaimKind::Acceptance,
                vec![named(GATE, &[ClaimKind::Acceptance])],
            )],
            bound_to: None,
            promoted_by: vec![gate(), builder()],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
    let held = world.fakes.store.claims_of(&index).unwrap();
    let before = counts(&world);
    assert_eq!(
        refused(promoted(&world, &ask(to("0.2.0")))),
        Why::Wanting {
            kind: ClaimKind::Acceptance,
            check: None,
            environment: None,
            signers: vec![SignerId::new(GATE)],
        }
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert_eq!(world.fakes.store.claims_of(&index).unwrap(), held);
}

#[test]
fn a_persons_move_names_person_as_its_asker_and_no_cause() {
    let Two { world, .. } = two();
    promoted(&world, &ask(to("0.2.0"))).unwrap();
    let chain = chain_of(&world, &stable());
    assert_eq!(chain[0].asker, Some(timber_seams::Asker::Person));
    assert_eq!(chain[0].cause, None);
}

#[test]
fn a_claim_the_channel_requires_wanting_is_refused_naming_it_and_its_signers() {
    let world = World::new();
    let index = index_of(&world.publish_one(&world.ask_for("lib")).unwrap(), "0.2.0");
    attach(&world, &index, GATE, ClaimKind::Acceptance, json!({}));
    world.fakes.signer.hold(&SignerId::new(GATE));
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_policy(None));
    let before = counts(&world);
    let why = refused(promoted(&world, &ask(to("0.2.0"))));
    assert_eq!(
        why,
        Why::Wanting {
            kind: ClaimKind::Rebuild,
            check: None,
            environment: None,
            signers: vec![SignerId::new(REBUILD)],
        }
    );
    assert!(why.to_string().contains("no rebuild"), "{why}");
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

#[test]
fn a_version_never_published_is_absent_and_nothing_is_written() {
    let Two { world, .. } = two();
    let before = counts(&world);
    match promoted(&world, &ask(to("0.9.0"))) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source.seam, Seam::Store);
            assert!(a.what.contains("lib-v0.9.0"), "{a:?}");
        }
        other => panic!("a version never published answered {other:?}"),
    }
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

// Requirement: A promotion is a person's move

/// The person's move `ask` asks, signed by `signer` on a device of its
/// own and recorded.
fn moved_by(world: &World, ask: &PromoteAsk, signer: &str) -> SeamResult<Promoted> {
    world::person_moves(&world.fakes.seams(), &world.history(), ask, signer)
}

/// `name` scripted as `member` under `acme`, and its listing.
fn a_member(world: &World, name: &str, member: &str) -> NamedSigner {
    world.fakes.signer.member(
        &SignerId::new(name),
        &timber_seams::MemberId::new(member),
        &world::acme(),
    );
    NamedSigner {
        id: SignerId::new(name),
        verified_by: format!("{member}@acme"),
        ..world::chuck()
    }
}

#[test]
fn a_host_the_policy_lets_claim_a_promotion_signs_no_persons_move_and_nothing_is_appended() {
    let Two { world, .. } = two();
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![gate(), builder()],
            approvers: Approvers::NoneNamed(vec![gate()]),
        },
    );
    let before = counts(&world);
    let answer = moved_by(&world, &ask(to("0.2.0")), GATE);
    let words = answer.as_ref().unwrap_err().to_string();
    assert_eq!(
        refused(answer),
        Why::NotAMember {
            channel: stable(),
            signer: SignerId::new(GATE),
        }
    );
    assert!(
        words.contains("a person's move is signed by a member"),
        "{words}"
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

/// `stable` as the policy gives it with no line written: promoted by the
/// gate and the host, the policy's move's promoters, and moved by a
/// person through `chuck`, the one member the policy lets claim a
/// promotion, as no approver is named (offering-is-never-trusting); with
/// `line` where one is.
fn given_stable(line: Vec<RequiredClaim>) -> Required {
    Required::Channel {
        claims: line,
        bound_to: None,
        promoted_by: vec![gate(), builder()],
        approvers: Approvers::NoneNamed(vec![world::chuck()]),
    }
}

#[test]
fn a_given_stable_is_moved_by_the_member_the_policy_lets_claim_a_promotion() {
    let Two { world, second, .. } = two();
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), given_stable(vec![]));
    let answer = promoted(&world, &ask(to("0.2.0")));
    let Ok(Promoted::Moved { to, .. }) = &answer else {
        panic!("the promoter did not promote a given stable: {answer:?}")
    };
    assert_eq!(to.index, second);
    let chain = chain_of(&world, &stable());
    assert_eq!(chain.len(), 1);
    assert_eq!(chain[0].asked_by, None);
    assert_eq!(chain[0].asker, Some(Asker::Person));
    assert_eq!(chain[0].cause, None);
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
            approvers: vec![SignerId::new(world::CHUCK)],
        }
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert!(matches!(
        world.fakes.ledger.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
}

// Requirement: Only an approver asks for a channel that names approvers

/// `stable` as the policy gives it, who may ask for it named by
/// `approvers`, each a member under `acme`, `chuck` as [`world::MEMBER`]
/// and `dana` as `mbr_9K4`; none meaning each member that may claim a
/// promotion, `chuck` and `dana` (offering-is-never-trusting).
fn stable_asked_by(world: &World, approvers: &[&str]) {
    let member = |name: &str| match name {
        "dana" => a_member(world, "dana", "mbr_9K4"),
        name => a_member(world, name, world::MEMBER),
    };
    let required = match given_stable(vec![]) {
        Required::Channel {
            claims,
            bound_to,
            promoted_by,
            ..
        } => Required::Channel {
            claims,
            bound_to,
            approvers: if approvers.is_empty() {
                Approvers::NoneNamed(vec![member(world::CHUCK), member("dana")])
            } else {
                Approvers::Named(approvers.iter().map(|a| member(a)).collect())
            },
            promoted_by,
        },
        other => other,
    };
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), required);
}

#[test]
fn an_asker_the_approvers_do_not_name_is_refused_naming_both_and_nothing_is_signed_or_appended() {
    let Two { world, .. } = two();
    stable_asked_by(&world, &[world::CHUCK]);
    let before = counts(&world);
    let answer = moved_by(&world, &ask(to("0.2.0")), "dana");
    let why = refused(answer);
    assert_eq!(
        why,
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new("dana"),
            approvers: vec![SignerId::new(world::CHUCK)],
        }
    );
    assert_eq!(
        why.to_string(),
        "dana may not ask for lib/stable; ask one of chuck: a person's move is signed by a member"
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert!(matches!(
        world.fakes.ledger.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
}

#[test]
fn a_channel_naming_no_approvers_is_moved_by_a_member_that_may_claim_a_promotion() {
    let Two { world, second, .. } = two();
    stable_asked_by(&world, &[]);
    let answer = moved_by(&world, &ask(to("0.2.0")), "dana");
    let Ok(Promoted::Moved { to, claim, .. }) = &answer else {
        panic!("a channel naming no approvers was answered {answer:?}")
    };
    assert_eq!(to.index, second);
    let head = world.fakes.ledger.chain(&stable()).unwrap().claims;
    assert_eq!(head.last().map(Envelope::digest).as_ref(), Some(claim));
    assert_eq!(
        head.last().and_then(|e| e.sole()).map(|s| s.signer.clone()),
        Some(SignerId::new("dana"))
    );
}

#[test]
fn an_asker_the_approvers_name_promotes_the_channel() {
    let Two { world, second, .. } = two();
    stable_asked_by(&world, &["dana", world::CHUCK]);
    let answer = promoted(&world, &ask(to("0.2.0")));
    let Ok(Promoted::Moved { to, .. }) = &answer else {
        panic!("an approver's asking was answered {answer:?}")
    };
    assert_eq!(to.index, second);
}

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

// Requirement: A channel moves only from where it is

#[test]
fn s7_a_promotion_from_a_version_the_channel_has_left_is_refused_naming_where_it_is() {
    let Two { world, second, .. } = two();
    claim_of(promoted(&world, &ask(to("0.1.0"))));
    claim_of(promoted(&world, &ask(to("0.2.0"))));
    let before = counts(&world);
    let why = refused(promoted(
        &world,
        &PromoteAsk {
            from: Some(Version::new("0.1.0")),
            ..ask(to("0.1.0"))
        },
    ));
    assert_eq!(
        why,
        Why::ChannelAt {
            channel: stable(),
            at: Some(Moved {
                version: Version::new("0.2.0"),
                index: second,
            }),
        }
    );
    assert!(why.to_string().contains("lib/stable is at 0.2.0"), "{why}");
    assert_eq!(writes_since(&world, before), Vec::<String>::new());

    let fresh = two();
    assert_eq!(
        refused(promoted(
            &fresh.world,
            &PromoteAsk {
                from: Some(Version::new("0.1.0")),
                ..ask(to("0.2.0"))
            },
        )),
        Why::ChannelAt {
            channel: stable(),
            at: None
        }
    );
}

/// A ledger that, the first time the chain is read, has another
/// promotion appended at its head, as a second gate's would be, and
/// counts the appends the core asks.
struct Raced {
    inner: FakeLedger,
    rival: Envelope,
    read: Cell<bool>,
    appends: Rc<Cell<usize>>,
}

impl Ledger for Raced {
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
        e: &timber_seams::EnvironmentName,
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
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        self.inner.sync()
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
fn another_promotion_got_there_first_and_the_ledgers_refusal_is_the_answer() {
    let Two { world, .. } = two();
    claim_of(promoted(&world, &ask(to("0.1.0"))));
    let rival = sealed(b"a second gate's promotion");
    let appends = Rc::new(Cell::new(0));
    let mut seams = world.fakes.seams();
    seams.ledger = Box::new(Raced {
        inner: world.fakes.ledger.clone(),
        rival: rival.clone(),
        read: Cell::new(false),
        appends: appends.clone(),
    });
    let signed = world::signed_move(&asked(&world, &ask(to("0.2.0"))).unwrap(), world::CHUCK);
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
            head: Some(rival.digest())
        }
    );
    assert_eq!(appends.get(), 1, "the append was retried");
    assert!(
        !world.fakes.store.calls()[before..]
            .iter()
            .any(|c| matches!(c.op, StoreOp::Attach | StoreOp::Name)),
        "the store was written"
    );
    let recorded = world.fakes.ledger.refusals_recorded();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0].act, Act::Promote);
    assert_eq!(recorded[0].source.seam, Seam::Ledger);
    assert!(
        recorded[0].words.contains(&rival.digest().to_string()),
        "{:?}",
        recorded[0].words
    );
}

/// `lib` published as 0.2.0 with no rebuild, the policy for `stable`
/// requiring the second signer's.
fn unaccepted() -> World {
    let world = World::new();
    world.publish_one(&world.ask_for("lib")).unwrap();
    world.fakes.signer.hold(&SignerId::new(GATE));
    world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_policy(None));
    world
}

#[test]
fn a_refused_promotion_is_recorded_through_the_keeper_naming_what_it_names() {
    let world = unaccepted();
    let answer = promoted(&world, &ask(to("0.2.0")));
    let words = answer.as_ref().unwrap_err().to_string();
    assert!(matches!(refused(answer), Why::Wanting { .. }));
    let recorded = world.fakes.ledger.refusals_recorded();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    let refusal = &recorded[0];
    assert_eq!(refusal.act, Act::Promote);
    assert_eq!(refusal.channel, Some(ChannelName::new("stable")));
    assert_eq!(refusal.component, Some(ComponentName::new("lib")));
    assert_eq!(refusal.version, Some(Version::new("0.2.0")));
    assert_eq!(
        refusal.revision,
        Some(world.history().head(&world.main).unwrap())
    );
    assert_eq!(refusal.branch, Some(Branch::new("main")));
    assert_eq!(refusal.source.seam, Seam::Policy);
    assert_eq!(refusal.words, words);
    assert_eq!(refusal.at, AT);
}

#[test]
fn a_refusal_the_keeper_cannot_record_is_answered_as_it_is_with_the_keepers_words_beside() {
    let world = unaccepted();
    world.fakes.ledger.fault(
        LedgerOp::Record,
        Fault::Unreadable("disk full".into()),
        Times::UntilHealed,
    );
    match promoted(&world, &ask(to("0.2.0"))) {
        Err(SeamError::Refused(r)) => {
            assert!(matches!(
                r.why,
                Why::Wanting {
                    kind: ClaimKind::Rebuild,
                    ..
                }
            ));
            let beside = r.unrecorded.expect("the keeper's words beside the refusal");
            assert!(beside.contains("disk full"), "{beside}");
        }
        other => panic!("the promotion answered {other:?}"),
    }
    assert!(world.fakes.ledger.refusals_recorded().is_empty());
}

#[test]
fn an_absent_promotion_records_no_refusal() {
    let Two { world, .. } = two();
    assert!(matches!(
        promoted(&world, &ask(to("9.9.9"))),
        Err(SeamError::Absent(_))
    ));
    assert!(world.fakes.ledger.refusals_recorded().is_empty());
    assert!(
        !world
            .fakes
            .ledger
            .calls()
            .iter()
            .any(|c| c.op == LedgerOp::Record && c.given["record"]["record"] == "refusal"),
        "an absent answer was recorded"
    );
}

#[test]
fn a_forked_chain_refuses_the_promotion_naming_both_claims_and_nothing_is_written() {
    let Two { world, .. } = two();
    claim_of(promoted(&world, &ask(to("0.1.0"))));
    let root = world.fakes.ledger.chain(&stable()).unwrap().claims[0].clone();
    let (a, b) = (sealed(b"one side"), sealed(b"the other"));
    world.fakes.ledger.fork(&stable(), &a, &b);
    let before = counts(&world);
    assert_eq!(
        refused(promoted(&world, &ask(to("0.2.0")))),
        Why::Fork {
            predecessor: Some(root.digest()),
            claims: vec![a.digest(), b.digest()],
        }
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

#[test]
fn a_move_asked_to_where_the_channel_is_answers_there_and_appends_nothing() {
    let Two { world, second, .. } = two();
    claim_of(promoted(&world, &ask(to("0.2.0"))));
    let before = counts(&world);
    match asked(&world, &ask(to("0.2.0"))) {
        Ok(Asked::There { at, store, .. }) => {
            assert_eq!(
                at,
                Moved {
                    version: Version::new("0.2.0"),
                    index: second.clone()
                }
            );
            assert_eq!(
                store,
                Ok(Mirrored {
                    attached: vec![],
                    name: Followed::There { at: second },
                })
            );
        }
        other => panic!("a move asked to where the channel is answered {other:?}"),
    }
    let writes = writes_since(&world, before);
    assert!(
        !writes
            .iter()
            .any(|w| w.starts_with("ledger") || w.starts_with("signer")),
        "a move asked to where the channel is appended or signed: {writes:?}"
    );
}

// Requirement: A wrong move is undone by a promotion back

#[test]
fn s8_back_moves_to_the_version_the_head_moved_from_and_the_version_left_stays_readable() {
    let Two {
        world,
        first,
        second,
    } = two();
    claim_of(promoted(&world, &ask(to("0.1.0"))));
    let (left, _) = moved(promoted(&world, &ask(to("0.2.0"))));
    match promoted(&world, &ask(To::Back)) {
        Ok(Promoted::Moved { to, from, .. }) => {
            assert_eq!(to.version, Version::new("0.1.0"));
            assert_eq!(from.map(|f| f.version), Some(Version::new("0.2.0")));
        }
        other => panic!("back answered {other:?}"),
    }
    let chain = chain_of(&world, &stable());
    assert_eq!(
        chain.iter().map(|p| p.to.index.clone()).collect::<Vec<_>>(),
        [first.clone(), second.clone(), first.clone()]
    );
    assert_eq!(
        world.fakes.store.resolve(&channel_name(&stable())),
        Ok(first)
    );
    assert!(world.fakes.store.read(&second).is_ok());
    assert!(world
        .fakes
        .store
        .claims_of(&second)
        .unwrap()
        .iter()
        .any(|e| e.digest() == left));
    assert_eq!(claims_of(&world, &second, ClaimKind::Acceptance).len(), 1);
}

#[test]
fn a_refused_promotion_back_is_recorded_naming_the_version_it_was_to_move_back_to() {
    let Two { world, .. } = two();
    claim_of(promoted(&world, &ask(to("0.1.0"))));
    claim_of(promoted(&world, &ask(to("0.2.0"))));
    let back = PromoteAsk {
        from: Some(Version::new("0.1.0")),
        ..ask(To::Back)
    };
    assert!(matches!(
        refused(promoted(&world, &back)),
        Why::ChannelAt { .. }
    ));
    let recorded = world.fakes.ledger.refusals_recorded();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0].act, Act::Promote);
    assert_eq!(recorded[0].channel, Some(ChannelName::new("stable")));
    assert_eq!(recorded[0].component, Some(ComponentName::new("lib")));
    assert_eq!(recorded[0].version, Some(Version::new("0.1.0")));
}

#[test]
fn back_from_an_empty_chain_or_a_first_move_is_absent_and_nothing_is_written() {
    let Two { world, .. } = two();
    let before = counts(&world);
    let absent = |answer: SeamResult<Promoted>| match answer {
        Err(SeamError::Absent(a)) => assert_eq!(a.what, "a version lib/stable moved from"),
        other => panic!("back answered {other:?}"),
    };
    absent(promoted(&world, &ask(To::Back)));
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    claim_of(promoted(&world, &ask(to("0.1.0"))));
    let before = counts(&world);
    absent(promoted(&world, &ask(To::Back)));
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

// Requirement: A bound channel takes only versions its bound channel held

/// The world with `beta` requiring the gate's acceptance alone and
/// `stable` bound to it.
fn bound() -> Two {
    let two = two();
    two.world.fakes.policy.require(
        Audience::Channel(beta()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![gate(), builder()],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
    two.world
        .fakes
        .policy
        .require(Audience::Channel(stable()), stable_policy(Some("beta")));
    two
}

fn to_beta(version: &str) -> PromoteAsk {
    PromoteAsk {
        channel: beta().name,
        ..ask(to(version))
    }
}

#[test]
fn a_version_the_bound_channel_never_held_is_refused_naming_it() {
    let Two { world, .. } = bound();
    claim_of(promoted(&world, &to_beta("0.2.0")));
    let before = counts(&world);
    let why = refused(promoted(&world, &ask(to("0.1.0"))));
    assert_eq!(
        why,
        Why::NeverHeld {
            channel: stable(),
            bound_to: beta(),
        }
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert!(matches!(
        world.fakes.ledger.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
}

/// A ledger that answers `beta`'s chain as last read, with words.
struct BetaKept(FakeLedger);

impl Ledger for BetaKept {
    fn append(&self, c: &ChannelId, p: &Envelope, d: Option<&Digest>) -> SeamResult<Digest> {
        self.0.append(c, p, d)
    }
    fn chain(&self, c: &ChannelId) -> SeamResult<Chain> {
        let chain = self.0.chain(c)?;
        Ok(if *c == beta() {
            Chain {
                read: Read::Kept {
                    at: AT,
                    said: "beta's source does not answer".into(),
                },
                ..chain
            }
        } else {
            chain
        })
    }
    fn record(&self, r: &timber_seams::Record) -> SeamResult<()> {
        self.0.record(r)
    }
    fn published(
        &self,
        c: Option<&timber_seams::ComponentName>,
    ) -> SeamResult<Vec<timber_seams::Publish>> {
        self.0.published(c)
    }
    fn reports(
        &self,
        e: &timber_seams::EnvironmentName,
        c: &timber_seams::ComponentName,
    ) -> SeamResult<timber_seams::HeldReports> {
        self.0.reports(e, c)
    }
    fn refusals(&self) -> SeamResult<Vec<timber_seams::ActRefused>> {
        self.0.refusals()
    }
    fn policies(&self) -> SeamResult<Vec<timber_seams::DeclaredPolicy>> {
        self.0.policies()
    }
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        self.0.sync()
    }

    fn read(&self) -> SeamResult<timber_seams::Read> {
        self.0.read()
    }
}

#[test]
fn a_version_the_bound_channel_held_and_left_moves_the_channel_from_a_chain_read_as_last_read() {
    let Two { world, first, .. } = bound();
    claim_of(promoted(&world, &to_beta("0.1.0")));
    claim_of(promoted(&world, &to_beta("0.2.0")));
    let mut seams = world.fakes.seams();
    seams.ledger = Box::new(BetaKept(world.fakes.ledger.clone()));
    match promoted_over(&world, &seams, &ask(to("0.1.0"))) {
        Ok(Promoted::Moved { to, .. }) => assert_eq!(to.index, first),
        other => panic!("a version beta held answered {other:?}"),
    }
}

// Requirement: The store is rewritten from the ledger

#[test]
fn the_channels_own_chain_read_as_last_read_is_unreadable_with_its_words() {
    let Two { world, .. } = two();
    claim_of(promoted(&world, &ask(to("0.1.0"))));
    world.fakes.ledger.chain(&stable()).unwrap();
    world.fakes.ledger.unreachable("ref unreadable");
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

#[test]
fn a_store_that_cannot_be_written_after_the_append_is_answered_beside_the_promotion() {
    let Two { world, second, .. } = two();
    world.fakes.store.fault(
        StoreOp::Attach,
        Fault::Unreadable("503 Service Unavailable".into()),
        Times::Once,
    );
    let (claim, store) = moved(promoted(&world, &ask(to("0.2.0"))));
    match &store {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.said.as_deref(), Some("503 Service Unavailable"))
        }
        other => panic!("the store's answer was {other:?}"),
    }
    let chain = world.fakes.ledger.chain(&stable()).unwrap().claims;
    assert_eq!(
        chain.iter().map(Envelope::digest).collect::<Vec<_>>(),
        [claim]
    );
    assert_eq!(claims_of(&world, &second, ClaimKind::Promotion), []);
    let json = answer_json(&asked(&world, &ask(to("0.2.0"))));
    assert_eq!(json["value"]["asked"], "there", "{json}");
    assert_eq!(json["value"]["store"]["answer"], "ok", "{json}");
}

#[test]
fn a_claim_missing_from_the_store_is_attached_by_the_next_promotion() {
    let Two {
        world,
        first,
        second,
    } = two();
    world.fakes.store.fault(
        StoreOp::Attach,
        Fault::Unreadable("503 Service Unavailable".into()),
        Times::Once,
    );
    let (one, store) = moved(promoted(&world, &ask(to("0.1.0"))));
    assert!(store.is_err());
    assert_eq!(claims_of(&world, &first, ClaimKind::Promotion), []);
    let appends = world.fakes.ledger.calls().len();
    let (two, store) = moved(promoted(&world, &ask(to("0.2.0"))));
    assert_eq!(
        store,
        Ok(Mirrored {
            attached: vec![one.clone(), two.clone()],
            name: Followed::LostRace {
                found: None,
                to: second.clone()
            },
        })
    );
    assert_eq!(claims_of(&world, &first, ClaimKind::Promotion), [one]);
    assert_eq!(claims_of(&world, &second, ClaimKind::Promotion), [two]);
    assert_eq!(
        world.fakes.ledger.calls()[appends..]
            .iter()
            .filter(|c| c.op == LedgerOp::Append)
            .count(),
        1,
        "the ledger was written but for the new promotion"
    );
}

#[test]
fn mirror_moves_the_channels_name_back_from_another_writers_index() {
    let Two {
        world,
        first,
        second,
    } = two();
    claim_of(promoted(&world, &ask(to("0.2.0"))));
    world
        .fakes
        .store
        .name(&channel_name(&stable()), &first, Some(&second))
        .unwrap();
    let appends = world.fakes.ledger.calls().len();
    assert_eq!(
        mirror(&world.fakes.store, &world.fakes.ledger, &stable()),
        Ok(Mirrored {
            attached: vec![],
            name: Followed::LostRace {
                found: Some(first),
                to: second.clone()
            },
        })
    );
    assert_eq!(
        world.fakes.store.resolve(&channel_name(&stable())),
        Ok(second)
    );
    assert!(!world.fakes.ledger.calls()[appends..]
        .iter()
        .any(|c| c.op == LedgerOp::Append));
}

// Requirement: An empty channel as last read says when

#[test]
fn an_empty_channel_read_as_last_read_says_when_and_with_the_ledgers_words() {
    let ledger = FakeLedger::new();
    assert_eq!(
        channel(&ledger, &stable()),
        Ok(Channel::Empty { read: Read::Source })
    );
    ledger.unreachable("fatal: unable to access");
    let answer = channel(&ledger, &stable());
    let Ok(Channel::Empty {
        read: Read::Kept { at, said },
    }) = &answer
    else {
        panic!("an empty channel as last read answered {answer:?}")
    };
    assert_eq!(said, "fatal: unable to access");
    assert_eq!(
        serde_json::to_value(answer.as_ref().unwrap()).unwrap(),
        json!({ "state": "empty", "read": { "kept": { "at": at, "said": said } } })
    );
    assert_eq!(
        serde_json::to_value(Channel::Empty { read: Read::Source }).unwrap(),
        json!({ "state": "empty", "read": "source" })
    );
}

// Requirement: A channel is read from the ledger alone

#[test]
fn a_channel_never_promoted_is_empty_and_the_store_is_asked_nothing() {
    let store = FakeStore::new();
    let ledger = FakeLedger::new();
    assert_eq!(
        channel(&ledger, &stable()),
        Ok(Channel::Empty { read: Read::Source })
    );
    assert_eq!(store.calls().len(), 0);
}

#[test]
fn a_channel_is_read_with_its_head_and_chain_from_the_ledger_alone() {
    let Two {
        world,
        first,
        second,
    } = two();
    let (one, _) = moved(promoted(&world, &ask(to("0.1.0"))));
    let (two, _) = moved(promoted(&world, &ask(to("0.2.0"))));
    let before = world.fakes.store.calls().len();
    let Ok(Channel::At { head, chain, read }) = channel(&world.fakes.ledger, &stable()) else {
        panic!("stable is not at a version")
    };
    assert_eq!(read, Read::Source);
    assert_eq!(head.to.index, second);
    assert_eq!(head.from.map(|f| f.index), Some(first.clone()));
    assert_eq!(
        chain
            .iter()
            .map(|(d, p)| (d.clone(), p.to.index.clone()))
            .collect::<Vec<_>>(),
        [(one, first), (two.clone(), second)]
    );
    assert_eq!(
        world.fakes.store.calls().len(),
        before,
        "the store was asked"
    );

    world.fakes.ledger.unreachable("ref unreadable");
    let Ok(Channel::At { read, chain, .. }) = channel(&world.fakes.ledger, &stable()) else {
        panic!("stable read as last read is not at a version")
    };
    assert!(matches!(read, Read::Kept { said, .. } if said == "ref unreadable"));
    assert_eq!(chain.last().map(|(d, _)| d.clone()), Some(two));
    let json = serde_json::to_value(channel(&world.fakes.ledger, &stable()).unwrap()).unwrap();
    assert_eq!(json["state"], "at", "{json}");
    assert_eq!(json["head"]["to"]["version"], "0.2.0", "{json}");
}

#[test]
fn a_chain_whose_claim_is_no_promotion_is_unreadable_naming_it() {
    let ledger = FakeLedger::new();
    let theirs = sealed(b"not a promotion");
    ledger.append(&stable(), &theirs, None).unwrap();
    match channel(&ledger, &stable()) {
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

/// A report of `environment` on `index`, as the host that applied it
/// observed it, signed by `signer` and attached to the index; its
/// envelope's digest.
fn report_on(world: &World, index: &Digest, signer: &str, environment: &str) -> Digest {
    let theirs = FakeSigner::new();
    let id = SignerId::new(signer);
    theirs.hold(&id);
    let claim = Reported {
        environment: EnvironmentName::new(environment),
        component: ComponentName::new("lib"),
        channel: ChannelName::new("stable"),
        version: Version::new("0.2.0"),
        index: index.clone(),
        runs: index.clone(),
        converged_at: "2026-11-05T09:00:00Z".into(),
        at: AT,
    }
    .claim(world.head.clone());
    let envelope = theirs.sign(&claim, &id).unwrap();
    world.fakes.store.attach(index, &envelope).unwrap();
    envelope.digest()
}

/// A policy requiring the gate's acceptance, a review by `desk`, which
/// may claim reviews alone, and a report of `first` by `reporters`.
fn after_first(reporters: Vec<NamedSigner>) -> Required {
    Required::Channel {
        claims: vec![
            wanted(ClaimKind::Review, vec![named("desk", &[ClaimKind::Review])]),
            RequiredClaim {
                kind: ClaimKind::Report,
                check: None,
                environment: Some(EnvironmentName::new("first")),
                signers: reporters,
                asked_of: AskedOf::Every,
            },
        ],
        bound_to: Some(ChannelName::new("stable")),
        promoted_by: vec![gate(), builder()],
        approvers: Approvers::NoneNamed(vec![world::chuck()]),
    }
}

fn deployer() -> NamedSigner {
    named(DEPLOYER, &[ClaimKind::Report])
}

/// The refusal of a report of `first` the policy lets `signers` make.
fn no_report_of_first(signers: &[&str]) -> Why {
    Why::Wanting {
        kind: ClaimKind::Report,
        check: None,
        environment: Some(EnvironmentName::new("first")),
        signers: signers.iter().map(|s| SignerId::new(*s)).collect(),
    }
}

/// `second`'s index under review by `desk`, as the policy requires.
/// The one check of a move judging `required` of 0.2.0 at `index`, as
/// read from a chain, with no name resolved: the claims that satisfied it.
fn judged_at(world: &World, required: &Required, index: &Digest) -> SeamResult<Vec<Digest>> {
    let seams = world.fakes.seams();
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
            counted: &[],
        },
        required,
    )?
    .1
    .counted()
}

fn reviewed() -> Two {
    let two = two();
    attach(
        &two.world,
        &two.second,
        "desk",
        ClaimKind::Review,
        json!({}),
    );
    two
}

#[test]
fn a_report_of_the_environment_required_by_a_signer_that_may_report_counts() {
    let Two { world, second, .. } = reviewed();
    let report = report_on(&world, &second, DEPLOYER, "first");
    let satisfied = judged_at(&world, &after_first(vec![deployer()]), &second).unwrap();
    assert_eq!(satisfied.len(), 2, "{satisfied:?}");
    assert_eq!(satisfied.last(), Some(&report));
    assert_eq!(claims_of(&world, &second, ClaimKind::Report), [report]);
}

#[test]
fn a_report_of_another_environment_is_refused_naming_the_environment_required() {
    let Two { world, second, .. } = reviewed();
    report_on(&world, &second, DEPLOYER, "second");
    assert_eq!(
        refused(judged_at(&world, &after_first(vec![deployer()]), &second)),
        no_report_of_first(&[DEPLOYER])
    );
}

#[test]
fn a_report_on_another_index_than_the_one_judged_does_not_count() {
    let Two {
        world,
        first,
        second,
    } = reviewed();
    report_on(&world, &first, DEPLOYER, "first");
    assert_eq!(
        refused(judged_at(&world, &after_first(vec![deployer()]), &second)),
        no_report_of_first(&[DEPLOYER])
    );
}

#[test]
fn a_report_by_a_signer_that_may_not_report_stays_attached_and_counts_for_nothing() {
    let Two { world, second, .. } = reviewed();
    let theirs = report_on(&world, &second, "desk", "first");
    assert_eq!(
        refused(judged_at(&world, &after_first(vec![deployer()]), &second)),
        no_report_of_first(&[DEPLOYER])
    );
    let listed = named("desk", &[ClaimKind::Review]);
    assert_eq!(
        refused(judged_at(&world, &after_first(vec![listed]), &second)),
        no_report_of_first(&["desk"]),
        "a signer listed for a report whose kinds lack it counted"
    );
    assert_eq!(claims_of(&world, &second, ClaimKind::Report), [theirs]);
}

#[test]
fn a_report_requirement_naming_no_signer_is_refused_naming_it_whatever_is_attached() {
    let Two { world, second, .. } = reviewed();
    report_on(&world, &second, DEPLOYER, "first");
    let why = refused(judged_at(&world, &after_first(vec![]), &second));
    assert_eq!(why, no_report_of_first(&[]));
    assert!(why.to_string().contains("no report of first"), "{why}");
}

// Requirement: A move brings a chain the store lacks before its first append

/// `stable`'s promotion to `to` from `from`, after `predecessor`, of
/// `asker`'s kind, none where it names none, signed by `signer` holding
/// `as`, as a gate before the drive's store made it.
fn attached_promotion(
    world: &World,
    signer: &FakeSigner,
    (as_, asker): (&str, Option<Asker>),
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
        asked_by: Some(SignerId::new(as_)),
        asker,
        cause: None,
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
        &chucks_device(),
        (world::CHUCK, Some(Asker::Person)),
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
        world.fakes.ledger.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
    let claim = claim_of(promoted(&world, &ask(to("0.2.0"))));
    let chain = world.fakes.ledger.chain(&stable()).unwrap().claims;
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
        ("laptop", Some(Asker::Person)),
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
            .ledger
            .calls()
            .iter()
            .any(|c| c.op == LedgerOp::Append),
        "the keeper was appended to"
    );
}

#[test]
fn an_attached_persons_move_a_key_signed_refuses_the_walk_as_no_members_and_appends_nothing() {
    let Two { world, first, .. } = two();
    world.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![gate(), builder()],
            approvers: Approvers::Named(vec![
                world::chuck(),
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
        ("desk", Some(Asker::Person)),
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
    assert_eq!(appended(&world), 0, "the keeper was appended to");
    assert!(matches!(
        world.fakes.ledger.chain(&stable()),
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
        (GATE, Some(Asker::Person)),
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
                    (GATE, Some(Asker::Person)),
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
        .ledger
        .calls()
        .iter()
        .any(|c| c.op == LedgerOp::Append));
}

#[test]
fn an_attached_chain_whose_claims_name_no_askers_kind_refuses_the_promotion_naming_the_first() {
    let Two {
        world,
        first,
        second,
    } = two();
    let to_first = attached_promotion(
        &world,
        &world.fakes.signer,
        (GATE, None),
        ("0.1.0", &first),
        None,
        None,
    );
    let to_second = attached_promotion(
        &world,
        &world.fakes.signer,
        (GATE, None),
        ("0.2.0", &second),
        Some(("0.1.0", &first)),
        Some(to_first.digest()),
    );
    world.fakes.store.attach(&first, &to_first).unwrap();
    world.fakes.store.attach(&second, &to_second).unwrap();
    world
        .fakes
        .store
        .name(&channel_name(&stable()), &second, None)
        .unwrap();
    let (before, refusals) = (counts(&world), world.fakes.ledger.refusals_recorded().len());
    let answer = promoted(&world, &ask(to("0.1.0")));
    let words = answer.as_ref().unwrap_err().to_string();
    assert_eq!(
        refused(answer),
        Why::NoAskersKind {
            channel: stable(),
            claim: to_first.digest(),
            signer: Some(SignerId::new(GATE)),
        }
    );
    assert!(
        words.contains(to_first.digest().as_str())
            && words.contains(GATE)
            && words.contains("names no asker's kind"),
        "{words}"
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert_eq!(appended(&world), 0, "the keeper was appended to");
    let recorded = world.fakes.ledger.refusals_recorded()[refusals..].to_vec();
    let [recorded] = <[_; 1]>::try_from(recorded).unwrap();
    assert_eq!(recorded.act, Act::Promote);
    assert_eq!(recorded.channel, Some(ChannelName::new("stable")));
}

/// `stable`'s name in the store at `first`, which carries the gate's
/// promotion to 0.1.0 as attached before the drive's store, the keeper
/// holding none of `stable`: that promotion.
fn attached_at_first(world: &World, first: &Digest) -> Envelope {
    let attached = attached_promotion(
        world,
        &chucks_device(),
        (world::CHUCK, Some(Asker::Person)),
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
        .ledger
        .calls()
        .iter()
        .filter(|c| c.op == LedgerOp::Append)
        .count()
}

#[test]
fn a_promotion_refused_or_absent_after_the_walk_brings_nothing_into_the_keeper() {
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
    assert_eq!(appended(&world), 0, "the keeper was appended to");
    assert!(matches!(
        world.fakes.ledger.chain(&stable()),
        Err(SeamError::Absent(_))
    ));
}

#[test]
fn a_move_asked_to_where_the_attached_chain_is_answers_there_and_brings_the_chain() {
    let Two { world, first, .. } = two();
    let attached = attached_at_first(&world, &first);
    let answer = asked(&world, &ask(to("0.1.0")));
    let Ok(Asked::There { at, .. }) = &answer else {
        panic!("a move asked to where stable is answered {answer:?}")
    };
    assert_eq!(at.index, first);
    assert_eq!(
        world.fakes.ledger.chain(&stable()).unwrap().claims,
        [attached],
        "the keeper does not hold the chain the store's claims project"
    );
}

// Requirement: A move is told before it is appended

/// What `stable`'s refused promotion to 0.2.0 left: nothing appended,
/// attached or moved, and one refusal of the act `promote` recorded.
fn nothing_appended(world: &World, before: (usize, usize, usize), refusals: usize) {
    assert_eq!(writes_since(world, before), Vec::<String>::new());
    assert!(
        world.fakes.ledger.chain(&stable()).is_err(),
        "stable's chain holds a refused move"
    );
    assert!(world.fakes.store.resolve(&channel_name(&stable())).is_err());
    let recorded = world.fakes.ledger.refusals_recorded()[refusals..].to_vec();
    let [recorded] = <[_; 1]>::try_from(recorded).unwrap();
    assert_eq!(recorded.act, Act::Promote);
    assert_eq!(recorded.channel, Some(ChannelName::new("stable")));
}

/// The move `ask` asks, signed as `chuck` on `device`, and recorded.
fn recorded_from(world: &World, ask: &PromoteAsk, device: &FakeSigner) -> SeamResult<Promoted> {
    let signed = world::signed_on(&asked(world, ask).unwrap(), device, world::CHUCK);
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

/// A device holding `chuck`.
fn chucks_device() -> FakeSigner {
    let device = FakeSigner::new();
    device.hold(&SignerId::new(world::CHUCK));
    device
}

#[test]
fn a_move_signed_with_a_key_the_members_listing_does_not_name_appends_nothing() {
    let Two { world, .. } = two();
    let device = chucks_device();
    device.stray(&SignerId::new(world::CHUCK));
    let (before, refusals) = (counts(&world), world.fakes.ledger.refusals_recorded().len());
    assert_eq!(
        refused(recorded_from(&world, &ask(to("0.2.0")), &device)),
        Why::NotApprover {
            channel: stable(),
            asker: SignerId::new(world::CHUCK),
            approvers: vec![SignerId::new(world::CHUCK)],
        }
    );
    nothing_appended(&world, before, refusals);
}

#[test]
fn a_persons_move_signed_in_a_ci_jobs_run_appends_nothing() {
    let Two { world, .. } = two();
    let dev = Branch::new("dev");
    let device = chucks_device();
    device.in_run(&SignerId::new(world::CHUCK), Some(&dev));
    let (before, refusals) = (counts(&world), world.fakes.ledger.refusals_recorded().len());
    let Why::PersonInRun { signer, ran } =
        refused(recorded_from(&world, &ask(to("0.2.0")), &device))
    else {
        panic!("a person's move signed in a run was refused for another reason")
    };
    assert_eq!(
        (signer, ran.branch),
        (SignerId::new(world::CHUCK), Some(dev))
    );
    nothing_appended(&world, before, refusals);
}
