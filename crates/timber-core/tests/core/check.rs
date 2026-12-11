//! The one check of a move over the fakes: a version of `lib` published
//! in the test, judged against the claims each version requires and then
//! a channel's own, at the branch's landed head.

use crate::world::{build_of, version_of, World, HOST, LANDING};
use serde_json::json;
use timber_core::check::{self, Asked, Count, Judging, Subject, WhyWanting};
use timber_core::{Landed, Published};
use timber_fakes::{FakeSigner, LedgerOp, PolicyOp, SignerOp, StoreOp};
use timber_seams::{
    Approvers, AskedOf, Asker, Audience, Branch, Cause, ChannelId, ChannelName, Check, Claim,
    ClaimKind, Component, ComponentName, DeclaredChannel, Digest, EnvironmentName, Ledger,
    MemberId, Moved, Moves, NamedSigner, Outcome, Promotion, Ran, Required, RequiredClaim,
    Revision, Root, Seam, SeamError, SeamResult, Signer, SignerId, Store, Unbuilt, Version, Why,
};

fn named(id: &str, kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: checks.iter().map(|c| Check::new(*c)).collect(),
        root: None,
    }
}

fn wanted(kind: ClaimKind, signer: NamedSigner, asked_of: AskedOf) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: None,
        environment: None,
        signers: vec![signer],
        asked_of,
    }
}

fn provenance() -> RequiredClaim {
    wanted(
        ClaimKind::Provenance,
        named(HOST, &[ClaimKind::Provenance], &[]),
        AskedOf::Every,
    )
}

/// A verdict of `test` from the landing, asked of built artifacts alone.
fn tested() -> RequiredClaim {
    RequiredClaim {
        check: Some(Check::new("test")),
        ..wanted(
            ClaimKind::Verdict,
            named(LANDING, &[ClaimKind::Verdict], &["test"]),
            AskedOf::Built,
        )
    }
}

/// A review from the reviewer, asked of built artifacts alone.
fn reviewed() -> RequiredClaim {
    wanted(
        ClaimKind::Review,
        named("reviewer", &[ClaimKind::Review], &[]),
        AskedOf::Built,
    )
}

/// A channel's policy requiring `claims`, promoted by `main`.
fn channel(claims: Vec<RequiredClaim>) -> Required {
    let main = named("main", &[ClaimKind::Promotion], &[]);
    Required::Channel {
        claims,
        bound_to: None,
        promoted_by: vec![main.clone()],
        approvers: Approvers::NoneNamed(vec![main]),
    }
}

/// A world whose `lib` was published at its head, each output's build
/// carrying the landing's passing `test`, the claims each version
/// requires being `each_version`.
fn published(each_version: Vec<RequiredClaim>) -> (World, Published) {
    let world = World::new();
    for o in ["lib-pack", "lib-docs"] {
        world.verdict("test", &build_of(o, &world.head), Outcome::Pass, LANDING);
    }
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: each_version,
        },
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    (world, published)
}

fn lib(world: &World) -> Component {
    world
        .declared
        .components
        .iter()
        .find(|c| c.name == ComponentName::new("lib"))
        .cloned()
        .unwrap()
}

/// `subject` judged under `required` at the branch's landed head, the
/// claims of `counted` counted at a move before.
fn judged_counting(
    world: &World,
    subject: &Subject,
    required: &Required,
    counted: &[Digest],
) -> SeamResult<(Judging, Count)> {
    let seams = world.fakes.seams();
    let history = world.history();
    let head = history.head(&world.main)?;
    let at_head = Landed::check(seams.landing.as_ref(), &world.main, &head)?;
    let component = lib(world);
    check::judge(
        &seams,
        &history,
        &Asked {
            branch: &world.main,
            at_head: &at_head,
            component: &component,
            subject,
            counted,
        },
        required,
    )
}

fn judged(world: &World, subject: &Subject, required: &Required) -> SeamResult<(Judging, Count)> {
    judged_counting(world, subject, required, &[])
}

fn named_version(version: &str) -> Subject {
    Subject::Named(Version::new(version))
}

fn count(world: &World, required: &Required) -> Count {
    judged(world, &named_version("0.2.0"), required)
        .expect("the check answered")
        .1
}

fn wanting(count: Count) -> (Digest, RequiredClaim, WhyWanting) {
    match count {
        Count::Wanting {
            artifact,
            wanting,
            why,
        } => (artifact, wanting, why),
        Count::Counted { .. } => panic!("the version was counted"),
    }
}

fn artifacts(published: &Published) -> Vec<Digest> {
    match published {
        Published::Version { artifacts, .. } => {
            artifacts.iter().map(|a| a.digest.clone()).collect()
        }
        Published::Unchanged { .. } => panic!("unchanged: {published:?}"),
    }
}

fn notes(published: &Published) -> (Digest, Digest) {
    match published {
        Published::Version {
            notes: Some(notes), ..
        } => (notes.digest.clone(), notes.claims[0].envelope.clone()),
        other => panic!("no notes: {other:?}"),
    }
}

/// Every write and signature the fakes were asked since `before`.
fn writes_since(world: &World, before: (usize, usize, usize)) -> Vec<String> {
    let mut writes: Vec<String> = world.fakes.store.calls()[before.0..]
        .iter()
        .filter(|c| {
            matches!(
                c.op,
                StoreOp::PutBytes | StoreOp::PutArtifact | StoreOp::Attach | StoreOp::Name
            )
        })
        .map(|c| format!("store {:?}", c.op))
        .collect();
    writes.extend(
        world.fakes.ledger.calls()[before.1..]
            .iter()
            .filter(|c| c.op != LedgerOp::Chain)
            .map(|c| format!("ledger {:?}", c.op)),
    );
    writes.extend(
        world.fakes.signer.calls()[before.2..]
            .iter()
            .filter(|c| c.op == SignerOp::Sign)
            .map(|c| format!("signer {:?}", c.op)),
    );
    writes
}

fn counts(world: &World) -> (usize, usize, usize) {
    (
        world.fakes.store.calls().len(),
        world.fakes.ledger.calls().len(),
        world.fakes.signer.calls().len(),
    )
}

/// A claim of `kind` about `subject` for the head, signed by `signer`
/// and attached.
fn attach(world: &World, subject: &Digest, kind: ClaimKind, signer: &str, body: serde_json::Value) {
    let theirs = FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    let claim = Claim {
        subject: subject.clone(),
        kind,
        revision: world.head.clone(),
        build: None,
        body,
    };
    let envelope = theirs.sign(&claim, &SignerId::new(signer)).unwrap();
    world.fakes.store.attach(subject, &envelope).unwrap();
}

// Requirement: A check resolves the version's name to its index first

#[test]
fn a_named_version_resolves_first_and_the_judging_names_its_index_and_both_revisions() {
    let (world, published) = published(vec![provenance(), tested()]);
    let (_, index) = version_of(&published);
    let before = world.fakes.store.calls().len();
    let (judging, count) = judged(&world, &named_version("0.2.0"), &channel(vec![])).unwrap();
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
    assert_eq!(&judging.index, index);
    assert_eq!(judging.revision, world.head);
    assert_eq!(judging.policy_at, world.head);
    assert_eq!(judging.component, ComponentName::new("lib"));
    let ops: Vec<StoreOp> = world.fakes.store.calls()[before..]
        .iter()
        .map(|c| c.op)
        .collect();
    assert_eq!(ops[0], StoreOp::Resolve, "{ops:?}");
}

#[test]
fn a_version_never_offered_is_absent_naming_its_tag_and_nothing_is_written() {
    let (world, _) = published(vec![provenance()]);
    let before = counts(&world);
    let Err(SeamError::Absent(a)) = judged(&world, &named_version("9.9.9"), &channel(vec![]))
    else {
        panic!("a version never offered was judged")
    };
    assert!(a.what.contains("lib-v9.9.9"), "{}", a.what);
    assert_eq!(a.source.seam, Seam::Store);
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

#[test]
fn an_index_a_chain_moved_to_is_judged_with_no_name_resolved() {
    let (world, published) = published(vec![provenance()]);
    let (_, index) = version_of(&published);
    let before = world.fakes.store.calls().len();
    let at = Subject::At(Moved {
        version: Version::new("0.2.0"),
        index: index.clone(),
    });
    let (judging, count) = judged(&world, &at, &channel(vec![])).unwrap();
    assert!(matches!(count, Count::Counted { .. }), "{count:?}");
    assert_eq!(&judging.index, index);
    assert!(
        !world.fakes.store.calls()[before..]
            .iter()
            .any(|c| c.op == StoreOp::Resolve),
        "the check resolved a name"
    );
}

// Requirement: A check reads the policy at the governed branch's landed head

#[test]
fn the_claims_each_version_requires_are_read_at_the_landed_head_never_at_the_version() {
    let (world, _) = published(vec![provenance()]);
    let later = world.repo.touch("chore: stricter", &["docs"]);
    world.fakes.landing.land(&world.main, &later);
    world.fakes.policy.require_at(
        &later,
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![provenance(), reviewed()],
        },
    );
    let policy = world.fakes.policy.calls().len();
    let (judging, count) = judged(&world, &named_version("0.2.0"), &channel(vec![])).unwrap();
    assert_eq!(judging.policy_at, later);
    assert_eq!(judging.revision, world.head);
    let (_, claim, why) = wanting(count);
    assert_eq!(claim, reviewed());
    assert_eq!(why, WhyWanting::Missing);
    for call in &world.fakes.policy.calls()[policy..] {
        if call.op == PolicyOp::PolicyFor {
            assert_eq!(call.given["revision"], later.as_str(), "{:?}", call.given);
        }
    }
}

#[test]
fn no_claims_each_version_requires_declared_asks_the_channels_alone() {
    let world = World::new();
    world.pushed(&["lib-pack", "lib-docs"]);
    world.publish_one(&world.ask_for("lib")).unwrap();
    let count = count(&world, &channel(vec![]));
    assert_eq!(count, Count::Counted { claims: vec![] });
}

// Requirement: A check judges a landed revision's version by its claims alone

#[test]
fn a_version_whose_revision_did_not_land_is_refused_naming_it_and_nothing_is_written() {
    let (world, _) = published(vec![provenance()]);
    let later = world.repo.touch("feat: lib again", &["crates/lib"]);
    let landing = timber_fakes::FakeLanding::new();
    landing.land(&world.main, &later);
    let mut seams = world.fakes.seams();
    seams.landing = Box::new(landing);
    let history = world.history();
    let at_head = Landed::check(seams.landing.as_ref(), &world.main, &later).unwrap();
    let before = counts(&world);
    let component = lib(&world);
    let Err(SeamError::Refused(r)) = check::judge(
        &seams,
        &history,
        &Asked {
            branch: &world.main,
            at_head: &at_head,
            component: &component,
            subject: &named_version("0.2.0"),
            counted: &[],
        },
        &channel(vec![]),
    ) else {
        panic!("a version whose revision did not land was judged")
    };
    assert_eq!(
        r.why,
        Why::NotLanded {
            branch: Branch::new("main"),
            revision: world.head.clone(),
        }
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

// Requirement: Each artifact is judged against the claims each version
// requires, then the channel's

#[test]
fn every_required_claim_found_counts_the_version_naming_the_claims() {
    let (world, published) = published(vec![provenance(), tested()]);
    let Count::Counted { claims } = count(&world, &channel(vec![])) else {
        panic!("the version was not counted")
    };
    let (_, provenance) = notes(&published);
    assert!(claims.contains(&provenance), "{claims:?}");
    // Each output's provenance and verdict, and the notes' provenance.
    assert_eq!(claims.len(), 5, "{claims:?}");
}

#[test]
fn the_claims_each_version_requires_come_before_the_channels() {
    let world = World::new();
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![wanted(
                ClaimKind::Provenance,
                named("builder", &[ClaimKind::Provenance], &[]),
                AskedOf::Every,
            )],
        },
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let rebuild = wanted(
        ClaimKind::Rebuild,
        named("box", &[ClaimKind::Rebuild], &[]),
        AskedOf::Built,
    );
    let (artifact, claim, _) = wanting(count(&world, &channel(vec![rebuild])));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim.kind, ClaimKind::Provenance);
}

#[test]
fn a_hand_declared_channel_asks_the_claims_each_version_requires_of_the_notes() {
    let world = World::new();
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![wanted(
                ClaimKind::Provenance,
                named("builder", &[ClaimKind::Provenance], &[]),
                AskedOf::Every,
            )],
        },
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let builder = FakeSigner::new();
    builder.hold(&SignerId::new("builder"));
    for artifact in artifacts(&published) {
        let held = world.fakes.store.claims_of(&artifact).unwrap();
        let ours = builder
            .sign(
                &Claim::from_envelope(&held[0]).unwrap(),
                &SignerId::new("builder"),
            )
            .unwrap();
        world.fakes.store.attach(&artifact, &ours).unwrap();
        attach(&world, &artifact, ClaimKind::Review, "reviewer", json!({}));
    }
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![reviewed()])));
    assert_eq!(artifact, notes(&published).0);
    assert_eq!(claim.kind, ClaimKind::Provenance);
    assert_eq!(why, WhyWanting::Missing);
}

#[test]
fn a_verdict_from_a_signer_the_policy_does_not_name_refuses_and_stays_attached() {
    let world = World::new();
    for o in ["lib-pack", "lib-docs"] {
        world.verdict("test", &build_of(o, &world.head), Outcome::Pass, "stranger");
    }
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![provenance(), tested()],
        },
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let first = &artifacts(&published)[0];
    let held = world.fakes.store.claims_of(first).unwrap();
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(&artifact, first);
    assert_eq!(claim, tested());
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
    let verdict = RequiredClaim {
        check: Some(Check::new("test")),
        ..wanted(ClaimKind::Verdict, host, AskedOf::Built)
    };
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![provenance(), verdict.clone()],
        },
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    world.publish_one(&world.ask_for("lib")).unwrap();
    let (_, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(claim, verdict);
    assert_eq!(why, WhyWanting::Missing);
}

#[test]
fn a_provenance_naming_another_revision_does_not_count() {
    let (world, published) = published(vec![provenance()]);
    let builder = FakeSigner::new();
    builder.hold(&SignerId::new("builder"));
    for artifact in artifacts(&published)
        .into_iter()
        .chain([notes(&published).0])
    {
        let held = world.fakes.store.claims_of(&artifact).unwrap();
        let claim = Claim {
            revision: Revision::new("0".repeat(40)),
            ..Claim::from_envelope(&held[0]).unwrap()
        };
        let other = builder.sign(&claim, &SignerId::new("builder")).unwrap();
        world.fakes.store.attach(&artifact, &other).unwrap();
    }
    let required = wanted(
        ClaimKind::Provenance,
        named("builder", &[ClaimKind::Provenance], &[]),
        AskedOf::Every,
    );
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![required.clone()])));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim, required);
    assert_eq!(why, WhyWanting::Missing);
}

#[test]
fn a_report_counts_only_of_the_environment_required() {
    let (world, published) = published(vec![provenance()]);
    let (_, index) = version_of(&published);
    let report = |environment: &str| RequiredClaim {
        environment: Some(timber_seams::EnvironmentName::new(environment)),
        ..wanted(
            ClaimKind::Report,
            named("deployer", &[ClaimKind::Report], &[]),
            AskedOf::Every,
        )
    };
    attach(
        &world,
        index,
        ClaimKind::Report,
        "deployer",
        json!({
            "environment": "first",
            "component": "lib",
            "channel": "stable",
            "version": "0.2.0",
            "index": index,
            "runs": index,
            "converged_at": "2026-01-01T00:00:00Z",
            "at": 0,
        }),
    );
    let (_, claim, _) = wanting(count(&world, &channel(vec![report("second")])));
    assert_eq!(claim, report("second"));
    let counted = count(&world, &channel(vec![report("first")]));
    assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
}

// Requirement: An artifact's making is told by its publisher's provenance

#[test]
fn the_notes_are_judged_against_the_claims_asked_of_every_artifact_alone() {
    let (world, published) = published(vec![provenance(), tested()]);
    let (notes, _) = notes(&published);
    let held = world.fakes.store.claims_of(&notes).unwrap();
    assert_eq!(
        Claim::from_envelope(&held[0]).map(|c| c.build),
        Some(None),
        "the notes' provenance names a build"
    );
    let counted = count(&world, &channel(vec![]));
    assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
}

#[test]
fn a_policy_that_asks_no_provenance_judges_the_notes_as_built() {
    let (world, published) = published(vec![tested()]);
    let (artifact, claim, _) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, notes(&published).0);
    assert_eq!(claim, tested());
}

#[test]
fn a_build_less_provenance_from_a_signer_named_for_no_provenance_makes_nothing_rendered() {
    let (world, published) = published(vec![tested()]);
    let (notes, _) = notes(&published);
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![
                wanted(
                    ClaimKind::Provenance,
                    named("builder", &[ClaimKind::Provenance], &[]),
                    AskedOf::Every,
                ),
                tested(),
            ],
        },
    );
    let (artifact, claim, _) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim.kind, ClaimKind::Provenance);
    assert_ne!(artifact, notes);
}

// Requirement: A rendered artifact still needs the claims asked of every
// artifact

#[test]
fn the_notes_wanting_a_claim_asked_of_every_artifact_refuse_the_version() {
    let (world, published) = published(vec![provenance()]);
    let review = wanted(
        ClaimKind::Review,
        named("reviewer", &[ClaimKind::Review], &[]),
        AskedOf::Every,
    );
    for artifact in artifacts(&published) {
        attach(&world, &artifact, ClaimKind::Review, "reviewer", json!({}));
    }
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![review.clone()])));
    assert_eq!(artifact, notes(&published).0);
    assert_eq!(claim, review);
    assert_eq!(why, WhyWanting::Missing);
}

// Requirement: An expired signer's claim does not count

#[test]
fn a_provenance_from_an_expired_signer_refuses_naming_it() {
    let (world, published) = published(vec![provenance(), tested()]);
    world.fakes.signer.expire(&SignerId::new(HOST));
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim, provenance());
    assert_eq!(
        why,
        WhyWanting::Expired {
            signer: SignerId::new(HOST)
        }
    );
}

#[test]
fn an_expired_signers_claim_a_move_counted_keeps_counting() {
    let (world, _) = published(vec![provenance(), tested()]);
    let Count::Counted { claims } = count(&world, &channel(vec![])) else {
        panic!("the version was not counted before the signer expired")
    };
    world.fakes.signer.expire(&SignerId::new(HOST));
    let (_, now) = judged(&world, &named_version("0.2.0"), &channel(vec![])).unwrap();
    assert!(
        matches!(
            now,
            Count::Wanting {
                why: WhyWanting::Expired { .. },
                ..
            }
        ),
        "{now:?}"
    );
    let (_, counted) =
        judged_counting(&world, &named_version("0.2.0"), &channel(vec![]), &claims).unwrap();
    assert_eq!(counted, Count::Counted { claims });
}

// Requirement: A version is counted or refused whole

#[test]
fn the_second_of_two_artifacts_wanting_refuses_the_version_whole() {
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
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![provenance(), tested()],
        },
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let before = counts(&world);
    let (artifact, claim, why) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, artifacts(&published)[1]);
    assert_eq!(claim, tested());
    assert_eq!(why, WhyWanting::Missing);
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

#[test]
fn the_refusal_a_wanting_makes_names_the_artifact_and_the_claim() {
    let artifact = Digest::of(b"artifact");
    let not = Count::Wanting {
        artifact: artifact.clone(),
        wanting: tested(),
        why: WhyWanting::Missing,
    }
    .counted()
    .unwrap_err();
    let SeamError::Refused(r) = not else {
        panic!("a wanting claim answered {not:?}")
    };
    assert_eq!(
        r.why,
        Why::Wanting {
            kind: ClaimKind::Verdict,
            check: Some(Check::new("test")),
            environment: None,
            signers: vec![SignerId::new(LANDING)],
        }
    );
    let said = r.said.unwrap();
    assert!(said.contains(artifact.as_str()), "{said}");
    assert!(said.contains("verdict of test"), "{said}");
    assert_eq!(
        Count::Counted { claims: vec![] }.counted(),
        Ok(Vec::<Digest>::new())
    );
}

// Requirement: An independent rebuild is counted, never made

fn rebuild() -> RequiredClaim {
    RequiredClaim {
        signers: vec![
            named(HOST, &[ClaimKind::Provenance, ClaimKind::Rebuild], &[]),
            named("verifier", &[ClaimKind::Rebuild], &[]),
        ],
        ..wanted(
            ClaimKind::Rebuild,
            named("verifier", &[], &[]),
            AskedOf::Built,
        )
    }
}

fn rebuild_by(world: &World, published: &Published, signer: &str, matched: bool) {
    for artifact in artifacts(published) {
        attach(
            world,
            &artifact,
            ClaimKind::Rebuild,
            signer,
            json!({ "matched": matched }),
        );
    }
}

#[test]
fn a_rebuild_by_the_offering_host_does_not_count() {
    let (world, published) = published(vec![provenance()]);
    rebuild_by(&world, &published, HOST, true);
    let (_, claim, why) = wanting(count(&world, &channel(vec![rebuild()])));
    assert_eq!(claim, rebuild());
    assert_eq!(
        why,
        WhyWanting::Unmatched {
            signer: SignerId::new(HOST)
        }
    );
}

#[test]
fn a_rebuild_that_did_not_match_does_not_count_and_one_that_did_does() {
    let (world, published) = published(vec![provenance()]);
    rebuild_by(&world, &published, "verifier", false);
    let (_, _, why) = wanting(count(&world, &channel(vec![rebuild()])));
    assert_eq!(
        why,
        WhyWanting::Unmatched {
            signer: SignerId::new("verifier")
        }
    );
    rebuild_by(&world, &published, "verifier", true);
    let counted = count(&world, &channel(vec![rebuild()]));
    assert!(matches!(counted, Count::Counted { .. }), "{counted:?}");
}

// Requirement: A verdict counts only carried in the artifact's provenance

#[test]
fn a_verdict_attached_on_its_own_does_not_count() {
    let world = World::new();
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![provenance(), tested()],
        },
    );
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    for artifact in artifacts(&published) {
        attach(
            &world,
            &artifact,
            ClaimKind::Verdict,
            LANDING,
            json!({ "check": "test", "outcome": "pass" }),
        );
    }
    let (artifact, claim, _) = wanting(count(&world, &channel(vec![])));
    assert_eq!(artifact, artifacts(&published)[0]);
    assert_eq!(claim, tested());
}

// Requirement: A check writes nothing, and timber signs no acceptance

#[test]
fn a_check_writes_nothing_and_signs_nothing() {
    let (world, _) = published(vec![provenance(), tested()]);
    let before = counts(&world);
    count(&world, &channel(vec![]));
    wanting(count(&world, &channel(vec![reviewed()])));
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
}

#[test]
fn an_acceptance_already_attached_counts_for_nothing_and_stays() {
    let (world, published) = published(vec![provenance()]);
    let (_, index) = version_of(&published);
    attach(&world, index, ClaimKind::Acceptance, "gate", json!({}));
    let held = world.fakes.store.claims_of(index).unwrap();
    let acceptance = wanted(
        ClaimKind::Acceptance,
        named("gate", &[ClaimKind::Acceptance], &[]),
        AskedOf::Every,
    );
    let (_, claim, why) = wanting(count(&world, &channel(vec![acceptance.clone()])));
    assert_eq!(claim, acceptance);
    assert_eq!(why, WhyWanting::Missing);
    let (_, claim, _) = wanting(count(&world, &channel(vec![reviewed()])));
    assert_eq!(claim, reviewed());
    assert_eq!(world.fakes.store.claims_of(index).unwrap(), held);
    assert!(held
        .iter()
        .filter_map(Claim::from_envelope)
        .any(|c| c.kind == ClaimKind::Acceptance));
}

#[test]
fn claims_that_cannot_be_read_are_unreadable_naming_the_digest() {
    let (world, _) = published(vec![provenance()]);
    world.fakes.store.fault(
        StoreOp::ClaimsOf,
        timber_fakes::Fault::Unreadable("connection reset by peer".into()),
        timber_fakes::Times::UntilHealed,
    );
    let Err(SeamError::Unreadable(u)) = judged(&world, &named_version("0.2.0"), &channel(vec![]))
    else {
        panic!("claims that cannot be read were judged")
    };
    assert_eq!(u.source.seam, Seam::Store);
    assert_eq!(u.said.as_deref(), Some("connection reset by peer"));
}

// Requirement: A move's signer is one the channel's policy names for its
// kind

fn declared(name: &str, moves: Moves) -> DeclaredChannel {
    DeclaredChannel {
        channel: ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new(name)),
        moves,
    }
}

/// The root `acme`, as a policy over the fakes holds it.
fn acme() -> Root {
    Root {
        name: "acme".into(),
        bytes: b"acme's trusted root".to_vec(),
    }
}

/// `beta` follows each publish, promoted by `ci`, its one approver `desk`,
/// listed under the root `acme`, a member where the fake signer scripts
/// it as one.
fn beta() -> (DeclaredChannel, Required) {
    let ci = named("ci", &[ClaimKind::Promotion], &[]);
    let desk = NamedSigner {
        root: Some(acme()),
        ..named("desk", &[ClaimKind::Promotion], &[])
    };
    (
        declared("beta", Moves::EachPublish { prereleases: false }),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![ci],
            approvers: Approvers::Named(vec![desk]),
        },
    )
}

fn a_publish() -> Cause {
    Cause::Publish {
        revision: Revision::new("4f2a9c1"),
        index: Digest::of(b"0.2.0's index"),
    }
}

fn signed(
    channel: &(DeclaredChannel, Required),
    signer: &str,
    asker: Asker,
    cause: Option<&Cause>,
) -> SeamResult<()> {
    check::may_sign(&channel.0, &channel.1, &SignerId::new(signer), asker, cause)
}

fn refused_why(answer: SeamResult<()>) -> Why {
    match answer {
        Err(SeamError::Refused(r)) => r.why,
        other => panic!("the move's signer was not refused: {other:?}"),
    }
}

fn ids(ids: &[&str]) -> Vec<SignerId> {
    ids.iter().map(|id| SignerId::new(*id)).collect()
}

#[test]
fn each_kind_of_move_counts_through_its_own_list() {
    let beta = beta();
    let publish = a_publish();
    assert_eq!(signed(&beta, "ci", Asker::Ci, Some(&publish)), Ok(()));
    assert_eq!(signed(&beta, "desk", Asker::Person, None), Ok(()));
    assert_eq!(
        refused_why(signed(&beta, "ci", Asker::Person, None)),
        Why::NotApprover {
            channel: beta.0.channel.clone(),
            asker: SignerId::new("ci"),
            approvers: ids(&["desk"]),
        }
    );
    assert_eq!(
        refused_why(signed(&beta, "desk", Asker::Ci, Some(&publish))),
        Why::NotPromoter {
            channel: beta.0.channel.clone(),
            signer: SignerId::new("desk"),
            promoters: ids(&["ci"]),
        }
    );
}

#[test]
fn a_stolen_build_credential_signs_no_move_that_counts() {
    let beta = beta();
    assert_eq!(
        refused_why(signed(&beta, "builder", Asker::Ci, Some(&a_publish()))),
        Why::NotPromoter {
            channel: beta.0.channel.clone(),
            signer: SignerId::new("builder"),
            promoters: ids(&["ci"]),
        }
    );
}

#[test]
fn the_policys_move_needs_a_cause_that_fits_how_the_channel_moves() {
    let beta = beta();
    let reports = Cause::Reports(vec![Digest::of(b"first's report")]);
    assert_eq!(
        refused_why(signed(&beta, "ci", Asker::Ci, Some(&reports))),
        Why::CauseUnfit {
            channel: beta.0.channel.clone(),
            cause: Some(reports.clone()),
            moves: Moves::EachPublish { prereleases: false },
        }
    );
    assert_eq!(
        refused_why(signed(&beta, "ci", Asker::Ci, None)),
        Why::CauseUnfit {
            channel: beta.0.channel.clone(),
            cause: None,
            moves: Moves::EachPublish { prereleases: false },
        }
    );

    let stable = (declared("stable", Moves::Promotion), beta.1.clone());
    let publish = a_publish();
    let Why::CauseUnfit { cause, moves, .. } =
        refused_why(signed(&stable, "ci", Asker::Ci, Some(&publish)))
    else {
        panic!("a publish's move of a channel that follows none was not refused as unfit")
    };
    assert_eq!((cause, moves), (Some(publish), Moves::Promotion));

    let second = (
        declared(
            "second",
            Moves::Bound {
                to: ChannelName::new("first"),
                after: vec![EnvironmentName::new("first")],
            },
        ),
        beta.1.clone(),
    );
    assert_eq!(signed(&second, "ci", Asker::Ci, Some(&reports)), Ok(()));
    assert!(matches!(
        refused_why(signed(&second, "ci", Asker::Ci, Some(&a_publish()))),
        Why::CauseUnfit { .. }
    ));
}

#[test]
fn a_persons_move_of_a_channel_an_after_makes_is_refused_naming_the_signer() {
    let second = (
        declared(
            "second",
            Moves::Bound {
                to: ChannelName::new("first"),
                after: vec![EnvironmentName::new("first")],
            },
        ),
        beta().1,
    );
    let Err(SeamError::Refused(r)) = signed(&second, "desk", Asker::Person, None) else {
        panic!("a person's move of a channel an after makes was not refused")
    };
    assert_eq!(
        r.why,
        Why::MovesOnReports {
            channel: second.0.channel.clone(),
            after: vec![EnvironmentName::new("first")],
        }
    );
    assert!(r.said.unwrap().contains("desk"));
}

#[test]
fn a_persons_move_where_the_channel_names_no_approvers_counts_through_the_promotion_signers() {
    let (main, desk) = (
        named("main", &[ClaimKind::Promotion], &[]),
        named("desk", &[ClaimKind::Promotion], &[]),
    );
    let stable = (
        declared(
            "stable",
            Moves::Bound {
                to: ChannelName::new("beta"),
                after: vec![],
            },
        ),
        Required::Channel {
            claims: vec![],
            bound_to: Some(ChannelName::new("beta")),
            promoted_by: vec![main.clone()],
            approvers: Approvers::NoneNamed(vec![main, desk]),
        },
    );
    assert_eq!(signed(&stable, "desk", Asker::Person, None), Ok(()));
    assert_eq!(signed(&stable, "main", Asker::Person, None), Ok(()));
    assert_eq!(
        refused_why(signed(&stable, "laptop", Asker::Person, None)),
        Why::NotApprover {
            channel: stable.0.channel.clone(),
            asker: SignerId::new("laptop"),
            approvers: ids(&["main", "desk"]),
        }
    );
}

// Requirement: A person's move of a channel bound to no other asks the
// build record

#[test]
fn a_persons_move_of_a_channel_bound_to_no_other_asks_the_build_record() {
    let (world, published) = published(vec![provenance()]);
    let (judging, _) = judged(&world, &named_version("0.2.0"), &channel(vec![])).unwrap();
    let edge = declared("edge", Moves::Promotion);
    let before = counts(&world);
    let Err(SeamError::Refused(r)) = judging.built_for(
        &world.fakes.seams(),
        &world.main,
        &edge,
        &channel(vec![]),
        Asker::Person,
    ) else {
        panic!("a person's move of a channel bound to no other asked no build record")
    };
    let Why::BuildRecord {
        artifact,
        branch,
        revision,
        why,
    } = r.why
    else {
        panic!("refused for another reason: {:?}", r.why)
    };
    assert!(artifacts(&published).contains(&artifact), "{artifact}");
    assert_eq!(branch, Branch::new("main"));
    assert_eq!(revision, world.head);
    assert_eq!(
        why,
        Unbuilt::NoProvenance,
        "the host's provenance is no promoter's"
    );
    assert_eq!(writes_since(&world, before), Vec::<String>::new());
    assert!(
        judging
            .built_for(
                &world.fakes.seams(),
                &world.main,
                &edge,
                &channel(vec![]),
                Asker::Ci
            )
            .is_err(),
        "the policy's move asked no build record"
    );
}

#[test]
fn a_bound_channels_person_move_asks_no_build_record() {
    let (world, _) = published(vec![provenance()]);
    let (judging, _) = judged(&world, &named_version("0.2.0"), &channel(vec![])).unwrap();
    let stable = declared(
        "stable",
        Moves::Bound {
            to: ChannelName::new("beta"),
            after: vec![],
        },
    );
    let before = world.fakes.signer.calls().len();
    assert_eq!(
        judging.built_for(
            &world.fakes.seams(),
            &world.main,
            &stable,
            &channel(vec![]),
            Asker::Person
        ),
        Ok(())
    );
    assert!(
        !world.fakes.signer.calls()[before..]
            .iter()
            .any(|c| c.op == SignerOp::Verify),
        "a bound channel's person's move asked the version's provenance"
    );
}

// Requirement: A move moves from where its predecessor moved to

fn a_move(from: Option<&str>, to: &str) -> Promotion {
    let moved = |version: &str| timber_seams::Moved {
        version: Version::new(version),
        index: Digest::of(version.as_bytes()),
    };
    Promotion {
        channel: ChannelName::new("stable"),
        component: ComponentName::new("lib"),
        to: moved(to),
        from: from.map(moved),
        predecessor: from.map(|f| Digest::of(format!("the move to {f}").as_bytes())),
        asked_by: Some(SignerId::new("desk")),
        asker: Some(Asker::Person),
        cause: None,
        policy: timber_seams::Satisfied {
            revision: Revision::new("4f2a9c1"),
            claims: vec![],
        },
        at: 0,
    }
}

fn stable() -> ChannelId {
    ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("stable"))
}

#[test]
fn a_first_move_from_nothing_counts() {
    assert_eq!(
        check::moves_from(&stable(), None, &a_move(None, "0.1.0")),
        Ok(())
    );
}

#[test]
fn a_move_from_where_the_claim_before_it_moved_counts() {
    let first = a_move(None, "0.1.0");
    assert_eq!(
        check::moves_from(&stable(), Some(&first), &a_move(Some("0.1.0"), "0.2.0")),
        Ok(())
    );
}

#[test]
fn a_head_that_moves_from_where_the_channel_was_not_is_refused_naming_both() {
    let first = a_move(None, "0.1.0");
    let Err(SeamError::Refused(r)) =
        check::moves_from(&stable(), Some(&first), &a_move(Some("0.3.0"), "0.4.0"))
    else {
        panic!("a head moving from elsewhere counted")
    };
    assert_eq!(
        r.why,
        Why::MovesFrom {
            channel: stable(),
            should: Some(Digest::of(b"0.1.0")),
            names: Some(Digest::of(b"0.3.0")),
        }
    );
}

#[test]
fn a_first_move_that_names_where_it_moved_from_is_refused_naming_nothing_and_it() {
    let Err(SeamError::Refused(r)) =
        check::moves_from(&stable(), None, &a_move(Some("0.1.0"), "0.2.0"))
    else {
        panic!("a first move naming a version it moved from counted")
    };
    assert_eq!(
        r.why,
        Why::MovesFrom {
            channel: stable(),
            should: None,
            names: Some(Digest::of(b"0.1.0")),
        }
    );
    assert!(r.why.to_string().contains("should move from nothing"));
}

#[test]
fn a_move_after_a_first_that_names_nothing_it_moves_from_is_refused() {
    let first = a_move(None, "0.1.0");
    let Err(SeamError::Refused(r)) =
        check::moves_from(&stable(), Some(&first), &a_move(None, "0.2.0"))
    else {
        panic!("a second move from nothing counted")
    };
    assert_eq!(
        r.why,
        Why::MovesFrom {
            channel: stable(),
            should: Some(Digest::of(b"0.1.0")),
            names: None,
        }
    );
}

// Requirement: A move the policy makes is made in a run on the governed
// branch; A person's move is made in no CI job's run

/// `beta`'s move of `asker`'s kind, signed by `signer` as the fake signer
/// signs, told through the list its kind names and then for its run on
/// the world's branch.
fn told_in_run(world: &World, signer: &str, asker: Asker) -> SeamResult<()> {
    told_under(world, beta(), signer, asker)
}

/// `desk` scripted as the member `mbr_7Q2` under `acme`.
fn desk_a_member(world: &World) {
    world
        .fakes
        .signer
        .member(&SignerId::new("desk"), &MemberId::new("mbr_7Q2"), &acme());
}

/// `beta`'s move of `asker`'s kind under `channel`'s policy, signed by
/// `signer` as the fake signer signs, told through the list its kind
/// names and then for its run on the world's branch.
fn told_under(
    world: &World,
    (declared, required): (DeclaredChannel, Required),
    signer: &str,
    asker: Asker,
) -> SeamResult<()> {
    let promotion = Promotion {
        channel: ChannelName::new("beta"),
        asked_by: Some(SignerId::new(signer)),
        asker: Some(asker),
        cause: (asker == Asker::Ci).then(a_publish),
        ..a_move(None, "0.2.0")
    };
    world.fakes.signer.hold(&SignerId::new(signer));
    let envelope = world.fakes.signer.sign(
        &promotion.claim(Revision::new("4f2a9c1")),
        &SignerId::new(signer),
    )?;
    let (kind, made) = check::signed(
        &world.fakes.seams(),
        &declared,
        &required,
        &envelope,
        &promotion,
        None,
    )?;
    assert_eq!(kind, asker);
    check::ran(&world.main, kind, &made)
}

#[test]
fn the_policys_move_made_in_a_run_on_the_governed_branch_counts() {
    let world = World::new();
    world
        .fakes
        .signer
        .in_run(&SignerId::new("ci"), Some(&world.main));
    assert_eq!(told_in_run(&world, "ci", Asker::Ci), Ok(()));
}

#[test]
fn the_policys_move_made_in_no_run_is_refused_naming_its_signer_and_the_branch() {
    let world = World::new();
    assert_eq!(
        refused_why(told_in_run(&world, "ci", Asker::Ci)),
        Why::MoveRun {
            signer: SignerId::new("ci"),
            branch: Branch::new("main"),
            ran: None,
        }
    );
}

#[test]
fn the_policys_move_made_in_a_run_on_another_branch_or_none_is_refused_naming_the_run() {
    let world = World::new();
    let dev = Branch::new("dev");
    world.fakes.signer.in_run(&SignerId::new("ci"), Some(&dev));
    assert_eq!(
        refused_why(told_in_run(&world, "ci", Asker::Ci)),
        Why::MoveRun {
            signer: SignerId::new("ci"),
            branch: Branch::new("main"),
            ran: Some(Ran {
                branch: Some(dev),
                revision: Revision::new("4f2a9c1"),
            }),
        }
    );
    world.fakes.signer.in_run(&SignerId::new("ci"), None);
    let Why::MoveRun { ran, .. } = refused_why(told_in_run(&world, "ci", Asker::Ci)) else {
        panic!("a move made in a run on no branch was not refused for its run")
    };
    assert_eq!(ran.and_then(|r| r.branch), None);
}

#[test]
fn a_persons_move_made_in_a_ci_jobs_run_is_refused_naming_its_signer_and_the_run() {
    let world = World::new();
    desk_a_member(&world);
    world
        .fakes
        .signer
        .in_run(&SignerId::new("desk"), Some(&world.main));
    assert_eq!(
        refused_why(told_in_run(&world, "desk", Asker::Person)),
        Why::PersonInRun {
            signer: SignerId::new("desk"),
            ran: Ran {
                branch: Some(Branch::new("main")),
                revision: Revision::new("4f2a9c1"),
            },
        }
    );
}

#[test]
fn a_persons_move_made_in_no_run_counts_its_signer() {
    let world = World::new();
    desk_a_member(&world);
    assert_eq!(told_in_run(&world, "desk", Asker::Person), Ok(()));
}

// Requirement: A person's move counts only through a member's signature;
// A move's signer is one the channel's policy names for its kind

#[test]
fn a_members_person_move_counts_naming_the_member() {
    let world = World::new();
    desk_a_member(&world);
    let (declared, required) = beta();
    let promotion = Promotion {
        channel: ChannelName::new("beta"),
        asked_by: None,
        asker: Some(Asker::Person),
        cause: None,
        ..a_move(None, "0.2.0")
    };
    world.fakes.signer.hold(&SignerId::new("desk"));
    let envelope = world
        .fakes
        .signer
        .sign(
            &promotion.claim(Revision::new("4f2a9c1")),
            &SignerId::new("desk"),
        )
        .unwrap();
    let (kind, made) = check::signed(
        &world.fakes.seams(),
        &declared,
        &required,
        &envelope,
        &promotion,
        None,
    )
    .unwrap();
    assert_eq!(kind, Asker::Person);
    assert_eq!(made.signer, SignerId::new("desk"));
    assert_eq!(made.member, Some(MemberId::new("mbr_7Q2")));
}

#[test]
fn a_persons_move_by_a_key_a_key_service_or_a_workflow_identity_is_refused_as_no_members() {
    for (verified_by, in_run) in [
        ("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv desk@laptop", false),
        (
            "arn:aws:kms:us-east-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab",
            false,
        ),
        (
            "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main",
            true,
        ),
    ] {
        let world = World::new();
        if in_run {
            world
                .fakes
                .signer
                .in_run(&SignerId::new("desk"), Some(&world.main));
        }
        let (declared, mut required) = beta();
        let Required::Channel { approvers, .. } = &mut required else {
            unreachable!("beta's policy is a channel's")
        };
        *approvers = Approvers::Named(vec![NamedSigner {
            verified_by: verified_by.into(),
            root: None,
            ..named("desk", &[ClaimKind::Promotion], &[])
        }]);
        let before = world.fakes.ledger.calls().len();
        assert_eq!(
            refused_why(told_under(
                &world,
                (declared, required),
                "desk",
                Asker::Person
            )),
            Why::NotAMember {
                channel: beta().0.channel,
                signer: SignerId::new("desk"),
            },
            "{verified_by}"
        );
        assert!(
            !world.fakes.ledger.calls()[before..]
                .iter()
                .any(|c| c.op == LedgerOp::Append),
            "{verified_by}: a refused move was appended"
        );
    }
}

#[test]
fn a_promoters_person_move_is_refused_through_the_approvers_before_its_member() {
    let world = World::new();
    world
        .fakes
        .signer
        .in_run(&SignerId::new("ci"), Some(&world.main));
    assert_eq!(
        refused_why(told_in_run(&world, "ci", Asker::Person)),
        Why::NotApprover {
            channel: beta().0.channel,
            asker: SignerId::new("ci"),
            approvers: ids(&["desk"]),
        }
    );
}

// Requirement: Every check refuses a move that names no asker's kind

#[test]
fn a_move_that_names_no_askers_kind_is_refused_naming_its_claim_and_signer_before_it_is_told() {
    let world = World::new();
    let (declared, required) = beta();
    world
        .fakes
        .signer
        .in_run(&SignerId::new("ci"), Some(&world.main));
    let promotion = Promotion {
        channel: ChannelName::new("beta"),
        asked_by: Some(SignerId::new("ci")),
        asker: None,
        cause: Some(a_publish()),
        ..a_move(None, "0.2.0")
    };
    world.fakes.signer.hold(&SignerId::new("ci"));
    let envelope = world
        .fakes
        .signer
        .sign(
            &promotion.claim(Revision::new("4f2a9c1")),
            &SignerId::new("ci"),
        )
        .unwrap();
    let before = world.fakes.signer.calls().len();
    let answer = check::signed(
        &world.fakes.seams(),
        &declared,
        &required,
        &envelope,
        &promotion,
        Some("the head of beta".into()),
    );
    let Err(SeamError::Refused(not)) = answer else {
        panic!("a move that names no asker's kind was not refused: {answer:?}")
    };
    assert_eq!(
        not.why,
        Why::NoAskersKind {
            channel: beta().0.channel,
            claim: envelope.digest(),
            signer: Some(SignerId::new("ci")),
        }
    );
    assert_eq!(not.source.seam, Seam::Policy);
    assert_eq!(not.said.as_deref(), Some("the head of beta"));
    let words = SeamError::Refused(not).to_string();
    assert!(
        words.contains(&envelope.digest().to_string())
            && words.contains("ci")
            && words.contains("lib/beta")
            && words.contains("names no asker's kind"),
        "{words}"
    );
    assert!(
        !world.fakes.signer.calls()[before..]
            .iter()
            .any(|c| c.op == SignerOp::Verify),
        "the signer seam was asked to verify a move that names no kind"
    );
    assert_eq!(check::kind(&envelope, &promotion).ok(), None);
    assert_eq!(
        check::kind(
            &envelope,
            &Promotion {
                asker: Some(Asker::Ci),
                ..promotion
            }
        ),
        Ok(Asker::Ci)
    );
}

// Requirement: A bound channel's move is to a version its bound channel
// held

/// `stable`, bound to `beta`.
fn stable_bound_to_beta() -> DeclaredChannel {
    declared(
        "stable",
        Moves::Bound {
            to: ChannelName::new("beta"),
            after: vec![],
        },
    )
}

fn lib_beta() -> ChannelId {
    ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta"))
}

/// `beta`'s chain in the world's ledger moved to each of `versions` in
/// turn, each promotion signed by `ci` as the fake signer signs and
/// appended after the one before it.
fn beta_moved_to(world: &World, versions: &[&str]) {
    let ci = SignerId::new("ci");
    world.fakes.signer.hold(&ci);
    let mut head: Option<Digest> = None;
    let mut from: Option<&str> = None;
    for version in versions {
        let promotion = Promotion {
            channel: ChannelName::new("beta"),
            asked_by: Some(ci.clone()),
            asker: Some(Asker::Ci),
            cause: Some(a_publish()),
            ..a_move(from, version)
        };
        let envelope = world
            .fakes
            .signer
            .sign(&promotion.claim(Revision::new("4f2a9c1")), &ci)
            .expect("the fake signer signs a held identity");
        head = Some(
            world
                .fakes
                .ledger
                .append(&lib_beta(), &envelope, head.as_ref())
                .expect("the fake ledger appends after its head"),
        );
        from = Some(version);
    }
}

fn held_by_stable(world: &World, version: &str) -> SeamResult<()> {
    check::held_by(
        &world.fakes.ledger,
        &stable_bound_to_beta(),
        &Digest::of(version.as_bytes()),
    )
}

fn never_held() -> Why {
    Why::NeverHeld {
        channel: stable(),
        bound_to: lib_beta(),
    }
}

#[test]
fn a_version_the_bound_channel_moved_to_and_has_since_left_counts() {
    let world = World::new();
    beta_moved_to(&world, &["0.2.0", "0.3.0"]);
    assert_eq!(held_by_stable(&world, "0.2.0"), Ok(()));
    assert_eq!(held_by_stable(&world, "0.3.0"), Ok(()));
}

#[test]
fn a_version_no_promotion_of_the_bound_channel_moved_to_is_refused_naming_both() {
    let world = World::new();
    beta_moved_to(&world, &["0.2.0", "0.3.0"]);
    let Err(SeamError::Refused(r)) = held_by_stable(&world, "0.4.0") else {
        panic!("a version beta never held counted")
    };
    assert_eq!(r.source.seam, Seam::Ledger);
    assert_eq!(r.why, never_held());
    assert_eq!(
        r.why.to_string(),
        "lib/stable is bound to lib/beta, whose chain never held the version"
    );
}

#[test]
fn a_bound_channel_the_ledger_holds_no_chain_of_holds_nothing() {
    let world = World::new();
    assert_eq!(refused_why(held_by_stable(&world, "0.2.0")), never_held());
}

#[test]
fn a_bound_channels_chain_answered_as_last_read_serves() {
    let world = World::new();
    beta_moved_to(&world, &["0.2.0"]);
    world
        .fakes
        .ledger
        .chain(&lib_beta())
        .expect("beta's chain is read once from the source");
    world.fakes.ledger.unreachable("ref unreadable");
    assert!(matches!(
        world.fakes.ledger.chain(&lib_beta()).map(|c| c.read),
        Ok(timber_seams::Read::Kept { .. })
    ));
    assert_eq!(held_by_stable(&world, "0.2.0"), Ok(()));
    assert_eq!(refused_why(held_by_stable(&world, "0.3.0")), never_held());
}

#[test]
fn a_channel_bound_to_none_counts_with_no_chain_read() {
    let world = World::new();
    let before = world.fakes.ledger.calls().len();
    for moves in [Moves::EachPublish { prereleases: false }, Moves::Promotion] {
        assert_eq!(
            check::held_by(
                &world.fakes.ledger,
                &declared("stable", moves),
                &Digest::of(b"0.4.0"),
            ),
            Ok(())
        );
    }
    let asked = world.fakes.ledger.calls()[before..].to_vec();
    assert!(
        asked.iter().all(|c| c.op != LedgerOp::Chain),
        "a chain was read for a channel bound to none: {asked:?}"
    );
}

// Requirement: A layout's admission counts a promotion through the checks
// of a move

/// A person's move of `beta` signed by `signer` as the fake signer signs,
/// and what the fake signer tells of it through `listing`.
fn person_made_through(world: &World, signer: &str, listing: NamedSigner) -> timber_seams::Made {
    let promotion = Promotion {
        channel: ChannelName::new("beta"),
        asked_by: None,
        asker: Some(Asker::Person),
        cause: None,
        ..a_move(None, "0.2.0")
    };
    world.fakes.signer.hold(&SignerId::new(signer));
    let envelope = world
        .fakes
        .signer
        .sign(
            &promotion.claim(Revision::new("4f2a9c1")),
            &SignerId::new(signer),
        )
        .unwrap();
    world.fakes.signer.verify(&envelope, &[listing]).unwrap()
}

#[test]
fn the_member_test_refuses_a_persons_move_by_a_host_key_and_passes_a_members_and_the_policys() {
    let world = World::new();
    let channel = beta().0.channel;
    let by_key = person_made_through(
        &world,
        "desk",
        NamedSigner {
            verified_by: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv desk@laptop".into(),
            root: None,
            ..named("desk", &[ClaimKind::Promotion], &[])
        },
    );
    assert_eq!(by_key.member, None);
    let Err(SeamError::Refused(not)) = check::member(&channel, Asker::Person, &by_key) else {
        panic!("a person's move by a host key passed the member test")
    };
    assert_eq!(
        not.why,
        Why::NotAMember {
            channel: channel.clone(),
            signer: SignerId::new("desk"),
        }
    );
    assert_eq!(not.source.seam, Seam::Policy);
    let words = SeamError::Refused(not).to_string();
    assert!(
        words.contains("lib/beta")
            && words.contains("desk")
            && words.contains("a person's move is signed by a member"),
        "{words}"
    );
    assert_eq!(
        check::member(&channel, Asker::Ci, &by_key),
        Ok(()),
        "the policy's move asks no member"
    );

    desk_a_member(&world);
    let by_member = person_made_through(
        &world,
        "desk",
        NamedSigner {
            root: Some(acme()),
            ..named("desk", &[ClaimKind::Promotion], &[])
        },
    );
    assert_eq!(by_member.member, Some(MemberId::new("mbr_7Q2")));
    assert_eq!(check::member(&channel, Asker::Person, &by_member), Ok(()));
}

/// `main`'s provenance of `artifact` at `revision`, signed as the fake
/// signer signs and forged as made in a run on `branch` at `revision`.
fn provenance_in_run(
    world: &World,
    artifact: &Digest,
    revision: &Revision,
    branch: &str,
) -> timber_seams::Envelope {
    let main = SignerId::new("main");
    world.fakes.signer.hold(&main);
    let claim = Claim {
        subject: artifact.clone(),
        kind: ClaimKind::Provenance,
        revision: revision.clone(),
        build: None,
        body: json!(null),
    };
    let envelope = world.fakes.signer.sign(&claim, &main).unwrap();
    FakeSigner::forge_run(
        &envelope,
        Some(&Ran {
            branch: Some(Branch::new(branch)),
            revision: revision.clone(),
        }),
    )
}

#[test]
fn the_build_record_over_two_artifacts_refuses_the_second_made_in_a_run_on_another_branch() {
    let world = World::new();
    let revision = Revision::new("4f2a9c1");
    let (first, second) = (Digest::of(b"lib-pack"), Digest::of(b"notes"));
    let on_first = vec![provenance_in_run(&world, &first, &revision, "main")];
    let on_second = vec![provenance_in_run(&world, &second, &revision, "dev")];
    let promoters = [named("main", &[ClaimKind::Promotion], &[])];
    let artifacts = [
        (&first, on_first.as_slice()),
        (&second, on_second.as_slice()),
    ];
    let Err(SeamError::Refused(not)) = check::build_record(
        &world.fakes.seams(),
        &world.main,
        &revision,
        &promoters,
        &artifacts,
    ) else {
        panic!("a version whose second artifact was built on dev has its build record")
    };
    assert_eq!(
        not.why,
        Why::BuildRecord {
            artifact: second.clone(),
            branch: Branch::new("main"),
            revision: revision.clone(),
            why: Unbuilt::OtherBranch {
                signer: SignerId::new("main"),
                ran: Ran {
                    branch: Some(Branch::new("dev")),
                    revision: revision.clone(),
                },
            },
        }
    );
    let words = SeamError::Refused(not).to_string();
    assert!(
        words.contains(second.as_str()) && words.contains("a run on dev"),
        "{words}"
    );
    assert_eq!(
        check::build_record(
            &world.fakes.seams(),
            &world.main,
            &revision,
            &promoters,
            &artifacts[..1],
        ),
        Ok(()),
        "the first artifact, built in a run on main, has no build record"
    );
}
