//! The gate's judgment of a version published in the test, under the
//! policy for acceptance at the branch's landed head, and the channels
//! that follow each publish.

use crate::common;
use crate::world;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::common::Fixture;
use crate::world::{build_of, version_of, World, HOST, LANDING};
use serde_json::json;
use timber_core::{
    accept, answer_json, channel, following, promote, AcceptAsk, Channel, Followed, Judged, Moved,
    PromoteAsk, Promoted, Published, To, ToldBy, WhyWanting,
};
use timber_fakes::{
    FakeLedger, FakeSigner, Fakes, Fault, LedgerOp, PolicyOp, SignerOp, StoreOp, Times,
};
use timber_seams::{
    channel_name, Act, Approvers, Artifact, ArtifactMeta, AskedOf, Audience, Branch, Chain,
    ChannelId, ChannelName, Check, Claim, ClaimKind, ComponentName, Digest, Ecosystem,
    EcosystemName, Envelope, Held, IndexMeta, Ledger, Manifest, Name, NamedSigner, Outcome,
    Promotion, Put, Required, RequiredClaim, Revision, Satisfied, Seam, SeamError, SeamResult,
    Seams, Signer, SignerId, Source, Store, Version, Why, REPOSITORY_COMPONENT,
};

/// The identity the gate signs as, held by a signer of its own beside
/// the host's.
const GATE: &str = "gate";

/// The moment every judgment here is made at.
const WHEN: u64 = 1_767_225_600;

fn named(id: &str, kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: checks.iter().map(|c| Check::new(*c)).collect(),
    }
}

fn provenance_from(signer: NamedSigner) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        environment: None,
        signers: vec![signer],
        asked_of: AskedOf::Every,
    }
}

/// A verdict of `check` from `signer`, asked of built artifacts alone
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
fn verdict_from(signer: NamedSigner, check: &str) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new(check)),
        environment: None,
        signers: vec![signer],
        asked_of: AskedOf::Built,
    }
}

/// A review from the reviewer, asked of built artifacts alone
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
fn a_review() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Review,
        check: None,
        environment: None,
        signers: vec![named("reviewer", &[ClaimKind::Review], &[])],
        asked_of: AskedOf::Built,
    }
}

/// Acceptance requires the host's provenance of every artifact and the
/// landing's verdict of `test` of built artifacts alone.
fn acceptance() -> Required {
    Required::Acceptance {
        claims: vec![
            provenance_from(named(HOST, &[ClaimKind::Provenance], &[])),
            verdict_from(named(LANDING, &[ClaimKind::Verdict], &["test"]), "test"),
        ],
    }
}

/// Acceptance requires the host's provenance alone.
fn provenance_only() -> Required {
    Required::Acceptance {
        claims: vec![provenance_from(named(HOST, &[ClaimKind::Provenance], &[]))],
    }
}

/// The channel `name` of `component`, as the world declares components.
fn of(component: &str, name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
}

/// `lib`'s `beta`.
fn beta() -> ChannelId {
    of("lib", "beta")
}

/// The gate's signer, as a channel's policy names it among its
/// promoters (offering-is-never-trusting).
fn the_gate() -> NamedSigner {
    named(GATE, &[ClaimKind::Acceptance], &[])
}

/// The gate's acceptance, which `beta` requires.
fn from_gate() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Acceptance,
        check: None,
        environment: None,
        signers: vec![named(GATE, &[ClaimKind::Acceptance], &[])],
        asked_of: AskedOf::Every,
    }
}

/// `channel` follows each publish, requires `claims`, and is promoted by
/// `promoted_by` (offering-is-never-trusting).
fn following_requires(
    world: &World,
    channel: &ChannelId,
    claims: Vec<RequiredClaim>,
    promoted_by: Vec<NamedSigner>,
) {
    world.fakes.policy.require(
        Audience::Channel(channel.clone()),
        Required::Channel {
            claims,
            bound_to: None,
            approvers: Approvers::NoneNamed(promoted_by.clone()),
            promoted_by,
        },
    );
    world.fakes.policy.follows(channel, false);
}

/// `beta` follows each publish, requires `claims`, and is promoted by
/// the gate.
fn beta_requires(world: &World, claims: Vec<RequiredClaim>) {
    following_requires(world, &beta(), claims, vec![the_gate()]);
}

/// A world whose `lib` was published at its head, each output's build
/// carrying the landing's passing `test` and `lint`, under `required`.
fn published_under(required: Required) -> (World, Published) {
    published_in(World::new(), required)
}

/// `published_in`, the policy naming the gate's identity for acceptance
/// through a channel that requires it and moves by promotion alone, as
/// the givens' channels name the gate
/// (only-the-gate-accepts-or-promotes).
fn published_in(world: World, required: Required) -> (World, Published) {
    world.fakes.policy.require(
        Audience::Channel(of("lib", "gated")),
        Required::Channel {
            claims: vec![from_gate()],
            bound_to: None,
            promoted_by: vec![the_gate()],
            approvers: Approvers::NoneNamed(vec![the_gate()]),
        },
    );
    offered_in(world, required)
}

/// A world whose `lib` was published at its head under `required`, as
/// [`published_in`], and whose policy names the gate for nothing else.
fn offered_in(world: World, required: Required) -> (World, Published) {
    for o in ["lib-pack", "lib-docs"] {
        let build = build_of(o, &world.head);
        world.verdict("test", &build, Outcome::Pass, LANDING);
        world.verdict("lint", &build, Outcome::Pass, LANDING);
    }
    world.fakes.policy.require(Audience::Acceptance, required);
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    (world, published)
}

fn ask(version: &str, told: ToldBy) -> AcceptAsk {
    AcceptAsk {
        branch: Branch::new("main"),
        component: Some(ComponentName::new("lib")),
        version: Version::new(version),
        told,
        gate: SignerId::new(GATE),
        when: WHEN,
    }
}

/// Told by `published`, a publish's answer naming the index it offered.
fn told(published: &Published) -> ToldBy {
    let (_, index) = version_of(published);
    ToldBy::Publish {
        index: index.clone(),
    }
}

/// The world's fakes bound, with a signer of its own holding each of
/// `holding` after the host's.
fn holding(world: &World, holding: &[&str]) -> Seams {
    let mut seams = world.fakes.seams();
    for id in holding {
        let signer = FakeSigner::new();
        signer.hold(&SignerId::new(*id));
        seams.signers.push(Box::new(signer));
    }
    seams
}

/// The gate's judgment of `ask`, the gate's identity at hand.
fn judged(world: &World, ask: &AcceptAsk) -> SeamResult<Judged> {
    accept(&holding(world, &[GATE]), &world.history(), ask)
}

/// Every write the store and the ledger were asked, and every signature
/// the host's signer was asked, since the counts `before`.
fn acts_since(world: &World, before: (usize, usize, usize)) -> Vec<String> {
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

// Requirement: The gate judges a version by its index's digest

#[test]
fn each_answer_renders_in_the_one_form_naming_the_index_and_both_revisions() {
    let (index, revision, head) = (
        Digest::of(b"index"),
        Revision::new("4f2a9c1"),
        Revision::new("7b3e0d2"),
    );
    let wanting = RequiredClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new("test")),
        environment: None,
        signers: vec![],
        asked_of: AskedOf::Every,
    };
    let promotion = Digest::of(b"promotion");
    let accepted: SeamResult<Judged> = Ok(Judged::Accepted {
        component: ComponentName::new("lib"),
        version: Version::new("0.2.0"),
        index: index.clone(),
        revision: revision.clone(),
        policy_at: head.clone(),
        acceptance: Digest::of(b"acceptance"),
        already: false,
        one_host: false,
        channels: vec![
            (
                beta(),
                Ok(Moved::Promoted {
                    from: None,
                    to: index.clone(),
                    promotion: promotion.clone(),
                    name: Followed::Moved { to: index.clone() },
                }),
            ),
            (
                of("lib", "edge"),
                Ok(Moved::Held {
                    artifact: Digest::of(b"artifact"),
                    wanting: wanting.clone(),
                    why: WhyWanting::Missing,
                    unrecorded: None,
                }),
            ),
            (
                ChannelId::new(None, ChannelName::new("next")),
                Err(SeamError::refused(
                    &Source::new(Seam::Ledger, "bound"),
                    Why::NotHead {
                        head: Some(promotion.clone()),
                    },
                    None,
                )),
            ),
        ],
    });
    let json = answer_json(&accepted);
    assert_eq!(json["answer"], "ok");
    let value = &json["value"];
    assert_eq!(value["judged"], "accepted");
    assert_eq!(value["index"], index.as_str());
    assert_eq!(value["revision"], revision.as_str());
    assert_eq!(value["policy_at"], head.as_str());
    let channels = value["channels"].as_array().unwrap();
    assert_eq!(
        channels[0]["channel"],
        json!({ "component": "lib", "name": "beta" })
    );
    assert_eq!(
        channels[2]["channel"],
        json!({ "component": null, "name": "next" })
    );
    assert_eq!(channels[0]["answer"], "ok");
    assert_eq!(channels[0]["value"]["moved"], "promoted");
    assert_eq!(channels[0]["value"]["promotion"], promotion.as_str());
    assert_eq!(channels[1]["value"]["moved"], "held");
    assert_eq!(channels[1]["value"]["why"], "missing");
    assert_eq!(channels[2]["answer"], "refused");
    assert_eq!(
        channels[2]["refused"]["why"],
        json!({ "not_head": { "head": promotion.as_str() } })
    );

    let refused: SeamResult<Judged> = Ok(Judged::Refused {
        component: ComponentName::new("lib"),
        version: Version::new("0.2.0"),
        index: index.clone(),
        revision: revision.clone(),
        policy_at: head.clone(),
        artifact: Digest::of(b"artifact"),
        wanting,
        why: WhyWanting::Expired {
            signer: SignerId::new("landing"),
        },
        unrecorded: None,
    });
    let value = &answer_json(&refused)["value"];
    assert_eq!(value["judged"], "refused");
    assert_eq!(value["index"], index.as_str());
    assert_eq!(value["revision"], revision.as_str());
    assert_eq!(value["policy_at"], head.as_str());
    assert_eq!(value["wanting"]["kind"], "verdict");
    assert_eq!(value["why"], json!({ "expired": { "signer": "landing" } }));
}

#[test]
fn the_answer_names_the_index_the_name_resolves_to_and_reads_nothing_before() {
    let (world, published) = published_under(provenance_only());
    let (_, index) = version_of(&published);
    let before = world.fakes.store.calls().len();
    let Ok(Judged::Accepted {
        index: judged,
        revision,
        policy_at,
        ..
    }) = judged(&world, &ask("0.2.0", ToldBy::Asked))
    else {
        panic!("the version was not accepted")
    };
    assert_eq!(&judged, index);
    assert_eq!(revision, world.head);
    assert_eq!(policy_at, world.head);
    let ops: Vec<StoreOp> = world.fakes.store.calls()[before..]
        .iter()
        .map(|c| c.op)
        .collect();
    assert_eq!(ops[0], StoreOp::Resolve, "{ops:?}");
}

#[test]
fn a_declared_components_version_is_accepted_by_its_component_and_tag() {
    let (world, published) = published_under(provenance_only());
    let (_, index) = version_of(&published);
    let names = world.fakes.store.contents().names;
    assert_eq!(names.get(&Name::new("lib:lib-v0.2.0")), Some(index));
    assert!(!names.contains_key(&Name::new("lib-v0.2.0")), "{names:?}");
    let before = world.fakes.store.calls().len();
    let Ok(Judged::Accepted { index: judged, .. }) = judged(&world, &ask("0.2.0", ToldBy::Asked))
    else {
        panic!("the version was not accepted")
    };
    assert_eq!(&judged, index);
    assert_eq!(
        world::resolved_since(&world.fakes.store, before),
        ["lib:lib-v0.2.0"]
    );
}

#[test]
fn told_the_index_the_name_resolves_to_the_gate_judges_it() {
    let (world, published) = beta_world();
    let (_, index) = version_of(&published);
    let answer = judged(&world, &ask("0.2.0", told(&published)));
    let Ok(Judged::Accepted {
        index: judged,
        channels,
        ..
    }) = answer
    else {
        panic!("the version a publish told of was not accepted: {answer:?}")
    };
    assert_eq!(&judged, index);
    assert_eq!(channels.len(), 1, "{channels:?}");
    acceptance_by(&world, index, GATE);
}

#[test]
fn told_an_index_the_name_does_not_resolve_to_is_unreadable_naming_both_and_writes_nothing() {
    let (world, published) = beta_world();
    let (_, index) = version_of(&published);
    let other = Digest::of(b"an index the publish did not offer");
    let claims_before = world.fakes.store.claims_of(index).unwrap().len();
    let before = counts(&world);

    let answer = judged(
        &world,
        &ask(
            "0.2.0",
            ToldBy::Publish {
                index: other.clone(),
            },
        ),
    );
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("a told index the name does not resolve to was answered {answer:?}")
    };
    assert_eq!(u.source.seam, Seam::Store);
    assert!(u.what.contains("lib-v0.2.0"), "{}", u.what);
    let said = u.said.unwrap_or_default();
    assert!(said.contains(index.as_str()), "{said}");
    assert!(said.contains(other.as_str()), "{said}");

    let read: Vec<StoreOp> = world.fakes.store.calls()[before.0..]
        .iter()
        .map(|c| c.op)
        .collect();
    assert_eq!(read, [StoreOp::Resolve], "more than the name was read");
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
    assert_eq!(keeper_asked(&world), Vec::<String>::new());
    assert_eq!(
        world.fakes.store.claims_of(index).unwrap().len(),
        claims_before
    );
    assert_eq!(named_at(&world, &beta()), None);
}

#[test]
fn a_version_never_offered_is_absent_naming_its_tag_and_nothing_is_written() {
    let (world, _) = published_under(provenance_only());
    let before = counts(&world);
    let Err(SeamError::Absent(a)) = judged(&world, &ask("9.9.9", ToldBy::Asked)) else {
        panic!("a version never offered was judged")
    };
    assert!(a.what.contains("lib-v9.9.9"), "{}", a.what);
    assert_eq!(a.source.seam, Seam::Store);
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
}

// Requirement: The policy is read at the governed branch's landed head

#[test]
fn a_branch_head_not_landed_is_refused_and_nothing_is_read_of_the_policy_or_written() {
    let (world, _) = published_under(provenance_only());
    let later = world.repo.touch("feat: lib again", &["crates/lib"]);
    let (before, policy) = (counts(&world), world.fakes.policy.calls().len());
    let Err(SeamError::Refused(r)) = judged(&world, &ask("0.2.0", ToldBy::Asked)) else {
        panic!("a head the landing has not landed was judged")
    };
    assert_eq!(
        r.why,
        Why::NotLanded {
            branch: Branch::new("main"),
            revision: later,
        }
    );
    assert_eq!(world.fakes.policy.calls().len(), policy);
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
}

#[test]
fn a_policy_landed_after_the_publish_is_the_one_read() {
    let (world, _) = published_under(provenance_only());
    let later = world.repo.touch("chore: stricter", &["docs"]);
    world.fakes.landing.land(&world.main, &later);
    let review = a_review();
    world.fakes.policy.require_at(
        &later,
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![
                provenance_from(named(HOST, &[ClaimKind::Provenance], &[])),
                review.clone(),
            ],
        },
    );
    let before = (counts(&world), world.fakes.policy.calls().len());
    let Ok(Judged::Refused {
        revision,
        policy_at,
        wanting,
        why,
        ..
    }) = judged(&world, &ask("0.2.0", ToldBy::Asked))
    else {
        panic!("the version was not refused under the later policy")
    };
    assert_eq!(revision, world.head);
    assert_eq!(policy_at, later);
    assert_eq!(wanting, review);
    assert_eq!(why, WhyWanting::Missing);
    // The declarations are the landed head's; every policy the judgment
    // reads is the later revision's.
    let asked: Vec<_> = world.fakes.policy.calls()[before.1..]
        .iter()
        .filter(|c| c.op != PolicyOp::Declarations)
        .cloned()
        .collect();
    assert!(!asked.is_empty());
    for call in asked {
        assert_eq!(call.op, PolicyOp::PolicyFor);
        assert_eq!(call.given["revision"], later.as_str(), "{:?}", call.given);
    }
    assert_eq!(acts_since(&world, before.0), Vec::<String>::new());
}

// Requirement: The gate judges only a landed revision's version

#[test]
fn a_version_whose_revision_did_not_land_is_refused_naming_it_and_nothing_is_attached() {
    let world = World::new();
    world
        .fakes
        .policy
        .require(Audience::Acceptance, provenance_only());
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    version_of(&published);
    let later = world.repo.touch("feat: lib again", &["crates/lib"]);
    let landing = timber_fakes::FakeLanding::new();
    landing.land(&world.main, &later);
    let mut seams = holding(&world, &[GATE]);
    seams.landing = Box::new(landing);
    let before = counts(&world);
    let Err(SeamError::Refused(r)) = accept(&seams, &world.history(), &ask("0.2.0", ToldBy::Asked))
    else {
        panic!("a version whose revision did not land was judged")
    };
    assert_eq!(
        r.why,
        Why::NotLanded {
            branch: Branch::new("main"),
            revision: world.head.clone(),
        }
    );
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
}

// Requirement: Each artifact is judged against each required claim in order

/// The artifacts a published answer names, in the index's order.
fn artifacts(published: &Published) -> Vec<Digest> {
    match published {
        Published::Version { artifacts, .. } => {
            artifacts.iter().map(|a| a.digest.clone()).collect()
        }
        Published::Unchanged { .. } => panic!("unchanged: {published:?}"),
    }
}

/// The notes a published answer names: their artifact's digest and the
/// envelope of the provenance the publisher attached to them
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
fn notes(published: &Published) -> (Digest, Digest) {
    match published {
        Published::Version {
            notes: Some(notes), ..
        } => (notes.digest.clone(), notes.claims[0].envelope.clone()),
        other => panic!("no notes: {other:?}"),
    }
}

/// The refusal a judgment answered: the artifact, the claim wanting and
/// why.
fn refusal(answer: SeamResult<Judged>) -> (Digest, RequiredClaim, WhyWanting) {
    match answer {
        Ok(Judged::Refused {
            artifact,
            wanting,
            why,
            ..
        }) => (artifact, wanting, why),
        other => panic!("the version was not refused: {other:?}"),
    }
}

#[test]
fn every_required_claim_found_accepts_the_version() {
    let (world, _) = published_under(acceptance());
    let answer = judged(&world, &ask("0.2.0", ToldBy::Asked));
    assert!(matches!(answer, Ok(Judged::Accepted { .. })), "{answer:?}");
}

#[test]
fn a_verdict_asked_of_built_artifacts_alone_is_never_asked_of_the_notes() {
    let (world, published) = published_under(acceptance());
    let (_, index) = version_of(&published);
    let (notes, provenance) = notes(&published);
    let on_notes: Vec<Digest> = world
        .fakes
        .store
        .claims_of(&notes)
        .unwrap()
        .iter()
        .map(Envelope::digest)
        .collect();
    assert_eq!(on_notes, std::slice::from_ref(&provenance));
    let notes_claim = Claim::from_envelope(&world.fakes.store.claims_of(&notes).unwrap()[0]);
    assert_eq!(notes_claim.map(|c| c.build), Some(None));

    let answer = judged(&world, &ask("0.2.0", ToldBy::Asked));
    assert!(matches!(answer, Ok(Judged::Accepted { .. })), "{answer:?}");
    let claim = acceptance_by(&world, index, GATE);
    let satisfied: Vec<&str> = claim.body["claims"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert!(satisfied.contains(&provenance.as_str()), "{satisfied:?}");
    // Each output's provenance and verdict, and of the notes their
    // provenance alone.
    assert_eq!(satisfied.len(), 5, "{satisfied:?}");
}

#[test]
fn a_verdict_from_a_signer_the_policy_does_not_name_refuses_and_stays_attached() {
    let world = World::new();
    for o in ["lib-pack", "lib-docs"] {
        world.verdict("test", &build_of(o, &world.head), Outcome::Pass, "stranger");
    }
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let first = &artifacts(&published)[0];
    let held = world.fakes.store.claims_of(first).unwrap();

    let (artifact, wanting, why) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(&artifact, first);
    assert_eq!(wanting.kind, ClaimKind::Verdict);
    assert_eq!(why, WhyWanting::Missing);
    assert_eq!(world.fakes.store.claims_of(first).unwrap(), held);
}

#[test]
fn a_verdict_from_a_signer_beyond_its_reach_does_not_count() {
    let world = World::new();
    for o in ["lib-pack", "lib-docs"] {
        world.verdict("test", &build_of(o, &world.head), Outcome::Pass, HOST);
    }
    let host = named(HOST, &[ClaimKind::Provenance], &[]);
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![provenance_from(host.clone()), verdict_from(host, "test")],
        },
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, wanting, why) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(wanting.kind, ClaimKind::Verdict);
    assert_eq!(why, WhyWanting::Missing);
}

#[test]
fn a_provenance_naming_another_revision_does_not_count() {
    let (world, published) = published_under(provenance_only());
    let builder = FakeSigner::new();
    builder.hold(&SignerId::new("builder"));
    let every = || {
        artifacts(&published)
            .into_iter()
            .chain([notes(&published).0])
    };
    for artifact in every() {
        let held = world.fakes.store.claims_of(&artifact).unwrap();
        let claim = Claim {
            revision: Revision::new("0".repeat(40)),
            ..Claim::from_envelope(&held[0]).unwrap()
        };
        let other = builder.sign(&claim, &SignerId::new("builder")).unwrap();
        world.fakes.store.attach(&artifact, &other).unwrap();
    }
    let required = provenance_from(named("builder", &[ClaimKind::Provenance], &[]));
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![required.clone()],
        },
    );
    let (artifact, wanting, why) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(wanting, required);
    assert_eq!(why, WhyWanting::Missing);

    for artifact in every() {
        let held = world.fakes.store.claims_of(&artifact).unwrap();
        let claim = Claim::from_envelope(&held[0]).unwrap();
        let ours = builder.sign(&claim, &SignerId::new("builder")).unwrap();
        world.fakes.store.attach(&artifact, &ours).unwrap();
    }
    let answer = judged(&world, &ask("0.2.0", ToldBy::Asked));
    assert!(
        matches!(answer, Ok(Judged::Accepted { .. })),
        "the builder's provenance of the version's revision did not count: {answer:?}"
    );
}

// Requirement: An expired signer's claim does not count at acceptance

#[test]
fn a_provenance_from_an_expired_signer_refuses_naming_it() {
    let (world, published) = published_under(acceptance());
    world.fakes.signer.expire(&SignerId::new(HOST));
    let (artifact, wanting, why) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(wanting.kind, ClaimKind::Provenance);
    assert_eq!(
        why,
        WhyWanting::Expired {
            signer: SignerId::new(HOST)
        }
    );
}

// Requirement: A version is accepted or refused whole

#[test]
fn the_second_of_two_artifacts_wanting_refuses_the_version_whole_and_attaches_nothing() {
    let world = World::new();
    let pack = build_of("lib-pack", &world.head);
    world.verdict("test", &pack, Outcome::Pass, LANDING);
    world.verdict(
        "lint",
        &build_of("lib-docs", &world.head),
        Outcome::Pass,
        LANDING,
    );
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, index) = version_of(&published);
    let digests = artifacts(&published);
    let held: Vec<_> = std::iter::once(index)
        .chain(&digests)
        .map(|d| world.fakes.store.claims_of(d).unwrap())
        .collect();
    let before = counts(&world);

    let (artifact, wanting, why) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(artifact, digests[1]);
    assert_eq!(wanting.kind, ClaimKind::Verdict);
    assert_eq!(wanting.check, Some(Check::new("test")));
    assert_eq!(why, WhyWanting::Missing);
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
    let now: Vec<_> = std::iter::once(index)
        .chain(&digests)
        .map(|d| world.fakes.store.claims_of(d).unwrap())
        .collect();
    assert_eq!(now, held);
}

// Requirement: An independent rebuild is counted, never made

/// Acceptance requires the host's provenance and a rebuild of built
/// artifacts alone, which the host and a verifier may each claim.
fn rebuilt() -> (RequiredClaim, Required) {
    let rebuild = RequiredClaim {
        kind: ClaimKind::Rebuild,
        check: None,
        environment: None,
        signers: vec![
            named(HOST, &[ClaimKind::Provenance, ClaimKind::Rebuild], &[]),
            named("verifier", &[ClaimKind::Rebuild], &[]),
        ],
        asked_of: AskedOf::Built,
    };
    let required = Required::Acceptance {
        claims: vec![
            provenance_from(named(HOST, &[ClaimKind::Provenance], &[])),
            rebuild.clone(),
        ],
    };
    (rebuild, required)
}

/// A rebuild of each artifact by `signer`, saying the digests `matched`
/// or did not, attached beside it.
fn rebuild_by(world: &World, published: &Published, signer: &str, matched: bool) {
    let theirs = FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    for artifact in artifacts(published) {
        let claim = Claim {
            subject: artifact.clone(),
            kind: ClaimKind::Rebuild,
            revision: world.head.clone(),
            build: None,
            body: json!({ "matched": matched }),
        };
        let envelope = theirs.sign(&claim, &SignerId::new(signer)).unwrap();
        world.fakes.store.attach(&artifact, &envelope).unwrap();
    }
}

#[test]
fn a_rebuild_by_the_offering_host_does_not_count() {
    let (rebuild, required) = rebuilt();
    let (world, published) = published_under(required);
    rebuild_by(&world, &published, HOST, true);
    let (_, wanting, why) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(wanting, rebuild);
    assert_eq!(
        why,
        WhyWanting::Unmatched {
            signer: SignerId::new(HOST)
        }
    );
}

#[test]
fn a_rebuild_that_did_not_match_does_not_count_and_one_that_did_does() {
    let (rebuild, required) = rebuilt();
    let (world, published) = published_under(required);
    rebuild_by(&world, &published, "verifier", false);
    let (_, wanting, why) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(wanting, rebuild);
    assert_eq!(
        why,
        WhyWanting::Unmatched {
            signer: SignerId::new("verifier")
        }
    );

    rebuild_by(&world, &published, "verifier", true);
    let answer = judged(&world, &ask("0.2.0", ToldBy::Asked));
    assert!(matches!(answer, Ok(Judged::Accepted { .. })), "{answer:?}");
}

/// A store that hands every operation to the fake, first answering
/// `claims_of` where the hook says so and telling `on_name` of each name
/// move asked.
struct Hooked {
    inner: timber_fakes::FakeStore,
    claims_of: Box<dyn Fn(&Digest) -> Option<SeamResult<Vec<Envelope>>>>,
    on_name: Box<dyn Fn(&Name)>,
}

impl Hooked {
    fn over(inner: &timber_fakes::FakeStore) -> Hooked {
        Hooked {
            inner: inner.clone(),
            claims_of: Box::new(|_| None),
            on_name: Box::new(|_| ()),
        }
    }
}

impl Store for Hooked {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.inner.put_bytes(bytes)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.inner.put_artifact(manifest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.inner.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        (self.claims_of)(digest).unwrap_or_else(|| self.inner.claims_of(digest))
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        (self.on_name)(name);
        self.inner.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.inner.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.inner.read(digest)
    }
    fn versions(
        &self,
        ecosystem: &timber_seams::Ecosystem,
        name: &timber_seams::EcosystemName,
    ) -> SeamResult<Vec<timber_seams::Version>> {
        self.inner.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.inner.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        at: &timber_seams::Digest,
    ) -> SeamResult<()> {
        self.inner.remove_cache_entry(build, at)
    }
}

#[test]
fn claims_that_cannot_be_read_are_unreadable_naming_the_digest_with_the_stores_words() {
    let (world, published) = published_under(acceptance());
    let second = artifacts(&published)[1].clone();
    let mut seams = holding(&world, &[GATE]);
    let failing = second.clone();
    seams.store = Box::new(Hooked {
        claims_of: Box::new(move |digest| {
            (*digest == failing).then(|| {
                Err(SeamError::unreadable(
                    &Source::new(Seam::Store, "failing"),
                    format!("the claims of {digest}"),
                    Some("connection reset by peer".into()),
                ))
            })
        }),
        ..Hooked::over(&world.fakes.store)
    });
    let before = counts(&world);
    let Err(SeamError::Unreadable(u)) =
        accept(&seams, &world.history(), &ask("0.2.0", ToldBy::Asked))
    else {
        panic!("claims that cannot be read were answered")
    };
    assert!(u.what.contains(second.as_str()), "{}", u.what);
    assert_eq!(u.said.as_deref(), Some("connection reset by peer"));
    assert_eq!(u.source.seam, Seam::Store);
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
}

#[test]
fn a_name_that_resolves_to_no_index_is_unreadable_and_no_refusal() {
    let (world, published) = published_under(acceptance());
    let (_, index) = version_of(&published);
    let artifact = artifacts(&published)[0].clone();
    let tag = Name::new("lib:lib-v0.2.0");
    world
        .fakes
        .store
        .name(&tag, &artifact, Some(index))
        .unwrap();
    let Err(SeamError::Unreadable(u)) = judged(&world, &ask("0.2.0", ToldBy::Asked)) else {
        panic!("a name naming no index was judged")
    };
    assert!(u.what.contains(artifact.as_str()), "{}", u.what);
    assert!(u.what.contains("index"), "{}", u.what);
}

// Requirement: Acceptance attaches one claim and changes no bytes

#[test]
fn an_accepted_version_holds_one_more_claim_on_its_index_and_no_byte_changes() {
    let (world, published) = published_under(acceptance());
    let (_, index) = version_of(&published);
    let digests = artifacts(&published);
    let on_index = world.fakes.store.claims_of(index).unwrap();
    let on_artifacts: Vec<_> = digests
        .iter()
        .map(|d| world.fakes.store.claims_of(d).unwrap())
        .collect();
    let manifest = world.fakes.store.read(index).unwrap();
    let before = world.fakes.store.calls().len();

    let Ok(Judged::Accepted {
        acceptance,
        already,
        one_host,
        channels,
        ..
    }) = judged(&world, &ask("0.2.0", ToldBy::Asked))
    else {
        panic!("the version was not accepted")
    };
    assert!(!already && !one_host && channels.is_empty());

    let now = world.fakes.store.claims_of(index).unwrap();
    assert_eq!(now.len(), on_index.len() + 1);
    assert_eq!(now[..on_index.len()], on_index[..]);
    let added = now.last().unwrap();
    assert_eq!(added.digest(), acceptance);
    let made = world
        .fakes
        .signer
        .verify(added, &[named(GATE, &[ClaimKind::Acceptance], &[])])
        .unwrap();
    assert_eq!(made.signer, SignerId::new(GATE));
    let claim = Claim::from_envelope(added).unwrap();
    assert_eq!(claim.subject, *index);
    assert_eq!(claim.kind, ClaimKind::Acceptance);
    assert_eq!(claim.revision, world.head);
    assert_eq!(claim.build, None);
    assert_eq!(claim.body["component"], "lib");
    assert_eq!(claim.body["version"], "0.2.0");
    assert_eq!(
        claim.body["policy"],
        json!({ "audience": "acceptance", "revision": world.head.as_str() })
    );
    // Each output's provenance and verdict, and the notes' provenance.
    assert_eq!(claim.body["claims"].as_array().unwrap().len(), 5);

    for (digest, held) in digests.iter().zip(&on_artifacts) {
        assert_eq!(&world.fakes.store.claims_of(digest).unwrap(), held);
    }
    assert_eq!(world.fakes.store.read(index).unwrap(), manifest);
    assert_eq!(
        world.fakes.store.resolve(&Name::new("lib:lib-v0.2.0")),
        Ok(index.clone())
    );
    let asked: Vec<StoreOp> = world.fakes.store.calls()[before..]
        .iter()
        .map(|c| c.op)
        .filter(|op| !matches!(op, StoreOp::Resolve | StoreOp::Read | StoreOp::ClaimsOf))
        .collect();
    assert_eq!(asked, [StoreOp::Attach], "the store was asked {asked:?}");
}

// Requirement: The gate signs only under the accepting credential

#[test]
fn a_host_with_no_gate_key_answers_absent_naming_the_identity_and_writes_nothing() {
    let (world, published) = published_under(acceptance());
    let before = counts(&world);
    let Err(SeamError::Absent(a)) = accept(
        &world.fakes.seams(),
        &world.history(),
        &ask("0.2.0", told(&published)),
    ) else {
        panic!("a host with no gate key accepted")
    };
    assert_eq!(a.source.seam, Seam::Signer);
    assert!(a.what.contains(GATE), "{}", a.what);
    assert_eq!(
        acts_since(&world, before),
        ["signer Sign"],
        "more than the one signature asked"
    );
    assert_eq!(keeper_asked(&world), Vec::<String>::new());
}

#[test]
fn a_gate_the_policy_lets_claim_no_acceptance_refuses_naming_its_signer_and_writes_nothing() {
    // Acceptance lists no provenance, so the gate's own provenance is
    // never what refuses it, and no channel names the gate.
    let (world, published) = offered_in(World::new(), Required::Acceptance { claims: vec![] });
    let before = counts(&world);
    let as_host = AcceptAsk {
        gate: SignerId::new(HOST),
        ..ask("0.2.0", told(&published))
    };
    let answer = accept(&holding(&world, &[HOST]), &world.history(), &as_host);
    let Err(SeamError::Refused(r)) = answer else {
        panic!("a gate the policy names for no acceptance answered {answer:?}")
    };
    assert_eq!(r.source.seam, Seam::Policy);
    let said = r.said.unwrap_or_default();
    assert!(
        said.starts_with(&format!("the gate signs as {HOST}, which the policy at ")),
        "{said}"
    );
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
    let refusals = world.fakes.ledger.refusals_recorded();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert_eq!(refusals[0].act, Act::Accept);
    assert_eq!(keeper_asked(&world), ["record refusal"]);
}

// Requirement: The gate never accepts what it offered, but on the one host

/// The acceptance claim on `index` signed by `signer`.
fn acceptance_by(world: &World, index: &Digest, signer: &str) -> Claim {
    let by = [named(signer, &[ClaimKind::Acceptance], &[])];
    world
        .fakes
        .store
        .claims_of(index)
        .unwrap()
        .iter()
        .filter(|e| world.fakes.signer.verify(e, &by).is_ok())
        .filter_map(Claim::from_envelope)
        .find(|c| c.kind == ClaimKind::Acceptance)
        .unwrap_or_else(|| panic!("no acceptance by {signer} on {index}"))
}

#[test]
fn a_build_host_running_the_gate_is_refused_as_offered_by_the_gate() {
    let (world, published) = published_under(acceptance());
    let before = counts(&world);
    let as_host = AcceptAsk {
        gate: SignerId::new(HOST),
        ..ask("0.2.0", told(&published))
    };
    let (artifact, wanting, why) =
        refusal(accept(&world.fakes.seams(), &world.history(), &as_host));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(wanting.kind, ClaimKind::Provenance);
    assert_eq!(
        why,
        WhyWanting::OfferedByGate {
            signer: SignerId::new(HOST)
        }
    );
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
}

// Requirement: A one-host acceptance says so

#[test]
fn the_solo_laptops_acceptance_says_one_host_offered_and_accepted() {
    let laptop = named(HOST, &[ClaimKind::Provenance, ClaimKind::Acceptance], &[]);
    let (world, published) = published_under(Required::Acceptance {
        claims: vec![
            provenance_from(laptop),
            verdict_from(named(LANDING, &[ClaimKind::Verdict], &["test"]), "test"),
        ],
    });
    let (_, index) = version_of(&published);
    let as_laptop = AcceptAsk {
        gate: SignerId::new(HOST),
        ..ask("0.2.0", ToldBy::Asked)
    };
    let answer = accept(&world.fakes.seams(), &world.history(), &as_laptop);
    let Ok(Judged::Accepted { one_host, .. }) = answer else {
        panic!("the laptop did not accept what it offered: {answer:?}")
    };
    assert!(one_host);
    let claim = acceptance_by(&world, index, HOST);
    assert_eq!(
        claim.body["offered"],
        json!({ "by": [HOST], "one_host": true })
    );
}

#[test]
fn a_separated_gates_acceptance_names_the_offerer() {
    let (world, published) = published_under(acceptance());
    let (_, index) = version_of(&published);
    let Ok(Judged::Accepted { one_host, .. }) = judged(&world, &ask("0.2.0", ToldBy::Asked)) else {
        panic!("the gate did not accept")
    };
    assert!(!one_host);
    let claim = acceptance_by(&world, index, GATE);
    assert_eq!(
        claim.body["offered"],
        json!({ "by": [HOST], "one_host": false })
    );
}

// Requirement: The channels that follow each publish come from the policy seam

/// What `following` answers for a release of `component` at the
/// world's head.
fn followers(world: &World, component: &str) -> SeamResult<Vec<ChannelId>> {
    following(
        &world.fakes.seams(),
        &common::landed(&world.head),
        &ComponentName::new(component),
        &Version::new("0.2.0"),
    )
}

/// `stable` of `component`, bound to its `beta` and promoted by the gate.
fn stable_bound(world: &World, component: &str) {
    world.fakes.policy.require(
        Audience::Channel(of(component, "stable")),
        Required::Channel {
            claims: vec![from_gate()],
            bound_to: Some(ChannelName::new("beta")),
            promoted_by: vec![the_gate()],
            approvers: Approvers::NoneNamed(vec![the_gate()]),
        },
    );
}

#[test]
fn beta_given_by_the_policy_follows_each_publish_and_stable_does_not() {
    let (world, published) = published_under(acceptance());
    let (_, index) = version_of(&published);
    beta_requires(&world, vec![from_gate()]);
    stable_bound(&world, "lib");
    assert_eq!(followers(&world, "lib"), Ok(vec![beta()]));

    let moved = beta_moved(judged(&world, &ask("0.2.0", told(&published))));
    assert!(matches!(moved, Ok(Moved::Promoted { .. })), "{moved:?}");
    assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));
    assert_eq!(named_at(&world, &of("lib", "stable")), None);
    assert!(
        world
            .fakes
            .policy
            .calls()
            .iter()
            .filter(|c| c.op == PolicyOp::Channels)
            .all(|c| c.given["revision"] == world.head.as_str()),
        "the channels were read at another revision than the head"
    );
}

#[test]
fn two_components_beta_only_the_published_ones_moves() {
    let (world, published) = published_under(acceptance());
    let (_, index) = version_of(&published);
    beta_requires(&world, vec![from_gate()]);
    following_requires(
        &world,
        &of("web", "beta"),
        vec![from_gate()],
        vec![the_gate()],
    );
    assert_eq!(followers(&world, "lib"), Ok(vec![beta()]));
    assert_eq!(followers(&world, "web"), Ok(vec![of("web", "beta")]));

    beta_moved(judged(&world, &ask("0.2.0", told(&published)))).unwrap();
    assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));
    assert_eq!(named_at(&world, &of("web", "beta")), None);
    assert_eq!(
        world.fakes.ledger.chain(&beta()).map(|c| c.claims.len()),
        Ok(1)
    );
    assert!(matches!(
        world.fakes.ledger.chain(&of("web", "beta")),
        Err(SeamError::Absent(_))
    ));
}

#[test]
fn a_following_channel_whose_promoters_exclude_the_gate_is_refused_while_the_acceptance_stands() {
    let (world, published) = published_under(acceptance());
    let (_, index) = version_of(&published);
    let release = named("release", &[ClaimKind::Promotion], &[]);
    let edge = of("lib", "edge");
    following_requires(&world, &edge, vec![from_gate()], vec![release]);

    let answer = judged(&world, &ask("0.2.0", told(&published)));
    let Ok(Judged::Accepted {
        already: false,
        acceptance,
        mut channels,
        ..
    }) = answer
    else {
        panic!("the version was not accepted: {answer:?}")
    };
    assert_eq!(channels.len(), 1, "{channels:?}");
    let (channel, moved) = channels.remove(0);
    assert_eq!(channel, edge);
    let Err(SeamError::Refused(r)) = moved else {
        panic!("a channel the gate may not promote was answered {moved:?}")
    };
    assert_eq!(
        r.why,
        Why::Wanting {
            kind: ClaimKind::Promotion,
            check: None,
            environment: None,
            signers: vec![SignerId::new("release")],
        }
    );
    assert!(world
        .fakes
        .store
        .claims_of(index)
        .unwrap()
        .iter()
        .any(|e| e.digest() == acceptance));
    assert_eq!(appends(&world), 0);
    assert_eq!(named_at(&world, &edge), None);
}

#[test]
fn an_unreadable_channels_answer_accepts_nothing() {
    let (world, published) = published_under(acceptance());
    beta_requires(&world, vec![from_gate()]);
    world.fakes.policy.fault(
        PolicyOp::Channels,
        Fault::Unreadable("the policy cannot be read".into()),
        Times::UntilHealed,
    );
    let before = counts(&world);
    let answer = judged(&world, &ask("0.2.0", told(&published)));
    let Err(SeamError::Unreadable(u)) = answer else {
        panic!("an unreadable channels answer was answered {answer:?}")
    };
    assert_eq!(u.said.as_deref(), Some("the policy cannot be read"));
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
}

// Requirement: A prerelease moves only the channels that take prereleases

/// `channel` of `lib` follows each publish, taking prereleases where
/// `prereleases`, requires the gate's acceptance, is promoted by the gate
/// and may be asked for by `approvers` alone where any are named
/// (offering-is-never-trusting).
fn follows_publishes(world: &World, name: &str, prereleases: bool, approvers: &[&str]) {
    let channel = of("lib", name);
    world.fakes.policy.require(
        Audience::Channel(channel.clone()),
        Required::Channel {
            claims: vec![from_gate()],
            bound_to: None,
            promoted_by: vec![the_gate()],
            approvers: if approvers.is_empty() {
                Approvers::NoneNamed(vec![the_gate()])
            } else {
                Approvers::Named(approvers.iter().map(|a| named(a, &[], &[])).collect())
            },
        },
    );
    world.fakes.policy.follows(&channel, prereleases);
}

/// Each channel a judgment that accepted answered, with whether it moved.
fn moved_of(answer: SeamResult<Judged>) -> Vec<(ChannelId, bool)> {
    let Ok(Judged::Accepted {
        already: false,
        channels,
        ..
    }) = answer
    else {
        panic!("the version was not accepted: {answer:?}")
    };
    channels
        .into_iter()
        .map(|(c, m)| (c, matches!(m, Ok(Moved::Promoted { .. }))))
        .collect()
}

#[test]
fn a_prerelease_moves_the_channel_that_takes_prereleases_alone() {
    let world = World::with_head(world::POLICY, "chore: lib tidies");
    let (world, published) = published_in(world, acceptance());
    let (version, index) = version_of(&published);
    assert!(version.as_str().contains('-'), "{version} is no prerelease");
    follows_publishes(&world, "alpha", true, &[]);
    follows_publishes(&world, "beta", false, &[]);

    let moved = moved_of(judged(&world, &ask(version.as_str(), told(&published))));
    assert_eq!(moved, [(of("lib", "alpha"), true)]);
    assert_eq!(named_at(&world, &of("lib", "alpha")).as_ref(), Some(index));
    assert_eq!(named_at(&world, &beta()), None);
    assert!(matches!(
        world.fakes.ledger.chain(&beta()),
        Err(SeamError::Absent(_))
    ));
}

#[test]
fn a_release_moves_both_the_channel_that_takes_prereleases_and_the_one_that_does_not() {
    let (world, published) = published_under(acceptance());
    let (version, index) = version_of(&published);
    assert_eq!(version.as_str(), "0.2.0");
    follows_publishes(&world, "alpha", true, &[]);
    follows_publishes(&world, "beta", false, &[]);

    let moved = moved_of(judged(&world, &ask("0.2.0", told(&published))));
    assert_eq!(moved, [(of("lib", "alpha"), true), (beta(), true)]);
    assert_eq!(named_at(&world, &of("lib", "alpha")).as_ref(), Some(index));
    assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));
}

// Requirement: The gate's move on a publish is no asking

#[test]
fn a_following_channel_whose_approvers_exclude_the_gate_is_moved_by_a_publish_the_gate_asking() {
    let (world, published) = published_under(acceptance());
    let (_, index) = version_of(&published);
    follows_publishes(&world, "beta", false, &["ci"]);

    let moved = beta_moved(judged(&world, &ask("0.2.0", told(&published))));
    assert!(matches!(moved, Ok(Moved::Promoted { .. })), "{moved:?}");
    assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));
    let chain = world.fakes.ledger.chain(&beta()).unwrap().claims;
    let claim = Claim::from_envelope(&chain[0]).unwrap();
    let made = Promotion::of(&claim).expect("the gate's promotion is not of the one body");
    assert_eq!(made.asked_by, SignerId::new(GATE));
}

// Requirement: Nothing accepted is un-accepted

/// A later revision landed whose policy for acceptance requires a review
/// no version carries.
fn stricter(world: &World) -> Revision {
    let later = world.repo.touch("chore: stricter", &["docs"]);
    world.fakes.landing.land(&world.main, &later);
    let review = a_review();
    let Required::Acceptance { mut claims } = acceptance() else {
        unreachable!()
    };
    claims.push(review);
    world.fakes.policy.require_at(
        &later,
        Audience::Acceptance,
        Required::Acceptance { claims },
    );
    later
}

#[test]
fn a_version_the_gate_accepted_is_accepted_again_after_a_stricter_policy_lands() {
    let (world, _) = published_in(World::new(), acceptance());
    beta_requires(&world, vec![from_gate()]);
    let Ok(Judged::Accepted {
        acceptance: first, ..
    }) = judged(&world, &ask("0.2.0", ToldBy::Asked))
    else {
        panic!("the gate did not accept")
    };
    let later = stricter(&world);
    let before = counts(&world);

    let answer = judged(&world, &ask("0.2.0", ToldBy::Asked));
    let Ok(Judged::Accepted {
        acceptance,
        already,
        policy_at,
        ..
    }) = answer
    else {
        panic!("an accepted version was un-accepted: {answer:?}")
    };
    assert!(already);
    assert_eq!(acceptance, first);
    assert_eq!(policy_at, later);
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
}

#[test]
fn an_acceptance_another_signer_made_is_not_the_gates() {
    let (world, published) = published_in(World::new(), acceptance());
    beta_requires(&world, vec![from_gate()]);
    let (_, index) = version_of(&published);
    let forged = Claim {
        subject: index.clone(),
        kind: ClaimKind::Acceptance,
        revision: world.head.clone(),
        build: None,
        body: json!({ "offered": { "by": [HOST], "one_host": false } }),
    };
    let forged = world
        .fakes
        .signer
        .sign(&forged, &SignerId::new(HOST))
        .unwrap();
    world.fakes.store.attach(index, &forged).unwrap();
    stricter(&world);
    let (_, wanting, _) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(wanting.kind, ClaimKind::Review);
}

#[test]
fn a_build_host_running_the_gate_over_its_own_acceptance_is_refused_not_accepted_already() {
    let (world, published) = published_in(World::new(), acceptance());
    beta_requires(&world, vec![from_gate()]);
    let (_, index) = version_of(&published);
    let forged = Claim {
        subject: index.clone(),
        kind: ClaimKind::Acceptance,
        revision: world.head.clone(),
        build: None,
        body: json!({ "offered": { "by": [HOST], "one_host": true } }),
    };
    let forged = world
        .fakes
        .signer
        .sign(&forged, &SignerId::new(HOST))
        .unwrap();
    world.fakes.store.attach(index, &forged).unwrap();
    let as_host = AcceptAsk {
        gate: SignerId::new(HOST),
        ..ask("0.2.0", told(&published))
    };
    let (_, _, why) = refusal(accept(&world.fakes.seams(), &world.history(), &as_host));
    assert_eq!(
        why,
        WhyWanting::OfferedByGate {
            signer: SignerId::new(HOST)
        }
    );
}

// Requirement: The gate moves each following channel after accepting what a publish told it of

/// What `channel`'s name in the store names, if anything.
fn named_at(world: &World, channel: &ChannelId) -> Option<Digest> {
    world.fakes.store.resolve(&channel_name(channel)).ok()
}

/// The appends the ledger was asked.
fn appends(world: &World) -> usize {
    world
        .fakes
        .ledger
        .calls()
        .iter()
        .filter(|c| c.op == LedgerOp::Append)
        .count()
}

#[test]
fn a_version_asked_of_rather_than_told_by_a_publish_moves_no_channel() {
    let (world, _) = published_in(World::new(), acceptance());
    beta_requires(&world, vec![from_gate()]);
    let Ok(Judged::Accepted { channels, .. }) = judged(&world, &ask("0.2.0", ToldBy::Asked)) else {
        panic!("the gate did not accept")
    };
    assert!(channels.is_empty(), "{channels:?}");
    assert_eq!(keeper_asked(&world), Vec::<String>::new());
    assert_eq!(named_at(&world, &beta()), None);
}

#[test]
fn a_channel_requiring_a_review_the_version_lacks_stays_while_the_version_is_accepted() {
    let (world, published) = published_in(World::new(), acceptance());
    let review = a_review();
    beta_requires(&world, vec![from_gate(), review.clone()]);
    let answer = judged(&world, &ask("0.2.0", told(&published)));
    let Ok(Judged::Accepted {
        already: false,
        channels,
        ..
    }) = answer
    else {
        panic!("the version was not accepted: {answer:?}")
    };
    assert_eq!(
        channels,
        [(
            beta(),
            Ok(Moved::Held {
                artifact: artifacts(&published)[0].clone(),
                wanting: review,
                why: WhyWanting::Missing,
                unrecorded: None,
            })
        )]
    );
    assert_eq!(appends(&world), 0);
    assert_eq!(named_at(&world, &beta()), None);
}

// Requirement: A following channel moves through the ledger first

/// A world whose `lib` was published under acceptance, `beta` following
/// each publish and requiring the gate's acceptance.
fn beta_world() -> (World, Published) {
    let (world, published) = published_in(World::new(), acceptance());
    beta_requires(&world, vec![from_gate()]);
    (world, published)
}

/// `beta`'s answer of a judgment that accepted.
fn beta_moved(answer: SeamResult<Judged>) -> SeamResult<Moved> {
    let Ok(Judged::Accepted { mut channels, .. }) = answer else {
        panic!("the version was not accepted: {answer:?}")
    };
    assert_eq!(channels.len(), 1, "{channels:?}");
    let (channel, moved) = channels.remove(0);
    assert_eq!(channel, beta());
    moved
}

/// `lib`'s `version` at `index`.
fn at(version: &str, index: &Digest) -> timber_seams::Moved {
    timber_seams::Moved {
        version: Version::new(version),
        index: index.clone(),
    }
}

/// `beta`'s first promotion, to 0.1.0 at `subject`, signed as the gate.
fn promotion_to(world: &World, subject: &Digest) -> Envelope {
    let gate = FakeSigner::new();
    gate.hold(&SignerId::new(GATE));
    let promotion = Promotion {
        channel: ChannelName::new("beta"),
        component: ComponentName::new("lib"),
        to: at("0.1.0", subject),
        from: None,
        predecessor: None,
        asked_by: SignerId::new(GATE),
        asker: None,
        cause: None,
        policy: Satisfied {
            revision: world.head.clone(),
            claims: vec![],
        },
        at: WHEN,
    };
    gate.sign(&promotion.claim(world.head.clone()), &SignerId::new(GATE))
        .unwrap()
}

#[test]
fn the_ledger_holds_the_promotion_before_the_name_moves() {
    let (world, published) = beta_world();
    let (_, index) = version_of(&published);
    let seen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let mut seams = holding(&world, &[GATE]);
    let (ledger, held) = (world.fakes.ledger.clone(), seen.clone());
    seams.store = Box::new(Hooked {
        on_name: Box::new(move |name| {
            if *name == channel_name(&beta()) {
                held.borrow_mut()
                    .push(ledger.chain(&beta()).map(|c| c.claims.len()).unwrap_or(0));
            }
        }),
        ..Hooked::over(&world.fakes.store)
    });

    let moved = beta_moved(accept(
        &seams,
        &world.history(),
        &ask("0.2.0", told(&published)),
    ));
    let Ok(Moved::Promoted {
        from,
        to,
        promotion,
        name,
    }) = moved
    else {
        panic!("beta was not promoted: {moved:?}")
    };
    assert_eq!((from, &to), (None, index));
    assert_eq!(name, Followed::Moved { to: index.clone() });
    assert_eq!(
        *seen.borrow(),
        [1],
        "the name moved before the ledger held the promotion"
    );
    assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));

    let chain = world.fakes.ledger.chain(&beta()).unwrap().claims;
    assert_eq!(chain.len(), 1);
    assert_eq!(chain[0].digest(), promotion);
    assert!(world
        .fakes
        .store
        .claims_of(index)
        .unwrap()
        .contains(&chain[0]));
    world
        .fakes
        .signer
        .verify(&chain[0], &[named(GATE, &[ClaimKind::Promotion], &[])])
        .unwrap();
    let claim = Claim::from_envelope(&chain[0]).unwrap();
    assert_eq!(
        (&claim.subject, claim.kind, &claim.revision),
        (index, ClaimKind::Promotion, &world.head)
    );
    let made = Promotion::of(&claim).expect("the gate's promotion is not of the one body");
    // The gate's acceptance, for each output and for the notes.
    assert_eq!(made.policy.claims.len(), 3);
    assert_eq!(
        made,
        Promotion {
            channel: ChannelName::new("beta"),
            component: ComponentName::new("lib"),
            to: at("0.2.0", index),
            from: None,
            predecessor: None,
            asked_by: SignerId::new(GATE),
            asker: None,
            cause: None,
            policy: Satisfied {
                revision: world.head.clone(),
                claims: made.policy.claims.clone(),
            },
            at: WHEN,
        }
    );
}

#[test]
fn a_promotion_names_the_chains_head_and_moves_the_name_from_where_it_left_it() {
    let (world, published) = beta_world();
    let (_, index) = version_of(&published);
    let before = Digest::of(b"the version before");
    world.fakes.store.put_bytes(b"the version before").unwrap();
    let first = promotion_to(&world, &before);
    world.fakes.ledger.append(&beta(), &first, None).unwrap();
    world
        .fakes
        .store
        .name(&channel_name(&beta()), &before, None)
        .unwrap();

    let moved = beta_moved(judged(&world, &ask("0.2.0", told(&published))));
    let Ok(Moved::Promoted { from, name, .. }) = moved else {
        panic!("beta was not promoted: {moved:?}")
    };
    assert_eq!(from, Some(before.clone()));
    assert_eq!(name, Followed::Moved { to: index.clone() });
    let chain = world.fakes.ledger.chain(&beta()).unwrap().claims;
    assert_eq!(chain.len(), 2);
    let made = Promotion::of(&Claim::from_envelope(&chain[1]).unwrap()).unwrap();
    assert_eq!(made.predecessor, Some(first.digest()));
    assert_eq!(made.from, Some(at("0.1.0", &before)));
    assert_eq!(made.to, at("0.2.0", index));
    assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));
}

// Requirement: The gate brings a chain the store lacks before its first append

/// `beta`'s name in the store at `subject`, which carries the gate's
/// promotion to 0.1.0 as attached before the drive's store, the keeper
/// holding none of `beta`: that promotion.
fn beta_attached_at(world: &World, subject: &Digest) -> Envelope {
    let attached = promotion_to(world, subject);
    world.fakes.store.attach(subject, &attached).unwrap();
    world
        .fakes
        .store
        .name(&channel_name(&beta()), subject, None)
        .unwrap();
    assert!(matches!(
        world.fakes.ledger.chain(&beta()),
        Err(SeamError::Absent(_))
    ));
    attached
}

#[test]
fn the_gates_own_promotion_of_a_following_channel_brings_its_attached_chain_first() {
    let (world, published) = beta_world();
    let (_, index) = version_of(&published);
    let before = Digest::of(b"the version before");
    world.fakes.store.put_bytes(b"the version before").unwrap();
    let attached = beta_attached_at(&world, &before);

    let moved = beta_moved(judged(&world, &ask("0.2.0", told(&published))));
    let Ok(Moved::Promoted {
        from, promotion, ..
    }) = moved
    else {
        panic!("beta was not promoted: {moved:?}")
    };
    assert_eq!(from, Some(before.clone()));
    let chain = world.fakes.ledger.chain(&beta()).unwrap().claims;
    assert_eq!(chain.len(), 2, "{chain:?}");
    assert_eq!(
        chain[0], attached,
        "the attached claim was not brought as signed"
    );
    assert_eq!(chain[1].digest(), promotion);
    let made = Promotion::of(&Claim::from_envelope(&chain[1]).unwrap()).unwrap();
    assert_eq!(made.predecessor, Some(attached.digest()));
    assert_eq!(made.from, Some(at("0.1.0", &before)));
    assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));
}

#[test]
fn an_attached_claim_no_promoter_made_holds_the_gates_move_and_brings_nothing() {
    let (world, published) = beta_world();
    let before = Digest::of(b"the version before");
    world.fakes.store.put_bytes(b"the version before").unwrap();
    let laptop = FakeSigner::new();
    laptop.hold(&SignerId::new("laptop"));
    let promotion = Promotion {
        asked_by: SignerId::new("laptop"),
        asker: None,
        cause: None,
        ..Promotion::of(&Claim::from_envelope(&promotion_to(&world, &before)).unwrap()).unwrap()
    };
    let theirs = laptop
        .sign(
            &promotion.claim(world.head.clone()),
            &SignerId::new("laptop"),
        )
        .unwrap();
    world.fakes.store.attach(&before, &theirs).unwrap();
    world
        .fakes
        .store
        .name(&channel_name(&beta()), &before, None)
        .unwrap();
    let before_appends = appends(&world);

    let moved = beta_moved(judged(&world, &ask("0.2.0", told(&published))));
    let Err(SeamError::Refused(r)) = moved else {
        panic!("a chain no promoter made was answered {moved:?}")
    };
    let Why::NotPromoter { signer, .. } = &r.why else {
        panic!("refused for {:?}", r.why)
    };
    assert_eq!(*signer, SignerId::new("laptop"));
    assert_eq!(
        appends(&world),
        before_appends,
        "the keeper was appended to"
    );
    assert_eq!(named_at(&world, &beta()), Some(before));
}

#[test]
fn a_following_channel_whose_attached_chain_is_at_the_version_is_there_and_brought() {
    let (world, published) = beta_world();
    let (_, index) = version_of(&published);
    let attached = beta_attached_at(&world, index);
    let moved = beta_moved(judged(&world, &ask("0.2.0", told(&published))));
    assert_eq!(moved, Ok(Moved::There { at: index.clone() }));
    assert_eq!(
        world.fakes.ledger.chain(&beta()).unwrap().claims,
        [attached],
        "the keeper does not hold the chain the store's claims project"
    );
}

/// A ledger another writer appends `then` to right after the first
/// chain it answers, counting the appends it is asked.
struct Racing {
    inner: FakeLedger,
    then: Envelope,
    raced: Cell<bool>,
    appended: Rc<Cell<usize>>,
}

impl Ledger for Racing {
    fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest> {
        self.appended.set(self.appended.get() + 1);
        self.inner.append(channel, promotion, predecessor)
    }
    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        let answer = self.inner.chain(channel);
        if !self.raced.replace(true) {
            let head = answer
                .as_ref()
                .ok()
                .and_then(|c| c.claims.last())
                .map(|e| e.digest());
            self.inner
                .append(channel, &self.then, head.as_ref())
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
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        self.inner.sync()
    }

    fn read(&self) -> SeamResult<timber_seams::Read> {
        self.inner.read()
    }
}

#[test]
fn a_chain_moved_between_read_and_append_is_refused_naming_its_head_and_nothing_is_retried() {
    let (world, published) = beta_world();
    let (_, index) = version_of(&published);
    let theirs = promotion_to(&world, &Digest::of(b"another version"));
    let appended = Rc::new(Cell::new(0));
    let mut seams = holding(&world, &[GATE]);
    seams.ledger = Box::new(Racing {
        inner: world.fakes.ledger.clone(),
        then: theirs.clone(),
        raced: Cell::new(false),
        appended: appended.clone(),
    });

    let moved = beta_moved(accept(
        &seams,
        &world.history(),
        &ask("0.2.0", told(&published)),
    ));
    let Err(SeamError::Refused(r)) = moved else {
        panic!("an append after another was answered {moved:?}")
    };
    assert_eq!(
        r.why,
        Why::NotHead {
            head: Some(theirs.digest())
        }
    );
    assert_eq!(appended.get(), 1, "the append was retried");
    assert_eq!(named_at(&world, &beta()), None);
    let promotions = world
        .fakes
        .store
        .claims_of(index)
        .unwrap()
        .iter()
        .filter_map(Claim::from_envelope)
        .filter(|c| c.kind == ClaimKind::Promotion)
        .count();
    assert_eq!(promotions, 0, "a refused promotion was attached");
}

#[test]
fn a_forked_chain_is_reported_and_nothing_is_appended_or_moved() {
    let (world, published) = beta_world();
    let root = promotion_to(&world, &Digest::of(b"the first"));
    world.fakes.ledger.append(&beta(), &root, None).unwrap();
    let (a, b) = (
        promotion_to(&world, &Digest::of(b"one")),
        promotion_to(&world, &Digest::of(b"two")),
    );
    world.fakes.ledger.fork(&beta(), &a, &b);
    let before = appends(&world);

    let moved = beta_moved(judged(&world, &ask("0.2.0", told(&published))));
    let Err(SeamError::Refused(r)) = moved else {
        panic!("a forked chain was answered {moved:?}")
    };
    assert_eq!(
        r.why,
        Why::Fork {
            predecessor: Some(root.digest()),
            claims: vec![a.digest(), b.digest()],
        }
    );
    assert_eq!(appends(&world), before);
    assert_eq!(named_at(&world, &beta()), None);
}

#[test]
fn a_channel_already_at_the_version_is_there_and_nothing_is_written() {
    let (world, published) = beta_world();
    let (_, index) = version_of(&published);
    beta_moved(judged(&world, &ask("0.2.0", told(&published)))).unwrap();
    let before = counts(&world);

    let answer = judged(&world, &ask("0.2.0", told(&published)));
    let Ok(Judged::Accepted { already: true, .. }) = &answer else {
        panic!("a version accepted was not answered accepted already: {answer:?}")
    };
    assert_eq!(beta_moved(answer), Ok(Moved::There { at: index.clone() }));
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
}

#[test]
fn a_version_the_gate_moved_beta_to_is_taken_by_stable_bound_to_beta() {
    let (world, published) = beta_world();
    let (_, index) = version_of(&published);
    world.fakes.signer.hold(&SignerId::new(GATE));
    let seams = world.fakes.seams();
    beta_moved(accept(
        &seams,
        &world.history(),
        &ask("0.2.0", told(&published)),
    ))
    .unwrap();
    let Ok(Channel::At { head, .. }) = channel(seams.ledger.as_ref(), &beta()) else {
        panic!("beta's chain does not read from the ledger")
    };
    assert_eq!(head.to, at("0.2.0", index));

    let stable = ChannelName::new("stable");
    stable_bound(&world, "lib");
    let answer = promote(
        &seams,
        &world.history(),
        &PromoteAsk {
            branch: Branch::new("main"),
            component: Some(ComponentName::new("lib")),
            channel: stable,
            to: To::Version(Version::new("0.2.0")),
            from: None,
            signer: SignerId::new(GATE),
            at: WHEN,
        },
    );
    let Ok(Promoted::Moved { to, store, .. }) = answer else {
        panic!("stable bound to beta did not take what the gate moved beta to: {answer:?}")
    };
    assert_eq!(to, at("0.2.0", index));
    assert!(store.is_ok(), "{store:?}");
    assert_eq!(named_at(&world, &of("lib", "stable")).as_ref(), Some(index));
}

// Requirement: The core knows no channel's name

#[test]
fn edge_moves_on_each_publish_and_next_bound_to_it_takes_what_the_gate_moved_edge_to() {
    let (world, published) = published_under(acceptance());
    let (_, index) = version_of(&published);
    let (edge, next) = (of("lib", "edge"), of("lib", "next"));
    following_requires(&world, &edge, vec![from_gate()], vec![the_gate()]);
    world.fakes.policy.require(
        Audience::Channel(next.clone()),
        Required::Channel {
            claims: vec![from_gate()],
            bound_to: Some(ChannelName::new("edge")),
            promoted_by: vec![the_gate()],
            approvers: Approvers::NoneNamed(vec![the_gate()]),
        },
    );
    world.fakes.signer.hold(&SignerId::new(GATE));
    let seams = world.fakes.seams();

    let answer = accept(&seams, &world.history(), &ask("0.2.0", told(&published)));
    let Ok(Judged::Accepted { channels, .. }) = answer else {
        panic!("the version was not accepted: {answer:?}")
    };
    assert_eq!(channels.len(), 1, "{channels:?}");
    assert_eq!(channels[0].0, edge);
    assert!(
        matches!(channels[0].1, Ok(Moved::Promoted { .. })),
        "{channels:?}"
    );
    assert_eq!(named_at(&world, &edge).as_ref(), Some(index));
    assert_eq!(named_at(&world, &next), None);

    let answer = promote(
        &seams,
        &world.history(),
        &PromoteAsk {
            branch: Branch::new("main"),
            component: Some(ComponentName::new("lib")),
            channel: ChannelName::new("next"),
            to: To::Version(Version::new("0.2.0")),
            from: None,
            signer: SignerId::new(GATE),
            at: WHEN,
        },
    );
    let Ok(Promoted::Moved { to, store, .. }) = answer else {
        panic!("next bound to edge did not take what the gate moved edge to: {answer:?}")
    };
    assert_eq!(to, at("0.2.0", index));
    assert!(store.is_ok(), "{store:?}");
    assert_eq!(named_at(&world, &next).as_ref(), Some(index));
    assert_eq!(
        world.fakes.ledger.chain(&next).map(|c| c.claims.len()),
        Ok(1)
    );
}

// Requirement: The gate and the ledger learn a channel through the answer

#[test]
fn a_gate_over_a_fake_policy_moves_edge_in_a_history_holding_no_policy_file() {
    let fixture = Fixture::new();
    let repo = fixture.repo("repo");
    let head = repo.touch("feat: start", &["site"]);
    repo.tag("v0.1.0", &head);
    let history = repo.history();
    assert!(
        matches!(
            history.blob(&common::landed(&head), common::POLICY_FILE),
            Err(SeamError::Absent(_))
        ),
        "the history holds a policy file"
    );

    let fakes = Fakes::new();
    fakes.landing.land(&Branch::new("main"), &head);
    fakes.signer.hold(&SignerId::new(HOST));
    let version = Version::new("0.1.0");
    let meta = ArtifactMeta::new(
        Ecosystem::new("eco-a"),
        EcosystemName::new("site"),
        version.clone(),
    )
    .unwrap();
    let layer = fakes.store.put_bytes(b"the site").unwrap().digest;
    let artifact = fakes
        .store
        .put_artifact(&Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![layer],
        })
        .unwrap()
        .digest;
    let index = IndexMeta::new(
        ComponentName::new(REPOSITORY_COMPONENT),
        version,
        vec![Artifact {
            digest: artifact.clone(),
            meta,
        }],
    )
    .unwrap();
    let index = fakes
        .store
        .put_artifact(&Manifest::Index(index))
        .unwrap()
        .digest;
    fakes
        .store
        .name(&Name::new("v0.1.0"), &index, None)
        .unwrap();
    let provenance = Claim {
        subject: artifact.clone(),
        kind: ClaimKind::Provenance,
        revision: head.clone(),
        build: None,
        body: json!({}),
    };
    let provenance = fakes
        .signer
        .sign(&provenance, &SignerId::new(HOST))
        .unwrap();
    fakes.store.attach(&artifact, &provenance).unwrap();

    let edge = ChannelId::new(None, ChannelName::new("edge"));
    fakes
        .policy
        .require(Audience::Acceptance, provenance_only());
    fakes.policy.require(
        Audience::Channel(edge.clone()),
        Required::Channel {
            claims: vec![from_gate()],
            bound_to: None,
            promoted_by: vec![the_gate()],
            approvers: Approvers::NoneNamed(vec![the_gate()]),
        },
    );
    fakes.policy.follows(&edge, false);
    let mut seams = fakes.seams();
    let gate = FakeSigner::new();
    gate.hold(&SignerId::new(GATE));
    seams.signers.push(Box::new(gate));

    let told = AcceptAsk {
        component: None,
        ..ask(
            "0.1.0",
            ToldBy::Publish {
                index: index.clone(),
            },
        )
    };
    let answer = accept(&seams, &history, &told);
    let Ok(Judged::Accepted { channels, .. }) = answer else {
        panic!("the version was not accepted: {answer:?}")
    };
    assert_eq!(channels.len(), 1, "{channels:?}");
    assert_eq!(channels[0].0, edge);
    assert!(
        matches!(channels[0].1, Ok(Moved::Promoted { .. })),
        "{channels:?}"
    );
    assert_eq!(fakes.store.resolve(&channel_name(&edge)), Ok(index));
    assert!(
        fakes
            .policy
            .calls()
            .iter()
            .all(|c| c.given["revision"] == head.as_str()),
        "the policy was read at another revision than the landed head"
    );
}

// Requirement: The gate tells a rendered artifact by its publisher's provenance

/// A claim of `kind` about `subject` at the world's head, signed by
/// `signer` and attached beside it.
fn attached_by(world: &World, subject: &Digest, kind: ClaimKind, signer: &str) {
    let theirs = FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    let claim = Claim {
        subject: subject.clone(),
        kind,
        revision: world.head.clone(),
        build: None,
        body: json!({ "matched": true }),
    };
    let envelope = theirs.sign(&claim, &SignerId::new(signer)).unwrap();
    world.fakes.store.attach(subject, &envelope).unwrap();
}

#[test]
fn the_notes_are_judged_against_the_claims_asked_of_every_artifact_alone() {
    let (world, published) = published_under(Required::Acceptance {
        claims: vec![
            provenance_from(named(HOST, &[ClaimKind::Provenance], &[])),
            verdict_from(named(LANDING, &[ClaimKind::Verdict], &["test"]), "test"),
            a_review(),
        ],
    });
    for artifact in artifacts(&published) {
        attached_by(&world, &artifact, ClaimKind::Review, "reviewer");
    }
    let answer = judged(&world, &ask("0.2.0", ToldBy::Asked));
    assert!(
        matches!(answer, Ok(Judged::Accepted { .. })),
        "the notes were asked a build's claims: {answer:?}"
    );
}

#[test]
fn a_build_less_provenance_from_a_signer_named_for_no_provenance_makes_nothing_rendered() {
    let (world, published) = published_under(Required::Acceptance {
        claims: vec![
            verdict_from(named(LANDING, &[ClaimKind::Verdict], &["test"]), "test"),
            provenance_from(named("builder", &[ClaimKind::Provenance], &[])),
        ],
    });
    let builder = FakeSigner::new();
    builder.hold(&SignerId::new("builder"));
    for artifact in artifacts(&published) {
        let held = world.fakes.store.claims_of(&artifact).unwrap();
        let claim = Claim::from_envelope(&held[0]).unwrap();
        let ours = builder.sign(&claim, &SignerId::new("builder")).unwrap();
        world.fakes.store.attach(&artifact, &ours).unwrap();
    }
    let (notes, _) = notes(&published);
    let held = world.fakes.store.claims_of(&notes).unwrap();

    let (artifact, wanting, why) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(artifact, notes, "the notes were not judged as built");
    assert_eq!(
        wanting,
        verdict_from(named(LANDING, &[ClaimKind::Verdict], &["test"]), "test")
    );
    assert_eq!(why, WhyWanting::Missing);
    assert_eq!(world.fakes.store.claims_of(&notes).unwrap(), held);
}

#[test]
fn an_outputs_provenance_naming_its_build_is_asked_the_verdict_of_built_artifacts() {
    let world = World::new();
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let first = artifacts(&published)[0].clone();
    let held = world.fakes.store.claims_of(&first).unwrap();
    let provenance = Claim::from_envelope(&held[0]).unwrap();
    assert_eq!(provenance.kind, ClaimKind::Provenance);
    assert!(provenance.build.is_some(), "{provenance:?}");

    let (artifact, wanting, why) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(artifact, first);
    assert_eq!(wanting.kind, ClaimKind::Verdict);
    assert_eq!(wanting.asked_of, AskedOf::Built);
    assert_eq!(why, WhyWanting::Missing);
}

#[test]
fn a_policy_that_asks_no_provenance_judges_the_notes_as_built() {
    let verdict = verdict_from(named(LANDING, &[ClaimKind::Verdict], &["test"]), "test");
    let (world, published) = published_under(Required::Acceptance {
        claims: vec![verdict.clone()],
    });
    let (artifact, wanting, why) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(artifact, notes(&published).0);
    assert_eq!(wanting, verdict);
    assert_eq!(why, WhyWanting::Missing);
}

// Requirement: A rendered artifact still needs the claims asked of every artifact

#[test]
fn the_notes_wanting_the_publishers_provenance_refuse_the_version_and_nothing_is_attached() {
    let (world, published) = published_under(provenance_only());
    let (notes, _) = notes(&published);
    let mut seams = holding(&world, &[GATE]);
    let hidden = notes.clone();
    seams.store = Box::new(Hooked {
        claims_of: Box::new(move |digest| (*digest == hidden).then(|| Ok(vec![]))),
        ..Hooked::over(&world.fakes.store)
    });
    let before = counts(&world);

    let (artifact, wanting, why) = refusal(accept(
        &seams,
        &world.history(),
        &ask("0.2.0", ToldBy::Asked),
    ));
    assert_eq!(artifact, notes);
    assert_eq!(
        wanting,
        provenance_from(named(HOST, &[ClaimKind::Provenance], &[]))
    );
    assert_eq!(why, WhyWanting::Missing);
    assert_eq!(acts_since(&world, before), Vec::<String>::new());
}

#[test]
fn the_second_outputs_verdict_wanting_refuses_naming_it_and_never_the_notes() {
    let world = World::new();
    world.verdict(
        "test",
        &build_of("lib-pack", &world.head),
        Outcome::Pass,
        LANDING,
    );
    world.verdict(
        "lint",
        &build_of("lib-docs", &world.head),
        Outcome::Pass,
        LANDING,
    );
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let (artifact, wanting, why) = refusal(judged(&world, &ask("0.2.0", ToldBy::Asked)));
    assert_eq!(artifact, artifacts(&published)[1]);
    assert_ne!(artifact, notes(&published).0);
    assert_eq!(
        wanting,
        verdict_from(named(LANDING, &[ClaimKind::Verdict], &["test"]), "test")
    );
    assert_eq!(why, WhyWanting::Missing);
}

// Requirement: A following channel judges each artifact by its making

/// A rebuild from the verifier, asked of built artifacts alone.
fn a_verifiers_rebuild() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Rebuild,
        check: None,
        environment: None,
        signers: vec![named("verifier", &[ClaimKind::Rebuild], &[])],
        asked_of: AskedOf::Built,
    }
}

#[test]
fn beta_moves_with_notes_that_carry_no_rebuild() {
    let (world, published) = published_under(acceptance());
    let (_, index) = version_of(&published);
    beta_requires(&world, vec![from_gate(), a_verifiers_rebuild()]);
    rebuild_by(&world, &published, "verifier", true);

    let moved = beta_moved(judged(&world, &ask("0.2.0", told(&published))));
    assert!(matches!(moved, Ok(Moved::Promoted { .. })), "{moved:?}");
    assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));
}

#[test]
fn beta_is_held_for_an_outputs_rebuild_while_the_version_is_accepted() {
    let (world, published) = published_under(acceptance());
    beta_requires(&world, vec![from_gate(), a_verifiers_rebuild()]);
    let outputs = artifacts(&published);
    attached_by(&world, &outputs[1], ClaimKind::Rebuild, "verifier");

    let answer = judged(&world, &ask("0.2.0", told(&published)));
    let Ok(Judged::Accepted {
        already: false,
        channels,
        ..
    }) = answer
    else {
        panic!("the version was not accepted: {answer:?}")
    };
    assert_eq!(
        channels,
        [(
            beta(),
            Ok(Moved::Held {
                artifact: outputs[0].clone(),
                wanting: a_verifiers_rebuild(),
                why: WhyWanting::Missing,
                unrecorded: None,
            })
        )]
    );
    assert_eq!(appends(&world), 0);
    assert_eq!(named_at(&world, &beta()), None);
}

#[test]
fn a_held_following_channel_is_recorded_naming_the_policys_revision_the_branch_and_the_index() {
    let (world, published) = published_under(acceptance());
    let (_, index) = version_of(&published);
    beta_requires(&world, vec![from_gate(), a_verifiers_rebuild()]);
    // The policy is read at a head landed after the version's revision.
    let later = world.repo.touch("chore: later", &["docs"]);
    world.fakes.landing.land(&world.main, &later);
    let answer = judged(&world, &ask("0.2.0", told(&published)));
    let Ok(Judged::Accepted {
        revision,
        policy_at,
        ..
    }) = &answer
    else {
        panic!("the version was not accepted: {answer:?}")
    };
    assert_eq!(policy_at, &later);
    assert_ne!(revision, &later);
    assert!(matches!(beta_moved(answer.clone()), Ok(Moved::Held { .. })));
    let refusals = world.fakes.ledger.refusals_recorded();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    let refusal = &refusals[0];
    assert_eq!(refusal.act, Act::Promote);
    assert_eq!(refusal.branch, Some(Branch::new("main")));
    assert_eq!(
        refusal.revision,
        Some(later),
        "the refusal does not name the revision the policy was read at"
    );
    assert_eq!(refusal.channel, Some(ChannelName::new("beta")));
    assert_eq!(refusal.index.as_ref(), Some(index));
}

/// What the gate asked the keeper, in order, each publish's record of the
/// world's setup left out.
fn keeper_asked(world: &World) -> Vec<String> {
    world
        .fakes
        .ledger
        .calls()
        .iter()
        .filter_map(|c| match c.op {
            LedgerOp::Record => {
                let kind = c.given["record"]["record"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();
                (kind != "publish").then(|| format!("record {kind}"))
            }
            op => Some(format!("{op:?}")),
        })
        .collect()
}

/// `lib`'s 0.2.0 published under provenance alone, the policy then
/// landed asking a review too, so the gate refuses it.
fn wanting_a_review() -> World {
    let (world, _) = published_under(provenance_only());
    let later = world.repo.touch("chore: stricter", &["docs"]);
    world.fakes.landing.land(&world.main, &later);
    world.fakes.policy.require_at(
        &later,
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![
                provenance_from(named(HOST, &[ClaimKind::Provenance], &[])),
                a_review(),
            ],
        },
    );
    world
}

#[test]
fn a_refused_judgment_is_recorded_as_accept_naming_the_artifact_and_the_claim_wanting() {
    let world = wanting_a_review();
    let Ok(Judged::Refused {
        component,
        version,
        index,
        revision,
        artifact,
        unrecorded,
        ..
    }) = judged(&world, &ask("0.2.0", ToldBy::Asked))
    else {
        panic!("the version was not refused")
    };
    assert_eq!(unrecorded, None);
    let refusals = world.fakes.ledger.refusals_recorded();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    let refusal = &refusals[0];
    assert_eq!(refusal.act, Act::Accept);
    assert_eq!(refusal.component.as_ref(), Some(&component));
    assert_eq!(refusal.version.as_ref(), Some(&version));
    assert_eq!(refusal.revision.as_ref(), Some(&revision));
    assert_eq!(refusal.branch, Some(Branch::new("main")));
    assert_eq!(refusal.index.as_ref(), Some(&index));
    assert_eq!(refusal.source.seam, Seam::Policy);
    assert!(
        refusal.words.contains(&artifact.to_string()) && refusal.words.contains("review"),
        "{:?}",
        refusal.words
    );
}

#[test]
fn a_refused_judgment_the_keeper_cannot_record_carries_the_keepers_words() {
    let world = wanting_a_review();
    world.fakes.ledger.fault(
        LedgerOp::Record,
        Fault::Unreadable("disk full".into()),
        Times::UntilHealed,
    );
    let Ok(Judged::Refused { unrecorded, .. }) = judged(&world, &ask("0.2.0", ToldBy::Asked))
    else {
        panic!("the version was not refused")
    };
    let beside = unrecorded.expect("the keeper's words beside the refusal");
    assert!(beside.contains("disk full"), "{beside}");
}
