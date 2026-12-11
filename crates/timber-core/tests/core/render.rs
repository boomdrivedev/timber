//! Consumer layouts rendered under a policy, over the fakes.

use crate::common;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Barrier};
use std::thread;
use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;
use timber_core::render::Kept;
use timber_core::{
    artifact_name, judge, layout_policy_body, locate, miss, own_policy, place, policy_for, readers,
    refresh, render, sync_checkout, Carried, CheckoutAsk, HeldEntry, HeldPin, Landed, Layouts,
    Located, MissAsk, Own, PinAnswer, PolicyOf, Provenance, Refresh, RenderAsk, RepositoryName,
    Under, ARTIFACT, CACHE,
};
use timber_fakes::{
    FakeProjection, FakeSigner, Fakes, Fault, PolicyOp, ProjectionOp, StoreOp, Times,
};
use timber_seams::{
    Artifact, ArtifactMeta, AskedOf, Asker, Audience, Branch, BuildId, Cause, Check, Claim,
    ClaimKind, ComponentName, Digest, Ecosystem, EcosystemName, Envelope, IndexMeta, Manifest,
    Moved, Name, NamedSigner, Outcome, OutputName, Pin, Pinned, Promotion, Ran, Range, Required,
    RequiredClaim, Requirement, Revision, Satisfied, Seam, SeamError, Signer, SignerId, Store,
    Verdict, Version, Why,
};

const ECO: &str = "eco";

fn eco() -> Ecosystem {
    Ecosystem::new(ECO)
}

fn pin(name: &str, version: &str) -> Pinned {
    Pinned {
        name: EcosystemName::new(name),
        version: Version::new(version),
    }
}

fn meta(ecosystem: &str, name: &str, version: &str) -> ArtifactMeta {
    ArtifactMeta::new(
        Ecosystem::new(ecosystem),
        EcosystemName::new(name),
        Version::new(version),
    )
    .unwrap()
}

/// An artifact of `meta` put in `store`, its bytes and its manifest.
fn artifact(store: &dyn Store, meta: ArtifactMeta) -> Artifact {
    let bytes = format!("{} {} {}", meta.ecosystem(), meta.name(), meta.version());
    let layer = store.put_bytes(bytes.as_bytes()).unwrap().digest;
    let digest = store
        .put_artifact(&Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![layer],
        })
        .unwrap()
        .digest;
    Artifact { digest, meta }
}

/// The index of `component` at `version` naming `artifacts`, put in
/// `store`.
fn index(store: &dyn Store, component: &str, version: &str, artifacts: Vec<Artifact>) -> Digest {
    let meta = IndexMeta::new(
        ComponentName::new(component),
        Version::new(version),
        artifacts,
    )
    .unwrap();
    store.put_artifact(&Manifest::Index(meta)).unwrap().digest
}

/// `version` of `name` in the ecosystem published to `store`, with a
/// second artifact of another ecosystem beside it in its index, and the
/// name a pin resolves through moved to the index.
fn published(store: &dyn Store, name: &str, version: &str) -> Located {
    let ours = artifact(store, meta(ECO, name, version));
    let other = artifact(store, meta("other", name, version));
    let artifacts = vec![other, ours.clone()];
    let index = index(store, name, version, artifacts.clone());
    store
        .name(
            &artifact_name(&eco(), &EcosystemName::new(name), &Version::new(version)),
            &index,
            None,
        )
        .unwrap();
    Located {
        index,
        artifact: ours,
        artifacts,
    }
}

#[test]
fn a_pins_name_is_its_ecosystem_name_and_version_under_artifact() {
    assert_eq!(ARTIFACT, "artifact/");
    assert_eq!(
        artifact_name(
            &eco(),
            &EcosystemName::new("@scope/pkg"),
            &Version::new("1.2.0-rc.1")
        ),
        Name::new("artifact/eco/@scope/pkg@1.2.0-rc.1")
    );
}

#[test]
fn a_pin_resolves_through_its_index_to_the_artifact_of_its_ecosystem_and_name() {
    let fakes = Fakes::new();
    let found = published(&fakes.store, "pkg", "1.1.0");
    assert_eq!(
        locate(&fakes.store, &eco(), &pin("pkg", "1.1.0")),
        Ok(Ok(found.clone()))
    );
    assert_eq!(found.artifact.meta, meta(ECO, "pkg", "1.1.0"));
    let ops: Vec<StoreOp> = fakes.store.calls().into_iter().map(|c| c.op).collect();
    assert_eq!(
        ops[ops.len() - 2..],
        [StoreOp::Resolve, StoreOp::Read],
        "a pin was found by other means"
    );
}

#[test]
fn a_name_the_store_does_not_hold_is_absent_naming_it() {
    let fakes = Fakes::new();
    published(&fakes.store, "pkg", "1.1.0");
    match locate(&fakes.store, &eco(), &pin("left-pad", "1.3.0")) {
        Ok(Err(SeamError::Absent(a))) => {
            assert_eq!(a.source.seam, Seam::Store);
            assert_eq!(a.what, "name artifact/eco/left-pad@1.3.0");
        }
        other => panic!("a third-party pin answered {other:?}"),
    }
}

#[test]
fn a_name_at_no_such_index_is_unreadable_naming_the_name_and_the_digest() {
    let fakes = Fakes::new();
    let store = &fakes.store;
    let unreadable = |pin: &Pinned, at: &Digest, says: &str| match locate(store, &eco(), pin) {
        Ok(Err(SeamError::Unreadable(u))) => {
            let name = artifact_name(&eco(), &pin.name, &pin.version);
            assert_eq!(u.what, format!("{name} at {at}"));
            let said = u.said.unwrap();
            assert!(said.contains(says), "{said}");
        }
        other => panic!("{pin:?} answered {other:?}"),
    };

    let bytes = store.put_bytes(b"no index").unwrap().digest;
    let at_bytes = pin("bytes", "1.0.0");
    let name = artifact_name(&eco(), &at_bytes.name, &at_bytes.version);
    store.name(&name, &bytes, None).unwrap();
    unreadable(&at_bytes, &bytes, "holds no index");

    let elsewhere = index(
        store,
        "lib",
        "2.0.0",
        vec![artifact(store, meta("other", "lib", "2.0.0"))],
    );
    let other_ecosystem = pin("lib", "2.0.0");
    let name = artifact_name(&eco(), &other_ecosystem.name, &other_ecosystem.version);
    store.name(&name, &elsewhere, None).unwrap();
    unreadable(
        &other_ecosystem,
        &elsewhere,
        "names 0 artifacts of eco lib 2.0.0",
    );

    let gone = Digest::of(b"never held");
    let at_nothing = pin("gone", "1.0.0");
    let name = artifact_name(&eco(), &at_nothing.name, &at_nothing.version);
    store.name(&name, &gone, None).unwrap();
    unreadable(&at_nothing, &gone, "is not held");
}

#[test]
fn a_store_that_cannot_be_read_is_the_outer_answer() {
    let fakes = Fakes::new();
    published(&fakes.store, "pkg", "1.1.0");
    fakes.store.fault(
        StoreOp::Resolve,
        Fault::Unreadable("connection refused".into()),
        Times::Once,
    );
    match locate(&fakes.store, &eco(), &pin("pkg", "1.1.0")) {
        Err(SeamError::Unreadable(u)) => assert_eq!(u.said.as_deref(), Some("connection refused")),
        other => panic!("an unreachable store answered {other:?}"),
    }
    fakes
        .store
        .fault(StoreOp::Read, Fault::Refused("denied".into()), Times::Once);
    assert!(matches!(
        locate(&fakes.store, &eco(), &pin("pkg", "1.1.0")),
        Err(SeamError::Refused(r)) if r.said.as_deref() == Some("denied")
    ));
}

const CI: &str = "ci";
const HOST: &str = "host";

fn named(id: &str, kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: checks.iter().map(|c| Check::new(*c)).collect(),
        root: None,
    }
}

/// A promotion by main's CI job's signer.
fn promotion() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        environment: None,
        signers: vec![named(CI, &[ClaimKind::Promotion], &[])],
        asked_of: AskedOf::Every,
    }
}

/// Provenance by the build host's signer.
fn provenance() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        environment: None,
        signers: vec![named(HOST, &[ClaimKind::Provenance], &[])],
        asked_of: AskedOf::Every,
    }
}

/// `revision` landed on `main` in `fakes`.
fn landed(fakes: &Fakes, revision: &str) -> Landed {
    let (main, revision) = (Branch::new("main"), Revision::new(revision));
    fakes.landing.land(&main, &revision);
    Landed::check(&fakes.landing, &main, &revision).unwrap()
}

/// A claim of `kind` about `subject` with `body`, signed as `signer`.
fn signed(subject: &Digest, kind: ClaimKind, body: serde_json::Value, signer: &str) -> Envelope {
    let id = SignerId::new(signer);
    let theirs = timber_fakes::FakeSigner::new();
    theirs.hold(&id);
    let claim = Claim {
        subject: subject.clone(),
        kind,
        revision: Revision::new("p1b11s4"),
        build: None,
        body,
    };
    theirs.sign(&claim, &id).unwrap()
}

/// A promotion about `index`, of `asker`'s kind, none where it names
/// none, signed as `signer`: the policy's move names the publish of
/// `index` as its cause. A layout reads its index and its kind alone.
fn promoted_as(index: &Digest, asker: Option<Asker>, signer: &str) -> Envelope {
    let promotion = Promotion {
        channel: timber_seams::ChannelName::new("beta"),
        component: ComponentName::new("pkg"),
        to: Moved {
            version: Version::new("1.1.0"),
            index: index.clone(),
        },
        from: None,
        predecessor: None,
        asked_by: Some(SignerId::new(signer)),
        asker,
        cause: (asker == Some(Asker::Ci)).then(|| Cause::Publish {
            revision: Revision::new("p1b11s4"),
            index: index.clone(),
        }),
        policy: Satisfied {
            revision: Revision::new("p1b11s4"),
            claims: vec![],
        },
        at: 1_793_000_000,
    };
    signed(
        index,
        ClaimKind::Promotion,
        serde_json::to_value(&promotion).unwrap(),
        signer,
    )
}

/// The layout's governed branch, the branch its sync runs for.
fn governed() -> Branch {
    Branch::new("main")
}

/// The run of main's workflow on `main` at the version's revision,
/// `p1b11s4`, which a counted move is made in.
fn on_main() -> Ran {
    Ran {
        branch: Some(governed()),
        revision: Revision::new("p1b11s4"),
    }
}

/// A move each apply counts: a promotion of `located`'s index naming
/// `ci`, by `signer`, forged as made in a run on `main` at the version's
/// revision and attached to the index in `store`, and `signer`'s
/// provenance of that revision, made in the same run, attached to each
/// artifact the index names, the version's build record. The promotion.
fn counted(store: &dyn Store, located: &Located, signer: &str) -> Envelope {
    let ran = on_main();
    let moves = promoted_as(&located.index, Some(Asker::Ci), signer);
    let moves = FakeSigner::forge_run(&moves, Some(&ran));
    store.attach(&located.index, &moves).unwrap();
    for artifact in &located.artifacts {
        let built = signed(&artifact.digest, ClaimKind::Provenance, json!(null), signer);
        let built = FakeSigner::forge_run(&built, Some(&ran));
        store.attach(&artifact.digest, &built).unwrap();
    }
    moves
}

/// The claims attached to `located`'s pinned artifact in `fakes`' store.
fn own_claims(fakes: &Fakes, located: &Located) -> Vec<Envelope> {
    fakes.store.claims_of(&located.artifact.digest).unwrap()
}

/// The publisher's layout policy requiring `claims`, about `index`.
fn publishers(index: &Digest, claims: &[RequiredClaim], signer: &str) -> Envelope {
    signed(
        index,
        ClaimKind::LayoutPolicy,
        layout_policy_body(claims),
        signer,
    )
}

#[test]
fn the_consumers_policy_is_read_at_the_landed_revision() {
    let fakes = Fakes::new();
    let at = landed(&fakes, "4f2a9c1");
    fakes.policy.require(
        Audience::Layout,
        Required::Layout {
            claims: vec![provenance()],
            given: false,
            signers: vec![],
        },
    );
    let files = vec![
        named(CI, &[ClaimKind::Promotion], &[]),
        named(HOST, &[ClaimKind::Provenance], &[]),
    ];
    fakes.policy.require_at(
        at.revision(),
        Audience::Layout,
        Required::Layout {
            claims: vec![promotion(), provenance()],
            given: false,
            signers: files.clone(),
        },
    );
    assert_eq!(
        own_policy(&fakes.policy, &at),
        Ok(Some(Own {
            revision: Revision::new("4f2a9c1"),
            claims: vec![promotion(), provenance()],
            given: false,
            signers: files.clone(),
        }))
    );
    let [asked] = <[_; 1]>::try_from(fakes.policy.calls()).unwrap();
    assert_eq!(asked.op, PolicyOp::PolicyFor);
    assert_eq!(asked.given["revision"], "4f2a9c1");
    assert_eq!(asked.given["audience"], "layout");

    fakes.policy.require_at(
        at.revision(),
        Audience::Layout,
        Required::Layout {
            claims: vec![promotion()],
            given: true,
            signers: files.clone(),
        },
    );
    assert_eq!(
        own_policy(&fakes.policy, &at),
        Ok(Some(Own {
            revision: Revision::new("4f2a9c1"),
            claims: vec![promotion()],
            given: true,
            signers: files,
        })),
        "the file's given was read as a layout line it writes, or without its signers"
    );
}

#[test]
fn a_consumer_with_no_policy_file_has_none_and_one_unread_answers_its_words() {
    let fakes = Fakes::new();
    let at = landed(&fakes, "4f2a9c1");
    assert_eq!(own_policy(&fakes.policy, &at), Ok(None));
    fakes.policy.fault(
        PolicyOp::PolicyFor,
        Fault::Unreadable("the policy file does not parse".into()),
        Times::Once,
    );
    assert!(matches!(
        own_policy(&fakes.policy, &at),
        Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("the policy file does not parse")
    ));
}

/// The signers the host trusts, its own among them, each by the host's
/// own key for it, with no claim of its own to make.
fn trusts(ids: &[&str]) -> Vec<NamedSigner> {
    ids.iter()
        .map(|id| NamedSigner {
            id: SignerId::new(*id),
            verified_by: format!("the host's key for {id}"),
            kinds: vec![],
            checks: vec![],
            root: None,
        })
        .collect()
}

/// `claim` as the host counts it: its signers that the host trusts, each
/// verified by the host's key for it.
fn as_trusted(claim: RequiredClaim, ids: &[&str]) -> RequiredClaim {
    RequiredClaim {
        signers: claim
            .signers
            .into_iter()
            .filter(|s| ids.contains(&s.id.as_str()))
            .map(|s| NamedSigner {
                verified_by: format!("the host's key for {}", s.id),
                ..s
            })
            .collect(),
        ..claim
    }
}

/// The consumer's policy for layouts at the landed revision requiring
/// `claims`: a layout line its file writes, or its file's given, its file
/// naming no signer.
fn consumers(claims: Vec<RequiredClaim>, given: bool) -> Own {
    naming(claims, given, vec![])
}

/// The consumer's policy as [`consumers`] has it, its file naming
/// `signers`.
fn naming(claims: Vec<RequiredClaim>, given: bool, signers: Vec<NamedSigner>) -> Own {
    Own {
        revision: Revision::new("4f2a9c1"),
        claims,
        given,
        signers,
    }
}

/// The given for a consumer with no policy file: a promotion by the
/// signers the host trusts, `ids`, each by the host's key for it and
/// allowed a promotion alone.
fn given_by_trusted(ids: &[&str]) -> (PolicyOf, Vec<RequiredClaim>) {
    let signers = ids
        .iter()
        .map(|id| NamedSigner {
            id: SignerId::new(*id),
            verified_by: format!("the host's key for {id}"),
            kinds: vec![ClaimKind::Promotion],
            checks: vec![],
            root: None,
        })
        .collect();
    let promotion = RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        environment: None,
        signers,
        asked_of: AskedOf::Every,
    };
    (PolicyOf::Given { revision: None }, vec![promotion])
}

#[test]
fn the_consumers_written_line_judges_over_a_publishers_claim() {
    let fakes = Fakes::new();
    let index = Digest::of(b"index");
    let own = consumers(vec![provenance()], false);
    let on_index = [publishers(&index, &[promotion()], CI)];
    assert_eq!(
        policy_for(
            &fakes.seams(),
            Some(&own),
            &trusts(&[CI]),
            &index,
            &on_index
        ),
        Ok(Ok((
            PolicyOf::Own {
                revision: Revision::new("4f2a9c1")
            },
            vec![provenance()]
        )))
    );
    assert_eq!(fakes.signer.calls(), [], "the publisher's claim was told");
}

#[test]
fn with_no_line_of_its_own_a_version_is_judged_under_its_publishers_through_a_trusted_signer() {
    let index = Digest::of(b"index");
    let on_index = [
        promoted_as(&index, Some(Asker::Ci), CI),
        publishers(&index, &[promotion(), provenance()], HOST),
        publishers(&index, &[promotion(), provenance()], CI),
        publishers(&Digest::of(b"another index"), &[provenance()], CI),
    ];
    let files_given = consumers(vec![promotion()], true);
    for own in [None, Some(&files_given)] {
        let fakes = Fakes::new();
        let (policy, claims) =
            policy_for(&fakes.seams(), own, &trusts(&[CI, HOST]), &index, &on_index)
                .unwrap()
                .unwrap();
        assert_eq!(
            policy,
            PolicyOf::Publisher {
                revision: Revision::new("p1b11s4")
            },
            "under {own:?}"
        );
        assert_eq!(
            claims,
            [
                as_trusted(promotion(), &[CI]),
                as_trusted(provenance(), &[HOST])
            ]
        );
        assert_eq!(
            claims[0].signers[0].verified_by, "the host's key for ci",
            "the publisher's signer is verified by a key the host does not hold"
        );
        assert_eq!(
            serde_json::to_value(&policy).unwrap(),
            json!({ "publisher": { "revision": "p1b11s4" } })
        );
    }
}

#[test]
fn a_publishers_policy_by_a_signer_the_host_does_not_trust_falls_to_the_given() {
    let fakes = Fakes::new();
    let index = Digest::of(b"index");
    let strangers = publishers(&index, &[provenance()], "stranger");
    let answer = policy_for(
        &fakes.seams(),
        None,
        &trusts(&[CI]),
        &index,
        std::slice::from_ref(&strangers),
    );
    assert_eq!(answer, Ok(Ok(given_by_trusted(&[CI]))));

    let moves = publishers(&index, &[promotion()], CI);
    let (policy, claims) = policy_for(
        &fakes.seams(),
        None,
        &trusts(&[CI]),
        &index,
        &[strangers, moves],
    )
    .unwrap()
    .unwrap();
    assert!(
        matches!(policy, PolicyOf::Publisher { .. }),
        "the untrusted claim was counted beside the trusted one: {policy:?}"
    );
    assert_eq!(claims, [as_trusted(promotion(), &[CI])]);
}

#[test]
fn a_required_claim_through_a_signer_the_host_does_not_trust_is_found_wanting() {
    let (fakes, located, _) = promoted_by_ci();
    let ci_or_box = RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        environment: None,
        signers: vec![
            named(CI, &[ClaimKind::Promotion], &[]),
            named("box", &[ClaimKind::Promotion], &[]),
        ],
        asked_of: AskedOf::Every,
    };
    let on_index = [
        publishers(&located.index, std::slice::from_ref(&ci_or_box), CI),
        promoted_as(&located.index, Some(Asker::Ci), "box"),
    ];
    let seams = fakes.seams();
    let (_, claims) = policy_for(&seams, None, &trusts(&[CI]), &located.index, &on_index)
        .unwrap()
        .unwrap();
    assert_eq!(claims, [as_trusted(ci_or_box, &[CI])]);
    let (wanted, checked) =
        wanting(judge(&seams, &governed(), &claims, &located, &on_index, &[]).unwrap());
    assert_eq!(wanted.kind, ClaimKind::Promotion);
    assert_eq!(checked, [SignerId::new(CI)]);
}

#[test]
fn the_files_given_judges_where_no_publishers_policy_counts_its_promoters_not_narrowed() {
    let (fakes, located, moves) = promoted_by_ci();
    let seams = fakes.seams();
    let own = consumers(vec![promotion()], true);
    let on_index = [
        moves,
        publishers(&located.index, &[provenance()], "stranger"),
    ];
    let (policy, claims) = policy_for(
        &seams,
        Some(&own),
        &trusts(&[HOST]),
        &located.index,
        &on_index,
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        policy,
        PolicyOf::Given {
            revision: Some(Revision::new("4f2a9c1"))
        }
    );
    assert_eq!(
        claims,
        [promotion()],
        "the file's promoters were narrowed to the host's trusted signers"
    );
    assert_eq!(
        serde_json::to_value(&policy).unwrap(),
        json!({ "given": { "revision": "4f2a9c1" } })
    );
    assert_eq!(
        judge(
            &seams,
            &governed(),
            &claims,
            &located,
            &on_index,
            &own_claims(&fakes, &located)
        ),
        Ok(Ok(vec![]))
    );
    assert_eq!(
        wanting(judge(&seams, &governed(), &claims, &located, &on_index[1..], &[]).unwrap()).0,
        promotion(),
        "a version the file's promoters did not move was held"
    );
}

#[test]
fn with_no_policy_file_the_given_is_a_promotion_by_a_signer_the_host_trusts() {
    let (fakes, located, moves) = promoted_by_ci();
    let seams = fakes.seams();
    let on_index = [moves];
    let (policy, claims) = policy_for(&seams, None, &trusts(&[CI]), &located.index, &on_index)
        .unwrap()
        .unwrap();
    assert_eq!((policy.clone(), claims.clone()), given_by_trusted(&[CI]));
    assert_eq!(
        serde_json::to_value(&policy).unwrap(),
        json!({ "given": { "revision": null } })
    );
    assert_eq!(
        judge(
            &seams,
            &governed(),
            &claims,
            &located,
            &on_index,
            &own_claims(&fakes, &located)
        ),
        Ok(Ok(vec![]))
    );
}

#[test]
fn an_acceptance_and_no_promotion_is_refused_under_the_given_and_counts_for_nothing() {
    let (fakes, located, _) = promoted_by_ci();
    let seams = fakes.seams();
    let on_index = [signed(
        &located.index,
        ClaimKind::Acceptance,
        json!(null),
        CI,
    )];
    let (_, claims) = policy_for(&seams, None, &trusts(&[CI]), &located.index, &on_index)
        .unwrap()
        .unwrap();
    let (wanting, _) =
        wanting(judge(&seams, &governed(), &claims, &located, &on_index, &[]).unwrap());
    assert_eq!(wanting.kind, ClaimKind::Promotion);
}

#[test]
fn a_host_trusting_none_refuses_naming_the_promotion_with_no_signer_checked() {
    let (fakes, located, moves) = promoted_by_ci();
    let seams = fakes.seams();
    let on_index = [moves, publishers(&located.index, &[promotion()], CI)];
    let (policy, claims) = policy_for(&seams, None, &[], &located.index, &on_index)
        .unwrap()
        .unwrap();
    assert_eq!((policy, claims.clone()), given_by_trusted(&[]));
    match judge(&seams, &governed(), &claims, &located, &on_index, &[]) {
        Ok(Err(SeamError::Refused(r))) => assert_eq!(
            r.why,
            Why::VersionWanting {
                version: located.artifact.meta.clone(),
                index: located.index.clone(),
                wanting: RequiredClaim {
                    kind: ClaimKind::Promotion,
                    check: None,
                    environment: None,
                    signers: vec![],
                    asked_of: AskedOf::Every,
                },
                checked: vec![],
            }
        ),
        other => panic!("a host trusting none judged {other:?}"),
    }
}

#[test]
fn a_claim_is_read_through_the_files_signers_for_it_else_the_hosts_trust() {
    let files = naming(
        vec![],
        true,
        vec![
            named(CI, &[ClaimKind::Promotion], &[]),
            named("box", &[ClaimKind::Verdict], &["test"]),
        ],
    );
    let trusted = trusts(&[HOST, "laptop"]);
    let ids = |signers: Vec<NamedSigner>| -> Vec<String> {
        signers
            .into_iter()
            .map(|s| s.id.as_str().to_string())
            .collect()
    };
    assert_eq!(
        ids(readers(Some(&files), &trusted, ClaimKind::Promotion, None)),
        [CI],
        "the host's trust was read for a claim the file names a signer for"
    );
    let test = Check::new("test");
    assert_eq!(
        ids(readers(
            Some(&files),
            &trusted,
            ClaimKind::Verdict,
            Some(&test)
        )),
        ["box"]
    );
    let lint = Check::new("lint");
    let through_trust = readers(Some(&files), &trusted, ClaimKind::Verdict, Some(&lint));
    assert_eq!(
        through_trust,
        [
            named(HOST, &[ClaimKind::Verdict], &["lint"]),
            named("laptop", &[ClaimKind::Verdict], &["lint"]),
        ]
        .map(|n| NamedSigner {
            verified_by: format!("the host's key for {}", n.id),
            ..n
        }),
        "a verdict of a check the file names no signer for was not read through the host's trust, \
         allowed that claim alone"
    );
    assert_eq!(
        ids(readers(
            Some(&files),
            &trusted,
            ClaimKind::LayoutPolicy,
            None
        )),
        [HOST, "laptop"]
    );
    assert_eq!(
        ids(readers(None, &trusted, ClaimKind::Promotion, None)),
        [HOST, "laptop"],
        "a consumer with no policy file read the promotion through another than the host's trust"
    );
}

#[test]
fn a_file_naming_signers_counts_a_publishers_policy_through_them_alone() {
    let index = Digest::of(b"index");
    let ci_or_box = RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        environment: None,
        signers: vec![
            named(CI, &[ClaimKind::Promotion], &[]),
            named("box", &[ClaimKind::Promotion], &[]),
        ],
        asked_of: AskedOf::Every,
    };
    let files = naming(
        vec![promotion()],
        true,
        vec![
            NamedSigner {
                verified_by: "the consumer's key for ci".into(),
                ..named(CI, &[ClaimKind::Promotion], &[])
            },
            named("curator", &[ClaimKind::LayoutPolicy], &[]),
        ],
    );
    let fakes = Fakes::new();
    let by_trusted = [publishers(&index, &[provenance()], HOST)];
    let (policy, _) = policy_for(
        &fakes.seams(),
        Some(&files),
        &trusts(&[HOST, "box"]),
        &index,
        &by_trusted,
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        policy,
        PolicyOf::Given {
            revision: Some(Revision::new("4f2a9c1"))
        },
        "a layout policy by a signer the host trusts counted where the file names its own"
    );

    let curated = [publishers(
        &index,
        std::slice::from_ref(&ci_or_box),
        "curator",
    )];
    let (policy, claims) = policy_for(
        &fakes.seams(),
        Some(&files),
        &trusts(&[HOST, "box"]),
        &index,
        &curated,
    )
    .unwrap()
    .unwrap();
    assert!(matches!(policy, PolicyOf::Publisher { .. }), "{policy:?}");
    assert_eq!(
        claims,
        [RequiredClaim {
            signers: vec![NamedSigner {
                verified_by: "the consumer's key for ci".into(),
                ..named(CI, &[ClaimKind::Promotion], &[])
            }],
            ..ci_or_box
        }],
        "the promotion counted through another than the promoter the file names, by its key"
    );
}

#[test]
fn a_claim_its_file_names_no_signer_for_is_read_through_the_hosts_trust() {
    let (fakes, located, _) = promoted_by_ci();
    let seams = fakes.seams();
    let nobody = RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        environment: None,
        signers: vec![],
        asked_of: AskedOf::Every,
    };
    let ones = naming(
        vec![nobody.clone()],
        true,
        vec![named("laptop", &[ClaimKind::Provenance], &[])],
    );
    let on_index = [promoted_as(&located.index, Some(Asker::Ci), "laptop")];
    let (policy, claims) = policy_for(
        &seams,
        Some(&ones),
        &trusts(&[HOST]),
        &located.index,
        &on_index,
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        (policy, claims.clone()),
        (
            PolicyOf::Given {
                revision: Some(Revision::new("4f2a9c1"))
            },
            given_by_trusted(&[HOST]).1
        ),
        "the file's one publisher, which may claim provenance alone, read the promotion"
    );
    let (wanted, checked) =
        wanting(judge(&seams, &governed(), &claims, &located, &on_index, &[]).unwrap());
    assert_eq!(
        (wanted.kind, checked),
        (ClaimKind::Promotion, vec![SignerId::new(HOST)])
    );
    let by_host = [counted(&fakes.store, &located, HOST)];
    assert_eq!(
        judge(
            &seams,
            &governed(),
            &claims,
            &located,
            &by_host,
            &own_claims(&fakes, &located)
        ),
        Ok(Ok(vec![])),
        "the version the host's signer moved in a run on main was not held"
    );

    let written = consumers(vec![nobody], false);
    let (policy, claims) = policy_for(
        &seams,
        Some(&written),
        &trusts(&[HOST]),
        &located.index,
        &on_index,
    )
    .unwrap()
    .unwrap();
    assert!(matches!(policy, PolicyOf::Own { .. }), "{policy:?}");
    assert_eq!(
        claims,
        given_by_trusted(&[HOST]).1,
        "a written line's claim naming no signer was not read through the host's trust"
    );
}

#[test]
fn two_publishers_policies_of_different_content_are_unreadable_naming_both() {
    let fakes = Fakes::new();
    let index = Digest::of(b"index");
    let first = publishers(&index, &[promotion()], HOST);
    let second = publishers(&index, &[provenance()], CI);
    match policy_for(
        &fakes.seams(),
        None,
        &trusts(&[CI, HOST]),
        &index,
        &[first.clone(), second.clone()],
    ) {
        Ok(Err(SeamError::Unreadable(u))) => {
            assert!(u.what.contains(&first.digest().to_string()), "{}", u.what);
            assert!(u.what.contains(&second.digest().to_string()), "{}", u.what);
            assert!(u.what.contains(&index.to_string()), "{}", u.what);
        }
        other => panic!("two policies answered {other:?}"),
    }
}

#[test]
fn a_signer_that_cannot_tell_the_publishers_policy_is_the_outer_answer() {
    let fakes = Fakes::new();
    let index = Digest::of(b"index");
    fakes.signer.fault(
        timber_fakes::SignerOp::Verify,
        Fault::Unreadable("key service down".into()),
        Times::Once,
    );
    assert!(matches!(
        policy_for(
            &fakes.seams(),
            None,
            &trusts(&[CI]),
            &index,
            &[publishers(&index, &[promotion()], CI)],
        ),
        Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("key service down")
    ));
}

const LANDING: &str = "landing";

/// The landing's verdict of `check` passing, by the landing's signer.
fn verdict(check: &str) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new(check)),
        environment: None,
        signers: vec![named(LANDING, &[ClaimKind::Verdict], &[check])],
        asked_of: AskedOf::Every,
    }
}

/// The host's provenance of the artifact at `located`, carrying the
/// landing's verdicts of `checks` as the landing made them.
fn provenance_of(located: &Located, checks: &[&str]) -> Envelope {
    let build = BuildId::new("b7e1");
    let carried = checks
        .iter()
        .map(|check| {
            let envelope = signed(
                &Digest::of(build.as_str().as_bytes()),
                ClaimKind::Verdict,
                json!({ "check": check, "outcome": "pass" }),
                LANDING,
            );
            Carried::from_landing(
                &Verdict {
                    check: Check::new(*check),
                    build: build.clone(),
                    outcome: Outcome::Pass,
                    signer: SignerId::new(LANDING),
                    envelope,
                    found: format!("the landing's record of {check}"),
                },
                &Revision::new("p1b11s4"),
            )
        })
        .collect();
    let meta = &located.artifact.meta;
    let body = Provenance {
        output: OutputName::new(meta.name().as_str()),
        ecosystem: meta.ecosystem().clone(),
        name: meta.name().clone(),
        version: meta.version().clone(),
        outcome: Outcome::Pass,
        carried,
    };
    signed(
        &located.artifact.digest,
        ClaimKind::Provenance,
        serde_json::to_value(body).unwrap(),
        HOST,
    )
}

/// The version `pkg 1.1.0` published to a fresh world's store, and the
/// main's CI job's promotion of its index, a move each apply counts
/// ([`counted`]).
fn promoted_by_ci() -> (Fakes, Located, Envelope) {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    let promotion = counted(&fakes.store, &located, CI);
    (fakes, located, promotion)
}

fn wanting(answer: Result<Vec<SignerId>, SeamError>) -> (RequiredClaim, Vec<SignerId>) {
    match answer {
        Err(SeamError::Refused(r)) => match r.why {
            Why::VersionWanting {
                wanting, checked, ..
            } => (wanting, checked),
            other => panic!("refused for {other:?}"),
        },
        other => panic!("judged {other:?}"),
    }
}

#[test]
fn every_required_claim_satisfied_on_the_index_or_the_artifact_holds_the_version() {
    let (fakes, located, moves) = promoted_by_ci();
    let mut on_artifact = own_claims(&fakes, &located);
    on_artifact.push(provenance_of(&located, &["test"]));
    let required = [promotion(), provenance(), verdict("test")];
    assert_eq!(
        judge(
            &fakes.seams(),
            &governed(),
            &required,
            &located,
            &[moves],
            &on_artifact
        ),
        Ok(Ok(vec![]))
    );
}

// Requirement: A promotion that names no asker's kind admits no version

#[test]
fn a_promotion_that_names_no_askers_kind_leaves_the_version_refused_naming_it() {
    let (fakes, located, _) = promoted_by_ci();
    let kindless = promoted_as(&located.index, None, CI);
    let answer = judge(
        &fakes.seams(),
        &governed(),
        &[promotion()],
        &located,
        std::slice::from_ref(&kindless),
        &[],
    )
    .unwrap();
    let Err(SeamError::Refused(not)) = &answer else {
        panic!("judged {answer:?}")
    };
    let words = not.said.clone().unwrap_or_default();
    assert!(
        words.contains(kindless.digest().as_str())
            && words.contains(CI)
            && words.contains("names no asker's kind"),
        "{words}"
    );
    let (wanted, checked) = wanting(answer);
    assert_eq!(wanted, promotion());
    assert_eq!(checked, [SignerId::new(CI)]);
    assert_eq!(
        fakes.signer.calls(),
        [],
        "a promotion that names no kind was told"
    );
}

#[test]
fn a_claim_of_the_promotions_kind_whose_body_is_no_promotions_leaves_the_version_refused() {
    let (fakes, located, _) = promoted_by_ci();
    let bodiless = signed(&located.index, ClaimKind::Promotion, json!(null), CI);
    let answer = judge(
        &fakes.seams(),
        &governed(),
        &[promotion()],
        &located,
        std::slice::from_ref(&bodiless),
        &[],
    )
    .unwrap();
    let Err(SeamError::Refused(not)) = &answer else {
        panic!("judged {answer:?}")
    };
    assert_eq!(not.said, None, "{not:?}");
    let (wanted, checked) = wanting(answer);
    assert_eq!(wanted, promotion());
    assert_eq!(checked, [SignerId::new(CI)]);
    assert_eq!(
        fakes.signer.calls(),
        [],
        "a claim that is no promotion was told"
    );
}

#[test]
fn a_claim_by_a_signer_the_policy_does_not_name_does_not_count() {
    let (fakes, located, _) = promoted_by_ci();
    let before = fakes.store.calls().len();
    let strangers = promoted_as(&located.index, Some(Asker::Ci), "stranger");
    let answer = judge(
        &fakes.seams(),
        &governed(),
        &[promotion()],
        &located,
        std::slice::from_ref(&strangers),
        &[],
    );
    let (wanted, checked) = wanting(answer.unwrap());
    assert_eq!(wanted, promotion());
    assert_eq!(checked, [SignerId::new(CI)]);
    assert_eq!(
        fakes.store.calls().len(),
        before,
        "the judgment asked the store something"
    );
}

#[test]
fn a_claim_of_a_kind_its_signer_may_not_make_does_not_count() {
    let (fakes, located, _) = promoted_by_ci();
    let by_ci = signed(
        &located.artifact.digest,
        ClaimKind::Provenance,
        json!({}),
        CI,
    );
    let ci_for_provenance = RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        environment: None,
        signers: vec![named(CI, &[ClaimKind::Promotion], &[])],
        asked_of: AskedOf::Every,
    };
    let answer = judge(
        &fakes.seams(),
        &governed(),
        std::slice::from_ref(&ci_for_provenance),
        &located,
        &[],
        &[by_ci],
    );
    assert_eq!(wanting(answer.unwrap()).0, ci_for_provenance);

    let other_check = provenance_of(&located, &["lint"]);
    let answer = judge(
        &fakes.seams(),
        &governed(),
        &[verdict("test")],
        &located,
        &[],
        &[other_check],
    );
    assert_eq!(wanting(answer.unwrap()).0, verdict("test"));
}

#[test]
fn a_claim_by_an_expired_signer_counts_and_is_reported() {
    let (fakes, located, moves) = promoted_by_ci();
    fakes.signer.expire(&SignerId::new(CI));
    assert_eq!(
        judge(
            &fakes.seams(),
            &governed(),
            &[promotion()],
            &located,
            &[moves],
            &own_claims(&fakes, &located)
        ),
        Ok(Ok(vec![SignerId::new(CI)]))
    );
}

#[test]
fn of_two_claims_wanting_the_first_in_the_policys_order_is_named() {
    let (fakes, located, _) = promoted_by_ci();
    let answer = judge(
        &fakes.seams(),
        &governed(),
        &[promotion(), provenance()],
        &located,
        &[],
        &[],
    );
    match answer {
        Ok(Err(SeamError::Refused(r))) => {
            assert_eq!(r.source.seam, Seam::Policy);
            assert_eq!(
                r.why,
                Why::VersionWanting {
                    version: located.artifact.meta.clone(),
                    index: located.index.clone(),
                    wanting: promotion(),
                    checked: vec![SignerId::new(CI)],
                }
            );
        }
        other => panic!("judged {other:?}"),
    }
    let hosts = provenance_of(&located, &[]);
    let answer = judge(
        &fakes.seams(),
        &governed(),
        &[provenance(), promotion()],
        &located,
        &[],
        &[hosts],
    );
    assert_eq!(wanting(answer.unwrap()).0, promotion());
}

#[test]
fn a_signer_that_cannot_say_is_the_outer_answer() {
    let (fakes, located, moves) = promoted_by_ci();
    fakes.signer.fault(
        timber_fakes::SignerOp::Verify,
        Fault::Unreadable("key service down".into()),
        Times::Once,
    );
    assert!(matches!(
        judge(&fakes.seams(), &governed(), &[promotion()], &located, &[moves], &[]),
        Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("key service down")
    ));
}

// Requirement: A layout counts a `ci` promotion only from a run on its
// governed branch; A layout counts a `ci` promotion only on the version's
// build record (a-given-layout-admits-what-a-counted-move-reached)

/// `id` named for a promotion, verified by `verified_by`.
fn promoter(id: &str, verified_by: &str) -> NamedSigner {
    NamedSigner {
        verified_by: verified_by.into(),
        ..named(id, &[ClaimKind::Promotion], &[])
    }
}

/// `main`, main's workflow's signer, named for a promotion by its
/// workflow identity.
fn main_workflow() -> NamedSigner {
    promoter(
        "main",
        "https://github.com/acme/shop/.github/workflows/release.yml@refs/heads/main",
    )
}

/// `laptop`, listed by a host key.
fn laptop_key() -> NamedSigner {
    promoter("laptop", "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv laptop")
}

/// The claims of the given of a consumer whose file names `signers` and
/// holds no layout line, where no publisher's policy counts: a promotion
/// by those of them that may claim one.
fn files_given(fakes: &Fakes, located: &Located, signers: Vec<NamedSigner>) -> Vec<RequiredClaim> {
    let nobody = RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        environment: None,
        signers: vec![],
        asked_of: AskedOf::Every,
    };
    let own = naming(vec![nobody], true, signers);
    let (policy, claims) = policy_for(&fakes.seams(), Some(&own), &[], &located.index, &[])
        .unwrap()
        .unwrap();
    assert!(matches!(policy, PolicyOf::Given { .. }), "{policy:?}");
    claims
}

/// A run on `branch`, none for a run on no branch, at `revision`.
fn run(branch: &str, revision: &str) -> Ran {
    Ran {
        branch: Some(Branch::new(branch)),
        revision: Revision::new(revision),
    }
}

/// A promotion of `located`'s index of `asker`'s kind by `signer`, forged
/// as made in `ran`, none for no run, and attached to the index.
fn moved_in(
    fakes: &Fakes,
    located: &Located,
    asker: Asker,
    signer: &str,
    ran: Option<&Ran>,
) -> Envelope {
    let moves = promoted_as(&located.index, Some(asker), signer);
    let moves = FakeSigner::forge_run(&moves, ran);
    fakes.store.attach(&located.index, &moves).unwrap();
    moves
}

/// `signer`'s provenance of `artifact` at the version's revision, forged
/// as made in `ran`, none for no run, and attached to it.
fn built_in(fakes: &Fakes, artifact: &Artifact, signer: &str, ran: Option<&Ran>) {
    let built = signed(&artifact.digest, ClaimKind::Provenance, json!(null), signer);
    let built = FakeSigner::forge_run(&built, ran);
    fakes.store.attach(&artifact.digest, &built).unwrap();
}

/// The version at `located` judged under `required` for the governed
/// branch `branch`, by the claims the store holds of its index and its
/// pinned artifact.
fn judged_for(
    fakes: &Fakes,
    branch: &str,
    required: &[RequiredClaim],
    located: &Located,
) -> Result<Vec<SignerId>, SeamError> {
    let on_index = fakes.store.claims_of(&located.index).unwrap();
    let on_artifact = own_claims(fakes, located);
    judge(
        &fakes.seams(),
        &Branch::new(branch),
        required,
        located,
        &on_index,
        &on_artifact,
    )
    .unwrap()
}

/// The words beside `answer`, a refusal naming the promotion as the claim
/// found wanting, checked against `checked`.
fn uncounted(answer: Result<Vec<SignerId>, SeamError>, checked: &[&str]) -> String {
    let said = match &answer {
        Err(SeamError::Refused(not)) => not.said.clone(),
        other => panic!("judged {other:?}"),
    };
    let (wanted, ids) = wanting(answer);
    assert_eq!(wanted.kind, ClaimKind::Promotion);
    assert_eq!(
        ids,
        checked
            .iter()
            .map(|id| SignerId::new(*id))
            .collect::<Vec<_>>()
    );
    said.unwrap_or_default()
}

#[test]
fn a_ci_promotion_made_in_a_run_on_main_with_the_build_record_holds_the_version() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    counted(&fakes.store, &located, "main");
    let required = files_given(&fakes, &located, vec![main_workflow()]);
    assert_eq!(judged_for(&fakes, "main", &required, &located), Ok(vec![]));
}

#[test]
fn a_host_keys_ci_promotion_is_refused_its_move_made_in_no_run() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_in(&fakes, &located, Asker::Ci, "laptop", None);
    for artifact in &located.artifacts {
        built_in(&fakes, artifact, "laptop", None);
    }
    let required = files_given(&fakes, &located, vec![laptop_key()]);
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["laptop"]);
    assert_eq!(
        words,
        "laptop's move was made in no run, and the policy's move counts only made in a run on main"
    );
}

#[test]
fn a_ci_promotion_made_in_a_run_on_dev_is_refused_naming_the_run_and_main() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_in(
        &fakes,
        &located,
        Asker::Ci,
        "main",
        Some(&run("dev", "p1b11s4")),
    );
    for artifact in &located.artifacts {
        built_in(&fakes, artifact, "main", Some(&on_main()));
    }
    let required = files_given(&fakes, &located, vec![main_workflow()]);
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["main"]);
    assert!(
        words.contains("main's move was made in a run on dev at p1b11s4")
            && words.contains("counts only made in a run on main"),
        "{words}"
    );
}

#[test]
fn a_ci_promotion_on_main_is_refused_where_the_sync_runs_for_trunk() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    counted(&fakes.store, &located, "main");
    let required = files_given(&fakes, &located, vec![main_workflow()]);
    let words = uncounted(judged_for(&fakes, "trunk", &required, &located), &["main"]);
    assert!(
        words.contains("main's move was made in a run on main at p1b11s4")
            && words.contains("counts only made in a run on trunk"),
        "{words}"
    );
}

#[test]
fn a_version_built_on_a_laptop_is_refused_naming_its_first_artifact() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_in(&fakes, &located, Asker::Ci, "main", Some(&on_main()));
    for artifact in &located.artifacts {
        built_in(&fakes, artifact, "laptop", None);
    }
    let required = files_given(&fakes, &located, vec![main_workflow()]);
    let first = &located.artifacts[0].digest;
    assert_ne!(
        *first, located.artifact.digest,
        "the first is the pinned one"
    );
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["main"]);
    assert_eq!(
        words,
        format!(
            "the artifact {first} has no build record made in a run on main at p1b11s4: \
             no promoter's provenance made in a run is found"
        )
    );
}

/// `pkg 1.1.0` published with its notes: an index naming its outputs,
/// the ecosystem's and another's, and then its notes, the pin's name
/// moved to it. The version and its notes.
fn published_with_notes(store: &dyn Store) -> (Located, Artifact) {
    let ours = artifact(store, meta(ECO, "pkg", "1.1.0"));
    let other = artifact(store, meta("other", "pkg", "1.1.0"));
    let notes = artifact(store, meta(timber_seams::NOTES, "pkg", "1.1.0"));
    let artifacts = vec![ours.clone(), other, notes.clone()];
    let index = index(store, "pkg", "1.1.0", artifacts.clone());
    store
        .name(
            &artifact_name(&eco(), &EcosystemName::new("pkg"), &Version::new("1.1.0")),
            &index,
            None,
        )
        .unwrap();
    let located = Located {
        index,
        artifact: ours,
        artifacts,
    };
    (located, notes)
}

#[test]
fn notes_without_the_build_record_are_refused_naming_the_notes() {
    let fakes = Fakes::new();
    let (located, notes) = published_with_notes(&fakes.store);
    moved_in(&fakes, &located, Asker::Ci, "main", Some(&on_main()));
    for artifact in &located.artifacts {
        if *artifact == notes {
            built_in(&fakes, artifact, "laptop", None);
        } else {
            built_in(&fakes, artifact, "main", Some(&on_main()));
        }
    }
    let required = files_given(&fakes, &located, vec![main_workflow()]);
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["main"]);
    assert!(
        words.starts_with(&format!(
            "the artifact {} has no build record",
            notes.digest
        )),
        "{words}"
    );
}

#[test]
fn a_build_record_made_at_another_revision_is_refused_naming_the_first_artifact_and_its_run() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_in(&fakes, &located, Asker::Ci, "main", Some(&on_main()));
    let elsewhere = run("main", "0a7c3e9");
    let (first, rest) = located.artifacts.split_first().unwrap();
    built_in(&fakes, first, "main", Some(&elsewhere));
    for artifact in rest {
        built_in(&fakes, artifact, "main", Some(&on_main()));
    }
    let required = files_given(&fakes, &located, vec![main_workflow()]);
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["main"]);
    assert_eq!(
        words,
        format!(
            "the artifact {} has no build record made in a run on main at p1b11s4: \
             main's provenance was made in a run on main at 0a7c3e9",
            first.digest
        )
    );
}

// Requirement: A layout counts a `person` promotion only by a member's
// signature (a-given-layout-admits-what-a-counted-move-reached,
// offering-is-never-trusting)

/// The root `acme`, as the consumer's file names it.
fn acme() -> timber_seams::Root {
    timber_seams::Root {
        name: "acme".into(),
        bytes: b"acme's trusted root".to_vec(),
    }
}

/// `chuck`, listed with the root `acme` as the consumer's file lists a
/// member by its passkey, and scripted in `fakes`' signer as the member
/// `mbr_7Q2` under it.
fn chuck_a_member(fakes: &Fakes) -> NamedSigner {
    fakes.signer.member(
        &SignerId::new("chuck"),
        &timber_seams::MemberId::new("mbr_7Q2"),
        &acme(),
    );
    NamedSigner {
        root: Some(acme()),
        ..promoter("chuck", "mbr_7Q2@acme")
    }
}

/// `desk`, listed by a host key.
fn desk_key() -> NamedSigner {
    promoter(
        "desk",
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv desk@laptop",
    )
}

#[test]
fn a_members_person_promotion_holds_the_version_reading_no_other_artifacts_claims() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_in(&fakes, &located, Asker::Person, "chuck", None);
    let chuck = chuck_a_member(&fakes);
    let required = files_given(&fakes, &located, vec![chuck]);
    let on_index = fakes.store.claims_of(&located.index).unwrap();
    let on_artifact = own_claims(&fakes, &located);
    let before = fakes.store.calls().len();
    assert_eq!(
        judge(
            &fakes.seams(),
            &governed(),
            &required,
            &located,
            &on_index,
            &on_artifact
        ),
        Ok(Ok(vec![]))
    );
    assert_eq!(
        fakes.store.calls()[before..].to_vec(),
        [],
        "the store was asked for another artifact's claims"
    );
}

#[test]
fn a_host_keys_person_promotion_is_refused_naming_it_and_that_a_member_signs() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_in(&fakes, &located, Asker::Person, "desk", None);
    let required = files_given(&fakes, &located, vec![desk_key()]);
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["desk"]);
    assert_eq!(
        words,
        "desk signed a person's move of pkg/beta and is no member; \
         a person's move is signed by a member"
    );
}

#[test]
fn a_members_signature_told_as_made_in_a_run_is_refused_naming_it_and_the_run() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_in(&fakes, &located, Asker::Person, "chuck", Some(&on_main()));
    let chuck = chuck_a_member(&fakes);
    let required = files_given(&fakes, &located, vec![chuck]);
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["chuck"]);
    assert_eq!(
        words,
        "chuck signed a person's move in a run on main at p1b11s4, \
         and a CI job never signs a person's move"
    );
}

// Requirement: A promotion that counts for nothing is named beside the
// refusal; The given where neither writes a layout policy requires a
// counted move

#[test]
fn two_promotions_each_counting_for_nothing_are_both_named_and_why() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_in(&fakes, &located, Asker::Ci, "main", None);
    moved_in(&fakes, &located, Asker::Person, "chuck", Some(&on_main()));
    let chuck = chuck_a_member(&fakes);
    let required = files_given(&fakes, &located, vec![main_workflow(), chuck]);
    let words = uncounted(
        judged_for(&fakes, "main", &required, &located),
        &["main", "chuck"],
    );
    assert_eq!(
        words,
        "main's move was made in no run, and the policy's move counts only made in a run on main; \
         chuck signed a person's move in a run on main at p1b11s4, \
         and a CI job never signs a person's move"
    );
}

#[test]
fn a_promotion_by_a_signer_the_claim_does_not_name_goes_unnamed() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_in(&fakes, &located, Asker::Ci, "box", None);
    let required = files_given(&fakes, &located, vec![main_workflow()]);
    assert_eq!(
        uncounted(judged_for(&fakes, "main", &required, &located), &["main"]),
        "",
        "a promotion no named signer made was named"
    );
}

#[test]
fn under_the_hosts_trust_its_own_workflows_move_is_held_and_its_keys_is_refused() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    counted(&fakes.store, &located, "main");
    let (_, required) = policy_for(
        &fakes.seams(),
        None,
        &trusts(&["main"]),
        &located.index,
        &[],
    )
    .unwrap()
    .unwrap();
    assert_eq!(required, given_by_trusted(&["main"]).1);
    assert_eq!(
        judged_for(&fakes, "main", &required, &located),
        Ok(vec![]),
        "the host's own signer's move in a run on main was not held"
    );

    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_in(&fakes, &located, Asker::Ci, "laptop", None);
    let (_, required) = policy_for(
        &fakes.seams(),
        None,
        &trusts(&["laptop"]),
        &located.index,
        &[],
    )
    .unwrap()
    .unwrap();
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["laptop"]);
    assert_eq!(
        words,
        "laptop's move was made in no run, and the policy's move counts only made in a run on main"
    );
}

/// A checkout's working tree and its record, each in a temporary
/// directory, over fakes binding the ecosystem's projection, with
/// `pkg 1.1.0` published and moved by main's CI job.
struct Checkout {
    fakes: Fakes,
    projection: FakeProjection,
    _dir: TempDir,
    tree: PathBuf,
    layouts: Layouts,
    pkg: Located,
}

impl Checkout {
    fn new() -> Checkout {
        let mut fakes = Fakes::new();
        let projection = fakes.projection(&eco());
        let dir = TempDir::new().unwrap();
        let tree = dir.path().join("checkout");
        fs::create_dir_all(&tree).unwrap();
        let layouts = Layouts::open(dir.path().join("git").join("timber").join("layouts"));
        let pkg = published(&fakes.store, "pkg", "1.1.0");
        counted(&fakes.store, &pkg, CI);
        Checkout {
            fakes,
            projection,
            _dir: dir,
            tree,
            layouts,
            pkg,
        }
    }

    /// The layout of `pins` asked under the consumer's own policy
    /// requiring `claims`, at `when`.
    fn ask(&self, pins: &[Pinned], claims: Vec<RequiredClaim>, when: u64) -> RenderAsk {
        let pins: Vec<Pin> = pins.iter().cloned().map(Pin::Version).collect();
        self.ask_for(&pins, claims, when)
    }

    /// The layout of `pins`, versions and ranges, asked under the
    /// consumer's own policy requiring `claims`, at `when`.
    fn ask_for(&self, pins: &[Pin], claims: Vec<RequiredClaim>, when: u64) -> RenderAsk {
        RenderAsk {
            ecosystem: eco(),
            pins: pins.to_vec(),
            branch: Branch::new("main"),
            own: Some(consumers(claims, false)),
            trusted: vec![],
            tree: self.tree.clone(),
            when,
        }
    }

    fn at(&self) -> String {
        place(&self.tree, &eco()).display().to_string()
    }

    /// The artifacts each render of the projection was given, by
    /// version, one list per render.
    fn renders(&self) -> Vec<Vec<String>> {
        self.projection
            .renders()
            .into_iter()
            .map(|(at, artifacts)| {
                assert_eq!(at, self.at(), "a render at another place");
                artifacts
                    .iter()
                    .map(|a| format!("{} {}", a.meta.name(), a.meta.version()))
                    .collect()
            })
            .collect()
    }
}

fn own() -> Option<PolicyOf> {
    Some(PolicyOf::Own {
        revision: Revision::new("4f2a9c1"),
    })
}

#[test]
fn a_layout_holds_what_the_policy_admits_at_its_place_ignored_by_git() {
    let checkout = Checkout::new();
    let pins = [pin("pkg", "1.1.0")];
    let refreshed = render(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.ask(&pins, vec![promotion()], 1_767_225_600),
    )
    .unwrap();
    assert_eq!(
        refreshed.at,
        checkout
            .tree
            .join(".timber/layouts/eco")
            .display()
            .to_string()
    );
    assert_eq!(refreshed.rendered_at, 1_767_225_600);
    assert_eq!(
        refreshed.policy,
        Under::Own {
            revision: Revision::new("4f2a9c1")
        }
    );
    assert_eq!(
        refreshed.pins,
        [PinAnswer {
            pin: pin("pkg", "1.1.0"),
            policy: own(),
            answer: Ok(HeldPin {
                index: checkout.pkg.index.clone(),
                artifact: checkout.pkg.artifact.digest.clone(),
                expired: vec![],
            }),
        }]
    );
    assert_eq!(checkout.renders(), [vec!["pkg 1.1.0".to_string()]]);
    assert_eq!(
        fs::read_to_string(checkout.tree.join(".timber/.gitignore")).unwrap(),
        "*\n"
    );
}

#[test]
fn a_third_party_pin_is_absent_and_the_rest_is_rendered() {
    let checkout = Checkout::new();
    let pins = [pin("left-pad", "1.3.0"), pin("pkg", "1.1.0")];
    let refreshed = render(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.ask(&pins, vec![promotion()], 1),
    )
    .unwrap();
    match &refreshed.pins[0].answer {
        Err(SeamError::Absent(a)) => assert_eq!(a.what, "name artifact/eco/left-pad@1.3.0"),
        other => panic!("the third-party pin answered {other:?}"),
    }
    assert_eq!(refreshed.pins[0].policy, None);
    assert!(refreshed.pins[1].answer.is_ok(), "{refreshed:?}");
    assert_eq!(checkout.renders(), [vec!["pkg 1.1.0".to_string()]]);
    let asked: Vec<String> = checkout
        .fakes
        .store
        .calls()
        .into_iter()
        .filter(|c| c.op == StoreOp::Resolve)
        .map(|c| c.given["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        asked,
        ["artifact/eco/left-pad@1.3.0", "artifact/eco/pkg@1.1.0"]
    );
}

#[test]
fn a_version_refused_now_leaves_the_layout() {
    let checkout = Checkout::new();
    let seams = checkout.fakes.seams();
    let pins = [pin("pkg", "1.1.0")];
    render(
        &seams,
        &checkout.layouts,
        &checkout.ask(&pins, vec![promotion()], 1),
    )
    .unwrap();
    let again = render(
        &seams,
        &checkout.layouts,
        &checkout.ask(&pins, vec![promotion(), provenance()], 2),
    )
    .unwrap();
    match &again.pins[0].answer {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::VersionWanting {
                version: checkout.pkg.artifact.meta.clone(),
                index: checkout.pkg.index.clone(),
                wanting: provenance(),
                checked: vec![SignerId::new(HOST)],
            }
        ),
        other => panic!("the version answered {other:?}"),
    }
    assert_eq!(again.pins[0].policy, own());
    assert_eq!(
        checkout.renders(),
        [vec!["pkg 1.1.0".to_string()], vec![]],
        "the refused version stayed in the layout"
    );
}

#[test]
fn a_store_that_cannot_be_reached_leaves_the_layout_as_it_was() {
    let checkout = Checkout::new();
    let seams = checkout.fakes.seams();
    let pins = [pin("pkg", "1.1.0")];
    let first = refresh(
        &seams,
        &checkout.layouts,
        &checkout.ask(&pins, vec![promotion()], 1_767_225_600),
    );
    assert!(matches!(first, Ok(Refresh::Refreshed(_))), "{first:?}");
    let record = fs::read(checkout.layouts.path(&eco())).unwrap();

    checkout.fakes.store.fault(
        StoreOp::Resolve,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    let second = refresh(
        &seams,
        &checkout.layouts,
        &checkout.ask(&pins, vec![promotion()], 1_767_312_000),
    )
    .unwrap();
    let Refresh::Kept(Kept {
        at,
        holds,
        rendered_at,
        policy,
        because,
    }) = second
    else {
        panic!("an unreachable store refreshed the layout: {second:?}")
    };
    assert_eq!(at, checkout.at());
    assert_eq!(
        holds,
        [HeldEntry {
            name: EcosystemName::new("pkg"),
            version: Version::new("1.1.0"),
            index: checkout.pkg.index.clone(),
            artifact: checkout.pkg.artifact.digest.clone(),
            policy: own().unwrap(),
        }]
    );
    assert_eq!(rendered_at, Some(1_767_225_600));
    assert_eq!(
        policy,
        Some(Under::Own {
            revision: Revision::new("4f2a9c1")
        })
    );
    assert!(
        matches!(&because, SeamError::Unreadable(u) if u.said.as_deref() == Some("connection refused")),
        "{because:?}"
    );
    assert_eq!(checkout.renders().len(), 1, "the projection rendered again");
    assert_eq!(
        fs::read(checkout.layouts.path(&eco())).unwrap(),
        record,
        "the record was written again"
    );
}

#[test]
fn a_layout_never_rendered_and_unreachable_holds_nothing() {
    let checkout = Checkout::new();
    checkout.fakes.store.fault(
        StoreOp::Resolve,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    let answer = refresh(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.ask(&[pin("pkg", "1.1.0")], vec![promotion()], 1),
    )
    .unwrap();
    let Refresh::Kept(kept) = answer else {
        panic!("an unreachable store refreshed the layout: {answer:?}")
    };
    assert_eq!(
        (kept.holds, kept.rendered_at, kept.policy),
        (vec![], None, None)
    );
    assert!(matches!(kept.because, SeamError::Unreadable(_)));
    assert!(
        checkout
            .projection
            .calls()
            .iter()
            .all(|c| c.op != ProjectionOp::Render),
        "the projection was asked to render"
    );
    assert!(!checkout.layouts.path(&eco()).exists());
    assert!(!checkout.tree.join(".timber").exists(), "a write was made");
}

#[test]
fn a_render_that_fails_leaves_the_record_as_it_was() {
    let checkout = Checkout::new();
    let seams = checkout.fakes.seams();
    let pins = [pin("pkg", "1.1.0")];
    refresh(
        &seams,
        &checkout.layouts,
        &checkout.ask(&pins, vec![promotion()], 1),
    )
    .unwrap();
    checkout.projection.fault(
        ProjectionOp::Render,
        Fault::Unreadable("disk full".into()),
        Times::Once,
    );
    let answer = refresh(&seams, &checkout.layouts, &checkout.ask(&pins, vec![], 2)).unwrap();
    let Refresh::Kept(kept) = answer else {
        panic!("a failed render refreshed the layout: {answer:?}")
    };
    assert_eq!(kept.rendered_at, Some(1));
    assert!(
        matches!(&kept.because, SeamError::Unreadable(u) if u.said.as_deref() == Some("disk full"))
    );
}

/// `pkg 1.1.0`, which main's CI job moved, `lib 2.0.0`, which it did not,
/// and `left-pad 1.3.0`, which the store does not name, rendered under
/// a promotion at `when`; the record read back as JSON.
fn rendered_with_one_of_each(checkout: &Checkout, when: u64) -> serde_json::Value {
    let pins = [
        pin("pkg", "1.1.0"),
        pin("lib", "2.0.0"),
        pin("left-pad", "1.3.0"),
    ];
    render(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.ask(&pins, vec![promotion()], when),
    )
    .unwrap();
    let text = fs::read_to_string(checkout.layouts.path(&eco())).unwrap();
    serde_json::from_str(&text).unwrap()
}

#[test]
fn a_layouts_record_is_json_naming_every_version_held_and_refused() {
    let checkout = Checkout::new();
    let lib = published(&checkout.fakes.store, "lib", "2.0.0");
    let record = rendered_with_one_of_each(&checkout, 1_767_225_600);
    assert_eq!(
        checkout.layouts.path(&eco()),
        checkout.layouts.dir().join("eco.json")
    );
    let own = json!({ "own": { "revision": "4f2a9c1" } });
    assert_eq!(
        record,
        json!({
            "ecosystem": "eco",
            "at": checkout.at(),
            "rendered_at": 1_767_225_600,
            "policy": own,
            "held": [{
                "name": "pkg",
                "version": "1.1.0",
                "index": checkout.pkg.index,
                "artifact": checkout.pkg.artifact.digest,
                "policy": own,
            }],
            "refused": [{
                "name": "lib",
                "version": "2.0.0",
                "index": lib.index,
                "wanting": promotion(),
                "policy": own,
            }],
        })
    );
    let mut entries: Vec<_> = fs::read_dir(checkout.layouts.dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    entries.sort();
    assert_eq!(
        entries,
        ["eco.json", "eco.lock"],
        "the record left a file beside it and its lock"
    );
}

#[test]
fn a_deleted_record_is_written_again_the_same_but_for_when() {
    let checkout = Checkout::new();
    published(&checkout.fakes.store, "lib", "2.0.0");
    let mut first = rendered_with_one_of_each(&checkout, 1);
    fs::remove_file(checkout.layouts.path(&eco())).unwrap();
    let mut again = rendered_with_one_of_each(&checkout, 2);
    assert_eq!(
        (first["rendered_at"].take(), again["rendered_at"].take()),
        (json!(1), json!(2))
    );
    assert_eq!(again, first);
    let renders = checkout.renders();
    assert_eq!(renders[0], renders[1], "the layout holds other versions");
}

#[test]
fn a_record_that_is_no_record_is_unreadable_naming_the_file_with_the_parsers_words() {
    let checkout = Checkout::new();
    let path = checkout.layouts.path(&eco());
    fs::create_dir_all(checkout.layouts.dir()).unwrap();
    fs::write(&path, "{ not json").unwrap();
    let words = serde_json::from_str::<serde_json::Value>("{ not json")
        .unwrap_err()
        .to_string();
    match checkout.layouts.read(&eco()) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Host);
            assert_eq!(u.what, path.display().to_string());
            assert_eq!(u.said, Some(words));
        }
        other => panic!("a broken record answered {other:?}"),
    }
    match Layouts::open(checkout.layouts.dir().join("none")).read(&eco()) {
        Err(SeamError::Absent(a)) => assert!(a.what.ends_with("eco.json"), "{a:?}"),
        other => panic!("no record answered {other:?}"),
    }
}

#[test]
fn the_record_is_kept_under_the_checkouts_own_git_directory() {
    let fixture = common::Fixture::new();
    let repo = fixture.repo("repo");
    repo.commit("chore: start", &[("README", "a repository")]);
    let history = repo.history();
    assert_eq!(
        Layouts::at(&history).dir(),
        history.git_dir().join("timber").join("layouts")
    );
}

const LANDED: &str = "4f2a9c1";

/// The repository the checkout is of, as its landing's remote names it.
fn consumer() -> RepositoryName {
    RepositoryName {
        owner: "agentplot".into(),
        name: "consumer".into(),
    }
}

impl Checkout {
    /// What sync asks of this checkout for the revision landed on `main`,
    /// at `when`, on a host trusting `trusted`.
    fn checkout_ask(&self, when: u64, trusted: Vec<NamedSigner>) -> CheckoutAsk {
        CheckoutAsk {
            branch: Branch::new("main"),
            revision: Revision::new(LANDED),
            tree: self.tree.clone(),
            when,
            trusted,
            repository: Ok(consumer()),
        }
    }

    /// The revision landed, its policy for layouts requiring `claims`,
    /// and the lockfile pinning `pins` where given.
    fn landed(&self, claims: Vec<RequiredClaim>, pins: Option<&[Pinned]>) {
        let revision = Revision::new(LANDED);
        self.fakes.landing.land(&Branch::new("main"), &revision);
        self.fakes.policy.require_at(
            &revision,
            Audience::Layout,
            Required::Layout {
                claims,
                given: false,
                signers: vec![],
            },
        );
        if let Some(pins) = pins {
            self.projection
                .lockfile(&self.tree.display().to_string(), pins);
        }
    }
}

/// A passing verdict of `test` on `build` at the landed revision, as the
/// landing signs it.
fn passing(build: &str) -> Verdict {
    let claim = signed(
        &Digest::of(build.as_bytes()),
        ClaimKind::Verdict,
        json!({ "check": "test", "outcome": "pass" }),
        LANDING,
    );
    Verdict {
        check: Check::new("test"),
        build: BuildId::new(build),
        outcome: Outcome::Pass,
        signer: SignerId::new(LANDING),
        envelope: claim,
        found: format!("the fake landing's record of test on {build}"),
    }
}

#[test]
fn a_checkout_is_synced_its_cache_and_then_each_layout_under_the_policy_at_the_landed_revision() {
    let checkout = Checkout::new();
    checkout.landed(
        vec![promotion()],
        Some(&[pin("pkg", "1.1.0"), pin("left-pad", "1.3.0")]),
    );
    checkout
        .fakes
        .landing
        .verdict(&Revision::new(LANDED), passing("b7e1"));
    let since = checkout.fakes.store.calls().len();
    let synced = sync_checkout(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.checkout_ask(1_767_225_600, vec![]),
    )
    .unwrap();

    assert_eq!(synced.entries.len(), 1, "{synced:?}");
    let [(ecosystem, Ok(Refresh::Refreshed(refreshed)))] = synced.layouts.as_slice() else {
        panic!("the layouts answered {:?}", synced.layouts)
    };
    assert_eq!(*ecosystem, eco());
    assert_eq!(
        refreshed.policy,
        Under::Own {
            revision: Revision::new(LANDED)
        }
    );
    assert!(refreshed.pins[0].answer.is_ok(), "{refreshed:?}");
    assert!(matches!(
        refreshed.pins[1].answer,
        Err(SeamError::Absent(_))
    ));

    let [asked] = <[_; 1]>::try_from(checkout.fakes.policy.calls()).unwrap();
    assert_eq!(asked.given["revision"], LANDED);
    assert_eq!(asked.given["audience"], "layout");
    let resolved: Vec<String> = checkout
        .fakes
        .store
        .calls()
        .split_off(since)
        .into_iter()
        .filter(|c| c.op == StoreOp::Resolve)
        .map(|c| c.given["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        resolved[0],
        format!("{CACHE}b7e1"),
        "the cache was not filled first"
    );
    assert_eq!(
        resolved[1..],
        ["artifact/eco/pkg@1.1.0", "artifact/eco/left-pad@1.3.0"],
        "the layouts resolved a name beginning {CACHE}"
    );

    let value = serde_json::to_value(&synced).unwrap();
    let keys: Vec<&String> = value.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["branch", "entries", "layouts", "revision"]);
    assert_eq!(value["revision"], LANDED);
    assert_eq!(value["entries"][0]["build"], "b7e1");
    let layout = &value["layouts"][0];
    assert_eq!(
        (&layout["ecosystem"], &layout["answer"]),
        (&json!("eco"), &json!("ok"))
    );
    let pins = &layout["value"]["refreshed"]["pins"];
    assert_eq!(
        (&pins[0]["name"], &pins[0]["answer"]),
        (&json!("pkg"), &json!("ok"))
    );
    assert_eq!(
        (&pins[1]["name"], &pins[1]["answer"]),
        (&json!("left-pad"), &json!("absent"))
    );
}

#[test]
fn with_nothing_pinned_the_policy_is_not_asked() {
    let checkout = Checkout::new();
    checkout.landed(vec![promotion()], None);
    let synced = sync_checkout(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.checkout_ask(1, vec![]),
    )
    .unwrap();
    assert_eq!(
        synced.layouts,
        [],
        "a projection with no lockfile has a layout"
    );
    assert_eq!(checkout.fakes.policy.calls(), [], "the policy was asked");
    assert!(
        !checkout.layouts.path(&eco()).exists(),
        "a layout was recorded"
    );
    assert!(!checkout.tree.join(".timber").exists(), "a layout was made");

    checkout
        .projection
        .lockfile(&checkout.tree.display().to_string(), &[]);
    let synced = sync_checkout(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.checkout_ask(2, vec![]),
    )
    .unwrap();
    let [(_, Ok(Refresh::Refreshed(refreshed)))] = synced.layouts.as_slice() else {
        panic!("an empty lockfile answered {:?}", synced.layouts)
    };
    assert_eq!(refreshed.pins, []);
    assert_eq!(checkout.fakes.policy.calls(), [], "the policy was asked");
}

#[test]
fn a_policy_that_cannot_be_read_leaves_every_layout_as_it_was() {
    let checkout = Checkout::new();
    checkout.landed(vec![promotion()], Some(&[pin("pkg", "1.1.0")]));
    let seams = checkout.fakes.seams();
    sync_checkout(&seams, &checkout.layouts, &checkout.checkout_ask(1, vec![])).unwrap();
    checkout.fakes.policy.fault(
        PolicyOp::PolicyFor,
        Fault::Unreadable("the policy file does not parse".into()),
        Times::Once,
    );
    let synced =
        sync_checkout(&seams, &checkout.layouts, &checkout.checkout_ask(2, vec![])).unwrap();
    let [(_, Ok(Refresh::Kept(kept)))] = synced.layouts.as_slice() else {
        panic!("an unread policy answered {:?}", synced.layouts)
    };
    assert_eq!(kept.rendered_at, Some(1));
    assert_eq!(kept.holds.len(), 1);
    assert!(
        matches!(&kept.because, SeamError::Unreadable(u) if u.said.as_deref() == Some("the policy file does not parse")),
        "{kept:?}"
    );
    assert_eq!(checkout.renders().len(), 1, "the layout was rendered again");
}

#[test]
fn a_revision_not_landed_is_refused_before_a_lockfile_is_read() {
    let checkout = Checkout::new();
    checkout
        .projection
        .lockfile(&checkout.tree.display().to_string(), &[pin("pkg", "1.1.0")]);
    let answer = sync_checkout(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.checkout_ask(1, vec![]),
    );
    assert!(matches!(answer, Err(SeamError::Refused(_))), "{answer:?}");
    assert!(
        checkout
            .projection
            .calls()
            .iter()
            .all(|c| c.op != ProjectionOp::Pinned),
        "a lockfile was read"
    );
}

// Requirement: A layout holds the lockfile's versions and no other; a
// range is held at the newest admitted version within it; what a held
// version requires is held through every level
// (the-core-closes-a-layout-through-the-projection-and-the-store)

impl Checkout {
    /// `version` of `name` published, moved by main's CI job where
    /// `moved`.
    fn publish(&self, name: &str, version: &str, moved: bool) -> Located {
        let located = published(&self.fakes.store, name, version);
        if moved {
            counted(&self.fakes.store, &located, CI);
        }
        located
    }

    /// The layout of `pins` rendered under a promotion by main's CI job.
    fn render(&self, pins: &[Pin]) -> Result<timber_core::Refreshed, SeamError> {
        render(
            &self.fakes.seams(),
            &self.layouts,
            &self.ask_for(pins, vec![promotion()], 1),
        )
    }

    /// Each version the store was asked to resolve, and each name whose
    /// versions it was asked to list, in the order asked.
    fn store_asked(&self) -> Vec<String> {
        self.fakes
            .store
            .calls()
            .into_iter()
            .filter_map(|c| match c.op {
                StoreOp::Resolve => Some(c.given["name"].as_str().unwrap().to_string()),
                StoreOp::Versions => Some(format!("versions of {}", c.given["name"])),
                _ => None,
            })
            .collect()
    }
}

fn range(name: &str, range: &str) -> Requirement {
    Requirement {
        name: EcosystemName::new(name),
        range: Range::new(range),
    }
}

/// Whether `answer` is refused naming a promotion as the claim wanting.
fn wanting_promotion(answer: &Result<HeldPin, SeamError>) -> bool {
    matches!(answer, Err(SeamError::Refused(r))
        if matches!(&r.why, Why::VersionWanting { wanting, .. } if *wanting == promotion()))
}

#[test]
fn s4_a_lockfiles_versions_and_no_other_and_the_store_asked_nothing_of_a_third() {
    let checkout = Checkout::new();
    checkout.publish("lib", "1.0.0", true);
    checkout.publish("lib", "1.2.0", true);
    let since = checkout.fakes.store.calls().len();
    let refreshed = checkout
        .render(&[
            Pin::Version(pin("pkg", "1.1.0")),
            Pin::Version(pin("lib", "1.0.0")),
        ])
        .unwrap();
    assert_eq!(
        checkout.renders(),
        [vec!["pkg 1.1.0".to_string(), "lib 1.0.0".to_string()]]
    );
    assert_eq!((refreshed.asked, refreshed.ranges), (vec![], vec![]));
    let asked = checkout.store_asked();
    assert!(
        checkout.fakes.store.calls()[since..].iter().all(|c| !c
            .given
            .to_string()
            .contains("1.2.0")
            && c.op != StoreOp::Versions),
        "the store was asked of the third version: {asked:?}"
    );
    assert_eq!(
        refreshed.at,
        checkout
            .tree
            .join(".timber/layouts/eco")
            .display()
            .to_string()
    );
}

#[test]
fn a_range_is_held_at_the_newest_version_within_it_the_policy_admits() {
    let checkout = Checkout::new();
    checkout.publish("site", "1.0.0", true);
    let held = checkout.publish("site", "1.1.0", true);
    checkout.publish("site", "1.2.0", false);
    checkout.publish("site", "2.0.0", true);
    let refreshed = checkout.render(&[Pin::Range(range("site", "1"))]).unwrap();

    assert_eq!(checkout.renders(), [vec!["site 1.1.0".to_string()]]);
    assert_eq!(
        refreshed.ranges,
        [timber_core::RangeAnswer {
            range: range("site", "1"),
            by: None,
            answer: Ok(Some(Version::new("1.1.0"))),
        }]
    );
    let asked: Vec<(String, bool)> = refreshed
        .asked
        .iter()
        .map(|a| (a.pin.version.to_string(), a.answer.is_ok()))
        .collect();
    assert_eq!(asked, [("1.2.0".into(), false), ("1.1.0".into(), true)]);
    assert!(
        wanting_promotion(&refreshed.asked[0].answer),
        "{refreshed:?}"
    );
    assert_eq!(
        refreshed.asked[1].answer.as_ref().unwrap().artifact,
        held.artifact.digest
    );
    assert!(
        checkout
            .store_asked()
            .iter()
            .all(|asked| !asked.contains("site@2.0.0") && !asked.contains("site@1.0.0")),
        "a version newer than the one held, or outside the range, was judged: {:?}",
        checkout.store_asked()
    );

    let record = checkout.layouts.read(&eco()).unwrap();
    let held: Vec<String> = record
        .held
        .iter()
        .map(|h| format!("{} {}", h.name, h.version))
        .collect();
    let refused: Vec<String> = record
        .refused
        .iter()
        .map(|r| format!("{} {}", r.name, r.version))
        .collect();
    assert_eq!(
        (held, refused),
        (
            vec!["site 1.1.0".to_string()],
            vec!["site 1.2.0".to_string()]
        )
    );
}

#[test]
fn a_range_the_store_names_nothing_within_is_held_at_none() {
    let checkout = Checkout::new();
    let refreshed = checkout.render(&[Pin::Range(range("ghost", "1"))]).unwrap();
    assert_eq!(checkout.renders(), [Vec::<String>::new()]);
    assert_eq!(
        refreshed.ranges,
        [timber_core::RangeAnswer {
            range: range("ghost", "1"),
            by: None,
            answer: Ok(None),
        }]
    );
    assert_eq!(refreshed.asked, []);
    assert!(
        checkout
            .projection
            .calls()
            .iter()
            .all(|c| c.op != ProjectionOp::Satisfying),
        "the projection was asked to read a range of an empty listing"
    );
}

#[test]
fn a_pinned_versions_dependencies_are_held_two_levels_down() {
    let checkout = Checkout::new();
    let app = checkout.publish("app", "1.0.0", true);
    checkout.publish("lib", "1.0.0", true);
    let lib = checkout.publish("lib", "1.1.0", true);
    checkout.publish("base", "0.3.0", true);
    checkout
        .projection
        .manifest(&app.artifact.digest, &[range("lib", "^1")]);
    checkout
        .projection
        .manifest(&lib.artifact.digest, &[range("base", "0.3")]);
    let refreshed = checkout
        .render(&[Pin::Version(pin("app", "1.0.0"))])
        .unwrap();
    assert_eq!(
        checkout.renders(),
        [vec![
            "app 1.0.0".to_string(),
            "lib 1.1.0".to_string(),
            "base 0.3.0".to_string()
        ]]
    );
    assert_eq!(
        refreshed.ranges,
        [
            timber_core::RangeAnswer {
                range: range("lib", "^1"),
                by: Some(pin("app", "1.0.0")),
                answer: Ok(Some(Version::new("1.1.0"))),
            },
            timber_core::RangeAnswer {
                range: range("base", "0.3"),
                by: Some(pin("lib", "1.1.0")),
                answer: Ok(Some(Version::new("0.3.0"))),
            },
        ]
    );
    let record = checkout.layouts.read(&eco()).unwrap();
    assert_eq!(record.held.len(), 3, "{record:?}");
}

#[test]
fn a_range_met_by_what_the_layout_holds_lists_nothing() {
    let checkout = Checkout::new();
    let app = checkout.publish("app", "1.0.0", true);
    checkout.publish("lib", "1.0.0", true);
    checkout.publish("lib", "1.1.0", true);
    checkout
        .projection
        .manifest(&app.artifact.digest, &[range("lib", "^1.0")]);
    let refreshed = checkout
        .render(&[
            Pin::Version(pin("app", "1.0.0")),
            Pin::Version(pin("lib", "1.0.0")),
        ])
        .unwrap();
    assert_eq!(
        checkout.renders(),
        [vec!["app 1.0.0".to_string(), "lib 1.0.0".to_string()]]
    );
    assert_eq!(
        refreshed.ranges,
        [timber_core::RangeAnswer {
            range: range("lib", "^1.0"),
            by: Some(pin("app", "1.0.0")),
            answer: Ok(Some(Version::new("1.0.0"))),
        }]
    );
    assert!(
        checkout
            .fakes
            .store
            .calls()
            .iter()
            .all(|c| c.op != StoreOp::Versions),
        "the store listed a name the layout meets"
    );
}

#[test]
fn a_range_the_projection_refuses_to_read_is_its_own_answer_and_the_rest_is_rendered() {
    let checkout = Checkout::new();
    checkout.publish("site", "1.0.0", true);
    let refreshed = checkout
        .render(&[
            Pin::Version(pin("pkg", "1.1.0")),
            Pin::Range(range("site", "not a range")),
        ])
        .unwrap();
    assert_eq!(checkout.renders(), [vec!["pkg 1.1.0".to_string()]]);
    let [answer] = refreshed.ranges.as_slice() else {
        panic!("the ranges answered {:?}", refreshed.ranges)
    };
    assert!(
        matches!(answer.answer, Err(SeamError::Refused(_))),
        "{answer:?}"
    );
}

#[test]
fn a_held_version_whose_requires_cannot_be_read_writes_nothing() {
    let checkout = Checkout::new();
    checkout.projection.fault(
        ProjectionOp::Requires,
        Fault::Unreadable("the manifest is gone".into()),
        Times::Once,
    );
    let answer = checkout.render(&[Pin::Version(pin("pkg", "1.1.0"))]);
    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("the manifest is gone")),
        "{answer:?}"
    );
    assert_eq!(checkout.renders(), Vec::<Vec<String>>::new());
    assert!(
        !checkout.layouts.path(&eco()).exists(),
        "a record was written"
    );
}

#[test]
fn a_listing_the_store_cannot_read_writes_nothing() {
    let checkout = Checkout::new();
    checkout.fakes.store.fault(
        StoreOp::Versions,
        Fault::Unreadable("connection refused".into()),
        Times::Once,
    );
    let answer = checkout.render(&[Pin::Range(range("site", "1"))]);
    assert!(
        matches!(&answer, Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("connection refused")),
        "{answer:?}"
    );
    assert_eq!(checkout.renders(), Vec::<Vec<String>>::new());
    assert!(
        !checkout.layouts.path(&eco()).exists(),
        "a record was written"
    );
}

#[test]
fn a_second_lock_of_one_layout_waits_until_the_first_is_dropped() {
    let dir = TempDir::new().unwrap();
    let layouts = Layouts::open(dir.path().join("git/timber/layouts"));
    let first = layouts.lock(&eco()).unwrap();
    assert!(layouts.dir().join("eco.lock").is_file());
    let dropped = Arc::new(AtomicBool::new(false));
    let (taken, waited) = mpsc::channel();
    let second = {
        let (layouts, dropped) = (layouts.clone(), Arc::clone(&dropped));
        thread::spawn(move || {
            let held = layouts.lock(&eco()).unwrap();
            taken.send(dropped.load(Ordering::SeqCst)).unwrap();
            drop(held);
        })
    };
    assert!(
        waited.recv_timeout(Duration::from_millis(300)).is_err(),
        "a second lock was taken while the first was held"
    );
    let other = layouts.lock(&Ecosystem::new("other")).unwrap();
    dropped.store(true, Ordering::SeqCst);
    drop(first);
    assert_eq!(
        waited.recv_timeout(Duration::from_secs(10)),
        Ok(true),
        "the second lock was not taken once the first was dropped"
    );
    second.join().unwrap();
    drop(other);
}

impl Checkout {
    /// What a miss in this checkout asks for `pin`, at `when`, on a host
    /// trusting `trusted`.
    fn miss_ask(&self, pin: Pinned, when: u64, trusted: Vec<NamedSigner>) -> MissAsk {
        MissAsk {
            branch: Branch::new("main"),
            revision: Revision::new(LANDED),
            ecosystem: eco(),
            tree: self.tree.clone(),
            pin,
            trusted,
            when,
        }
    }

    /// The layout rendered holding `pkg 1.2.0` under the consumer's own
    /// policy requiring a promotion, its record's bytes, and how many
    /// store operations had been asked.
    fn holding_one(&self) -> (Vec<u8>, usize) {
        self.publish("pkg", "1.2.0", true);
        self.landed(vec![promotion()], None);
        render(
            &self.fakes.seams(),
            &self.layouts,
            &self.ask(&[pin("pkg", "1.2.0")], vec![promotion()], 1),
        )
        .unwrap();
        let record = fs::read(self.layouts.path(&eco())).unwrap();
        (record, self.fakes.store.calls().len())
    }

    /// The layout and its record as `holding_one` left them.
    fn unchanged(&self, record: &[u8]) {
        assert_eq!(
            fs::read(self.layouts.path(&eco())).unwrap(),
            record,
            "the record was written"
        );
        assert_eq!(
            self.renders(),
            [vec!["pkg 1.2.0".to_string()]],
            "the layout was rendered"
        );
    }
}

#[test]
fn a_miss_the_policy_admits_is_rendered_beside_what_the_layout_holds_reading_it_alone() {
    let checkout = Checkout::new();
    let (_, since) = checkout.holding_one();
    let held = miss(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.miss_ask(pin("pkg", "1.1.0"), 2, vec![]),
    )
    .unwrap();
    assert_eq!(
        held,
        HeldPin {
            index: checkout.pkg.index.clone(),
            artifact: checkout.pkg.artifact.digest.clone(),
            expired: vec![],
        }
    );
    assert_eq!(
        checkout.renders(),
        [
            vec!["pkg 1.2.0".to_string()],
            vec!["pkg 1.2.0".to_string(), "pkg 1.1.0".to_string()]
        ]
    );
    let record = checkout.layouts.read(&eco()).unwrap();
    let versions: Vec<&str> = record.held.iter().map(|h| h.version.as_str()).collect();
    assert_eq!(versions, ["1.2.0", "1.1.0"]);
    assert_eq!(
        record.held[1].policy,
        own().unwrap(),
        "judged under another"
    );
    assert_eq!(record.rendered_at, 2);

    let asked = checkout.fakes.store.calls().split_off(since);
    assert!(!asked.is_empty(), "the store was asked nothing");
    let mut ours = vec![
        "artifact/eco/pkg@1.1.0".to_string(),
        checkout.pkg.index.to_string(),
    ];
    ours.extend(checkout.pkg.artifacts.iter().map(|a| a.digest.to_string()));
    for call in asked {
        let given = call.given.to_string();
        assert!(
            ours.iter().any(|o| given.contains(o)),
            "the store was asked about another version: {:?} {given}",
            call.op
        );
    }
}

#[test]
fn a_version_the_record_holds_is_answered_held_and_nothing_is_read() {
    let checkout = Checkout::new();
    let (record, since) = checkout.holding_one();
    let landing = checkout.fakes.landing.calls().len();
    let held = miss(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.miss_ask(pin("pkg", "1.2.0"), 2, vec![]),
    )
    .unwrap();
    assert_eq!(
        held.index,
        checkout.layouts.read(&eco()).unwrap().held[0].index
    );
    assert_eq!(
        checkout.fakes.store.calls().len(),
        since,
        "the store was asked"
    );
    assert_eq!(
        checkout.fakes.landing.calls().len(),
        landing,
        "the landing was asked"
    );
    checkout.unchanged(&record);
}

#[test]
fn a_miss_the_policy_refuses_names_the_claim_and_changes_nothing() {
    let checkout = Checkout::new();
    let (record, _) = checkout.holding_one();
    checkout.publish("pkg", "1.3.0", false);
    match miss(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.miss_ask(pin("pkg", "1.3.0"), 2, vec![]),
    ) {
        Err(SeamError::Refused(r)) => match r.why {
            Why::VersionWanting {
                version, wanting, ..
            } => {
                assert_eq!(version, meta(ECO, "pkg", "1.3.0"));
                assert_eq!(wanting, promotion());
            }
            why => panic!("refused for {why:?}"),
        },
        other => panic!("a version wanting a promotion answered {other:?}"),
    }
    checkout.unchanged(&record);
}

#[test]
fn a_miss_the_store_does_not_name_is_absent_naming_it_and_changes_nothing() {
    let checkout = Checkout::new();
    let (record, _) = checkout.holding_one();
    match miss(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.miss_ask(pin("pkg", "9.9.9"), 2, vec![]),
    ) {
        Err(SeamError::Absent(a)) => assert_eq!(a.what, "name artifact/eco/pkg@9.9.9"),
        other => panic!("a version the store does not name answered {other:?}"),
    }
    checkout.unchanged(&record);
}

#[test]
fn a_miss_while_the_store_is_unreachable_is_unreadable_in_its_words() {
    let checkout = Checkout::new();
    let (record, _) = checkout.holding_one();
    checkout.fakes.store.fault(
        StoreOp::Resolve,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    match miss(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.miss_ask(pin("pkg", "1.1.0"), 2, vec![]),
    ) {
        Err(SeamError::Unreadable(u)) => assert_eq!(u.said.as_deref(), Some("connection refused")),
        other => panic!("an unreachable store answered {other:?}"),
    }
    checkout.unchanged(&record);
}

#[test]
fn a_miss_is_judged_under_the_publishers_policy_through_a_trusted_signer() {
    let checkout = Checkout::new();
    let revision = Revision::new(LANDED);
    checkout.fakes.landing.land(&Branch::new("main"), &revision);
    checkout.fakes.policy.require_at(
        &revision,
        Audience::Layout,
        Required::Layout {
            claims: vec![promotion()],
            given: true,
            signers: vec![],
        },
    );
    let located = checkout.publish("pkg", "1.3.0", true);
    let policy = publishers(&located.index, &[promotion(), provenance()], CI);
    checkout
        .fakes
        .store
        .attach(&located.index, &policy)
        .unwrap();
    let trusted = trusts(&[CI, HOST]);
    let ask = checkout.miss_ask(pin("pkg", "1.3.0"), 1, trusted.clone());

    match miss(&checkout.fakes.seams(), &checkout.layouts, &ask) {
        Err(SeamError::Refused(r)) => match r.why {
            Why::VersionWanting { wanting, .. } => {
                assert_eq!(wanting, as_trusted(provenance(), &[HOST]));
            }
            why => panic!("refused for {why:?}"),
        },
        other => panic!("a version wanting the publisher's provenance answered {other:?}"),
    }
    assert!(
        !checkout.layouts.path(&eco()).exists(),
        "a record was written"
    );

    let made = signed(
        &located.artifact.digest,
        ClaimKind::Provenance,
        json!(null),
        HOST,
    );
    checkout
        .fakes
        .store
        .attach(&located.artifact.digest, &made)
        .unwrap();
    miss(&checkout.fakes.seams(), &checkout.layouts, &ask).unwrap();
    let record = checkout.layouts.read(&eco()).unwrap();
    assert_eq!(record.held.len(), 1);
    assert_eq!(
        record.held[0].policy,
        PolicyOf::Publisher {
            revision: Revision::new("p1b11s4")
        }
    );
    assert_eq!(record.policy, Under::Publisher);
    assert_eq!(checkout.renders(), [vec!["pkg 1.3.0".to_string()]]);
}

#[test]
fn two_misses_at_once_on_two_threads_leave_both_held() {
    let dir = TempDir::new().unwrap();
    let tree = dir.path().join("checkout");
    fs::create_dir_all(&tree).unwrap();
    let layouts = Layouts::open(dir.path().join("git/timber/layouts"));
    let together = Arc::new(Barrier::new(2));
    let threads: Vec<_> = ["1.2.0", "1.3.0"]
        .into_iter()
        .map(|version| {
            let (tree, layouts, together) = (tree.clone(), layouts.clone(), Arc::clone(&together));
            thread::spawn(move || {
                // Each thread's fakes hold the same versions at the same
                // digests; the layout and its record are the one on disk.
                let fakes = Fakes::new();
                let revision = Revision::new(LANDED);
                fakes.landing.land(&Branch::new("main"), &revision);
                fakes.policy.require_at(
                    &revision,
                    Audience::Layout,
                    Required::Layout {
                        claims: vec![promotion()],
                        given: false,
                        signers: vec![],
                    },
                );
                for v in ["1.2.0", "1.3.0"] {
                    let located = published(&fakes.store, "pkg", v);
                    counted(&fakes.store, &located, CI);
                }
                let mut fakes = fakes;
                fakes.projection(&eco());
                let ask = MissAsk {
                    branch: Branch::new("main"),
                    revision,
                    ecosystem: eco(),
                    tree,
                    pin: pin("pkg", version),
                    trusted: vec![],
                    when: 1,
                };
                together.wait();
                miss(&fakes.seams(), &layouts, &ask).map(|_| ())
            })
        })
        .collect();
    for thread in threads {
        assert_eq!(thread.join().unwrap(), Ok(()));
    }
    let mut held: Vec<String> = layouts
        .read(&eco())
        .unwrap()
        .held
        .into_iter()
        .map(|h| h.version.to_string())
        .collect();
    held.sort();
    assert_eq!(held, ["1.2.0", "1.3.0"]);
}

impl Checkout {
    /// The layout rendered holding `@family/widget 1.4.0`, and
    /// `@family/widget 1.3.0` published requiring `@family/base` at
    /// `^2.0.0`, each moved by main's CI job.
    fn widget_requiring_base(&self) {
        self.publish("@family/widget", "1.4.0", true);
        let missed = self.publish("@family/widget", "1.3.0", true);
        self.projection
            .manifest(&missed.artifact.digest, &[range("@family/base", "^2.0.0")]);
        self.landed(vec![promotion()], None);
        render(
            &self.fakes.seams(),
            &self.layouts,
            &self.ask(&[pin("@family/widget", "1.4.0")], vec![promotion()], 1),
        )
        .unwrap();
    }

    /// What the layout's record holds and refuses, each by name and
    /// version, held in the order held.
    fn recorded(&self) -> (Vec<String>, Vec<String>) {
        let record = self.layouts.read(&eco()).unwrap();
        let held = record
            .held
            .iter()
            .map(|h| format!("{} {}", h.name, h.version))
            .collect();
        let refused = record
            .refused
            .iter()
            .map(|r| format!("{} {}", r.name, r.version))
            .collect();
        (held, refused)
    }
}

#[test]
fn a_miss_that_requires_a_name_the_layout_lacks_holds_the_newest_admitted_within_it() {
    let checkout = Checkout::new();
    checkout.widget_requiring_base();
    checkout.publish("@family/base", "2.0.0", true);
    checkout.publish("@family/base", "2.2.0", true);
    let (since, asked) = (
        checkout.fakes.store.calls().len(),
        checkout.store_asked().len(),
    );
    miss(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.miss_ask(pin("@family/widget", "1.3.0"), 2, vec![]),
    )
    .unwrap();

    let widgets_and_base = vec![
        "@family/widget 1.4.0".to_string(),
        "@family/widget 1.3.0".to_string(),
        "@family/base 2.2.0".to_string(),
    ];
    assert_eq!(
        checkout.renders().last(),
        Some(&widgets_and_base),
        "the layout holds another"
    );
    assert_eq!(checkout.recorded(), (widgets_and_base, vec![]));
    assert_eq!(
        checkout.store_asked()[asked..],
        [
            "artifact/eco/@family/widget@1.3.0",
            "versions of \"@family/base\"",
            "artifact/eco/@family/base@2.2.0",
        ],
        "the store was asked about another"
    );
    for call in &checkout.fakes.store.calls()[since..] {
        let given = call.given.to_string();
        assert!(
            !given.contains("widget@1.4.0") && !given.contains("base@2.0.0"),
            "the store was asked about a version the miss needs not: {:?} {given}",
            call.op
        );
    }
}

#[test]
fn a_miss_requiring_a_name_none_of_whose_versions_is_admitted_is_held_as_a_sync_holds_it() {
    let checkout = Checkout::new();
    checkout.widget_requiring_base();
    checkout.publish("@family/base", "2.0.0", false);
    let held = miss(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.miss_ask(pin("@family/widget", "1.3.0"), 2, vec![]),
    )
    .unwrap();

    let record = checkout.layouts.read(&eco()).unwrap();
    assert_eq!(held.artifact, record.held[1].artifact);
    let widgets = vec![
        "@family/widget 1.4.0".to_string(),
        "@family/widget 1.3.0".to_string(),
    ];
    assert_eq!(checkout.renders().last(), Some(&widgets));
    assert_eq!(
        checkout.recorded(),
        (widgets, vec!["@family/base 2.0.0".to_string()]),
        "the record does not keep the refused version as a sync keeps it"
    );
    assert_eq!(record.refused[0].wanting, promotion());

    // A sync of the same pin and range answers the range as held at none,
    // the version it refused named so.
    let synced = checkout
        .render(&[Pin::Version(pin("@family/widget", "1.3.0"))])
        .unwrap();
    assert_eq!(
        synced.ranges,
        [timber_core::RangeAnswer {
            range: range("@family/base", "^2.0.0"),
            by: Some(pin("@family/widget", "1.3.0")),
            answer: Ok(None),
        }]
    );
    assert_eq!(
        checkout.recorded().1,
        ["@family/base 2.0.0"],
        "the sync keeps another"
    );
}

#[test]
fn a_layout_whose_projection_serves_none_names_no_address() {
    let checkout = Checkout::new();
    checkout.projection.serves_none();
    checkout.landed(vec![promotion()], Some(&[pin("pkg", "1.1.0")]));
    let synced = sync_checkout(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.checkout_ask(1, vec![]),
    )
    .unwrap();
    assert!(matches!(
        synced.layouts.as_slice(),
        [(_, Ok(Refresh::Refreshed(_)))]
    ));
    assert_eq!(synced.served(&eco()), None);
    let value = serde_json::to_value(&synced).unwrap();
    assert_eq!(value["layouts"][0]["served"], json!(null));
    assert_eq!(checkout.projection.misses(), [], "the probe asked the core");
}

#[test]
fn a_served_layout_names_its_address_asking_its_projection_once() {
    let checkout = Checkout::new();
    checkout.landed(vec![promotion()], Some(&[pin("pkg", "1.1.0")]));
    let synced = sync_checkout(
        &checkout.fakes.seams(),
        &checkout.layouts,
        &checkout.checkout_ask(1, vec![]),
    )
    .unwrap();
    assert_eq!(
        synced.served(&eco()),
        Some(&Ok(
            "http://127.0.0.1:7420/agentplot/consumer/eco/".to_string()
        ))
    );
    let requests = checkout.projection.requests();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(requests[0].path, "");
    assert_eq!(
        requests[0].base,
        "http://127.0.0.1:7420/agentplot/consumer/eco"
    );
    assert_eq!(checkout.projection.misses(), [], "the probe asked the core");
    let value = serde_json::to_value(&synced).unwrap();
    assert_eq!(
        value["layouts"][0]["served"],
        json!({ "answer": "ok", "value": "http://127.0.0.1:7420/agentplot/consumer/eco/" })
    );
}

#[test]
fn a_served_layout_of_a_repository_its_remote_names_none_for_answers_why() {
    let checkout = Checkout::new();
    checkout.landed(vec![promotion()], Some(&[pin("pkg", "1.1.0")]));
    let unnamed = SeamError::unreadable(
        &timber_seams::Source::history("origin"),
        "an owner and a name in the address of the remote origin, /srv/consumer.git",
        None,
    );
    let ask = CheckoutAsk {
        repository: Err(unnamed.clone()),
        ..checkout.checkout_ask(1, vec![])
    };
    let synced = sync_checkout(&checkout.fakes.seams(), &checkout.layouts, &ask).unwrap();
    assert!(matches!(
        synced.layouts.as_slice(),
        [(_, Ok(Refresh::Refreshed(_)))]
    ));
    assert_eq!(synced.served(&eco()), Some(&Err(unnamed)));
}
