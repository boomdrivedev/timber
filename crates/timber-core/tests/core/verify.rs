//! Which signer the policy names made each attestation on a version, over
//! a version published in the test.

use crate::world;
use std::cell::RefCell;
use std::rc::Rc;

use crate::world::{build_of, World, HOST, LANDING};
use serde_json::json;
use timber_core::{verify, Published, Told, Verified, VerifiedNotes, VerifyAsk, NOTES};
use timber_fakes::{Fault, LandingOp, PolicyOp, SignerOp, StoreOp, Times};
use timber_seams::{
    Approvers, AskedOf, Audience, ChannelId, ChannelName, Check, Claim, ClaimKind, ComponentName,
    DeclaredEnvironment, Digest, Envelope, Held, IndexMeta, Manifest, Name, NamedSigner, Outcome,
    Policy, PolicyChannels, Required, RequiredClaim, Revision, Seam, SeamError, SeamResult,
    SignerId, Store, Version, Why,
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

/// Acceptance requires the host's provenance and the landing's verdict
/// of `test`.
fn acceptance() -> Required {
    Required::Acceptance {
        claims: vec![
            RequiredClaim {
                kind: ClaimKind::Provenance,
                check: None,
                environment: None,
                signers: vec![named(HOST, &[ClaimKind::Provenance], &[])],
                asked_of: AskedOf::Every,
            },
            RequiredClaim {
                kind: ClaimKind::Verdict,
                check: Some(Check::new("test")),
                environment: None,
                signers: vec![named(LANDING, &[ClaimKind::Verdict], &["test"])],
                asked_of: AskedOf::Every,
            },
        ],
    }
}

/// A world whose `lib` was published at its head with two verdicts of
/// the landing's on each output's build, under the acceptance policy.
fn published() -> (World, Published) {
    let world = World::new();
    for o in ["lib-pack", "lib-docs"] {
        let build = build_of(o, &world.head);
        world.verdict("test", &build, Outcome::Pass, LANDING);
        world.verdict("lint", &build, Outcome::Pass, LANDING);
    }
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    world.pushed(&["lib-pack", "lib-docs"]);
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    (world, published)
}

fn ask(version: &str) -> VerifyAsk {
    VerifyAsk {
        branch: timber_seams::Branch::new("main"),
        component: Some(ComponentName::new("lib")),
        version: Version::new(version),
        audience: Audience::Acceptance,
    }
}

fn verified(world: &World, ask: &VerifyAsk) -> SeamResult<Verified> {
    verify(&world.fakes.seams(), &world.history(), ask)
}

fn provenances(verified: &Verified) -> Vec<&Told> {
    verified
        .claims
        .iter()
        .filter(|t| t.kind == Some(ClaimKind::Provenance))
        .collect()
}

fn carried(verified: &Verified) -> Vec<&Told> {
    verified
        .claims
        .iter()
        .filter(|t| t.carried_in.is_some())
        .collect()
}

// Requirement: Verify resolves the version to its index first

#[test]
fn a_declared_components_version_is_verified_by_its_component_and_tag() {
    let (world, published) = published();
    let (_, index) = world::version_of(&published);
    let before = world.fakes.store.calls().len();
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(&verified.index, index);
    assert_eq!(
        world::resolved_since(&world.fakes.store, before),
        ["lib:lib-v0.2.0"]
    );
}

#[test]
fn an_undeclared_components_version_is_verified_by_its_bare_tag() {
    let world = World::with_policy(world::UNDECLARED);
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    let published = world.publish_one(&world.ask()).unwrap();
    let (_, index) = world::version_of(&published);
    let before = world.fakes.store.calls().len();
    let verified = verified(
        &world,
        &VerifyAsk {
            component: None,
            ..ask("0.1.0")
        },
    )
    .unwrap();
    assert_eq!(&verified.index, index);
    assert_eq!(verified.tag, "v0.1.0");
    assert_eq!(
        world::resolved_since(&world.fakes.store, before),
        ["v0.1.0"]
    );
}

#[test]
fn a_published_version_names_its_index_and_every_artifact() {
    let (world, published) = published();
    let Published::Version {
        index, artifacts, ..
    } = &published
    else {
        unreachable!()
    };
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(&verified.index, index);
    assert_eq!(verified.tag, "lib-v0.2.0");
    assert_eq!(verified.revision, world.head);
    assert_eq!(
        verified.artifacts[..2]
            .iter()
            .map(|a| &a.digest)
            .collect::<Vec<_>>(),
        artifacts.iter().map(|a| &a.digest).collect::<Vec<_>>()
    );
    let [.., notes] = verified.artifacts.as_slice() else {
        unreachable!()
    };
    assert_eq!(verified.artifacts.len(), 3);
    assert_eq!(notes.meta.ecosystem().as_str(), NOTES);
}

#[test]
fn a_version_never_published_is_absent_naming_its_name() {
    let (world, _) = published();
    let Err(SeamError::Absent(a)) = verified(&world, &ask("9.9.9")) else {
        panic!("a version never published was verified")
    };
    assert!(a.what.contains("lib-v9.9.9"), "{}", a.what);
    assert_eq!(a.source.seam, Seam::Store);
}

#[test]
fn several_components_and_none_named_is_refused_naming_them() {
    let (world, _) = published();
    let Err(SeamError::Refused(r)) = verified(
        &world,
        &VerifyAsk {
            component: None,
            ..ask("0.2.0")
        },
    ) else {
        panic!("a version of no component was verified")
    };
    assert_eq!(
        r.why,
        Why::WhichComponent {
            declared: vec![ComponentName::new("lib"), ComponentName::new("web")]
        }
    );
}

// Requirement: Verify reads the policy at the version's landed revision

/// A policy that delegates to the fake and records, at each asking, how
/// many times the landing had said yes.
struct Watched {
    inner: timber_fakes::FakePolicy,
    landing: timber_fakes::FakeLanding,
    seen: Rc<RefCell<Vec<Vec<(Revision, bool)>>>>,
}

impl Policy for Watched {
    fn policy_for(&self, revision: &Revision, audience: &Audience) -> SeamResult<Required> {
        let yeses = self
            .landing
            .calls()
            .into_iter()
            .filter(|c| c.op == LandingOp::Landed)
            .map(|c| {
                (
                    serde_json::from_value(c.given["revision"].clone()).unwrap(),
                    c.answer.as_ref().is_ok_and(|a| a["landed"] == json!(true)),
                )
            })
            .collect();
        self.seen.borrow_mut().push(yeses);
        self.inner.policy_for(revision, audience)
    }

    fn channels(&self, revision: &Revision) -> SeamResult<PolicyChannels> {
        self.inner.channels(revision)
    }

    fn environments(&self, revision: &Revision) -> SeamResult<Vec<DeclaredEnvironment>> {
        self.inner.environments(revision)
    }

    fn cache_kept(&self, revision: &Revision) -> SeamResult<timber_seams::Keeping> {
        self.inner.cache_kept(revision)
    }

    fn declarations(&self, revision: &Revision) -> SeamResult<timber_seams::Declarations> {
        self.inner.declarations(revision)
    }
}

#[test]
fn the_policy_is_read_once_for_acceptance_at_the_tags_revision_after_the_landing() {
    let (world, _) = published();
    let later = world.repo.touch("feat: lib again", &["crates/lib"]);
    world.fakes.landing.land(&world.main, &later);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut seams = world.fakes.seams();
    seams.policy = Box::new(Watched {
        inner: world.fakes.policy.clone(),
        landing: world.fakes.landing.clone(),
        seen: seen.clone(),
    });
    let before = world.fakes.policy.calls().len();
    let verified = verify(&seams, &world.history(), &ask("0.2.0")).unwrap();
    assert_eq!(verified.revision, world.head);

    // The declarations at the landed head, then the acceptance policy at
    // the tag's revision, once.
    let (declarations, asked): (Vec<_>, Vec<_>) = world.fakes.policy.calls()[before..]
        .iter()
        .cloned()
        .partition(|c| c.op == PolicyOp::Declarations);
    assert_eq!(declarations.len(), 1, "{declarations:?}");
    assert_eq!(declarations[0].given["revision"], later.as_str());
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].op, PolicyOp::PolicyFor);
    assert_eq!(asked[0].given["revision"], world.head.as_str());
    assert_eq!(asked[0].given["audience"], json!("acceptance"));
    let seen = seen.borrow();
    assert!(
        seen[0].contains(&(world.head.clone(), true)),
        "the policy was asked before the landing said yes: {seen:?}"
    );
}

#[test]
fn no_policy_for_the_audience_is_absent_naming_it_and_the_revision() {
    let (world, _) = published();
    let Err(SeamError::Absent(a)) = verified(
        &world,
        &VerifyAsk {
            audience: Audience::Channel(ChannelId::new(None, ChannelName::new("beta"))),
            ..ask("0.2.0")
        },
    ) else {
        panic!("a version was verified under no policy")
    };
    assert!(a.what.contains("beta"), "{}", a.what);
    assert!(a.what.contains(world.head.as_str()), "{}", a.what);
    assert_eq!(a.source.seam, Seam::Policy);
}

#[test]
fn a_channel_named_alone_is_the_versions_components() {
    let (world, _) = published();
    let libs = ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta"));
    world.fakes.policy.require(
        Audience::Channel(libs.clone()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
    let verified = verified(
        &world,
        &VerifyAsk {
            audience: Audience::Channel(ChannelId::new(None, ChannelName::new("beta"))),
            ..ask("0.2.0")
        },
    )
    .unwrap();
    assert_eq!(verified.audience, Audience::Channel(libs.clone()));
    // The publish asked the policy for a layout before verify asked.
    let asked = world.fakes.policy.calls();
    let policy_for = asked
        .iter()
        .rev()
        .find(|c| c.op == PolicyOp::PolicyFor)
        .expect("the policy for the channel was asked");
    assert_eq!(
        policy_for.given["audience"],
        serde_json::to_value(Audience::Channel(libs)).unwrap()
    );
}

// Requirement: Each attestation is told by the signer that made it

#[test]
fn a_provenance_and_its_carried_verdicts_are_told_by_their_signers() {
    let (world, published) = published();
    let Published::Version { artifacts, .. } = &published else {
        unreachable!()
    };
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    let provenances = provenances(&verified);
    assert_eq!(provenances.len(), 3, "two outputs' and the notes'");
    for (told, artifact) in provenances.iter().zip(artifacts) {
        assert_eq!(told.on, artifact.digest);
        assert_eq!(told.envelope, artifact.claims[0].envelope);
        assert_eq!(told.made_by, Some(SignerId::new(HOST)));
        assert!(told.counts && !told.expired);
    }
    let notes = &provenances[2];
    assert_eq!(notes.on, verified.artifacts[2].digest);
    assert_eq!(notes.made_by, Some(SignerId::new(HOST)));
    assert!(notes.counts && !notes.expired);
    let carried = carried(&verified);
    assert_eq!(carried.len(), 4);
    for told in &carried {
        assert_eq!(told.made_by, Some(SignerId::new(LANDING)));
        assert_eq!(told.kind, Some(ClaimKind::Verdict));
        let check = told.check.as_ref().unwrap().as_str();
        assert_eq!(told.counts, check == "test", "{told:?}");
    }
    assert_eq!(carried[0].carried_in, Some(provenances[0].envelope.clone()));
    // The publish's link, the one claim on the index, told with the rest.
    let Published::Version { index, link, .. } = &published else {
        unreachable!()
    };
    let links: Vec<&Told> = verified
        .claims
        .iter()
        .filter(|t| t.kind == Some(ClaimKind::Link))
        .collect();
    assert_eq!(links.len(), 1, "{:?}", verified.claims);
    assert_eq!(links[0].on, *index);
    assert_eq!(links[0].envelope, link.envelope);
}

// Requirement: An expired signer is reported as such

#[test]
fn a_signer_whose_identity_expired_is_named_and_marked_expired() {
    let (world, _) = published();
    world.fakes.signer.expire(&SignerId::new(LANDING));
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    let carried = carried(&verified);
    assert!(!carried.is_empty());
    for told in carried {
        assert_eq!(told.made_by, Some(SignerId::new(LANDING)));
        assert!(told.expired);
        if told.check == Some(Check::new("test")) {
            assert!(told.counts, "expiry alone stopped it counting");
        }
    }
    for told in provenances(&verified) {
        assert!(!told.expired);
    }
}

// Requirement: A claim from no named signer is kept and never counted

#[test]
fn a_verdict_from_a_signer_the_policy_names_for_nothing_is_kept_and_not_counted() {
    let world = World::new();
    let pack = build_of("lib-pack", &world.head);
    world.verdict("test", &pack, Outcome::Pass, LANDING);
    let stranger = world.verdict("test", &pack, Outcome::Pass, "stranger");
    world.verdict(
        "test",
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
    let Published::Version { artifacts, .. } = &published else {
        unreachable!()
    };

    let verified = verified(&world, &ask("0.2.0")).unwrap();
    let theirs: Vec<&Told> = verified
        .claims
        .iter()
        .filter(|t| t.envelope == stranger.envelope.digest())
        .collect();
    assert_eq!(theirs.len(), 1);
    assert_eq!(theirs[0].made_by, None);
    assert!(!theirs[0].counts);
    assert_eq!(
        theirs[0].checked,
        [SignerId::new(HOST), SignerId::new(LANDING)]
    );
    let held = world.fakes.store.claims_of(&artifacts[0].digest).unwrap();
    let provenance = timber_core::Provenance::of(&Claim::from_envelope(&held[0]).unwrap()).unwrap();
    assert!(provenance
        .carried
        .iter()
        .any(|c| c.envelope == stranger.envelope));
}

#[test]
fn a_signer_beyond_its_reach_does_not_count() {
    let (world, published) = published();
    let Published::Version { artifacts, .. } = &published else {
        unreachable!()
    };
    let claim = Claim {
        subject: artifacts[0].digest.clone(),
        kind: ClaimKind::Test,
        revision: world.head.clone(),
        build: Some(build_of("lib-pack", &world.head)),
        body: json!({ "suite": "theirs" }),
    };
    let envelope =
        timber_seams::Signer::sign(&world.fakes.signer, &claim, &SignerId::new(HOST)).unwrap();
    world
        .fakes
        .store
        .attach(&artifacts[0].digest, &envelope)
        .unwrap();

    let verified = verified(&world, &ask("0.2.0")).unwrap();
    let told = verified
        .claims
        .iter()
        .find(|t| t.envelope == envelope.digest())
        .unwrap();
    assert_eq!(told.kind, Some(ClaimKind::Test));
    assert_eq!(told.made_by, Some(SignerId::new(HOST)));
    assert!(!told.counts);
}

#[test]
fn a_changed_attestation_is_made_by_no_named_signer() {
    let (world, published) = published();
    let Published::Version { artifacts, .. } = &published else {
        unreachable!()
    };
    let held = world.fakes.store.claims_of(&artifacts[0].digest).unwrap();
    let mut claim = Claim::from_envelope(&held[0]).unwrap();
    claim.revision = Revision::new("0000000");
    let changed = Envelope {
        payload: claim.payload(),
        ..held[0].clone()
    };
    world
        .fakes
        .store
        .attach(&artifacts[0].digest, &changed)
        .unwrap();

    let verified = verified(&world, &ask("0.2.0")).unwrap();
    let told = verified
        .claims
        .iter()
        .find(|t| t.envelope == changed.digest())
        .unwrap();
    assert_eq!(told.made_by, None);
    assert!(!told.counts);
}

// Requirement: A listing that no bound signer profile reads is unreadable

/// Acceptance requiring the host's provenance and the provenance of `x`,
/// whom the policy lists by the key `hello`.
fn acceptance_with_hello() -> Required {
    let mut x = named("x", &[ClaimKind::Provenance], &[]);
    x.verified_by = "hello".into();
    Required::Acceptance {
        claims: vec![RequiredClaim {
            kind: ClaimKind::Provenance,
            check: None,
            environment: None,
            signers: vec![named(HOST, &[ClaimKind::Provenance], &[]), x],
            asked_of: AskedOf::Every,
        }],
    }
}

fn verifies(calls: &[timber_fakes::Call<SignerOp>]) -> usize {
    calls.iter().filter(|c| c.op == SignerOp::Verify).count()
}

#[test]
fn a_listing_no_bound_signer_profile_reads_is_unreadable() {
    let (world, _) = published();
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance_with_hello());
    world.fakes.signer.not_read("hello");
    let before = verifies(&world.fakes.signer.calls());

    let answer = verified(&world, &ask("0.2.0"));
    let Err(SeamError::Unreadable(u)) = &answer else {
        panic!("{answer:?}")
    };
    assert_eq!(u.source.seam, Seam::Signer);
    assert!(
        u.what.contains("hello") && u.what.contains('x'),
        "{}",
        u.what
    );
    assert_eq!(
        verifies(&world.fakes.signer.calls()),
        before,
        "a signer profile was asked to verify"
    );
}

#[test]
fn a_listing_one_of_two_bound_profiles_reads_is_told() {
    let (world, _) = published();
    let first = timber_fakes::FakeSigner::new();
    for listing in [format!("{HOST}'s key"), format!("{LANDING}'s key")] {
        first.not_read(&listing);
    }
    first.fault(
        SignerOp::Verify,
        Fault::Refused("none of mine".into()),
        Times::UntilHealed,
    );
    let mut seams = world.fakes.seams();
    seams.signers.insert(0, Box::new(first.clone()));

    let verified = verify(&seams, &world.history(), &ask("0.2.0")).unwrap();
    let provenances = provenances(&verified);
    assert_eq!(provenances.len(), 3);
    for told in provenances {
        assert_eq!(told.made_by, Some(SignerId::new(HOST)));
        assert!(told.counts);
    }
    assert!(first.calls().iter().any(|c| c.op == SignerOp::Reads));
}

// Requirement: Verify shows the notes the index names

/// The digest of the notes' artifact `published`'s index names, and the
/// text of the bytes the fake store holds under its one layer.
fn notes_held(world: &World, published: &Published) -> (Digest, String) {
    let Published::Version { index, .. } = published else {
        unreachable!()
    };
    let held = world.fakes.store.contents().held;
    let Held::Manifest(Manifest::Index(meta)) = &held[index] else {
        panic!("no index under {index}")
    };
    let notes = meta
        .artifacts()
        .iter()
        .find(|a| a.meta.ecosystem().as_str() == NOTES)
        .expect("the index names notes");
    let Held::Manifest(Manifest::Artifact { layers, .. }) = &held[&notes.digest] else {
        panic!("no artifact under {}", notes.digest)
    };
    let Held::Bytes(bytes) = &held[&layers[0]] else {
        panic!("no bytes under {}", layers[0])
    };
    (
        notes.digest.clone(),
        String::from_utf8(bytes.clone()).unwrap(),
    )
}

#[test]
fn a_published_versions_notes_are_shown_with_their_digest_and_their_claim_told() {
    let (world, published) = published();
    let (digest, text) = notes_held(&world, &published);
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(
        verified.notes,
        Some(Ok(VerifiedNotes {
            digest: digest.clone(),
            text: text.clone(),
        }))
    );
    let on_notes: Vec<&Told> = verified.claims.iter().filter(|t| t.on == digest).collect();
    assert_eq!(on_notes.len(), 1, "{on_notes:?}");
    assert_eq!(on_notes[0].kind, Some(ClaimKind::Provenance));
    assert_eq!(on_notes[0].made_by, Some(SignerId::new(HOST)));

    let json = serde_json::to_value(&verified).unwrap();
    assert_eq!(json["notes"]["answer"], "ok");
    assert_eq!(json["notes"]["value"]["digest"], digest.as_str());
    assert_eq!(json["notes"]["value"]["text"], text.as_str());
}

#[test]
fn a_version_whose_index_names_no_notes_shows_none_and_tells_every_claim() {
    let world = World::new();
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    world::published_before_notes(&world);
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(verified.notes, None);
    assert_eq!(verified.artifacts.len(), 2);
    let on: Vec<&Digest> = provenances(&verified).iter().map(|t| &t.on).collect();
    assert_eq!(
        on,
        verified
            .artifacts
            .iter()
            .map(|a| &a.digest)
            .collect::<Vec<_>>()
    );
    let json = serde_json::to_value(&verified).unwrap();
    assert!(json.get("notes").is_none(), "{json}");
}

#[test]
fn notes_whose_bytes_are_not_text_are_unreadable_naming_the_digest() {
    let (world, published) = published();
    let Published::Version { index, .. } = &published else {
        unreachable!()
    };
    let store = &world.fakes.store;
    let Held::Manifest(Manifest::Index(meta)) = store.read(index).unwrap() else {
        panic!("no index under {index}")
    };
    // The name moved to an index whose notes are bytes that are not text.
    let bytes = store.put_bytes(&[0xff, 0xfe, 0x00]).unwrap().digest;
    let mut artifacts = meta.artifacts().to_vec();
    let last = artifacts.last_mut().unwrap();
    last.digest = store
        .put_artifact(&Manifest::Artifact {
            meta: last.meta.clone(),
            layers: vec![bytes.clone()],
        })
        .unwrap()
        .digest;
    let notes = last.digest.clone();
    let other =
        IndexMeta::new(meta.component().clone(), meta.version().clone(), artifacts).unwrap();
    let other = store.put_artifact(&Manifest::Index(other)).unwrap().digest;
    store
        .name(&Name::new("lib:lib-v0.2.0"), &other, Some(index))
        .unwrap();

    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert_eq!(verified.index, other);
    let Some(Err(SeamError::Unreadable(u))) = &verified.notes else {
        panic!("bytes that are not text were shown: {:?}", verified.notes)
    };
    assert!(u.what.contains(notes.as_str()), "{u:?}");
    assert!(u.said.as_deref().unwrap().contains(bytes.as_str()), "{u:?}");
    let json = serde_json::to_value(&verified).unwrap();
    assert_eq!(json["notes"]["answer"], "unreadable");
}

// Requirement: A failed read is not an empty answer

#[test]
fn claims_that_cannot_be_read_are_unreadable_with_the_stores_words() {
    let (world, _) = published();
    world.fakes.store.fault(
        StoreOp::ClaimsOf,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    let Err(SeamError::Unreadable(u)) = verified(&world, &ask("0.2.0")) else {
        panic!("claims that cannot be read were answered")
    };
    assert_eq!(u.said.as_deref(), Some("connection refused"));
    assert_eq!(u.source.seam, Seam::Store);
}

// Requirement: Verify writes nothing

#[test]
fn a_verify_puts_attaches_names_signs_and_records_nothing() {
    let (world, _) = published();
    let store = world.fakes.store.calls().len();
    let signer = world.fakes.signer.calls().len();
    let keeper = world.fakes.ledger.calls().len();
    let tags = world.repo.tags(None);

    let verified = verified(&world, &ask("0.2.0")).unwrap();
    assert!(
        matches!(verified.notes, Some(Ok(_))),
        "{:?}",
        verified.notes
    );
    for call in &world.fakes.store.calls()[store..] {
        assert!(
            matches!(
                call.op,
                StoreOp::Resolve | StoreOp::Read | StoreOp::ClaimsOf
            ),
            "verify asked the store {:?}",
            call.op
        );
    }
    for call in &world.fakes.signer.calls()[signer..] {
        assert!(
            matches!(call.op, SignerOp::Verify | SignerOp::Reads),
            "verify asked the signer {:?}",
            call.op
        );
    }
    assert!(
        world.fakes.ledger.calls()[keeper..]
            .iter()
            .all(|c| c.op != timber_fakes::LedgerOp::Record),
        "verify recorded through the keeper"
    );
    assert_eq!(world.repo.tags(None), tags);
}

// Requirement: An acceptance a store holds is named as made and counts
// for no check

/// An acceptance about `index` signed as `signer`, attached to it.
fn acceptance_by(
    world: &World,
    index: &timber_seams::Digest,
    signer: &str,
) -> timber_seams::Digest {
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&SignerId::new(signer));
    let claim = Claim {
        subject: index.clone(),
        kind: ClaimKind::Acceptance,
        revision: world.head.clone(),
        build: None,
        body: serde_json::json!({}),
    };
    let envelope = timber_seams::Signer::sign(&theirs, &claim, &SignerId::new(signer)).unwrap();
    timber_seams::Store::attach(&world.fakes.store, index, &envelope).unwrap();
    envelope.digest()
}

#[test]
fn an_old_acceptance_by_a_signer_the_policy_names_is_named_and_counts_for_nothing() {
    let (world, published) = published();
    let Published::Version { index, .. } = &published else {
        unreachable!()
    };
    let mut policy = acceptance();
    if let Required::Acceptance { claims } = &mut policy {
        claims.push(RequiredClaim {
            kind: ClaimKind::Promotion,
            check: None,
            environment: None,
            signers: vec![named(
                "ci",
                &[ClaimKind::Provenance, ClaimKind::Promotion],
                &[],
            )],
            asked_of: AskedOf::Every,
        });
    }
    world.fakes.policy.require(Audience::Acceptance, policy);
    let made = acceptance_by(&world, index, "ci");
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    let told: Vec<&Told> = verified
        .claims
        .iter()
        .filter(|t| t.envelope == made)
        .collect();
    assert_eq!(told.len(), 1, "{:?}", verified.claims);
    assert_eq!(told[0].kind, Some(ClaimKind::Acceptance));
    assert_eq!(told[0].made_by, Some(SignerId::new("ci")));
    assert!(!told[0].counts, "an acceptance counted");
    assert!(world
        .fakes
        .store
        .claims_of(index)
        .unwrap()
        .iter()
        .any(|e| e.digest() == made));
}

#[test]
fn an_old_acceptance_by_a_signer_the_policy_no_longer_names_is_made_by_no_named_signer() {
    let (world, published) = published();
    let Published::Version { index, .. } = &published else {
        unreachable!()
    };
    let made = acceptance_by(&world, index, "gate");
    let verified = verified(&world, &ask("0.2.0")).unwrap();
    let told = verified
        .claims
        .iter()
        .find(|t| t.envelope == made)
        .expect("the acceptance is listed");
    assert_eq!(told.kind, Some(ClaimKind::Acceptance));
    assert_eq!(told.made_by, None);
    assert!(!told.counts);
    assert_eq!(told.checked, [SignerId::new(HOST), SignerId::new(LANDING)]);
}
