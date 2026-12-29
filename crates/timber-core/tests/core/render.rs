//! Consumer layouts rendered under a policy, over the fakes. The layouts'
//! main paths and the stack of policies a version is judged under are
//! the conformance suite's layouts scenarios; these tests hold the two
//! rules of who a claim counts through as property tests, and what the
//! scenarios leave: a name the store points at no artifact of it, two
//! publishers' policies that differ, the record's form and place, a
//! layout left as it was where its render or its policy fails, a sync
//! refused at a revision not landed, a closure that holds no second
//! version or writes nothing it cannot read, and two misses at once; and
//! a promotion counted only as each apply counts its move, a `ci` move
//! made in a run on the governed branch with the version's build record
//! and a `person` move signed by a member, each one that counts for
//! nothing named beside the refusal, one whose claim names another
//! revision than its version's among them.

use crate::common;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Barrier};
use std::thread;

use crate::world::MEMBER;
use proptest::prelude::*;
use serde_json::json;
use tempfile::TempDir;
use timber_core::{
    artifact_name, judge, layout_policy_body, locate, miss, place, policy_for, readers, refresh,
    render, sync_checkout, Carried, CheckoutAsk, Layouts, Located, MissAsk, Own, PolicyOf,
    Provenance, PublicPolicy, Publisher, Refresh, RenderAsk, RepositoryName, Under, CACHE,
};
use timber_fakes::form::{ran, signed_by, signed_in};
use timber_fakes::{
    FakeProjection, FakeSigner, Fakes, Fault, Form, PolicyOp, ProjectionOp, StoreOp, Times,
};
use timber_seams::keys::Standing;
use timber_seams::{
    Artifact, ArtifactMeta, AskedOf, Asker, Audience, Branch, BuildId, Cause, Check, Claim,
    ClaimKind, ComponentName, Digest, DriveStore as _, Ecosystem, EcosystemName, Envelope,
    IndexMeta, Manifest, Moved, NamedResult, NamedSigner, Outcome, OutputName, Pin, Pinned,
    Promotion, Ran, Range, Required, RequiredClaim, Requirement, Revision, Satisfied, Seam,
    SeamError, Signer, SignerId, Store, Verdict, Version, Why,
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
        revision: None,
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

const CI: &str = "ci";
const HOST: &str = "host";

fn named(id: &str, kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: checks.iter().map(|c| Check::new(*c)).collect(),
        root: None,
        installations: None,
        machines: None,
    }
}

/// A promotion by main's CI job's signer.
fn promotion() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![named(CI, &[ClaimKind::Promotion], &[])],
        asked_of: AskedOf::Every,
    }
}

/// Provenance by the build host's signer.
fn provenance() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![named(HOST, &[ClaimKind::Provenance], &[])],
        asked_of: AskedOf::Every,
    }
}

/// A claim of `kind` about `subject` with `body`, signed as `signer`.
fn signed(subject: &Digest, kind: ClaimKind, body: serde_json::Value, signer: &str) -> Envelope {
    signed_of(subject, kind, None, body, signer)
}

/// [`signed`], naming `build`. A provenance that names none is of the notes.
fn signed_of(
    subject: &Digest,
    kind: ClaimKind,
    build: Option<BuildId>,
    body: serde_json::Value,
    signer: &str,
) -> Envelope {
    signed_on(&FakeSigner::new(), (subject, kind), build, body, signer)
}

/// [`signed_of`] by `theirs`, which names what its test says.
fn signed_on(
    theirs: &FakeSigner,
    (subject, kind): (&Digest, ClaimKind),
    build: Option<BuildId>,
    body: serde_json::Value,
    signer: &str,
) -> Envelope {
    let id = SignerId::new(signer);
    theirs.hold(&id);
    let claim = Claim {
        subject: subject.clone(),
        kind,
        revision: Revision::new("p1b11s4"),
        build,
        body,
    };
    theirs.sign(&claim, &id).unwrap()
}

/// A promotion about `index`, of `asker`'s kind, none where it names
/// none, signed as `signer`: the policy's move names the publish of
/// `index` as its cause. A layout reads its index, its kind, its component and
/// its claim's revision alone.
fn promoted_as(
    theirs: &FakeSigner,
    (index, component): (&Digest, ComponentName),
    asker: Option<Asker>,
    signer: &str,
) -> Envelope {
    let promotion = Promotion {
        channel: timber_seams::ChannelName::new("beta"),
        component,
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
        executor: None,
        policy: Satisfied {
            revision: Revision::new("p1b11s4"),
            claims: vec![],
        },
        at: 1_793_000_000,
    };
    signed_on(
        theirs,
        (index, ClaimKind::Promotion),
        None,
        serde_json::to_value(&promotion).unwrap(),
        signer,
    )
}

/// The component that the index `located` names is of.
fn component_of(store: &dyn Store, located: &Located) -> ComponentName {
    match store.read(&located.index) {
        Ok(timber_seams::Held::Manifest(Manifest::Index(meta))) => meta.component().clone(),
        other => panic!("{} answered {other:?}", located.index),
    }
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
    let theirs = FakeSigner::new();
    counted_by((&theirs, &theirs), store, located, signer)
}

/// [`counted`], the move signed on `mover` and each build record on
/// `builder`, each naming what its test says.
fn counted_by(
    (mover, builder): (&FakeSigner, &FakeSigner),
    store: &dyn Store,
    located: &Located,
    signer: &str,
) -> Envelope {
    let ran = on_main();
    let of = (&located.index, component_of(store, located));
    let moves = promoted_as(mover, of, Some(Asker::Ci), signer);
    let moves = FakeSigner::forge_run(&moves, Some(&ran));
    store.attach(&located.index, &moves).unwrap();
    for artifact in &located.artifacts {
        let of = (&artifact.digest, ClaimKind::Provenance);
        let built = signed_on(builder, of, None, json!(null), signer);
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
            installations: None,
            machines: None,
        })
        .collect()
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

/// The claim kinds a consumer's file may name a signer for, each with the
/// check a verdict is read for.
fn claim_of(kind: usize, check: bool) -> (ClaimKind, Option<Check>) {
    let check = Check::new(if check { "test" } else { "lint" });
    match kind {
        0 => (ClaimKind::Promotion, None),
        1 => (ClaimKind::Provenance, None),
        2 => (ClaimKind::LayoutPolicy, None),
        _ => (ClaimKind::Verdict, Some(check)),
    }
}

/// A signer the consumer's file names, by its id among a few, and by the
/// bits of `kinds` and `checks`, which kinds and checks it may make.
fn file_signer(id: usize, kinds: u8, checks: u8) -> NamedSigner {
    let all = [
        ClaimKind::Promotion,
        ClaimKind::Provenance,
        ClaimKind::LayoutPolicy,
        ClaimKind::Verdict,
    ];
    NamedSigner {
        id: SignerId::new(format!("file-{id}")),
        verified_by: format!("the consumer's key for file-{id}"),
        kinds: (0..4)
            .filter(|bit| kinds & (1 << bit) != 0)
            .map(|bit| all[bit])
            .collect(),
        checks: [("test", 1), ("lint", 2)]
            .into_iter()
            .filter(|(_, bit)| checks & bit != 0)
            .map(|(check, _)| Check::new(check))
            .collect(),
        root: None,
        installations: None,
        machines: None,
    }
}

proptest! {
    /// A consumer reads a claim through the signers its file names that
    /// may make it, and where its file names none, through the signers
    /// the host trusts, each allowed that claim alone: the host's trust
    /// never widens a file, and no reader may make another claim
    /// (a-claim-counts-only-through-a-signer-the-policy-names,
    /// the-host-binds-its-seams-in-one-file). For every file, or none,
    /// every host's trust and every claim.
    #[test]
    fn a_claim_is_read_through_the_files_signers_that_may_make_it_else_the_hosts_trust(
        file in prop::option::of(prop::collection::vec((0..4usize, 0..16u8, 0..4u8), 0..4)),
        trusted in prop::collection::vec(0..4usize, 0..3),
        kind in 0..4usize,
        check in any::<bool>(),
    ) {
        let own = file.map(|signers| {
            naming(
                vec![],
                true,
                signers.into_iter().map(|(id, kinds, checks)| file_signer(id, kinds, checks)).collect(),
            )
        });
        let trusted = trusts(&trusted.iter().map(|t| ["ci", "host", "laptop", "box"][*t]).collect::<Vec<_>>());
        let (kind, check) = claim_of(kind, check);
        let read = readers(own.as_ref(), &trusted, kind, check.as_ref());

        let may = |s: &NamedSigner| {
            s.kinds.contains(&kind) && check.as_ref().is_none_or(|c| s.checks.contains(c))
        };
        let files: Vec<NamedSigner> = own
            .iter()
            .flat_map(|own| own.signers.iter().filter(|s| may(s)).cloned())
            .collect();
        if files.is_empty() {
            let alone: Vec<NamedSigner> = trusted
                .iter()
                .map(|t| NamedSigner {
                    kinds: vec![kind],
                    checks: check.iter().cloned().collect(),
                    ..t.clone()
                })
                .collect();
            prop_assert_eq!(&read, &alone);
        } else {
            prop_assert_eq!(&read, &files);
        }
        prop_assert!(read.iter().all(may), "a reader may not make {:?}: {:?}", kind, read);
    }
}

/// The index of a version of `pkg` that holds no artifact, put in `fakes`'
/// store.
fn bare_index(fakes: &Fakes) -> Digest {
    index(&fakes.store, "pkg", "1.1.0", vec![])
}

/// The claims a layout requires of [`bare_index`], `index`, which carries
/// `policies`.
fn layout_asks(index: &Digest, policies: &[Envelope]) -> Vec<RequiredClaim> {
    let fakes = Fakes::new();
    assert_eq!(bare_index(&fakes), *index);
    let (policy, claims) = policy_for(
        &fakes.seams(),
        None,
        &trusts(&[CI, HOST]),
        index,
        policies,
        &Publisher::of(&fakes.seams(), index),
    )
    .unwrap()
    .unwrap_or_else(|not| panic!("the layout policies answered {not:?}"));
    assert!(
        matches!(policy, PolicyOf::Publisher { .. }),
        "judged under {policy:?}"
    );
    claims
}

/// One layout policy signed in both forms, and one signed again with a
/// member that timber does not know, at its top or in a claim, are each one
/// policy.
#[test]
fn claim_form_reads_one_layout_policy_signed_twice_as_one() {
    let index = bare_index(&Fakes::new());
    let policy = || publishers(&index, &[promotion()], HOST);
    let (before, stays) = (policy(), signed_in(Form::Stays, policy));
    assert_ne!(before, stays);
    let mut body = layout_policy_body(&[promotion()]);
    body["added_later"] = json!({ "says": "more" });
    body["claims"][0]["added_later"] = json!(true);
    let later = signed(&index, ClaimKind::LayoutPolicy, body, CI);

    let alone = layout_asks(&index, std::slice::from_ref(&before));
    for policies in [
        vec![stays.clone()],
        vec![later.clone()],
        vec![before.clone(), stays.clone()],
        vec![later.clone(), before.clone()],
        vec![before, stays, later],
    ] {
        assert_eq!(layout_asks(&index, &policies), alone);
    }
}

#[test]
fn two_publishers_policies_of_different_content_are_unreadable_naming_both() {
    let fakes = Fakes::new();
    let index = bare_index(&fakes);
    let first = publishers(&index, &[promotion()], HOST);
    let second = publishers(&index, &[provenance()], CI);
    match policy_for(
        &fakes.seams(),
        None,
        &trusts(&[CI, HOST]),
        &index,
        &[first.clone(), second.clone()],
        &Publisher::of(&fakes.seams(), &index),
    ) {
        Ok(Err(SeamError::Unreadable(u))) => {
            assert!(u.what.contains(&first.digest().to_string()), "{}", u.what);
            assert!(u.what.contains(&second.digest().to_string()), "{}", u.what);
            assert!(u.what.contains(&index.to_string()), "{}", u.what);
        }
        other => panic!("two policies answered {other:?}"),
    }
}

const LANDING: &str = "landing";

/// The landing's verdict of `check` passing, by the landing's signer.
fn verdict(check: &str) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new(check)),
        installation: None,
        suite: None,
        soak_time: None,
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
            let run = ran("p1b11s4", build.as_str(), &[(check, Outcome::Pass)]);
            let envelope = signed_by(LANDING, run);
            Carried::from_landing(
                &Verdict {
                    check: Check::new(*check),
                    build: build.clone(),
                    outcome: Outcome::Pass,
                    signer: SignerId::new(LANDING),
                    envelope,
                    found: format!("the landing's record of {check}"),
                    files: Vec::new(),
                    replays: Vec::new(),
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
        made_by: None,
        executor: None,
        carried,
    };
    let claim = body.claim(
        located.artifact.digest.clone(),
        Revision::new("p1b11s4"),
        build,
    );
    signed_by(HOST, claim.payload())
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
            (&governed(), None),
            (&required, &provenance().signers),
            &located,
            std::slice::from_ref(&moves),
            &on_artifact,
            &Publisher::of(&fakes.seams(), &located.index),
        ),
        Ok(Ok(vec![]))
    );
    // A verdict counts only carried with the check the policy names.
    let mut other_check = own_claims(&fakes, &located);
    other_check.push(provenance_of(&located, &["lint"]));
    let answer = judge(
        &fakes.seams(),
        (&governed(), None),
        (&required, &provenance().signers),
        &located,
        &[moves],
        &other_check,
        &Publisher::of(&fakes.seams(), &located.index),
    );
    assert_eq!(wanting(answer.unwrap()).0, verdict("test"));
}

/// The signers a property draws from; a claim by the fourth is a
/// stranger's, whom no policy names.
const SIGNERS: [&str; 4] = ["a", "b", "c", "stranger"];

/// The kinds a signer may make, by the bits of `mask`: provenance, then a
/// promotion.
fn kinds(mask: u8) -> Vec<ClaimKind> {
    [ClaimKind::Provenance, ClaimKind::Promotion]
        .into_iter()
        .enumerate()
        .filter(|(bit, _)| mask & (1 << bit) != 0)
        .map(|(_, kind)| kind)
        .collect()
}

proptest! {
    /// A claim counts only through a signer the policy names, and only for
    /// a kind that signer may make; an expired signer's claim still
    /// counts, and the answer names its signer
    /// (a-claim-counts-only-through-a-signer-the-policy-names,
    /// a-lapsed-signers-signature-is-made-and-expired). For every
    /// provenance a layout requires, by signers each allowed some kinds,
    /// and every list of provenance claims on the artifact by those
    /// signers, others and a stranger, some expired, the version is held
    /// through the first claim by a named signer that may make it, and
    /// refused naming the claim and the signers checked where there is
    /// none.
    #[test]
    fn a_claim_counts_only_through_a_named_signer_that_may_make_it(
        named in prop::collection::btree_map(0..3usize, 0..4u8, 0..=3),
        claims in prop::collection::vec(0..4usize, 0..5),
        expired in prop::collection::btree_set(0..3usize, 0..=3),
    ) {
        let fakes = Fakes::new();
        let located = published(&fakes.store, "pkg", "1.1.0");
        for signer in &expired {
            fakes.signer.expire(&SignerId::new(SIGNERS[*signer]));
        }
        let required = RequiredClaim { suite: None, soak_time: None,
            kind: ClaimKind::Provenance,
            check: None,
            installation: None,
            signers: named
                .iter()
                .map(|(signer, mask)| NamedSigner {
                    id: SignerId::new(SIGNERS[*signer]),
                    verified_by: format!("{}'s key", SIGNERS[*signer]),
                    kinds: kinds(*mask),
                    checks: vec![],
                    root: None, installations: None, machines: None,
                })
                .collect(),
            asked_of: AskedOf::Every,
        };
        let on_artifact: Vec<Envelope> = claims
            .iter()
            .map(|signer| {
                signed(&located.artifact.digest, ClaimKind::Provenance, json!({}), SIGNERS[*signer])
            })
            .collect();
        let answer = judge(
            &fakes.seams(),
            (&governed(), None),
            (std::slice::from_ref(&required), &provenance().signers),
            &located,
            &[],
            &on_artifact,
&Publisher::of(&fakes.seams(), &located.index),
)
        .unwrap();

        let may = |signer: &usize| named.get(signer).is_some_and(|mask| mask & 1 != 0);
        match claims.iter().find(|signer| may(signer)) {
            Some(signer) => {
                let reported = match expired.contains(signer) {
                    true => vec![SignerId::new(SIGNERS[*signer])],
                    false => vec![],
                };
                prop_assert_eq!(answer, Ok(reported));
            }
            None => {
                let checked: Vec<SignerId> = required.signers.iter().map(|s| s.id.clone()).collect();
                prop_assert_eq!(wanting(answer), (required, checked));
            }
        }
    }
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
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![],
        asked_of: AskedOf::Every,
    };
    let own = naming(vec![nobody], true, signers);
    let (policy, claims) = policy_for(
        &fakes.seams(),
        Some(&own),
        &[],
        &located.index,
        &[],
        &Publisher::of(&fakes.seams(), &located.index),
    )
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
    let of = (&located.index, component_of(&fakes.store, located));
    let moves = promoted_as(&FakeSigner::new(), of, Some(asker), signer);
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
        (&Branch::new(branch), Some(&released())),
        (required, &provenance().signers),
        located,
        &on_index,
        &on_artifact,
        &Publisher::of(&fakes.seams(), &located.index),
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

/// The revision of each version published here.
fn released() -> Revision {
    Revision::new("p1b11s4")
}

/// How often the landing was asked.
fn landings_asked(fakes: &Fakes) -> usize {
    fakes.landing.calls().len()
}

/// `located`'s version built and moved by `laptop`, which every profile bound
/// is told lists by a key, so what it signs is made in no run. Whether its
/// revision landed in the layout's repository is the caller's to say.
fn moved_by_laptop(fakes: &Fakes, located: &Located) {
    fakes.signer.by_key(&SignerId::new("laptop"));
    moved_in(fakes, located, Asker::Ci, "laptop", None);
    for artifact in &located.artifacts {
        built_in(fakes, artifact, "laptop", None);
    }
}

#[test]
fn a_listed_keys_ci_promotion_admits_its_version() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_by_laptop(&fakes, &located);
    fakes.landing.land(&governed(), &released());
    let required = files_given(&fakes, &located, vec![laptop_key()]);
    assert_eq!(judged_for(&fakes, "main", &required, &located), Ok(vec![]));
}

/// A pinned domain holds the laptop's key: revoked with no head before, or a
/// person's, it admits no version, and the words say why.
#[test]
fn a_listed_key_that_does_not_stand_admits_no_version() {
    use timber_seams::keys::PrincipalKind;
    for (kind, revoked, said) in [
        (PrincipalKind::Machine, false, None),
        (PrincipalKind::Machine, true, Some("28")),
        (PrincipalKind::Member, false, Some("a person's key")),
    ] {
        let fakes = Fakes::new();
        let located = published(&fakes.store, "pkg", "1.1.0");
        moved_by_laptop(&fakes, &located);
        fakes.landing.land(&governed(), &released());
        let held = timber_seams::Member {
            key: timber_seams::domain::KeyLine::new("the key of laptop"),
            ..timber_fakes::person(Digest::of(b"the laptop").as_str())
        };
        let domain = Digest::of(b"acme's first entry");
        fakes.policy.pins("acme", domain.clone());
        fakes.keys.holds_as(&domain, &held, kind, 12);
        if revoked {
            fakes.keys.revokes(&domain, &held.key, 28);
        }
        let required = files_given(&fakes, &located, vec![laptop_key()]);
        let answer = judged_for(&fakes, "main", &required, &located);
        match said {
            None => assert_eq!(answer, Ok(vec![])),
            Some(said) => {
                let words = uncounted(answer, &["laptop"]);
                assert!(words.contains(said), "{words}");
            }
        }
    }
}

/// A layout in another repository holds no landing of the version's revision,
/// and one that runs for another branch holds none there.
#[test]
fn a_keys_ci_promotion_is_refused_where_the_landing_is_not_read() {
    for landed in [None, Some("dev")] {
        let fakes = Fakes::new();
        let located = published(&fakes.store, "pkg", "1.1.0");
        moved_by_laptop(&fakes, &located);
        if let Some(branch) = landed {
            fakes.landing.land(&Branch::new(branch), &released());
        }
        let required = files_given(&fakes, &located, vec![laptop_key()]);
        let words = uncounted(judged_for(&fakes, "main", &required, &located), &["laptop"]);
        let unread = Why::LandingUnread {
            signer: SignerId::new("laptop"),
            branch: governed(),
        };
        assert!(words.starts_with(&unread.to_string()), "{words}");
        assert!(words.contains("p1b11s4"), "{words}");
    }
}

/// A workflow moved what a key built: the landing is asked for the build
/// record, and the words name the artifact where it is not there.
#[test]
fn a_keys_build_that_a_workflow_moved_wants_the_landing() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    fakes.signer.by_key(&SignerId::new("laptop"));
    moved_in(&fakes, &located, Asker::Ci, "main", Some(&on_main()));
    for artifact in &located.artifacts {
        built_in(&fakes, artifact, "laptop", None);
    }
    let required = files_given(&fakes, &located, vec![main_workflow(), laptop_key()]);
    let answer = judged_for(&fakes, "main", &required, &located);
    let words = uncounted(answer, &["main", "laptop"]);
    assert!(
        words.contains(located.artifacts[0].digest.as_str())
            && words.contains("the landing on main cannot be read here"),
        "{words}"
    );
    fakes.landing.land(&governed(), &released());
    assert_eq!(judged_for(&fakes, "main", &required, &located), Ok(vec![]));
}

#[test]
fn a_landing_that_cannot_be_read_is_no_refusal() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_by_laptop(&fakes, &located);
    fakes.landing.unreachable("the remote hung up");
    let required = files_given(&fakes, &located, vec![laptop_key()]);
    let answer = judge(
        &fakes.seams(),
        (&governed(), None),
        (&required, &provenance().signers),
        &located,
        &fakes.store.claims_of(&located.index).unwrap(),
        &own_claims(&fakes, &located),
        &Publisher::of(&fakes.seams(), &located.index),
    );
    match answer {
        Err(SeamError::Unreadable(not)) => {
            let said = not.said.unwrap_or_default();
            assert!(said.contains("the remote hung up"), "{said}");
        }
        other => panic!("judged {other:?}"),
    }
}

/// A workflow's signature proves the branch of its run, so a layout of its
/// moves asks no landing, which can be a fetch for each version.
#[test]
fn a_workflows_ci_promotion_asks_no_landing() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    counted(&fakes.store, &located, "main");
    let required = files_given(&fakes, &located, vec![main_workflow()]);
    assert_eq!(judged_for(&fakes, "main", &required, &located), Ok(vec![]));
    assert_eq!(landings_asked(&fakes), 0);
}

/// Where a layout reads the landing, it holds a file to the signed result that
/// the landing commit names, as an apply does.
#[test]
fn a_layout_that_reads_the_landing_holds_a_file_to_its_named_result() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    fakes.signer.by_key(&SignerId::new("laptop"));
    moved_in(&fakes, &located, Asker::Ci, "laptop", None);
    for artifact in &located.artifacts {
        let built = signed_of(
            &artifact.digest,
            ClaimKind::Provenance,
            Some(BuildId::new("b7e1")),
            json!(null),
            "laptop",
        );
        fakes.store.attach(&artifact.digest, &built).unwrap();
    }
    fakes.landing.land(&governed(), &released());
    let result = NamedResult {
        check: Check::new("site:release"),
        system: "linux-x64".into(),
        digest: Digest::of(b"the signed result"),
    };
    fakes.landing.names_result(&governed(), &released(), result);
    let required = files_given(&fakes, &located, vec![laptop_key()]);
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["laptop"]);
    assert!(
        words.contains("laptop's provenance names no signed result"),
        "{words}"
    );
}

#[test]
fn a_key_that_the_layout_does_not_name_admits_nothing() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_by_laptop(&fakes, &located);
    let required = files_given(&fakes, &located, vec![main_workflow()]);
    assert_eq!(
        uncounted(judged_for(&fakes, "main", &required, &located), &["main"]),
        "",
        "a promotion by a key that the layout does not name was named"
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
        revision: None,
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
        domain: Digest::of(b"acme's first entry"),
    }
}

/// `chuck`, listed with the root `acme` as the consumer's file lists a
/// person by their principal's id, and scripted in `fakes`' signer as the member
/// `sha256:7c2f…` under it.
fn chuck_a_member(fakes: &Fakes) -> NamedSigner {
    fakes.member(
        &SignerId::new("chuck"),
        &timber_fakes::person(MEMBER),
        &acme(),
    );
    NamedSigner {
        root: Some(acme()),
        ..promoter(
            "chuck",
            "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f@acme",
        )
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
            (&governed(), None),
            (&required, &provenance().signers),
            &located,
            &on_index,
            &on_artifact,
            &Publisher::of(&fakes.seams(), &located.index),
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

// Requirement: A move names its version's revision
// (every-claim-names-its-revision-and-its-build)

/// `pkg 1.1.0` published to `store`, its index naming `revision`, and
/// located as a pin of it is.
fn published_at(store: &dyn Store, revision: &str) -> Located {
    let ours = artifact(store, meta(ECO, "pkg", "1.1.0"));
    let index = IndexMeta::new(ComponentName::new("pkg"), Version::new("1.1.0"), vec![ours])
        .unwrap()
        .with(Some(Revision::new(revision)), None);
    let index = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
    let at = pin("pkg", "1.1.0");
    store
        .name(&artifact_name(&eco(), &at.name, &at.version), &index, None)
        .unwrap();
    locate(store, &eco(), &at).unwrap().unwrap()
}

#[test]
fn a_ci_promotion_whose_claim_names_another_revision_is_refused_naming_both() {
    let fakes = Fakes::new();
    // Built at the revision the promotion names too, so its revision alone
    // is what counts it for nothing.
    let located = published_at(&fakes.store, "7b0e3d9");
    counted(&fakes.store, &located, "main");
    let required = files_given(&fakes, &located, vec![main_workflow()]);
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["main"]);
    assert_eq!(words, another_revision("p1b11s4", "7b0e3d9"));
}

#[test]
fn a_persons_promotion_whose_claim_names_another_revision_is_refused_naming_both() {
    let fakes = Fakes::new();
    let located = published_at(&fakes.store, "7b0e3d9");
    moved_in(&fakes, &located, Asker::Person, "chuck", None);
    let chuck = chuck_a_member(&fakes);
    let required = files_given(&fakes, &located, vec![chuck]);
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["chuck"]);
    assert_eq!(words, another_revision("p1b11s4", "7b0e3d9"));
}

/// The words an apply refuses a move with whose claim names `named` for a
/// version at `revision`.
fn another_revision(named: &str, revision: &str) -> String {
    Why::MoveRevision {
        named: Revision::new(named),
        revision: Revision::new(revision),
    }
    .to_string()
}

#[test]
fn a_promotion_whose_claim_names_the_indexs_revision_holds_the_version() {
    let fakes = Fakes::new();
    let located = published_at(&fakes.store, "p1b11s4");
    counted(&fakes.store, &located, "main");
    let required = files_given(&fakes, &located, vec![main_workflow()]);
    assert_eq!(judged_for(&fakes, "main", &required, &located), Ok(vec![]));

    let fakes = Fakes::new();
    let located = published_at(&fakes.store, "p1b11s4");
    moved_in(&fakes, &located, Asker::Person, "chuck", None);
    let chuck = chuck_a_member(&fakes);
    let required = files_given(&fakes, &located, vec![chuck]);
    assert_eq!(judged_for(&fakes, "main", &required, &located), Ok(vec![]));
}

// Requirement: A layout counts a person's promotion by the host's copy of the
// ledger; A layout that needs a ledger the host lacks is unreadable

/// `pkg` 1.1.0, `chuck`'s promotion of it, and the claims a consumer's file
/// that names him requires.
fn chucks_promotion(fakes: &Fakes) -> (Located, Envelope, Vec<RequiredClaim>) {
    let located = published(&fakes.store, "pkg", "1.1.0");
    let act = moved_in(fakes, &located, Asker::Person, "chuck", None);
    let required = files_given(fakes, &located, vec![chuck_a_member(fakes)]);
    (located, act, required)
}

/// `chuck`'s key revoked since: his promotion that the drive's store holds,
/// which counts for good, holds the version, and so does one that waits;
/// one the store holds not is told by the key, and refused naming its
/// fingerprint and the revocation's entry.
#[test]
fn a_persons_promotion_of_a_key_revoked_since_counts_only_where_the_store_holds_it() {
    let member = timber_fakes::person(MEMBER);
    for standing in [Standing::ForGood { entry: 20 }, Standing::Waits] {
        let fakes = Fakes::new();
        let (located, act, required) = chucks_promotion(&fakes);
        let beta = timber_seams::ChannelId::new(
            Some(timber_seams::ComponentName::new("pkg")),
            timber_seams::ChannelName::new("beta"),
        );
        fakes.drive_store.append(&beta, &act, None).unwrap();
        fakes.keys.revokes(&acme().domain, &member.key, 35);
        fakes.keys.stands(&act.digest(), standing);
        assert_eq!(
            judged_for(&fakes, "main", &required, &located),
            Ok(vec![]),
            "{standing:?}"
        );
    }

    let fakes = Fakes::new();
    let (located, _, required) = chucks_promotion(&fakes);
    fakes.keys.revokes(&acme().domain, &member.key, 35);
    let words = uncounted(judged_for(&fakes, "main", &required, &located), &["chuck"]);
    let key = timber_core::domain::fingerprint(&member.key);
    assert!(
        words.contains(&key) && words.contains("entry 35"),
        "{words}"
    );
}

/// A consumer whose file requires a promotion by `chuck` under a domain
/// that the host holds no ledger of: the judging answers nothing, unreadable
/// naming `chuck`, the root and the domain.
#[test]
fn a_layout_that_needs_a_ledger_the_host_lacks_is_unreadable() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    moved_in(&fakes, &located, Asker::Person, "chuck", None);
    let chuck = chuck_a_member(&fakes);
    fakes.keys.fault(
        timber_fakes::KeysOp::Standing,
        Fault::Unreadable("this host is attached to no account".into()),
        Times::Once,
    );
    let required = files_given(&fakes, &located, vec![chuck]);
    let on_index = fakes.store.claims_of(&located.index).unwrap();
    match judge(
        &fakes.seams(),
        (&governed(), None),
        (&required, &provenance().signers),
        &located,
        &on_index,
        &[],
        &Publisher::of(&fakes.seams(), &located.index),
    ) {
        Err(SeamError::Unreadable(not)) => {
            for part in ["chuck", "acme", acme().domain.as_str()] {
                assert!(not.what.contains(part), "{}", not.what);
            }
        }
        other => panic!("judged {other:?}"),
    }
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
fn under_the_hosts_trust_its_own_workflows_move_is_held_and_so_is_its_keys() {
    let fakes = Fakes::new();
    let located = published(&fakes.store, "pkg", "1.1.0");
    counted(&fakes.store, &located, "main");
    let (_, required) = policy_for(
        &fakes.seams(),
        None,
        &trusts(&["main"]),
        &located.index,
        &[],
        &Publisher::of(&fakes.seams(), &located.index),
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
    moved_by_laptop(&fakes, &located);
    fakes.landing.land(&governed(), &released());
    let (_, required) = policy_for(
        &fakes.seams(),
        None,
        &trusts(&["laptop"]),
        &located.index,
        &[],
        &Publisher::of(&fakes.seams(), &located.index),
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        judged_for(&fakes, "main", &required, &located),
        Ok(vec![]),
        "the host's own key's move was not held"
    );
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
            installations: None,
            machines: None,
        })
        .collect();
    let promotion = RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers,
        asked_of: AskedOf::Every,
    };
    (PolicyOf::Given { revision: None }, vec![promotion])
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
    _fixture: common::Fixture,
    repo: common::Repo,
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
        let fixture = common::Fixture::new();
        let repo = fixture.repo("repo");
        Checkout {
            _fixture: fixture,
            repo,
            fakes,
            projection,
            _dir: dir,
            tree,
            layouts,
            pkg,
        }
    }

    /// The checkout's history, whose `main` has no head until a test
    /// commits to it.
    fn history(&self) -> timber_core::History {
        self.repo.history()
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
            upstreams: Default::default(),
            fetcher: None,
            public: PublicPolicy::read(None),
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
            upstreams: Default::default(),
            fetcher: None,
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
    let run = ran(LANDED, build, &[("test", Outcome::Pass)]);
    Verdict {
        check: Check::new("test"),
        build: BuildId::new(build),
        outcome: Outcome::Pass,
        signer: SignerId::new(LANDING),
        envelope: signed_by(LANDING, run),
        found: format!("the fake landing's record of test on {build}"),
        files: Vec::new(),
        replays: Vec::new(),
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
        &checkout.history(),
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
    // left-pad, which the owner's names do not hold, is then read
    // through its upstream name, and with no upstream bound, absent
    // (timber-reads-public-packages-through-a-pull-through-cache).
    assert_eq!(
        resolved[1..],
        [
            "artifact/eco/pkg@1.1.0",
            "artifact/eco/left-pad@1.3.0",
            "upstream/eco/left-pad@1.3.0",
        ],
        "the layouts resolved a name beginning {CACHE}"
    );

    let value = serde_json::to_value(&synced).unwrap();
    // In the order written, as the binary prints it: serde_json's
    // preserve_order, which timber-verify takes, reaches the core's build.
    let keys: Vec<&String> = value.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["branch", "revision", "entries", "layouts"]);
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

/// A sync at the head, whose policy holds a key that timber does not know,
/// renders no layout under it and names no key; below the head it renders
/// the layout and names the key, and a miss reads the policy the same.
#[test]
fn unknown_key_asked_of_a_sync_is_unread_at_the_head_and_named_below_it() {
    let checkout = Checkout::new();
    checkout.landed(vec![promotion()], Some(&[pin("pkg", "1.1.0")]));
    let keys = crate::world::misspelled(&checkout.fakes.policy, &Revision::new(LANDED));
    let synced = |when| {
        sync_checkout(
            &checkout.fakes.seams(),
            &checkout.history(),
            &checkout.layouts,
            &checkout.checkout_ask(when, vec![]),
        )
        .unwrap()
    };
    let missed = |when| {
        miss(
            &checkout.fakes.seams(),
            &checkout.history(),
            &checkout.layouts,
            &checkout.miss_ask(pin("pkg", "1.1.0"), when, vec![]),
        )
    };
    let head = synced(1);
    assert!(
        !matches!(head.layouts[..], [(_, Ok(Refresh::Refreshed(_)))]),
        "{:?}",
        head.layouts
    );
    assert_eq!(head.unknown_keys, []);
    assert!(matches!(missed(1), Err(SeamError::Unreadable(_))));

    checkout
        .repo
        .commit("fix: the key", &[("README", "mended")]);
    let below = synced(2);
    assert!(
        matches!(below.layouts[..], [(_, Ok(Refresh::Refreshed(_)))]),
        "{:?}",
        below.layouts
    );
    assert_eq!(below.unknown_keys, keys);
    let json = serde_json::to_value(&below).unwrap();
    assert_eq!(json["unknown_keys"][0]["key"], "aprovers", "{json}");
    assert!(missed(3).is_ok());
}

#[test]
fn a_policy_that_cannot_be_read_leaves_every_layout_as_it_was() {
    let checkout = Checkout::new();
    checkout.landed(vec![promotion()], Some(&[pin("pkg", "1.1.0")]));
    let seams = checkout.fakes.seams();
    let history = checkout.history();
    sync_checkout(
        &seams,
        &history,
        &checkout.layouts,
        &checkout.checkout_ask(1, vec![]),
    )
    .unwrap();
    checkout.fakes.policy.fault(
        PolicyOp::PolicyFor,
        Fault::Unreadable("the policy file does not parse".into()),
        Times::Once,
    );
    let synced = sync_checkout(
        &seams,
        &history,
        &checkout.layouts,
        &checkout.checkout_ask(2, vec![]),
    )
    .unwrap();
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
        &checkout.history(),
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
            upstreams: Default::default(),
            fetcher: None,
        }
    }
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
                    upstreams: Default::default(),
                    fetcher: None,
                };
                let fixture = common::Fixture::new();
                let history = fixture.repo("repo").history();
                together.wait();
                miss(&fakes.seams(), &history, &layouts, &ask).map(|_| ())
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
        &checkout.history(),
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

// Requirement: The host keeps what each layout holds, a public package
// among it (timber-reads-public-packages-through-a-pull-through-cache)

/// A record as a sync wrote it before the pull-through cache, every
/// version held and refused at its index and none naming an upstream,
/// reads back with every index and no upstream name, and is written again
/// in the same form.
#[test]
fn pull_through_a_record_written_before_reads_as_it_was() {
    let dir = TempDir::new().unwrap();
    let layouts = Layouts::open(dir.path().join("git/timber/layouts"));
    let (index, artifact, refused) = (
        Digest::of(b"the index of pkg 1.0.0"),
        Digest::of(b"pkg 1.0.0"),
        Digest::of(b"the index of pkg 2.0.0"),
    );
    let before = json!({
        "ecosystem": ECO,
        "at": ".timber/layouts/eco",
        "rendered_at": 1,
        "policy": "publisher",
        "held": [{
            "name": "pkg",
            "version": "1.0.0",
            "index": index,
            "artifact": artifact,
            "policy": { "given": { "revision": null } },
        }],
        "refused": [{
            "name": "pkg",
            "version": "2.0.0",
            "index": refused,
            "wanting": {
                "kind": "promotion",
                "check": null,
                "signers": [],
            },
            "policy": { "given": { "revision": null } },
        }],
    });
    fs::create_dir_all(layouts.dir()).unwrap();
    fs::write(
        layouts.path(&eco()),
        serde_json::to_string(&before).unwrap(),
    )
    .unwrap();
    let read = layouts.read(&eco()).unwrap();
    let [held] = read.held.as_slice() else {
        panic!("the record holds {:?}", read.held);
    };
    assert_eq!(
        (held.index.as_ref(), &held.artifact, held.upstream.as_ref()),
        (Some(&index), &artifact, None)
    );
    let [wanting] = read.refused.as_slice() else {
        panic!("the record refuses {:?}", read.refused);
    };
    assert_eq!(
        (wanting.index.as_ref(), wanting.upstream.as_ref()),
        (Some(&refused), None)
    );
    layouts.write(&read).unwrap();
    let again: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(layouts.path(&eco())).unwrap()).unwrap();
    assert_eq!(again, before, "the record is written in another form");
}

/// The core's one resolution of a pin through the host's pull-through
/// cache, over the fakes: the owner's name, then the upstream name, then a
/// fetch from the upstream the host binds
/// (timber-reads-public-packages-through-a-pull-through-cache).
mod pull_through {
    use std::cell::Cell;
    use std::collections::BTreeMap;

    use timber_core::Refreshed;
    use timber_seams::{upstream_name, Checksum, FetchBody, Held, Name, Put, Upstream};

    use super::*;

    /// The upstream the host binds for the ecosystem.
    const UPSTREAM: &str = "https://upstream.test/registry";

    /// The host's own signer, which signs a fetch and which it trusts.
    const BOX: &str = "box";

    /// The bytes the upstream serves for `left-pad` 1.3.0.
    const LEFT_PAD: &[u8] = b"left-pad 1.3.0 as the upstream serves it";

    fn upstream() -> Upstream {
        Upstream::new(UPSTREAM)
    }

    pub(super) fn left_pad() -> Pinned {
        pin("left-pad", "1.3.0")
    }

    fn sha256(bytes: &[u8]) -> Checksum {
        Checksum::Sha256(Digest::of(bytes).hex().to_string())
    }

    /// The address the upstream serves `pin`'s bytes at.
    fn address(pin: &Pinned) -> String {
        format!("{UPSTREAM}/{}/{}", pin.name, pin.version)
    }

    /// `pin`'s upstream name in the ecosystem.
    fn kept_name(pin: &Pinned) -> Name {
        upstream_name(&eco(), &pin.name, &pin.version)
    }

    /// A checkout whose host binds [`UPSTREAM`] for the ecosystem, signs
    /// as [`BOX`] and trusts it, the upstream serving `left-pad` 1.3.0.
    pub(super) fn pulling() -> Checkout {
        let checkout = Checkout::new();
        checkout.fakes.signer.hold(&SignerId::new(BOX));
        checkout.projection.upstream_serves(
            &upstream(),
            &left_pad(),
            LEFT_PAD,
            &address(&left_pad()),
            sha256(LEFT_PAD),
        );
        checkout
    }

    impl Checkout {
        /// The layout of `pins` asked on a host binding [`UPSTREAM`],
        /// signing a fetch as [`BOX`] and trusting it, the owner's own
        /// packages judged under a promotion by main's CI job, at `when`.
        pub(super) fn pulled(&self, pins: &[Pinned], when: u64) -> RenderAsk {
            RenderAsk {
                trusted: trusts(&[BOX]),
                upstreams: BTreeMap::from([(eco(), upstream())]),
                fetcher: Some(SignerId::new(BOX)),
                ..self.ask(pins, vec![promotion()], when)
            }
        }

        /// The layout `ask` names rendered.
        pub(super) fn rendered(&self, ask: &RenderAsk) -> Refreshed {
            render(&self.fakes.seams(), &self.layouts, ask).unwrap()
        }

        /// The store's writes since its call `since`, in order.
        fn writes_since(&self, since: usize) -> Vec<StoreOp> {
            self.fakes.store.calls()[since..]
                .iter()
                .map(|c| c.op)
                .filter(|op| {
                    matches!(
                        op,
                        StoreOp::PutBytes
                            | StoreOp::PutArtifact
                            | StoreOp::PutCopy
                            | StoreOp::Attach
                            | StoreOp::Name
                    )
                })
                .collect()
        }
    }

    /// The first pin's answer of `refreshed`.
    pub(super) fn first(refreshed: &Refreshed) -> &timber_core::PinAnswer {
        &refreshed.pins[0]
    }

    /// That `answer` is unreadable and its words, `what` and `said`
    /// together, hold each of `words`.
    fn unreadable_naming<T: std::fmt::Debug>(answer: &SeamResult<T>, words: &[&str]) {
        match answer {
            Err(SeamError::Unreadable(u)) => {
                let told = format!("{} {}", u.what, u.said.as_deref().unwrap_or_default());
                for word in words {
                    assert!(told.contains(word), "{u:?} names no {word}");
                }
            }
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    /// That `answer` is absent and names each of `words`.
    fn absent_naming<T: std::fmt::Debug>(answer: &SeamResult<T>, words: &[&str]) {
        match answer {
            Err(SeamError::Absent(a)) => {
                for word in words {
                    assert!(a.what.contains(word), "{a:?} names no {word}");
                }
            }
            other => panic!("answered {other:?}, not absent"),
        }
    }

    use timber_seams::SeamResult;

    // Requirement: The owner's package is read before the pull-through cache

    #[test]
    fn pull_through_the_owners_name_is_read_first() {
        let checkout = pulling();
        let owners = pin("pkg", "1.1.0");
        checkout.projection.upstream_serves(
            &upstream(),
            &owners,
            b"a public pkg",
            &address(&owners),
            sha256(b"a public pkg"),
        );
        let since = checkout.fakes.store.calls().len();
        let refreshed = checkout.rendered(&checkout.pulled(std::slice::from_ref(&owners), 1));
        let held = first(&refreshed).answer.as_ref().unwrap();
        assert_eq!(
            (held.index.as_ref(), &held.artifact, held.upstream.as_ref()),
            (
                Some(&checkout.pkg.index),
                &checkout.pkg.artifact.digest,
                None
            )
        );
        assert!(
            !crate::world::resolved_since(&checkout.fakes.store, since)
                .contains(&kept_name(&owners).to_string()),
            "the upstream name of an owner's package was resolved"
        );
        assert_eq!(checkout.projection.fetches(), []);
    }

    // Requirement: A package the registry lacks is fetched from the host's
    // upstream; A kept package is one artifact of the upstream's bytes; A
    // fetch claim is attached before the upstream name is made

    #[test]
    fn pull_through_a_first_fetch_keeps_one_artifact_and_its_claim_before_the_name() {
        let checkout = pulling();
        let since = checkout.fakes.store.calls().len();
        let refreshed = checkout.rendered(&checkout.pulled(&[left_pad()], 1_765_700_000));
        let answer = first(&refreshed);
        let held = answer.answer.as_ref().unwrap();
        assert_eq!(answer.fetched, Some(upstream()));
        assert_eq!(held.index, None);
        assert_eq!(held.upstream, Some(kept_name(&left_pad())));
        assert_eq!(
            answer.policy,
            Some(PolicyOf::UpstreamGiven { revision: None })
        );
        assert_eq!(
            checkout.projection.fetches(),
            [(upstream(), left_pad())],
            "the upstream was not asked for left-pad 1.3.0 once alone"
        );
        assert_eq!(
            checkout.writes_since(since),
            [
                StoreOp::PutBytes,
                StoreOp::PutArtifact,
                StoreOp::Attach,
                StoreOp::Name
            ],
            "the fetch kept its package in another order"
        );
        let store = &checkout.fakes.store;
        assert_eq!(
            store.resolve(&kept_name(&left_pad())),
            Ok(held.artifact.clone())
        );
        assert_eq!(
            store.read(&held.artifact),
            Ok(Held::Manifest(Manifest::Artifact {
                meta: meta(ECO, "left-pad", "1.3.0"),
                layers: vec![Digest::of(LEFT_PAD)],
            }))
        );
        assert_eq!(
            store.read(&Digest::of(LEFT_PAD)),
            Ok(Held::Bytes(LEFT_PAD.to_vec()))
        );
        let [claim] = store.claims_of(&held.artifact).unwrap().try_into().unwrap();
        assert_eq!(claim.sole().map(|s| s.signer.as_str()), Some(BOX));
        let claim = Claim::from_envelope(&claim).unwrap();
        assert_eq!(
            FetchBody::of(&claim),
            Some(FetchBody {
                ecosystem: eco(),
                name: EcosystemName::new("left-pad"),
                version: Version::new("1.3.0"),
                upstream: upstream(),
                address: address(&left_pad()),
                checksum: sha256(LEFT_PAD),
                fetched_at: 1_765_700_000,
            })
        );
        let held_by_layout = checkout.projection.renders().last().unwrap().1.clone();
        assert_eq!(
            held_by_layout.iter().map(|a| &a.digest).collect::<Vec<_>>(),
            [&held.artifact]
        );
    }

    // Requirement: A kept package is read from its upstream name

    #[test]
    fn pull_through_a_kept_package_is_read_and_nothing_fetched() {
        let checkout = pulling();
        let ask = checkout.pulled(&[left_pad()], 1);
        let first_held = first(&checkout.rendered(&ask)).answer.clone().unwrap();
        let since = checkout.fakes.store.calls().len();
        let again = checkout.rendered(&ask);
        let answer = first(&again);
        assert_eq!(answer.fetched, None, "the second sync fetched again");
        assert_eq!(answer.answer, Ok(first_held));
        assert_eq!(checkout.projection.fetches().len(), 1);
        assert_eq!(checkout.writes_since(since), []);
    }

    #[test]
    fn pull_through_a_package_another_host_kept_is_read_with_no_upstream_bound() {
        let checkout = pulling();
        let kept = first(&checkout.rendered(&checkout.pulled(&[left_pad()], 1)))
            .answer
            .clone()
            .unwrap();
        let elsewhere = RenderAsk {
            upstreams: BTreeMap::new(),
            fetcher: None,
            ..checkout.pulled(&[left_pad()], 2)
        };
        let answer = first(&checkout.rendered(&elsewhere)).clone();
        assert_eq!(answer.answer, Ok(kept));
        assert_eq!(answer.fetched, None);
        assert_eq!(
            checkout.projection.fetches().len(),
            1,
            "a host bound to no upstream fetched"
        );
    }

    #[test]
    fn pull_through_an_upstream_name_at_no_such_artifact_is_unreadable() {
        let checkout = pulling();
        let store = &checkout.fakes.store;
        let other = published(store, "right-pad", "1.3.0");
        for at in [other.index.clone(), other.artifact.digest.clone()] {
            let name = kept_name(&left_pad());
            let expected = store.resolve(&name).ok();
            store.name(&name, &at, expected.as_ref()).unwrap();
            let refreshed = checkout.rendered(&checkout.pulled(&[left_pad()], 1));
            unreadable_naming(&first(&refreshed).answer, &[name.as_str(), at.as_str()]);
        }
        assert_eq!(checkout.projection.fetches(), []);
    }

    #[test]
    fn pull_through_no_upstream_bound_is_absent() {
        let checkout = pulling();
        let ask = RenderAsk {
            upstreams: BTreeMap::new(),
            ..checkout.pulled(&[left_pad()], 1)
        };
        let refreshed = checkout.rendered(&ask);
        absent_naming(&first(&refreshed).answer, &["left-pad@1.3.0"]);
        assert_eq!(checkout.projection.fetches(), []);
    }

    // Requirement: A fetch keeps only bytes that match the upstream's
    // checksum

    #[test]
    fn pull_through_bytes_of_another_checksum_keep_nothing() {
        let checkout = pulling();
        let given = sha256(b"the bytes the listing names");
        checkout.projection.upstream_serves(
            &upstream(),
            &left_pad(),
            LEFT_PAD,
            &address(&left_pad()),
            given.clone(),
        );
        let since = checkout.fakes.store.calls().len();
        let refreshed = checkout.rendered(&checkout.pulled(&[left_pad()], 1));
        unreadable_naming(
            &first(&refreshed).answer,
            &[
                UPSTREAM,
                "left-pad",
                "1.3.0",
                &given.to_string(),
                &sha256(LEFT_PAD).to_string(),
            ],
        );
        assert_eq!(
            checkout.writes_since(since),
            [],
            "bytes of another checksum were kept"
        );
        assert!(checkout
            .fakes
            .store
            .resolve(&kept_name(&left_pad()))
            .is_err());
    }

    // Requirement: A fetch is signed by the signer `[signing]` names

    #[test]
    fn pull_through_no_signer_fetches_nothing() {
        let checkout = pulling();
        let ask = RenderAsk {
            fetcher: None,
            ..checkout.pulled(&[left_pad()], 1)
        };
        let since = checkout.fakes.store.calls().len();
        let refreshed = checkout.rendered(&ask);
        unreadable_naming(&first(&refreshed).answer, &["[signing]", "left-pad"]);
        assert_eq!(checkout.projection.fetches(), [], "the upstream was asked");
        assert_eq!(checkout.writes_since(since), []);
    }

    #[test]
    fn pull_through_a_claim_the_store_does_not_take_makes_no_name() {
        let checkout = pulling();
        checkout.fakes.store.fault(
            StoreOp::Attach,
            Fault::Unreadable("the registry refused the referrer".into()),
            Times::Once,
        );
        let since = checkout.fakes.store.calls().len();
        let refreshed = checkout.rendered(&checkout.pulled(&[left_pad()], 1));
        unreadable_naming(
            &first(&refreshed).answer,
            &["the registry refused the referrer"],
        );
        assert!(
            !checkout.writes_since(since).contains(&StoreOp::Name),
            "a name was made for a package whose claim was not attached"
        );
        assert!(checkout
            .fakes
            .store
            .resolve(&kept_name(&left_pad()))
            .is_err());
    }

    // Requirement: An upstream that holds no such version answers absent

    #[test]
    fn pull_through_a_version_the_upstream_lacks_is_absent() {
        let checkout = pulling();
        let never = pin("left-pad", "9.9.9");
        let since = checkout.fakes.store.calls().len();
        let refreshed = checkout.rendered(&checkout.pulled(std::slice::from_ref(&never), 1));
        absent_naming(&first(&refreshed).answer, &["left-pad", "9.9.9", UPSTREAM]);
        assert_eq!(
            checkout.writes_since(since),
            [],
            "a version the upstream lacks kept something"
        );
        assert_eq!(checkout.projection.fetches(), [(upstream(), never)]);
    }

    // Requirement: An upstream that cannot be read answers unreadable

    #[test]
    fn pull_through_an_upstream_unreadable_leaves_the_layout() {
        let checkout = pulling();
        let owners = pin("pkg", "1.1.0");
        checkout.rendered(&checkout.pulled(std::slice::from_ref(&owners), 1));
        let record = checkout.layouts.read(&eco()).unwrap();
        let renders = checkout.projection.renders().len();
        checkout.projection.fault(
            ProjectionOp::Fetch,
            Fault::Unreadable("connection refused".into()),
            Times::UntilHealed,
        );
        let since = checkout.fakes.store.calls().len();
        let refresh = refresh(
            &checkout.fakes.seams(),
            &checkout.layouts,
            &checkout.pulled(&[owners, left_pad()], 2),
        )
        .unwrap();
        let Refresh::Kept(kept) = refresh else {
            panic!("the layout was rendered: {refresh:?}");
        };
        unreadable_naming::<()>(&Err(kept.because), &["connection refused"]);
        assert_eq!(
            checkout.projection.renders().len(),
            renders,
            "the layout was rendered"
        );
        assert_eq!(checkout.layouts.read(&eco()), Ok(record));
        assert_eq!(
            checkout.writes_since(since),
            [],
            "an upstream unread kept something"
        );
    }

    // Requirement: Two fetches of one package keep one

    /// A store that, at the first make of `name` from nothing, makes it at
    /// `first` itself, as another host's fetch winning the race would,
    /// before it hands the make to the fake.
    struct Racing {
        inner: timber_fakes::FakeStore,
        name: Name,
        first: Digest,
        raced: Cell<bool>,
    }

    impl Store for Racing {
        fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
            self.inner.put_bytes(bytes)
        }
        fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
            self.inner.put_artifact(manifest)
        }
        fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
            self.inner.put_copy(manifest, digest)
        }
        fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
            self.inner.attach(subject, attestation)
        }
        fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
            self.inner.claims_of(digest)
        }
        fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
            if *name == self.name && expected.is_none() && !self.raced.replace(true) {
                self.inner.name(name, &self.first, None)?;
            }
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
            ecosystem: &Ecosystem,
            name: &EcosystemName,
        ) -> SeamResult<Vec<Version>> {
            self.inner.versions(ecosystem, name)
        }
        fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<timber_seams::Pushed>)>> {
            self.inner.cache_entries()
        }
        fn remove_cache_entry(&self, build: &BuildId, at: &Digest) -> SeamResult<()> {
            self.inner.remove_cache_entry(build, at)
        }
    }

    #[test]
    fn pull_through_a_race_reads_the_package_the_name_is_at() {
        let checkout = pulling();
        let store = &checkout.fakes.store;
        // The first host's fetch: the same version kept as its own artifact,
        // under bytes it read, with its own fetch claim.
        let theirs = b"left-pad 1.3.0 as the first host read it";
        let bytes = store.put_bytes(theirs).unwrap().digest;
        let first = store
            .put_artifact(&Manifest::Artifact {
                meta: meta(ECO, "left-pad", "1.3.0"),
                layers: vec![bytes],
            })
            .unwrap()
            .digest;
        let claim = FetchBody {
            ecosystem: eco(),
            name: EcosystemName::new("left-pad"),
            version: Version::new("1.3.0"),
            upstream: upstream(),
            address: address(&left_pad()),
            checksum: sha256(theirs),
            fetched_at: 1,
        }
        .claim(first.clone());
        let envelope = checkout
            .fakes
            .signer
            .sign(&claim, &SignerId::new(BOX))
            .unwrap();
        store.attach(&first, &envelope).unwrap();
        let name = kept_name(&left_pad());
        let mut seams = checkout.fakes.seams();
        seams.store = Box::new(Racing {
            inner: store.clone(),
            name: name.clone(),
            first: first.clone(),
            raced: Cell::new(false),
        });
        let refreshed = render(
            &seams,
            &checkout.layouts,
            &checkout.pulled(&[left_pad()], 2),
        )
        .unwrap();
        let held = first_answer(&refreshed);
        assert_eq!(
            held.artifact, first,
            "the fetch that lost the race answered its own"
        );
        assert_eq!(held.upstream, Some(name.clone()));
        assert_eq!(store.resolve(&name), Ok(first));
    }

    fn first_answer(refreshed: &Refreshed) -> timber_core::HeldPin {
        first(refreshed).answer.clone().unwrap()
    }

    // Requirement: A public package is judged under the policy for upstream
    // packages

    /// `left-pad` 1.3.0 kept under its upstream name as a host signing as
    /// `signer` keeps it; its artifact's digest.
    fn kept_as(checkout: &Checkout, signer: &str) -> Digest {
        let store = &checkout.fakes.store;
        let bytes = store.put_bytes(LEFT_PAD).unwrap().digest;
        let artifact = store
            .put_artifact(&Manifest::Artifact {
                meta: meta(ECO, "left-pad", "1.3.0"),
                layers: vec![bytes],
            })
            .unwrap()
            .digest;
        let claim = FetchBody {
            ecosystem: eco(),
            name: EcosystemName::new("left-pad"),
            version: Version::new("1.3.0"),
            upstream: upstream(),
            address: address(&left_pad()),
            checksum: sha256(LEFT_PAD),
            fetched_at: 1,
        }
        .claim(artifact.clone());
        let theirs = timber_fakes::FakeSigner::new();
        theirs.hold(&SignerId::new(signer));
        let envelope = theirs.sign(&claim, &SignerId::new(signer)).unwrap();
        store.attach(&artifact, &envelope).unwrap();
        store
            .name(&kept_name(&left_pad()), &artifact, None)
            .unwrap();
        artifact
    }

    /// The consumer's `[upstream]` line at the landed revision, requiring
    /// a fetch by `ci`, whom its file lets claim one.
    fn a_fetch_by_ci() -> PublicPolicy {
        let ci = named(CI, &[ClaimKind::Fetch], &[]);
        PublicPolicy::read(Some(Own {
            revision: Revision::new(LANDED),
            claims: vec![RequiredClaim {
                kind: ClaimKind::Fetch,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: vec![ci.clone()],
                asked_of: AskedOf::Every,
            }],
            given: false,
            signers: vec![ci],
        }))
    }

    #[test]
    fn pull_through_a_public_package_is_held_under_the_given() {
        let checkout = pulling();
        checkout.landed(vec![promotion()], Some(&[left_pad()]));
        let ask = CheckoutAsk {
            upstreams: BTreeMap::from([(eco(), upstream())]),
            fetcher: Some(SignerId::new(BOX)),
            ..checkout.checkout_ask(1, trusts(&[BOX]))
        };
        let since = checkout.fakes.policy.calls().len();
        let synced = sync_checkout(
            &checkout.fakes.seams(),
            &checkout.history(),
            &checkout.layouts,
            &ask,
        )
        .unwrap();
        let [(_, Ok(Refresh::Refreshed(layout)))] = synced.layouts.as_slice() else {
            panic!("the layout answered {:?}", synced.layouts);
        };
        let given = PolicyOf::UpstreamGiven {
            revision: Some(Revision::new(LANDED)),
        };
        let answer = first(layout);
        assert!(answer.answer.is_ok(), "{answer:?}");
        assert_eq!(answer.policy, Some(given.clone()));
        let record = checkout.layouts.read(&eco()).unwrap();
        assert_eq!(
            record.held.iter().map(|h| &h.policy).collect::<Vec<_>>(),
            [&given]
        );
        let asked: Vec<_> = checkout.fakes.policy.calls()[since..]
            .iter()
            .map(|c| c.given["audience"].clone())
            .collect();
        assert_eq!(
            asked,
            [json!("layout"), json!("upstream")],
            "the policy for upstream packages was not read once beside the layout's"
        );
    }

    #[test]
    fn pull_through_a_fetch_by_a_signer_the_consumer_does_not_read_is_refused() {
        let checkout = pulling();
        let artifact = kept_as(&checkout, "laptop");
        let ask = RenderAsk {
            public: a_fetch_by_ci(),
            ..checkout.pulled(&[left_pad()], 1)
        };
        let refreshed = checkout.rendered(&ask);
        let answer = first(&refreshed);
        let Err(SeamError::Refused(refusal)) = &answer.answer else {
            panic!("a fetch by laptop answered {answer:?}");
        };
        let Why::VersionWanting {
            wanting, checked, ..
        } = &refusal.why
        else {
            panic!("refused {:?}", refusal.why);
        };
        assert_eq!(wanting.kind, ClaimKind::Fetch);
        assert_eq!(checked, &[SignerId::new(CI)]);
        assert_eq!(
            answer.policy,
            Some(PolicyOf::UpstreamOwn {
                revision: Revision::new(LANDED)
            })
        );
        let (_, rendered) = checkout.projection.renders().last().unwrap().clone();
        assert!(
            rendered.iter().all(|a| a.digest != artifact),
            "the layout holds a package its policy refused"
        );
        let record = checkout.layouts.read(&eco()).unwrap();
        let [refused] = record.refused.as_slice() else {
            panic!("the record refuses {:?}", record.refused);
        };
        assert_eq!(
            (refused.index.as_ref(), refused.upstream.as_ref()),
            (None, Some(&kept_name(&left_pad())))
        );
    }

    #[test]
    fn pull_through_the_layout_line_does_not_judge_a_public_package() {
        let checkout = pulling();
        kept_as(&checkout, BOX);
        // The consumer's [layout] requires a promotion by ci, and its file
        // writes no [upstream] and lets no signer claim a fetch.
        let ask = RenderAsk {
            public: PublicPolicy::read(Some(Own {
                revision: Revision::new(LANDED),
                claims: vec![RequiredClaim {
                    kind: ClaimKind::Fetch,
                    check: None,
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: vec![],
                    asked_of: AskedOf::Every,
                }],
                given: true,
                signers: vec![named(CI, &[ClaimKind::Promotion], &[])],
            })),
            ..checkout.pulled(&[left_pad()], 1)
        };
        assert_eq!(ask.own.as_ref().unwrap().claims, [promotion()]);
        let refreshed = checkout.rendered(&ask);
        let answer = first(&refreshed);
        assert!(
            answer.answer.is_ok(),
            "a public package was judged under the layout line: {answer:?}"
        );
        assert_eq!(
            answer.policy,
            Some(PolicyOf::UpstreamGiven {
                revision: Some(Revision::new(LANDED))
            })
        );
    }

    // Requirement: Every version is judged before anything is written, and
    // no manifest is read by the core

    #[test]
    fn pull_through_a_fetch_kept_before_a_refusal_stays_kept() {
        let checkout = pulling();
        let ask = RenderAsk {
            public: a_fetch_by_ci(),
            ..checkout.pulled(&[left_pad()], 1)
        };
        let refreshed = checkout.rendered(&ask);
        assert!(
            matches!(first(&refreshed).answer, Err(SeamError::Refused(_))),
            "{:?}",
            first(&refreshed)
        );
        let store = &checkout.fakes.store;
        let artifact = store.resolve(&kept_name(&left_pad())).unwrap();
        let claims = store.claims_of(&artifact).unwrap();
        assert_eq!(
            claims
                .iter()
                .filter_map(Claim::from_envelope)
                .map(|c| c.kind)
                .collect::<Vec<_>>(),
            [ClaimKind::Fetch],
            "the kept package lost its claim"
        );
        let (_, rendered) = checkout.projection.renders().last().unwrap().clone();
        assert!(rendered.iter().all(|a| a.digest != artifact));
        assert!(checkout.layouts.read(&eco()).unwrap().held.is_empty());
    }

    // Requirement: A served miss reads through the pull-through cache as a
    // pin does

    impl Checkout {
        /// What a miss of `pin` asks on a host binding [`UPSTREAM`],
        /// signing a fetch as [`BOX`] and trusting it, at `when`.
        fn missed_through(&self, pin: Pinned, when: u64) -> MissAsk {
            MissAsk {
                upstreams: BTreeMap::from([(eco(), upstream())]),
                fetcher: Some(SignerId::new(BOX)),
                ..self.miss_ask(pin, when, trusts(&[BOX]))
            }
        }
    }

    #[test]
    fn pull_through_a_served_miss_fetches_keeps_and_renders_a_public_package() {
        let checkout = pulling();
        checkout.landed(vec![promotion()], None);
        let held = miss(
            &checkout.fakes.seams(),
            &checkout.history(),
            &checkout.layouts,
            &checkout.missed_through(left_pad(), 1),
        )
        .unwrap();
        assert_eq!(
            (held.index.as_ref(), held.upstream.as_ref()),
            (None, Some(&kept_name(&left_pad())))
        );
        assert_eq!(checkout.projection.fetches(), [(upstream(), left_pad())]);
        assert_eq!(
            checkout.fakes.store.resolve(&kept_name(&left_pad())),
            Ok(held.artifact.clone())
        );
        let (_, rendered) = checkout.projection.renders().last().unwrap().clone();
        assert_eq!(
            rendered.iter().map(|a| &a.digest).collect::<Vec<_>>(),
            [&held.artifact],
            "the layout does not hold the package the miss kept"
        );
        let record = checkout.layouts.read(&eco()).unwrap();
        let [entry] = record.held.as_slice() else {
            panic!("the record holds {:?}", record.held);
        };
        assert_eq!(
            (entry.upstream.as_ref(), &entry.policy),
            (
                Some(&kept_name(&left_pad())),
                &PolicyOf::UpstreamGiven {
                    revision: Some(Revision::new(LANDED))
                }
            )
        );
        let again = miss(
            &checkout.fakes.seams(),
            &checkout.history(),
            &checkout.layouts,
            &checkout.missed_through(left_pad(), 2),
        )
        .unwrap();
        assert_eq!(again.artifact, held.artifact);
        assert_eq!(
            checkout.projection.fetches().len(),
            1,
            "a held miss fetched again"
        );
    }

    #[test]
    fn pull_through_a_served_miss_the_upstream_lacks_leaves_the_layout() {
        let checkout = pulling();
        checkout.landed(vec![promotion()], None);
        let owners = miss(
            &checkout.fakes.seams(),
            &checkout.history(),
            &checkout.layouts,
            &checkout.missed_through(pin("pkg", "1.1.0"), 1),
        );
        assert!(owners.is_ok(), "{owners:?}");
        let record = checkout.layouts.read(&eco()).unwrap();
        let renders = checkout.projection.renders().len();
        let since = checkout.fakes.store.calls().len();
        let never = pin("left-pad", "9.9.9");
        let answer = miss(
            &checkout.fakes.seams(),
            &checkout.history(),
            &checkout.layouts,
            &checkout.missed_through(never, 2),
        );
        absent_naming(&answer, &["left-pad", "9.9.9", UPSTREAM]);
        assert_eq!(checkout.layouts.read(&eco()), Ok(record));
        assert_eq!(
            checkout.projection.renders().len(),
            renders,
            "the layout was rendered"
        );
        assert_eq!(checkout.writes_since(since), []);
    }

    // Requirement: The host keeps what each layout holds

    #[test]
    fn pull_through_the_record_names_a_public_package_by_its_upstream_name() {
        let checkout = pulling();
        let owners = pin("pkg", "1.1.0");
        let refreshed = checkout.rendered(&checkout.pulled(&[owners, left_pad()], 1));
        let public = refreshed.pins[1].answer.clone().unwrap();
        let record: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(checkout.layouts.path(&eco())).unwrap())
                .unwrap();
        assert_eq!(
            record["held"],
            json!([
                {
                    "name": "pkg",
                    "version": "1.1.0",
                    "index": checkout.pkg.index,
                    "artifact": checkout.pkg.artifact.digest,
                    "policy": { "own": { "revision": LANDED } },
                },
                {
                    "name": "left-pad",
                    "version": "1.3.0",
                    "artifact": public.artifact,
                    "upstream": kept_name(&left_pad()),
                    "policy": { "upstream_given": { "revision": null } },
                },
            ])
        );
    }
}

// Requirement: A layout counts a version's claims for the repository that its
// index names

/// `pkg 1.1.0` whose index names the repository `acme/<name>`.
fn published_by(store: &dyn Store, name: &str) -> Located {
    let ours = artifact(store, meta(ECO, "pkg", "1.1.0"));
    let repository = RepositoryName {
        owner: "acme".into(),
        name: name.into(),
    };
    let index = IndexMeta::new(ComponentName::new("pkg"), Version::new("1.1.0"), vec![ours])
        .unwrap()
        .with(Some(released()), Some(repository));
    let index = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
    let at = pin("pkg", "1.1.0");
    let name = artifact_name(&eco(), &at.name, &at.version);
    store.name(&name, &index, None).unwrap();
    locate(store, &eco(), &at).unwrap().unwrap()
}

/// What signs for the repository at `address`.
fn signs_at(address: &str) -> FakeSigner {
    let signer = FakeSigner::new();
    signer.at(timber_seams::Address::parse(address));
    signer
}

/// A layout's answer to a version of `acme/app` whose move `mover` signed and
/// whose build records `builder` did.
fn answers(
    fakes: &Fakes,
    (mover, builder): (&FakeSigner, &FakeSigner),
) -> Result<Vec<SignerId>, SeamError> {
    let located = published_by(&fakes.store, "app");
    counted_by((mover, builder), &fakes.store, &located, "main");
    let required = files_given(fakes, &located, vec![main_workflow()]);
    judged_for(fakes, "main", &required, &located)
}

#[test]
fn names_hold_a_layouts_claims_to_the_indexs_repository() {
    let app = signs_at(crate::world::APP);
    assert_eq!(answers(&Fakes::new(), (&app, &app)), Ok(vec![]));
    let site = signs_at(crate::world::SITE);
    for signs in [(&site, &site), (&site, &app), (&app, &site)] {
        let said = uncounted(answers(&Fakes::new(), signs), &["main"]);
        assert!(said.contains(crate::world::SITE), "{said}");
        assert!(said.contains("acme/app"), "{said}");
    }
}

/// The index names no host: the first claim that counts gives it, and every
/// other one names the same.
#[test]
fn names_of_a_layouts_claims_are_of_one_address() {
    let app = signs_at(crate::world::APP);
    let elsewhere = signs_at("https://git.example.com/acme/app");
    assert_eq!(answers(&Fakes::new(), (&elsewhere, &elsewhere)), Ok(vec![]));
    let said = uncounted(answers(&Fakes::new(), (&app, &elsewhere)), &["main"]);
    assert!(said.contains("https://git.example.com/acme/app"), "{said}");
    assert!(said.contains(crate::world::APP), "{said}");
}

#[test]
fn names_of_a_layouts_claims_are_of_the_indexs_component() {
    let app = signs_at(crate::world::APP);
    let web = signs_at(crate::world::APP);
    web.component("web");
    let said = uncounted(answers(&Fakes::new(), (&app, &web)), &["main"]);
    assert!(said.contains("names the component web"), "{said}");
    assert!(said.contains("read for pkg"), "{said}");
}

/// Claims without the names count where the consumer's drive took the
/// version's publish before them, by its records of the publisher; on another
/// drive nothing shows it, and a drive that can't be read refuses nothing.
#[test]
fn names_missing_from_a_layouts_claims_count_by_the_drives_records() {
    let before = signs_at(crate::world::APP);
    before.unnamed();
    let signs = (&before, &before);
    let said = uncounted(answers(&Fakes::new(), signs), &["main"]);
    assert!(said.contains("names no repository"), "{said}");

    let taken = |index: Digest| {
        let fakes = Fakes::new();
        let app = RepositoryName {
            owner: "acme".into(),
            name: "app".into(),
        };
        let publish = timber_seams::Publish {
            component: ComponentName::new("pkg"),
            version: Version::new("1.1.0"),
            tag: "pkg-v1.1.0".into(),
            revision: released(),
            branch: governed(),
            index,
            store: crate::world::store(),
            notes: None,
            link: None,
        };
        let record = timber_seams::Record::Publish(publish);
        fakes.drive_store.record_beside(&app, &record);
        fakes
    };
    let index = published_by(&Fakes::new().store, "app").index;
    assert_eq!(answers(&taken(index), signs), Ok(vec![]));
    let another = taken(Digest::of(b"another version"));
    let said = uncounted(answers(&another, signs), &["main"]);
    assert!(said.contains("publish the version again"), "{said}");

    let fakes = Fakes::new();
    fakes.drive_store.fault(
        timber_fakes::DriveStoreOp::Taken,
        Fault::Unreadable("the drive did not answer".into()),
        Times::UntilHealed,
    );
    let index = published_by(&fakes.store, "app").index;
    let policy = signed_on(
        &before,
        (&index, ClaimKind::LayoutPolicy),
        None,
        layout_policy_body(&[promotion()]),
        HOST,
    );
    let answer = policy_for(
        &fakes.seams(),
        None,
        &trusts(&[HOST]),
        &index,
        &[policy],
        &Publisher::of(&fakes.seams(), &index),
    );
    match answer {
        Err(SeamError::Unreadable(not)) => {
            assert_eq!(not.said.as_deref(), Some("the drive did not answer"));
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

// Requirement: A fetch says that it has no repository

/// A public package fetched for one repository says none, and another
/// repository's layout holds the same kept package with nothing fetched or
/// signed again.
#[test]
fn names_fetch_of_no_repository_and_two_repositories_hold_it() {
    use pull_through::{first, left_pad, pulling};
    let checkout = pulling();
    let ask = checkout.pulled(&[left_pad()], 1);
    let held = first(&checkout.rendered(&ask)).answer.clone().unwrap();
    let claims = checkout.fakes.store.claims_of(&held.artifact).unwrap();
    let [fetch] = <[Envelope; 1]>::try_from(claims).unwrap();
    let claim = Claim::from_envelope(&fetch).unwrap();
    assert_eq!(claim.kind, ClaimKind::Fetch);
    assert_eq!(claim.names(), timber_seams::NamedRepository::NoAddress);
    assert!(!String::from_utf8_lossy(&fetch.payload).contains("acme"));

    checkout
        .fakes
        .roots
        .set_address(timber_seams::Address::parse(crate::world::SITE));
    let dir = TempDir::new().unwrap();
    let theirs = Layouts::open(dir.path().join("layouts"));
    let tree = dir.path().join("checkout");
    fs::create_dir_all(&tree).unwrap();
    let ask = RenderAsk { tree, ..ask };
    let refreshed = render(&checkout.fakes.seams(), &theirs, &ask).unwrap();
    assert_eq!(first(&refreshed).answer, Ok(held.clone()));
    let claims = checkout.fakes.store.claims_of(&held.artifact).unwrap();
    assert_eq!(claims, [fetch]);
}

// Requirement: The names are read in one release and signed in the next

/// A layout on a host that does not name its claims yet holds a version whose
/// claims name nothing, as before, with nothing asked of the drive; one for
/// another repository is refused.
#[test]
fn names_read_first_leave_a_layout_as_it_was() {
    let reading = || {
        let fakes = Fakes::new();
        fakes.roots.names_no_claims();
        fakes.drive_store.fault(
            timber_fakes::DriveStoreOp::Taken,
            Fault::Unreadable("no drive is bound".into()),
            Times::UntilHealed,
        );
        fakes
    };
    let before = signs_at(crate::world::APP);
    before.unnamed();
    assert_eq!(answers(&reading(), (&before, &before)), Ok(vec![]));
    let site = signs_at(crate::world::SITE);
    let said = uncounted(answers(&reading(), (&site, &site)), &["main"]);
    assert!(said.contains(crate::world::SITE), "{said}");
}
