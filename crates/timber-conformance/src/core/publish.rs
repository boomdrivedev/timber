//! The publish group: a landed revision offered as a version with its
//! notes, and offered again to the same index with nothing written, its
//! outputs read from the store's cache entries where the landing carries
//! verdicts, and what publish refuses
//! (bytes-are-written-only-under-their-own-digest,
//! every-act-resolves-a-name-to-a-digest-first,
//! an-attestation-is-kept-only-beside-its-digest,
//! a-claim-counts-only-through-a-signer-the-policy-names,
//! timber-signs-only-what-its-own-party-observed,
//! every-claim-names-its-revision-and-its-build,
//! publish-refuses-a-revision-that-has-not-landed,
//! publish-offers-only-what-the-verdicts-name-and-moves-nothing,
//! every-outputs-outcome-is-read-before-anything-is-offered,
//! the-version-is-derived-from-history-after-the-landing,
//! the-version-is-derived-and-claimed-before-anything-is-packed,
//! absent-refused-and-unreadable-are-three-answers,
//! a-versions-notes-are-rendered-by-the-version-rules-tool); and, below
//! the marker, a landing read from its copy as last fetched, a no refused
//! saying when and a yes published as from the remote; and a moved
//! repository's first publish carrying its history to its new root, and a
//! publish under a root left refused
//! (every-record-is-readable-with-no-timber-process-running,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head); and
//! the policy a landing declares: a landing's policy recorded before its
//! version, a landing that touched no component recording its policy, a
//! policy that cannot be read and a policy the drive store cannot hold each
//! stopping no component, and a revision not landed recording no policy
//! (timbers-records-are-events-of-its-store-for-each-drive,
//! the-core-starts-nothing-after-an-offer-or-a-landing); and the
//! publish's link: a version's link naming the landed revision and each
//! verdict, attached before the first name and recorded whole, a
//! landing with no verdict linked with none, and the same revision again
//! signing no second link (every-publish-signs-a-link-to-its-landing);
//! and each channel's gate in the policy a landing declares: a landing's
//! gates recorded, each channel's promotion policy, the claims each
//! version requires and then its own, and the teams it names as its
//! approvers, and
//! a gate's policy that cannot be read stopping no component
//! (a-stores-gate-records-use-the-gates-words); and the declarations at
//! the revision whose gate judged the landing: a landing that adds a
//! component versioned without it, a judging revision with no policy file
//! publishing no component, and a judging revision whose declarations
//! cannot be read publishing none, the landing's own policy recorded first
//! in each
//! (a-publish-records-its-landings-policy-after-its-root-and-before-its-components);
//! and the signed results that a landing commit names: an output taken from
//! the one named and from no other pass, a version refused where that one is
//! not recorded, does not count or pushed no file, and a landing that names
//! none published as before
//! (a-policys-move-counts-only-for-a-version-that-landed-on-its-branch); and
//! each provenance stating the executor that made it
//! (a-channels-policy-says-which-executors-it-trusts).

use std::cell::RefCell;
use std::rc::Rc;

use timber_core::{
    answer_json, layout_policy_body, publish, Declares, FromResult, MadeBy, Provenance, Publish,
    Published, CACHE, NOTES,
};
use timber_fakes::{FakeBuild, FakeStore, Fault, PolicyOp, Recording, SignerOp, Times, PROFILE};
use timber_seams::{
    AgentRules, AppliedBy, Check, ComponentName, Declarations, DeclaredInstallation,
    DeclaredPolicy, InstallationName, PolicyChannel, PolicyClaim, PolicyInstallation,
    PromotionPolicy, ReleaseBinding, SignerId, StartedBy, Team, VersionOutput,
    REPOSITORY_COMPONENT,
};
use timber_seams::{
    Approvers, Artifact, AskedOf, Audience, BuildId, ChannelId, ChannelName, Claim, ClaimKind,
    Contents, Digest, Ecosystem, EcosystemName, Envelope, Fetched, Held, LandedResult, Layout,
    Manifest, Miss, Name, NamedSigner, Outcome, Output, OutputName, PackAt, Packed, Pin, Pinned,
    Projection, Put, Range, Rendered, Request, Required, RequiredClaim, Requirement, Response,
    Revision, Seam, SeamError, SeamResult, Source, Store, Upstream, Verdict, Version, Why,
};

use crate::fixture::{DATE, POLICY_FILE};
use crate::world::{
    build_of, two_components_declared, FakeWorld, Write, FILE, IMAGE, LANDING, MAKER,
};
use crate::{ok, Scenario};

pub const GROUP: &str = "publish";

pub fn scenarios() -> Vec<Scenario<FakeWorld>> {
    vec![
        Scenario {
            name: "a landed revision published",
            plays: Some("S1"),
            cites: &[6, 7, 11, 12, 13, 17, 19, 20, 21, 22, 110, 134, 138],
            run: a_landed_revision_published,
        },
        Scenario {
            name: "the same revision again",
            plays: Some("S2"),
            cites: &[3, 5, 18, 134],
            run: the_same_revision_again,
        },
        Scenario {
            name: "a revision not landed",
            plays: None,
            cites: &[14],
            run: a_revision_not_landed,
        },
        Scenario {
            name: "an output that did not pass",
            plays: None,
            cites: &[16, 111],
            run: an_output_that_did_not_pass,
        },
        Scenario {
            name: "a build no verdict names",
            plays: None,
            cites: &[15],
            run: a_build_no_verdict_names,
        },
        Scenario {
            name: "a publish that stops before its index",
            plays: None,
            cites: &[17],
            run: a_publish_that_stops_before_its_index,
        },
        Scenario {
            name: "a store that names bytes wrongly",
            plays: None,
            cites: &[2],
            run: a_store_that_names_bytes_wrongly,
        },
        Scenario {
            name: "a repeat that packs differently",
            plays: None,
            cites: &[18, 87],
            run: a_repeat_that_packs_differently,
        },
        Scenario {
            name: "channels declared or not",
            plays: None,
            cites: &[20, 102],
            run: channels_declared_or_not,
        },
        Scenario {
            name: "attestations beside their digest",
            plays: None,
            cites: &[8],
            run: attestations_beside_their_digest,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "S1 with the outputs read from the cache",
            plays: None,
            cites: &[15, 16, 52],
            run: s1_with_the_outputs_read_from_the_cache,
        },
        Scenario {
            name: "an entry missing from the store",
            plays: None,
            cites: &[15, 16, 58],
            run: an_entry_missing_from_the_store,
        },
        Scenario {
            name: "a revision not landed as last fetched",
            plays: None,
            cites: &[14, 59, 77],
            run: a_revision_not_landed_as_last_fetched,
        },
        Scenario {
            name: "a revision landed as last fetched",
            plays: None,
            cites: &[14, 59, 77],
            run: a_revision_landed_as_last_fetched,
        },
        Scenario {
            name: "a moved repository's first publish carries its history",
            plays: None,
            cites: &[22, 62, 103, 105],
            run: a_moved_repositorys_first_publish_carries_its_history,
        },
        Scenario {
            name: "a publish under a root left is refused",
            plays: None,
            cites: &[22, 58],
            run: a_publish_under_a_root_left_is_refused,
        },
        Scenario {
            name: "a landing's policy recorded",
            plays: None,
            cites: POLICY_CITES,
            run: a_landings_policy_recorded,
        },
        Scenario {
            name: "a landing that touched no component",
            plays: None,
            cites: POLICY_CITES,
            run: a_landing_that_touched_no_component,
        },
        Scenario {
            name: "a policy that cannot be read",
            plays: None,
            cites: POLICY_CITES,
            run: a_policy_that_cannot_be_read,
        },
        Scenario {
            name: "a policy the drive store cannot hold",
            plays: None,
            cites: POLICY_CITES,
            run: a_policy_the_drive_store_cannot_hold,
        },
        Scenario {
            name: "a revision not landed records no policy",
            plays: None,
            cites: POLICY_CITES,
            run: a_revision_not_landed_records_no_policy,
        },
        Scenario {
            name: "a version's link",
            plays: None,
            cites: LINK_CITES,
            run: a_versions_link,
        },
        Scenario {
            name: "a landing with no verdict linked",
            plays: None,
            cites: LINK_CITES,
            run: a_landing_with_no_verdict_linked,
        },
        Scenario {
            name: "the same revision linked once",
            plays: None,
            cites: LINK_CITES,
            run: the_same_revision_linked_once,
        },
        Scenario {
            name: "a landing's gates recorded",
            plays: None,
            cites: GATE_CITES,
            run: a_landings_gates_recorded,
        },
        Scenario {
            name: "a gate's policy that cannot be read",
            plays: None,
            cites: GATE_CITES,
            run: a_gates_policy_that_cannot_be_read,
        },
        Scenario {
            name: "a landing that adds a component",
            plays: None,
            cites: JUDGED_CITES,
            run: a_landing_that_adds_a_component,
        },
        Scenario {
            name: "a judging revision with no policy file",
            plays: None,
            cites: JUDGED_CITES,
            run: a_judging_revision_with_no_policy_file,
        },
        Scenario {
            name: "a judging revision whose declarations cannot be read",
            plays: None,
            cites: JUDGED_CITES,
            run: a_judging_revision_whose_declarations_cannot_be_read,
        },
        Scenario {
            name: "a publish takes the named result",
            plays: None,
            cites: NAMED_CITES,
            run: a_publish_takes_the_named_result,
        },
        Scenario {
            name: "a named result that the store lacks refuses the version",
            plays: None,
            cites: NAMED_CITES,
            run: a_named_result_that_the_store_lacks_refuses_the_version,
        },
        Scenario {
            name: "a named result that does not count refuses the version",
            plays: None,
            cites: NAMED_CITES,
            run: a_named_result_that_does_not_count_refuses_the_version,
        },
        Scenario {
            name: "a named result that pushed no file refuses the version",
            plays: None,
            cites: NAMED_CITES,
            run: a_named_result_that_pushed_no_file_refuses_the_version,
        },
        Scenario {
            name: "a landing that names none publishes as before",
            plays: None,
            cites: NAMED_CITES,
            run: a_landing_that_names_none_publishes_as_before,
        },
        Scenario {
            name: "each provenance states the signer and an open executor",
            plays: None,
            cites: &[7, 11],
            run: each_provenance_states_the_signer_and_an_open_executor,
        },
    ]
}

/// The clauses each scenario of a channel's gate in the policy recorded
/// cites.
const GATE_CITES: &[u16] = &[61, 65, 136];

/// The clauses each scenario of the declarations at the judging revision
/// cites.
const JUDGED_CITES: &[u16] = &[57, 58, 65, 77];

/// The clauses each scenario of the signed results that a landing commit
/// names cites.
const NAMED_CITES: &[u16] = &[7, 11, 19, 20];

/// The clauses each scenario of the publish's link cites.
const LINK_CITES: &[u16] = &[7, 11, 78, 144];

/// The clauses each scenario of the policy a landing declares cites.
const POLICY_CITES: &[u16] = &[57, 58, 61, 65, 131, 136];

/// The world's two outputs, as the policy file declares them.
const OUTPUTS: [&str; 2] = ["site", "server"];

/// The version `head` takes: a feature since `v0.1.0`.
pub(crate) const VERSION: &str = "0.2.0";
pub(crate) const TAG: &str = "v0.2.0";

/// `revision` landed with a passing verdict of each output's task,
/// `<output>:make`, naming its build, each output built and passing, and
/// each build's cache
/// entry pushed before the landing, as a publish of it reads them
/// (a-host-pushes-only-the-cache-entries-of-its-own-tasks); the
/// verdicts.
pub(crate) fn passing(world: &FakeWorld, revision: &Revision) -> Vec<Verdict> {
    let verdicts = landed(world, revision);
    world.pushed(&verdicts);
    verdicts
}

/// `revision` landed as [`passing`] lands it, with no cache entry pushed;
/// the verdicts.
pub(crate) fn landed(world: &FakeWorld, revision: &Revision) -> Vec<Verdict> {
    let verdicts = tasks_passed(world, revision);
    world.land(revision, &verdicts);
    world.outputs(
        revision,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    verdicts
}

/// A passing verdict of each output's task, `<output>:make`, on its
/// build at `revision`, by the landing's signer, as the checks that made
/// them record it; not landed
/// (a-publish-with-verdicts-asks-the-build-seam-for-nothing).
pub(crate) fn tasks_passed(world: &FakeWorld, revision: &Revision) -> Vec<Verdict> {
    OUTPUTS
        .iter()
        .map(|o| {
            world.verdict(
                revision,
                &format!("{o}:make"),
                &build_of(o, revision),
                Outcome::Pass,
                MAKER,
            )
        })
        .collect()
}

/// `revision` landed as [`passing`] lands it, with a passing verdict of
/// each of `checks` on each output's build beside each output's task's,
/// and each build's cache entry pushed; the verdicts, the tasks' last.
pub(crate) fn passing_with(
    world: &FakeWorld,
    revision: &Revision,
    checks: &[&str],
) -> Vec<Verdict> {
    let mut verdicts: Vec<Verdict> = OUTPUTS
        .iter()
        .flat_map(|o| {
            checks.iter().map(move |check| {
                world.verdict(
                    revision,
                    check,
                    &build_of(o, revision),
                    Outcome::Pass,
                    LANDING,
                )
            })
        })
        .collect();
    verdicts.extend(tasks_passed(world, revision));
    world.land(revision, &verdicts);
    world.pushed(&verdicts);
    world.outputs(
        revision,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    verdicts
}

/// The one component's answer of a publish that answered.
pub(crate) fn one(answer: SeamResult<Publish>) -> SeamResult<Published> {
    let publish = answer?;
    assert_eq!(
        publish.components.len(),
        1,
        "the publish answered {} components: {publish:?}",
        publish.components.len()
    );
    publish
        .components
        .into_iter()
        .next()
        .expect("one component")
        .1
}

/// The one link the fake store holds beside `index`.
pub(crate) fn link_on(world: &FakeWorld, index: &Digest) -> Envelope {
    let links: Vec<Envelope> = ok(world.fakes.store.claims_of(index), "the index's claims")
        .into_iter()
        .filter(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == ClaimKind::Link))
        .collect();
    let [link] = <[Envelope; 1]>::try_from(links)
        .unwrap_or_else(|links| panic!("the index carries {} links", links.len()));
    link
}

/// The version a published answer names, and its index.
pub(crate) fn version_of(published: &Published) -> (&Version, &Digest) {
    match published {
        Published::Version { version, index, .. } => (version, index),
        Published::Unchanged { .. } | Published::Waiting { .. } => {
            panic!("no version: {published:?}")
        }
    }
}

fn refused(answer: SeamResult<Published>, asked: &str) -> timber_seams::Refusal {
    match answer {
        Err(SeamError::Refused(r)) => r,
        other => panic!("{asked} answered {other:?}, not refused"),
    }
}

/// Nothing was offered, packed or claimed: no write of the store, no pack
/// and no tag of the version in either history.
fn nothing_offered(world: &FakeWorld, case: &str) {
    assert_eq!(
        world.writes(),
        [],
        "{case}: the store was offered something"
    );
    assert_eq!(world.packs(), [], "{case}: an output was packed");
    for repo in [world.repo(), world.shared()] {
        assert_eq!(
            repo.tag_at(TAG),
            None,
            "{case}: the version's name was claimed"
        );
    }
}

fn a_landed_revision_published(world: &FakeWorld) {
    let verdicts = passing(world, &world.head);
    // The file writes a policy for layouts, which the index carries before
    // anything names it
    // (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim,
    // an-artifacts-name-points-at-its-versions-index).
    let required = vec![RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![NamedSigner {
            id: world.host.clone(),
            verified_by: "the host's key".into(),
            kinds: vec![ClaimKind::Provenance],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }],
        asked_of: AskedOf::Every,
    }];
    world.fakes.policy.require_at(
        &world.head,
        Audience::Layout,
        Required::Layout {
            claims: required.clone(),
            given: false,
            signers: vec![],
        },
    );
    let published = ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let Published::Version {
        component,
        version,
        tag,
        revision,
        index,
        artifacts,
        notes,
        ..
    } = &published
    else {
        panic!("the landed revision was not published: {published:?}")
    };
    assert_eq!(
        (component.as_str(), version.as_str(), tag.as_str()),
        ("repository", VERSION, TAG),
        "the version is not the one history derives"
    );
    assert_eq!(revision, &world.head);
    let notes = notes.as_ref().expect("the publish answered no notes");

    // The index names the version's artifacts, each at its one version,
    // the notes last.
    let store = &world.fakes.store;
    let Ok(Held::Manifest(Manifest::Index(meta))) = store.read(index) else {
        panic!("{index} holds no index")
    };
    assert_eq!((meta.component(), meta.version()), (component, version));
    // The index names the revision it was published from
    // (every-claim-names-its-revision-and-its-build,
    // an-artifacts-name-points-at-its-versions-index).
    assert_eq!(
        meta.revision(),
        Some(&world.head),
        "the index names no revision"
    );
    let named: Vec<&Digest> = meta.artifacts().iter().map(|a| &a.digest).collect();
    let answered: Vec<&Digest> = artifacts
        .iter()
        .map(|a| &a.digest)
        .chain(std::iter::once(&notes.digest))
        .collect();
    assert_eq!(named, answered, "the index names other artifacts");
    let mut ecosystems: Vec<&str> = meta
        .artifacts()
        .iter()
        .map(|a| {
            assert_eq!(a.meta.version(), version, "{a:?} carries another version");
            a.meta.ecosystem().as_str()
        })
        .collect();
    ecosystems.sort_unstable();
    assert_eq!(
        ecosystems,
        [FILE, IMAGE, NOTES],
        "two packages, one per ecosystem, and the notes"
    );

    // The notes, an artifact named by the component, whose one layer is
    // the notes rendered from the commits since the last release the
    // version is derived from: the head's feature
    // (the-version-is-derived-from-history-after-the-landing).
    let held = &meta.artifacts()[2];
    assert_eq!(held.meta.name().as_str(), component.as_str());
    let Ok(Held::Manifest(Manifest::Artifact { layers, .. })) = store.read(&notes.digest) else {
        panic!("{} holds no artifact", notes.digest)
    };
    assert_eq!(
        layers,
        std::slice::from_ref(&notes.bytes),
        "the notes hold other bytes"
    );
    let Ok(Held::Bytes(bytes)) = store.read(&notes.bytes) else {
        panic!("{} holds no bytes", notes.bytes)
    };
    assert_eq!(
        bytes,
        notes.text.as_bytes(),
        "the answer's notes are not the bytes the store holds"
    );
    // The repository keeps no template, so git-cliff's own default
    // renders them, dated the day of the tagged revision.
    let day = &DATE[..10];
    assert_eq!(
        notes.text,
        format!("## [{VERSION}] - {day}\n\n### 🚀 Features\n\n- The server answers\n"),
        "the notes are not the commits the version is derived from"
    );

    // Every artifact and its claims before the index, then the layout
    // policy on it, then its link, then the names: each artifact's by its
    // ecosystem, name and version, then the version's
    // (every-outputs-outcome-is-read-before-anything-is-offered,
    // an-artifacts-name-points-at-its-versions-index).
    let writes = world.writes();
    let indexes: Vec<usize> = (0..writes.len())
        .filter(|i| writes[*i].is_index())
        .collect();
    assert_eq!(
        indexes.len(),
        1,
        "the index was put {} times",
        indexes.len()
    );
    let at = indexes[0];
    assert_eq!(
        writes[..at]
            .iter()
            .filter(|w| matches!(w, Write::Attach { .. }))
            .count(),
        3,
        "the index was put before every artifact's claim and the notes': {writes:?}"
    );
    assert!(
        writes[..at]
            .iter()
            .all(|w| !matches!(w, Write::Name { .. })),
        "a name was moved before the index was put: {writes:?}"
    );
    let Some(Write::Attach { subject, envelope }) = writes.get(at + 1) else {
        panic!("the layout policy was not attached next to the index: {writes:?}")
    };
    let policy = Claim::from_envelope(envelope).expect("a claim of timber's form");
    // Beside the policy, the claim names its repository and its component.
    let mut body = layout_policy_body(&required);
    body["repository"] = serde_json::json!("https://github.com/acme/app");
    body["component"] = serde_json::json!(REPOSITORY_COMPONENT);
    assert_eq!(
        (subject, policy.kind, &policy.body),
        (index, ClaimKind::LayoutPolicy, &body),
        "another claim was attached next to the index"
    );
    let Some(Write::Attach { subject, envelope }) = writes.get(at + 2) else {
        panic!("the link was not attached after the layout policy: {writes:?}")
    };
    let link = Claim::from_envelope(envelope).expect("a claim of timber's form");
    assert_eq!(
        (subject, link.kind),
        (index, ClaimKind::Link),
        "another claim was attached after the layout policy"
    );
    let made: Vec<Write> = artifacts
        .iter()
        .map(|a| {
            assert_eq!(
                a.store_name,
                timber_seams::artifact_name(&a.ecosystem, &a.name, version),
                "an artifact's name is spelled otherwise"
            );
            a.store_name.clone()
        })
        .chain(std::iter::once(Name::new(TAG)))
        .map(|name| Write::Name {
            name,
            to: index.clone(),
            expected: None,
        })
        .collect();
    assert_eq!(
        &writes[at + 3..],
        made,
        "after the layout policy and the link, each artifact's name and then the version's were not made from nothing at the index, alone"
    );

    // One provenance per artifact, in the host's identity, about that
    // artifact, naming the revision and the build, the landing's
    // verdict carried as made
    // (timber-signs-only-what-its-own-party-observed,
    // every-claim-names-its-revision-and-its-build).
    for artifact in artifacts {
        let held = ok(store.claims_of(&artifact.digest), "claims-of");
        assert_eq!(held.len(), 1, "{} carries {held:?}", artifact.digest);
        let envelope = &held[0];
        assert_eq!(
            envelope.sole().map(|s| &s.signer),
            Some(&world.host),
            "signed by another"
        );
        let claim = Claim::from_envelope(envelope).expect("a claim of timber's form");
        assert_eq!(claim.kind, ClaimKind::Provenance);
        assert_eq!(claim.subject, artifact.digest, "about another digest");
        assert_eq!(claim.revision, world.head, "about another revision");
        let build = build_of(artifact.output.as_str(), &world.head);
        assert_eq!(claim.build.as_ref(), Some(&build), "about another build");
        let provenance = Provenance::of(&claim).expect("a provenance");
        let made = verdicts
            .iter()
            .find(|v| v.build == build)
            .expect("a verdict names the build");
        assert_eq!(provenance.carried.len(), 1, "{provenance:?}");
        let carried = &provenance.carried[0];
        assert_eq!(
            (&carried.envelope.payload, &carried.envelope.signatures),
            (&made.envelope.payload, &made.envelope.signatures),
            "the landing's verdict was not carried byte for byte"
        );
        assert_eq!(carried.found.seam, Seam::Landing);
        assert_eq!(artifact.claims.len(), 1);
        assert_eq!(artifact.claims[0].on, artifact.digest);
        assert_eq!(artifact.claims[0].envelope, envelope.digest());
    }

    // The notes' one provenance, in the host's identity, about the notes,
    // naming the revision and no build, carrying no verdict
    // (timber-signs-only-what-its-own-party-observed,
    // every-claim-names-its-revision-and-its-build).
    let held = ok(store.claims_of(&notes.digest), "claims-of the notes");
    assert_eq!(held.len(), 1, "the notes carry {held:?}");
    assert_eq!(held[0].sole().map(|s| &s.signer), Some(&world.host));
    let claim = Claim::from_envelope(&held[0]).expect("a claim of timber's form");
    assert_eq!(
        (claim.kind, &claim.subject, &claim.revision, &claim.build),
        (ClaimKind::Provenance, &notes.digest, &world.head, &None),
        "the notes' claim is another"
    );
    assert_eq!(Provenance::of(&claim), None, "the notes carry a verdict");
    assert_eq!(
        claim.body["buildDefinition"]["internalParameters"]["commits"],
        serde_json::json!([world.head.as_str()]),
        "the notes' claim names other commits"
    );
    assert_eq!(notes.claims.len(), 1);
    assert_eq!(notes.claims[0].envelope, held[0].digest());
    for call in world.fakes.signer.calls() {
        // A publish reads the signers that the policy lists and verifies the
        // results that it takes, which sign nothing; anything else that it
        // asks of the signer is a claim's signing.
        if matches!(call.op, SignerOp::Reads | SignerOp::Verify) {
            continue;
        }
        assert_eq!(call.op, SignerOp::Sign, "{call:?}");
        let kind = &call.given["claim"]["kind"];
        assert!(
            kind == "provenance" || kind == "layout_policy" || kind == "link",
            "the host signed a claim not its own to make: {kind}"
        );
    }

    // The name claimed at the revision in the shared history, before any
    // pack
    // (the-version-is-derived-and-claimed-before-anything-is-packed).
    assert_eq!(world.shared().tag_at(TAG).as_ref(), Some(&world.head));
    let packs = world.packs();
    assert_eq!(packs.len(), 2);
    for packing in &packs {
        assert_eq!(&packing.version, version);
        assert!(
            packing.shared_tags.iter().any(|t| t == TAG),
            "{} was packed before the name was claimed: {packing:?}",
            packing.ecosystem
        );
    }

    // The answer names every digest and where each claim is attached.
    let json = answer_json(&Ok::<_, SeamError>(published.clone()));
    let value = &json["value"];
    assert_eq!(value["index"], index.as_str());
    assert_eq!(value["version"], VERSION);
    for (i, artifact) in artifacts.iter().enumerate() {
        let answered = &value["artifacts"][i];
        assert_eq!(answered["digest"], artifact.digest.as_str());
        assert_eq!(answered["ecosystem"], artifact.ecosystem.as_str());
        assert_eq!(answered["name"], artifact.name.as_str());
        assert_eq!(answered["claims"][0]["on"], artifact.digest.as_str());
    }
    assert_eq!(value["notes"]["digest"], notes.digest.as_str());
    assert_eq!(value["notes"]["text"], notes.text.as_str());
    assert_eq!(
        value["notes"]["claims"][0]["envelope"],
        notes.claims[0].envelope.as_str()
    );

    // The record names the index, and each output and the notes as the index
    // names them, with the notes' text
    // (timbers-records-are-events-of-its-store-for-each-drive).
    let recorded = world.fakes.drive_store.publishes_recorded();
    let [recorded] = recorded.as_slice() else {
        panic!("one publish was recorded as {recorded:?}")
    };
    assert_eq!(&recorded.index, index, "the record names another index");
    assert_eq!(
        recorded.outputs,
        VersionOutput::all_of(&meta),
        "the record names other outputs than the index"
    );
    let kept = recorded.notes.as_ref().expect("the record keeps no notes");
    assert_eq!(
        (&kept.digest, &kept.text, kept.cut),
        (&notes.digest, &notes.text, false),
        "the record keeps other notes"
    );

    // Nothing else moved
    // (publish-offers-only-what-the-verdicts-name-and-moves-nothing).
    assert_eq!(world.chain_calls(), [], "a chain was asked");
    assert!(
        world.only_publishes_and_policies_recorded(),
        "the drive store recorded {:?}, not the publish and its policy alone",
        world.records_given()
    );
    assert_eq!(world.target_calls(), [], "a target was asked");
    assert_eq!(
        world.files_beside_git(),
        Vec::<std::path::PathBuf>::new(),
        "a record or copy file was written beside git"
    );
}

fn the_same_revision_again(world: &FakeWorld) {
    passing(world, &world.head);
    let ask = world.ask(&world.head);
    let first = ok(world.publish(&ask), "the first publish");
    let held = world.fakes.store.contents();
    let writes = world.writes().len();
    let asked = world.fakes.store.calls().len();
    let tags = (world.repo().tags(), world.shared().tags());
    let record = world.record();

    let second = ok(world.publish(&ask), "the second publish");
    assert_eq!(second, first, "the second publish answered otherwise");
    let notes = |p: &Publish| match p.components[0].1.as_ref() {
        Ok(Published::Version { notes, .. }) => notes.clone(),
        other => panic!("not published: {other:?}"),
    };
    assert!(
        notes(&first).is_some(),
        "the first publish carried no notes"
    );
    assert_eq!(notes(&second), notes(&first), "the notes changed");
    assert_eq!(
        &world.writes()[writes..],
        [],
        "the second publish wrote to the store"
    );
    assert_eq!(world.fakes.store.contents(), held, "the store changed");
    assert_eq!(
        (world.repo().tags(), world.shared().tags()),
        tags,
        "a tag moved"
    );
    assert_eq!(world.record(), record, "the host's record changed");

    // The name resolved first, past the landing's cache entries the
    // repeat renders again, and every read of the digest it named or of
    // the digests that index names
    // (every-act-resolves-a-name-to-a-digest-first).
    let (_, index) = version_of(first.components[0].1.as_ref().expect("published"));
    let calls: Vec<_> = world.fakes.store.calls()[asked..]
        .iter()
        .filter(|c| {
            c.op != timber_fakes::StoreOp::Resolve
                || !c.given["name"]
                    .as_str()
                    .is_some_and(|n| n.starts_with(CACHE))
        })
        .cloned()
        .collect();
    assert_eq!(calls[0].op, timber_fakes::StoreOp::Resolve, "{calls:?}");
    assert_eq!(calls[0].given["name"], TAG);
    let Ok(Held::Manifest(Manifest::Index(meta))) = world.fakes.store.read(index) else {
        panic!("{index} holds no index")
    };
    let mut known: Vec<&str> = meta.artifacts().iter().map(|a| a.digest.as_str()).collect();
    known.push(index.as_str());
    for call in calls.iter().filter(|c| c.op == timber_fakes::StoreOp::Read) {
        let read = call.given["digest"].as_str().expect("a digest");
        assert!(
            known.contains(&read),
            "the repeat read {read}, which the name does not resolve to"
        );
    }
}

fn a_revision_not_landed(world: &FakeWorld) {
    world.outputs(
        &world.head,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    match world.publish(&world.ask(&world.head)) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NotLanded {
                branch: world.main.clone(),
                revision: world.head.clone()
            },
            "the refusal names another branch or revision"
        ),
        other => panic!("a revision not landed answered {other:?}"),
    }
    let landing: Vec<_> = world
        .fakes
        .landing
        .calls()
        .into_iter()
        .map(|c| c.op)
        .collect();
    // Whether the branch makes versions at all is asked before the revision.
    assert_eq!(
        landing,
        [
            timber_fakes::LandingOp::DefaultBranch,
            timber_fakes::LandingOp::Landed
        ]
    );
    let fakes = &world.fakes;
    assert_eq!(
        world.asked(),
        landing.len(),
        "a seam but the landing was asked: store {:?}, build {:?}, signer {:?}, policy {:?}",
        fakes.store.calls(),
        fakes.build.calls(),
        fakes.signer.calls(),
        fakes.policy.calls()
    );
    assert_eq!(world.chain_calls(), [], "a chain was asked");
    assert_eq!(
        world.records_given(),
        ["refusal"],
        "the drive store did not record the refusal alone"
    );
    nothing_offered(world, "a revision not landed");
}

fn an_output_that_did_not_pass(world: &FakeWorld) {
    let server = || timber_seams::OutputName::new("server");
    let built = |w: &FakeWorld| build_of("server", &w.head);

    // On a landing with no verdicts, the server never built.
    world.land(&world.head, &[]);
    world.outputs(&world.head, &[("site", Outcome::Pass)]);
    let r = refused(
        one(world.publish(&world.ask(&world.head))),
        "an output unmade",
    );
    assert_eq!(
        r.why,
        Why::Unmade {
            outputs: vec![server()]
        }
    );
    nothing_offered(world, "an output unmade");

    // On a landing with no verdicts, the server's build failed.
    let failed = FakeWorld::new();
    failed.land(&failed.head, &[]);
    failed.outputs(
        &failed.head,
        &[("site", Outcome::Pass), ("server", Outcome::Fail)],
    );
    let r = refused(
        one(failed.publish(&failed.ask(&failed.head))),
        "a build that failed",
    );
    assert_eq!(
        r.why,
        Why::NotPassed {
            output: server(),
            build: built(&failed),
            outcome: Outcome::Fail
        }
    );
    assert_eq!(r.source.seam, Seam::Build);
    nothing_offered(&failed, "a build that failed");

    // Only a failing verdict is of the server's task.
    let judged = FakeWorld::new();
    let verdicts = [
        judged.verdict(
            &judged.head,
            "site:make",
            &build_of("site", &judged.head),
            Outcome::Pass,
            MAKER,
        ),
        judged.verdict(
            &judged.head,
            "server:make",
            &built(&judged),
            Outcome::Fail,
            MAKER,
        ),
    ];
    judged.land(&judged.head, &verdicts);
    judged.outputs(
        &judged.head,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    let r = refused(
        one(judged.publish(&judged.ask(&judged.head))),
        "a failing verdict",
    );
    assert_eq!(
        r.why,
        Why::NotPassed {
            output: server(),
            build: built(&judged),
            outcome: Outcome::Fail
        }
    );
    assert_eq!(r.source.seam, Seam::Landing);
    nothing_offered(&judged, "a failing verdict");
}

fn a_build_no_verdict_names(world: &FakeWorld) {
    world.land(
        &world.head,
        &[
            world.verdict(
                &world.head,
                "site:make",
                &build_of("site", &world.head),
                Outcome::Pass,
                MAKER,
            ),
            world.verdict(
                &world.head,
                "test",
                &build_of("server", &world.head),
                Outcome::Pass,
                LANDING,
            ),
        ],
    );
    world.outputs(
        &world.head,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    let r = refused(
        one(world.publish(&world.ask(&world.head))),
        "a build no verdict names",
    );
    assert_eq!(
        r.why,
        Why::Unchecked {
            output: timber_seams::OutputName::new("server"),
            task: Some(timber_seams::BuildTask::new("server:make")),
            checks: vec![
                timber_seams::Check::new("site:make"),
                timber_seams::Check::new("test")
            ],
        }
    );
    nothing_offered(world, "a build no verdict names");
}

/// A store over the fake that refuses every index it is given.
struct RefusingIndex(FakeStore);

/// A store over the fake that names every bytes it is given by another
/// digest.
struct Misnaming(FakeStore);

/// What `Misnaming` names every bytes by.
const NOT_THESE: &[u8] = b"not these bytes";

/// The store's operations handed to the fake, but for the puts each
/// wrapper answers its own way.
macro_rules! delegate {
    ($store:ident) => {
        impl Store for $store {
            fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
                self.put_bytes_as(bytes)
            }
            fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
                self.put_artifact_as(manifest)
            }
            fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
                self.0.put_copy(manifest, digest)
            }
            fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
                self.0.attach(subject, attestation)
            }
            fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
                self.0.claims_of(digest)
            }
            fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
                self.0.name(name, to, expected)
            }
            fn resolve(&self, name: &Name) -> SeamResult<Digest> {
                self.0.resolve(name)
            }
            fn read(&self, digest: &Digest) -> SeamResult<Held> {
                self.0.read(digest)
            }
            fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
                self.0.bytes_of(digest)
            }
            fn versions(
                &self,
                ecosystem: &timber_seams::Ecosystem,
                name: &timber_seams::EcosystemName,
            ) -> SeamResult<Vec<timber_seams::Version>> {
                self.0.versions(ecosystem, name)
            }
            fn cache_entries(
                &self,
            ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
                self.0.cache_entries()
            }
            fn remove_cache_entry(
                &self,
                build: &timber_seams::BuildId,
                listed: &timber_seams::Pushed,
            ) -> SeamResult<()> {
                self.0.remove_cache_entry(build, listed)
            }
        }
    };
}

delegate!(RefusingIndex);
delegate!(Misnaming);

impl RefusingIndex {
    fn put_bytes_as(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.0.put_bytes(bytes)
    }

    fn put_artifact_as(&self, manifest: &Manifest) -> SeamResult<Put> {
        match manifest {
            Manifest::Index(_) => Err(SeamError::refused(
                &Source::new(Seam::Store, PROFILE),
                Why::Said,
                Some("the index is refused".into()),
            )),
            Manifest::Artifact { .. } => self.0.put_artifact(manifest),
        }
    }
}

impl Misnaming {
    fn put_bytes_as(&self, bytes: &[u8]) -> SeamResult<Put> {
        let put = self.0.put_bytes(bytes)?;
        Ok(Put {
            digest: Digest::of(NOT_THESE),
            ..put
        })
    }

    fn put_artifact_as(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.0.put_artifact(manifest)
    }
}

/// `world`'s publish of its head over its seams with `store` bound in the
/// fake store's place.
fn over(world: &FakeWorld, store: Box<dyn Store>) -> SeamResult<Published> {
    let mut seams = world.seams();
    seams.store = store;
    let history = world.history();
    one(publish(&seams, &history, &world.ask(&world.head)))
}

fn a_publish_that_stops_before_its_index(world: &FakeWorld) {
    passing(world, &world.head);
    let answer = over(world, Box::new(RefusingIndex(world.fakes.store.clone())));
    let r = refused(answer, "a publish whose index is refused");
    assert_eq!(r.said.as_deref(), Some("the index is refused"));
    let held = world.fakes.store.contents().held;
    assert!(
        held.values()
            .any(|h| matches!(h, Held::Manifest(Manifest::Artifact { .. }))),
        "no artifact was put before the index"
    );
    assert!(
        !held
            .values()
            .any(|h| matches!(h, Held::Manifest(Manifest::Index(_)))),
        "an index is held"
    );
    match world.fakes.store.resolve(&Name::new(TAG)) {
        Err(SeamError::Absent(_)) => {}
        other => panic!("the version's name names {other:?}"),
    }
    assert_eq!(world.record(), [], "the host recorded a version");
}

fn a_store_that_names_bytes_wrongly(world: &FakeWorld) {
    passing(world, &world.head);
    let names = world.fakes.store.contents().names;
    let answer = over(world, Box::new(Misnaming(world.fakes.store.clone())));
    let r = refused(answer, "a publish to a store that names bytes wrongly");
    let Some(Write::Bytes(expected)) = world.writes().into_iter().next() else {
        panic!("no bytes were put")
    };
    assert_eq!(
        r.why,
        Why::OtherBytes {
            expected,
            answered: Digest::of(NOT_THESE)
        },
        "the refusal names other digests"
    );
    assert!(
        !world.writes().iter().any(Write::is_index),
        "an index was put"
    );
    assert_eq!(world.fakes.store.contents().names, names, "a name moved");
}

fn a_repeat_that_packs_differently(world: &FakeWorld) {
    passing(world, &world.head);
    let ask = world.ask(&world.head);
    let first = ok(one(world.publish(&ask)), "the first publish");
    let (_, index) = version_of(&first);
    let Published::Version { artifacts, .. } = &first else {
        unreachable!()
    };
    let site = artifacts
        .iter()
        .find(|a| a.ecosystem.as_str() == FILE)
        .expect("the site was published");
    world.fakes.projections[&Ecosystem::new(FILE)].unsteady();
    let writes = world.writes().len();

    let r = refused(one(world.publish(&ask)), "a repeat that packs differently");
    let Why::Differed {
        artifact,
        first: held,
        now,
    } = &r.why
    else {
        panic!("the repeat was refused for {:?}", r.why)
    };
    assert_eq!(
        (artifact.ecosystem(), artifact.name()),
        (&Ecosystem::new(FILE), &EcosystemName::new("site")),
        "the refusal names another artifact"
    );
    assert_eq!(
        held.as_ref(),
        Some(&site.bytes),
        "the first digest is not named"
    );
    assert_ne!(now, &site.bytes, "the digest packed now is the first");
    assert_eq!(
        &world.writes()[writes..],
        [],
        "the repeat wrote to the store"
    );
    assert_eq!(
        world.fakes.store.resolve(&Name::new(TAG)).as_ref(),
        Ok(index),
        "the version's name left the first index"
    );
}

fn channels_declared_or_not(world: &FakeWorld) {
    let declared = FakeWorld::new();
    for w in [world, &declared] {
        passing(w, &w.head);
    }
    declared.fakes.policy.require(
        Audience::Channel(ChannelId::new(None, ChannelName::new(crate::world::STABLE))),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
    let plain = ok(world.publish(&world.ask(&world.head)), "the publish");
    let with = ok(
        declared.publish(&declared.ask(&declared.head)),
        "the publish where a channel is declared",
    );
    assert_eq!(
        with.components, plain.components,
        "declaring a channel changed what a publish answers of its components"
    );
    fn channels(publish: &Publish) -> Result<Vec<PolicyChannel>, &SeamError> {
        publish.policy.as_ref().map(|p| p.channels.clone())
    }
    assert_eq!(
        channels(&plain),
        Ok(vec![]),
        "the policy of a world that declares no channel names one"
    );
    assert_eq!(
        channels(&with),
        Ok(vec![PolicyChannel {
            component: ComponentName::new(REPOSITORY_COMPONENT),
            channel: ChannelName::new(crate::world::STABLE),
            promotes_from: None,
            after: vec![],
            policy: Some(PromotionPolicy::Manual),
            require: vec![],
            approvers: vec![],
            followers_see: vec![],
        }]),
        "the policy of a world that declares a channel does not name it"
    );
    for (w, case) in [(world, "no channel"), (&declared, "a channel declared")] {
        assert_eq!(w.chain_calls(), [], "{case}: a chain was asked");
        assert!(
            w.only_publishes_and_policies_recorded(),
            "{case}: the drive store recorded {:?}, not the publish and its policy alone",
            w.records_given()
        );
        assert_eq!(w.target_calls(), [], "{case}: a target was asked");
    }
}

fn attestations_beside_their_digest(world: &FakeWorld) {
    passing(world, &world.head);
    ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let store = &world.fakes.store;
    let signed: Vec<Envelope> = world
        .fakes
        .signer
        .calls()
        .into_iter()
        .filter(|c| c.op == SignerOp::Sign)
        .filter_map(|c| c.answer.ok())
        .map(|e| e.as_str().expect("a text").parse().expect("an envelope"))
        .collect();
    assert_eq!(
        signed.len(),
        4,
        "one claim per artifact, the notes among them, and the link"
    );
    for envelope in &signed {
        let subject = Claim::from_envelope(envelope)
            .expect("a claim of timber's form")
            .subject;
        assert!(
            ok(store.claims_of(&subject), "claims-of").contains(envelope),
            "a claim is not held beside {subject}"
        );
    }
    for write in world.writes() {
        if let Write::Attach { subject, envelope } = write {
            assert_eq!(
                Claim::from_envelope(&envelope).map(|c| c.subject),
                Some(subject.clone()),
                "a claim was attached beside another digest"
            );
        }
    }
    // The record keeps no envelope but the link, byte for byte the one
    // beside the index (timbers-records-are-events-of-its-store-for-each-drive).
    for (path, bytes, _) in world.record() {
        let publish: timber_seams::Publish =
            serde_json::from_slice(&bytes).expect("a publish reads back");
        assert_eq!(
            publish.link.as_ref(),
            Some(&link_on(world, &publish.index)),
            "{} keeps another link than the index carries",
            path.display()
        );
        let text = serde_json::to_string(&timber_seams::Publish {
            link: None,
            ..publish
        })
        .expect("a publish is plain data");
        for envelope in &signed {
            assert!(
                !text.contains(envelope.digest().as_str()) && !text.contains("signature"),
                "{} keeps a claim apart from its digest",
                path.display()
            );
        }
    }
}

/// A projection over another that, at each render of cache entries,
/// keeps the build identities rendered and how many operations the build
/// had been asked by then.
struct Filling {
    inner: Box<dyn Projection>,
    build: FakeBuild,
    seen: Rc<RefCell<Vec<(Vec<BuildId>, usize)>>>,
}

impl Projection for Filling {
    fn pack(
        &self,
        output: &Output,
        at: &BuildId,
        version: Option<&PackAt<'_>>,
    ) -> SeamResult<Packed> {
        self.inner.pack(output, at, version)
    }

    fn render(&self, contents: Contents<'_>, at: &str) -> SeamResult<Rendered> {
        if let Contents::CacheEntries(entries) = contents {
            let builds = entries.iter().map(|e| e.build.clone()).collect();
            self.seen
                .borrow_mut()
                .push((builds, self.build.calls().len()));
        }
        self.inner.render(contents, at)
    }

    fn serve(&self, layout: &Layout, request: &Request, miss: Miss<'_>) -> SeamResult<Response> {
        self.inner.serve(layout, request, miss)
    }

    fn pinned(&self, checkout: &str) -> SeamResult<Vec<Pin>> {
        self.inner.pinned(checkout)
    }

    fn requires(&self, held: &Artifact) -> SeamResult<Vec<Requirement>> {
        self.inner.requires(held)
    }

    fn satisfying(&self, range: &Range, versions: &[Version]) -> SeamResult<Vec<Version>> {
        self.inner.satisfying(range, versions)
    }

    fn fetch(&self, upstream: &Upstream, pin: &Pinned) -> SeamResult<Fetched> {
        self.inner.fetch(upstream, pin)
    }
}

fn s1_with_the_outputs_read_from_the_cache(world: &FakeWorld) {
    passing(world, &world.head);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut seams = world.seams();
    for ecosystem in world.fakes.projections.keys() {
        let inner = seams
            .projections
            .remove(ecosystem)
            .expect("the world binds each ecosystem");
        seams.projections.insert(
            ecosystem.clone(),
            Box::new(Filling {
                inner,
                build: world.fakes.build.clone(),
                seen: seen.clone(),
            }),
        );
    }
    let history = world.history();
    let published = ok(
        one(publish(&seams, &history, &world.ask(&world.head))),
        "the publish",
    );

    // Every passing verdict's entry rendered by every projection, each
    // before a restore of any: before the version's name is claimed, and
    // again before the pack.
    let seen = seen.borrow();
    let mut asked: Vec<usize> = seen.iter().map(|(_, asked)| *asked).collect();
    asked.dedup();
    assert_eq!(
        asked,
        [0, OUTPUTS.len()],
        "the entries were not all rendered before each restore of the outputs"
    );
    let mut rendered: Vec<BuildId> = Vec::new();
    for (builds, _) in seen.iter() {
        rendered.extend(builds.iter().cloned());
    }
    rendered.sort();
    let mut expected: Vec<BuildId> = Vec::new();
    for _ in world.fakes.projections.keys() {
        for _ in 0..2 {
            expected.extend(OUTPUTS.iter().map(|o| build_of(o, &world.head)));
        }
    }
    expected.sort();
    assert_eq!(
        rendered, expected,
        "the entries rendered are not the landing's passing builds, twice per projection"
    );

    // The version offered, and the answer naming every digest
    // (publish-offers-only-what-the-verdicts-name-and-moves-nothing,
    // every-outputs-outcome-is-read-before-anything-is-offered).
    let (version, index) = version_of(&published);
    assert_eq!(version.as_str(), VERSION);
    let Published::Version { artifacts, .. } = &published else {
        unreachable!()
    };
    assert_eq!(artifacts.len(), OUTPUTS.len(), "{artifacts:?}");
    let json = answer_json(&Ok::<_, SeamError>(published.clone()));
    assert_eq!(json["value"]["index"], index.as_str());
    for (i, artifact) in artifacts.iter().enumerate() {
        assert_eq!(
            json["value"]["artifacts"][i]["digest"],
            artifact.digest.as_str()
        );
    }
}

fn an_entry_missing_from_the_store(world: &FakeWorld) {
    let verdicts = landed(world, &world.head);
    let site = build_of("site", &world.head);
    let held: Vec<Verdict> = verdicts
        .iter()
        .filter(|v| v.build == site)
        .cloned()
        .collect();
    world.pushed(&held);
    // The server's pass names a file that the store never took.
    let server = build_of("server", &world.head);
    world.names_file(&server, &Digest::of(b"never pushed"));
    let r = refused(
        one(world.publish(&world.ask(&world.head))),
        "a publish whose entry the store lacks",
    );
    assert_eq!(
        r.why,
        Why::NotInStore {
            output: OutputName::new("server"),
            build: build_of("server", &world.head),
        },
        "the refusal names another output or build"
    );
    assert_eq!(r.source.seam, Seam::Store);
    nothing_offered(world, "an entry missing from the store");
}

/// The landing's remote's words, once the world's landing is cut off.
const UNREACHABLE: &str = "fatal: unable to access 'https://forge.example/o/r.git/': \
                           Could not resolve host: forge.example\n";

/// A revision the landing answers not landed from its copy, because it
/// landed after the copy was fetched, is refused naming the branch, the
/// revision, the copy's time and the remote's words, saying to ask
/// again, before any seam but the landing is asked
/// (publish-refuses-a-revision-that-has-not-landed,
/// absent-refused-and-unreadable-are-three-answers).
fn a_revision_not_landed_as_last_fetched(world: &FakeWorld) {
    let landing = &world.fakes.landing;
    ok(
        timber_seams::Landing::landed(landing, &world.main, &world.head),
        "the landing's first read",
    );
    passing(world, &world.head);
    landing.unreachable(UNREACHABLE);

    let r = refused(
        one(world.publish(&world.ask(&world.head))),
        "a publish of a revision not landed as last fetched",
    );
    let Why::NotLandedAsFetched {
        branch,
        revision,
        fetched,
    } = &r.why
    else {
        panic!("the refusal is not one as last fetched: {}", r.why)
    };
    assert_eq!(
        (branch, revision),
        (&world.main, &world.head),
        "the refusal names another branch or revision"
    );
    assert_eq!(
        *fetched,
        timber_fakes::NOW,
        "the refusal names {fetched}, not when the copy was fetched by the fakes' clock"
    );
    assert_eq!(
        r.said.as_deref(),
        Some(UNREACHABLE),
        "the refusal did not carry the remote's words unchanged"
    );
    assert!(
        r.why.to_string().contains("ask again"),
        "the refusal does not say to ask again: {}",
        r.why
    );
    let landing = world.fakes.landing.calls().len();
    assert_eq!(
        world.asked(),
        landing,
        "a seam but the landing was asked: store {:?}, build {:?}, signer {:?}, policy {:?}",
        world.fakes.store.calls(),
        world.fakes.build.calls(),
        world.fakes.signer.calls(),
        world.fakes.policy.calls()
    );
    nothing_offered(world, "a revision not landed as last fetched");
}

/// A revision the landing answers landed from its copy is published as
/// in a world alike whose landing answers from itself
/// (publish-refuses-a-revision-that-has-not-landed,
/// absent-refused-and-unreadable-are-three-answers).
fn a_revision_landed_as_last_fetched(world: &FakeWorld) {
    passing(world, &world.head);
    let landing = &world.fakes.landing;
    ok(
        timber_seams::Landing::landed(landing, &world.main, &world.head),
        "the landing's first read",
    );
    landing.unreachable(UNREACHABLE);
    let from_copy = world.publish(&world.ask(&world.head));
    // What a commit says of its results is in the commit, so that answer
    // names no copy; nor does which branch is the default one.
    let read: Vec<_> = landing
        .calls()
        .into_iter()
        .skip(1)
        .filter(|c| {
            use timber_fakes::LandingOp::{DefaultBranch, ResultsOf};
            !matches!(c.op, DefaultBranch | ResultsOf)
        })
        .map(|c| c.answer.map(|a| a["read"].clone()))
        .collect();
    assert!(
        !read.is_empty()
            && read
                .iter()
                .all(|r| r.as_ref().is_ok_and(|r| r["kept"]["said"] == UNREACHABLE)),
        "the publish was not answered from the landing's copy: {read:?}"
    );

    let alike = FakeWorld::new();
    assert_eq!(alike.head, world.head, "the world alike has another head");
    passing(&alike, &alike.head);
    let from_remote = alike.publish(&alike.ask(&alike.head));
    assert_eq!(
        answer_json(&from_copy),
        answer_json(&from_remote),
        "a revision landed as last fetched was published otherwise than one landed on the remote"
    );
    assert!(from_copy.is_ok(), "{from_copy:?}");
    assert_eq!(
        world.writes(),
        alike.writes(),
        "the store was offered otherwise"
    );
}

/// The root the world's repository publishes under first, and the one it
/// moves to.
pub(crate) fn app() -> timber_core::RepositoryName {
    timber_core::RepositoryName {
        owner: "acme".into(),
        name: "app".into(),
    }
}

pub(crate) fn site() -> timber_core::RepositoryName {
    timber_core::RepositoryName {
        owner: "acme".into(),
        name: "site".into(),
    }
}

/// What a moved world's first publish found and did: the move, the
/// indexes of `0.1.0` and `0.2.0` published before it, the claim at
/// `stable`'s head before it, and the publish's answer.
pub(crate) struct Carried {
    pub moved: crate::world::Move,
    pub indexes: (Digest, Digest),
    pub head_left: Digest,
    pub publish: Publish,
}

/// The world published under `acme/app`, `start` as `0.1.0` and `head`
/// as `0.2.0`, each index carrying the gate's test and the rebuild
/// signer's matching rebuild, and `stable` promoted to `0.1.0`; then moved
/// to `acme/site`, and a revision grown since landed with no verdicts under a
/// policy that lists no signer of results, so its publish builds it, and
/// published, which carries the history
/// (the-version-is-derived-and-claimed-before-anything-is-packed,
/// every-record-is-readable-with-no-timber-process-running,
/// a-promotion-is-appended-only-after-its-predecessor-is-the-head).
pub(crate) fn carried(world: &FakeWorld) -> Carried {
    world.root_at(&app());
    let mut indexes = Vec::new();
    for revision in [&world.start, &world.head] {
        passing(world, revision);
        let published = ok(one(world.publish(&world.ask(revision))), "the publish");
        let Published::Version { index, .. } = published else {
            panic!("{revision} was not published: {published:?}")
        };
        world.attach_tested(crate::world::GATE, &index, revision);
        world.attach_rebuild(crate::world::REBUILDER, &index, revision, true);
        indexes.push(index);
    }
    world.channel_policy(crate::world::STABLE, true, None);
    let head_left = match world.promote(&world.promote_ask(
        crate::world::STABLE,
        timber_core::To::Version(Version::new("0.1.0")),
    )) {
        Ok(timber_core::Promoted::Moved { claim, .. }) => claim,
        other => panic!("stable's promotion under acme/app answered {other:?}"),
    };

    let moved = world.move_to(&app(), &site());
    let grown = world.grow();
    world.land(&grown, &[]);
    world.fakes.policy.makers(&[]);
    world.outputs(
        &grown,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    let publish = ok(
        world.publish(&world.ask(&grown)),
        "the publish after the move",
    );
    Carried {
        moved,
        indexes: (indexes[0].clone(), indexes[1].clone()),
        head_left,
        publish,
    }
}

/// The roots the record of claimed versions names at `revision`.
fn record(world: &FakeWorld, revision: &Revision) -> Vec<timber_core::RepositoryName> {
    let landed = ok(
        timber_core::Landed::check(&world.fakes.landing, &world.main, revision),
        "the landing",
    );
    ok(world.history().roots(&landed), "the record's roots")
}

fn a_moved_repositorys_first_publish_carries_its_history(world: &FakeWorld) {
    let Carried {
        moved,
        indexes,
        head_left,
        publish,
    } = carried(world);
    let Some(timber_core::carry::Rooted::Carried(carried)) = &publish.rooted else {
        panic!("the first publish after the move carried nothing: {publish:?}")
    };
    assert_eq!((&carried.from, &carried.to), (&app(), &site()));
    let versions: Vec<(&str, timber_core::carry::VersionCarried)> = carried
        .versions
        .iter()
        .map(|v| (v.name.as_str(), v.carried))
        .collect();
    assert_eq!(
        versions,
        [
            ("v0.1.0", timber_core::carry::VersionCarried::Copied),
            ("v0.2.0", timber_core::carry::VersionCarried::Copied)
        ],
        "the versions the record claims were not carried"
    );
    let stable = ChannelId::new(None, ChannelName::new(crate::world::STABLE));
    assert_eq!(carried.channels.len(), 1, "{carried:?}");
    assert_eq!(carried.channels[0].channel, stable);
    assert_eq!(carried.channels[0].head, head_left);

    for (version, index) in [("v0.1.0", &indexes.0), ("v0.2.0", &indexes.1)] {
        assert_eq!(
            ok(
                moved.store.resolve(&Name::new(version)),
                "resolve at acme/site"
            ),
            *index,
            "{version} is not at its index at acme/site"
        );
        assert_eq!(
            ok(moved.store.claims_of(index), "the claims at acme/site"),
            ok(moved.left.claims_of(index), "the claims at acme/app"),
            "{version}'s claims were not carried with it"
        );
    }
    assert!(
        ok(moved.store.claims_of(&indexes.0), "the claims at acme/site")
            .iter()
            .any(|e| e.digest() == head_left),
        "stable's promotion was not carried beside its index"
    );
    assert_eq!(
        ok(
            moved.store.resolve(&timber_seams::channel_name(&stable)),
            "resolve stable at acme/site"
        ),
        indexes.0,
        "stable's name at acme/site is not at its head"
    );
    let mark = ok(
        moved.left.resolve(&timber_seams::moved_name()),
        "the mark at acme/app",
    );
    let Held::Bytes(bytes) = ok(moved.left.read(&mark), "the mark's bytes") else {
        panic!("the mark at acme/app holds no bytes")
    };
    assert_eq!(
        timber_seams::MovedTo::of_bytes(&bytes).map(|m| m.to),
        Some(site()),
        "the mark at acme/app does not name acme/site"
    );
    let grown = &publish.components[0];
    assert!(
        matches!(&grown.1, Ok(Published::Version { version, .. }) if version.as_str() == "0.3.0"),
        "the revision after the move was not published: {grown:?}"
    );
    assert!(
        moved.store.resolve(&Name::new("v0.3.0")).is_ok()
            && moved.left.resolve(&Name::new("v0.3.0")).is_err(),
        "0.3.0 was not published at acme/site alone"
    );
    let landed_at = world.repo().head();
    assert_eq!(record(world, &landed_at), [app(), site()]);
}

fn a_publish_under_a_root_left_is_refused(world: &FakeWorld) {
    world.root_at(&site());
    let web = timber_core::RepositoryName {
        owner: "acme".into(),
        name: "web".into(),
    };
    let mark = ok(
        world
            .fakes
            .store
            .put_bytes(&timber_seams::MovedTo { to: web.clone() }.to_bytes()),
        "the mark's bytes",
    )
    .digest;
    ok(
        world
            .fakes
            .store
            .name(&timber_seams::moved_name(), &mark, None),
        "the mark",
    );
    passing(world, &world.head);
    let writes = world.writes().len();

    let answer = world.publish(&world.ask(&world.head));
    match answer {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::RootMoved {
                from: site(),
                to: web,
            },
            "the refusal does not name where the root went"
        ),
        other => panic!("a publish under a root left answered {other:?}"),
    }
    assert_eq!(world.writes().len(), writes, "the store was written");
    assert!(world.build_calls().is_empty(), "the build was asked");
    assert_eq!(world.shared().tag_at(TAG), None, "{TAG} was claimed");
    assert_eq!(record(world, &world.head), [], "the record was written");
}

/// The installation `srv` of the world's one component, following `beta`
/// and applied by the repository's CI service `github-actions`.
fn srv() -> DeclaredInstallation {
    DeclaredInstallation {
        name: InstallationName::new("srv"),
        channel: ChannelId::new(None, ChannelName::new("beta")),
        waits: false,
        approvers: vec![],
        target: None,
        applied_by: Some(AppliedBy::Ci("github-actions".into())),
        setup: vec![],
        address: None,
        agents: AgentRules::default(),
    }
}

/// [`srv`] as a declared policy names it.
fn srv_named() -> PolicyInstallation {
    PolicyInstallation {
        component: ComponentName::new(REPOSITORY_COMPONENT),
        installation: InstallationName::new("srv"),
        channel: ChannelName::new("beta"),
        applied_by: Some(AppliedBy::Ci("github-actions".into())),
        machine: None,
        address: None,
        agents: AgentRules::default(),
    }
}

/// The publish's policy, unreadable with `words`, or the scenario fails
/// naming `case`.
fn policy_unreadable(publish: &Publish, words: &str, seam: Seam, case: &str) {
    match &publish.policy {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.said.as_deref(), Some(words), "{case}: {u:?}");
            assert_eq!(u.source.seam, seam, "{case}: {u:?}");
        }
        other => panic!("{case} answered {other:?}"),
    }
}

/// A landing whose policy declares `srv` following `beta` and applied by
/// the CI service `github-actions`, and names the kind `timber/publish` to
/// start its publish, published: the drive store records the
/// policy before the version's publish, and the answer names it
/// (timbers-records-are-events-of-its-store-for-each-drive).
fn a_landings_policy_recorded(world: &FakeWorld) {
    passing(world, &world.head);
    world.fakes.policy.declares_at(&world.head, srv());
    let kind = StartedBy::Kind("timber/publish".into());
    world.fakes.policy.releases_at(
        &world.head,
        ReleaseBinding {
            publish: Some(kind.clone()),
            codebuild: None,
        },
    );
    let publish = ok(world.publish(&world.ask(&world.head)), "the publish");
    let policy = DeclaredPolicy {
        branch: world.main.clone(),
        revision: world.head.clone(),
        installations: vec![srv_named()],
        channels: vec![],
        publish: Some(kind),
        waits: vec![],
    };
    assert_eq!(
        world.records_given(),
        ["policy", "publish"],
        "the policy was not recorded before the version's publish"
    );
    assert_eq!(
        world.fakes.drive_store.policies_recorded(),
        std::slice::from_ref(&policy),
        "the drive store holds another policy than the landing's"
    );
    assert_eq!(
        publish.policy,
        Ok(policy),
        "the publish's answer names another policy"
    );
    assert!(
        matches!(
            &publish.components[..],
            [(_, Ok(Published::Version { .. }))]
        ),
        "the version was not published: {publish:?}"
    );
    assert_eq!(world.target_calls(), [], "a target was asked");
}

/// In a repository declaring `lib` and `app`, a revision that touched
/// neither since its last release, whose policy declares `srv` of `lib`,
/// published: every component unchanged, and the drive store holds the
/// policy. The repository's one undeclared component covers every path,
/// so the scenario runs over a world of two components of its own.
fn a_landing_that_touched_no_component(_: &FakeWorld) {
    let world = &FakeWorld::two_components();
    world.repo().tag("lib-v0.2.0", &world.head);
    let docs = world
        .repo()
        .commit(&[("README.md", "a readme\n")], "docs: a readme");
    world.repo().push();
    world.land(&docs, &[]);
    let srv = DeclaredInstallation {
        channel: ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta")),
        ..srv()
    };
    world.fakes.policy.declares_at(&docs, srv);
    let publish = ok(world.publish(&world.ask(&docs)), "the publish");
    assert!(
        publish
            .components
            .iter()
            .all(|(_, answer)| matches!(answer, Ok(Published::Unchanged { .. }))),
        "a component was not unchanged: {publish:?}"
    );
    let held = world.fakes.drive_store.policies_recorded();
    assert_eq!(held.len(), 1, "the drive store holds {held:?}");
    assert_eq!(held[0].revision, docs, "the policy names another revision");
    assert_eq!(
        held[0].installations,
        [PolicyInstallation {
            component: ComponentName::new("lib"),
            ..srv_named()
        }]
    );
    assert_eq!(publish.policy, Ok(held[0].clone()));
}

/// The policy's installations and its channels unreadable with `bad table`
/// each time they are asked, as one broken table leaves both: the version is
/// published, the policy answers unreadable with those words, and the
/// drive store holds no policy and no refusal
/// (absent-refused-and-unreadable-are-three-answers).
fn a_policy_that_cannot_be_read(world: &FakeWorld) {
    passing(world, &world.head);
    for op in [PolicyOp::Channels, PolicyOp::Installations] {
        world.fakes.policy.fault(
            op,
            Fault::Unreadable("bad table".into()),
            Times::UntilHealed,
        );
    }
    let publish = ok(world.publish(&world.ask(&world.head)), "the publish");
    assert!(
        matches!(
            &publish.components[..],
            [(_, Ok(Published::Version { .. }))]
        ),
        "the version was not published: {publish:?}"
    );
    policy_unreadable(
        &publish,
        "bad table",
        Seam::Policy,
        "a policy that cannot be read",
    );
    assert_eq!(world.fakes.drive_store.policies_recorded(), []);
    assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
    assert_eq!(world.records_given(), ["publish"]);
}

/// The drive store's record of a policy unreadable with `disk full`: the
/// version is published and its publish recorded, and the policy answers
/// unreadable with those words.
fn a_policy_the_drive_store_cannot_hold(world: &FakeWorld) {
    passing(world, &world.head);
    world.fakes.drive_store.fault_recording(
        Recording::Policy,
        Fault::Unreadable("disk full".into()),
        Times::UntilHealed,
    );
    let publish = ok(world.publish(&world.ask(&world.head)), "the publish");
    assert!(
        matches!(
            &publish.components[..],
            [(_, Ok(Published::Version { .. }))]
        ),
        "the version was not published: {publish:?}"
    );
    policy_unreadable(
        &publish,
        "disk full",
        Seam::DriveStore,
        "a policy the drive store cannot hold",
    );
    let published = world.fakes.drive_store.publishes_recorded();
    assert_eq!(published.len(), 1, "the drive store holds {published:?}");
    assert_eq!(published[0].version, Version::new(VERSION));
    assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
}

/// A revision the branch has not landed, published: the policy is asked
/// nothing, and the drive store records the publish's refusal and no policy.
fn a_revision_not_landed_records_no_policy(world: &FakeWorld) {
    world.outputs(
        &world.head,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    assert!(
        matches!(
            world.publish(&world.ask(&world.head)),
            Err(SeamError::Refused(_))
        ),
        "a revision not landed was published"
    );
    assert_eq!(world.fakes.policy.calls(), [], "the policy was asked");
    assert_eq!(world.fakes.drive_store.policies_recorded(), []);
    assert_eq!(world.records_given(), ["refusal"]);
}

/// A signer listed by a key, which may make claims of `kind`.
fn keyed(id: &str, kind: ClaimKind) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: vec![kind],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// A claim of `kind`, of `check` where it names one, that `signer` alone
/// may make, asked of every artifact.
fn required_of(kind: ClaimKind, check: Option<&str>, signer: &str) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: check.map(Check::new),
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![keyed(signer, kind)],
        asked_of: AskedOf::Every,
    }
}

/// The world's acceptance requiring a verdict of `test` from the landing,
/// its `beta` auto and its `stable` manual, bound to `beta`, requiring a
/// review from `qa` and naming [`crate::world::CASEY`] as its approver,
/// published: the drive store records the policy before the version's publish,
/// each channel with its gate in the gate's words, the claims each version
/// requires first, and its approvers as the team its policy names
/// (a-stores-gate-records-use-the-gates-words,
/// every-gate-names-its-approvers-as-members).
fn a_landings_gates_recorded(world: &FakeWorld) {
    passing(world, &world.head);
    let channel = |name: &str| ChannelId::new(None, ChannelName::new(name));
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![required_of(ClaimKind::Verdict, Some("test"), LANDING)],
        },
    );
    world.fakes.policy.require(
        Audience::Channel(channel("beta")),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![crate::world::casey()]),
        },
    );
    world.fakes.policy.auto(&channel("beta"), false);
    world.fakes.policy.require(
        Audience::Channel(channel(crate::world::STABLE)),
        Required::Channel {
            claims: vec![required_of(ClaimKind::Review, None, "qa")],
            promotes_from: Some(ChannelName::new("beta")),
            promoted_by: vec![],
            approvers: Approvers::Named(vec![Team::new("@release")]),
        },
    );
    let publish = ok(world.publish(&world.ask(&world.head)), "the publish");
    assert_eq!(
        world.records_given(),
        ["policy", "publish"],
        "the policy was not recorded before the version's publish"
    );
    let verdict = PolicyClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new("test")),
        installation: None,
        signers: vec![SignerId::new(LANDING)],
        suite: None,
        soak_time: None,
    };
    let component = ComponentName::new(REPOSITORY_COMPONENT);
    let gates = vec![
        PolicyChannel {
            component: component.clone(),
            channel: ChannelName::new("beta"),
            promotes_from: None,
            after: vec![],
            policy: Some(PromotionPolicy::Auto),
            require: vec![verdict.clone()],
            approvers: vec![],
            followers_see: vec![],
        },
        PolicyChannel {
            component,
            channel: ChannelName::new(crate::world::STABLE),
            promotes_from: Some(ChannelName::new("beta")),
            after: vec![],
            policy: Some(PromotionPolicy::Manual),
            require: vec![
                verdict,
                PolicyClaim {
                    kind: ClaimKind::Review,
                    check: None,
                    installation: None,
                    signers: vec![SignerId::new("qa")],
                    suite: None,
                    soak_time: None,
                },
            ],
            approvers: vec![Team::new("@release")],
            followers_see: vec![],
        },
    ];
    let held = world.fakes.drive_store.policies_recorded();
    assert_eq!(held.len(), 1, "the drive store holds {held:?}");
    assert_eq!(
        held[0].channels, gates,
        "the drive store holds other gates than the landing's"
    );
    assert_eq!(
        publish.policy,
        Ok(held[0].clone()),
        "the publish's answer names another policy"
    );
    assert!(
        matches!(
            &publish.components[..],
            [(_, Ok(Published::Version { .. }))]
        ),
        "the version was not published: {publish:?}"
    );
}

/// The policy for the channel `stable` unreadable with `bad table` each time
/// it is asked: the version is published, the publish's policy answers
/// unreadable with those words, and the drive store holds no policy
/// (absent-refused-and-unreadable-are-three-answers).
fn a_gates_policy_that_cannot_be_read(world: &FakeWorld) {
    passing(world, &world.head);
    let stable = ChannelId::new(None, ChannelName::new(crate::world::STABLE));
    let stable = Audience::Channel(stable);
    world.fakes.policy.require(
        stable.clone(),
        Required::Channel {
            claims: vec![required_of(ClaimKind::Verdict, Some("test"), LANDING)],
            promotes_from: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
    world.fakes.policy.cannot_read(stable, "bad table");
    let publish = ok(world.publish(&world.ask(&world.head)), "the publish");
    assert!(
        matches!(
            &publish.components[..],
            [(_, Ok(Published::Version { .. }))]
        ),
        "the version was not published: {publish:?}"
    );
    policy_unreadable(
        &publish,
        "bad table",
        Seam::Policy,
        "a gate's policy that cannot be read",
    );
    assert_eq!(world.fakes.drive_store.policies_recorded(), []);
    assert_eq!(world.records_given(), ["publish"]);
}

/// The links the fake store holds beside `index`, each with its envelope,
/// in the order attached.
fn links_on(world: &FakeWorld, index: &Digest) -> Vec<(Envelope, timber_seams::Link)> {
    ok(world.fakes.store.claims_of(index), "the index's claims")
        .into_iter()
        .filter_map(|e| {
            let link = timber_seams::Link::of(&Claim::from_envelope(&e)?)?;
            Some((e, link))
        })
        .collect()
}

/// The link a published answer names.
fn link_of(published: &Published) -> &timber_core::Attached {
    match published {
        Published::Version { link, .. } => link,
        Published::Unchanged { .. } | Published::Waiting { .. } => {
            panic!("no version: {published:?}")
        }
    }
}

/// How many links the fake signer signed.
fn links_signed(world: &FakeWorld) -> usize {
    world
        .fakes
        .signer
        .calls()
        .into_iter()
        .filter(|c| c.op == timber_fakes::SignerOp::Sign && c.given["claim"]["kind"] == "link")
        .count()
}

fn a_versions_link(world: &FakeWorld) {
    let verdicts = passing(world, &world.head);
    assert_eq!(verdicts.len(), 2, "the landing records two verdicts");
    let published = ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let (version, index) = version_of(&published);
    assert_eq!(version.as_str(), VERSION);
    let [(envelope, link)] = <[_; 1]>::try_from(links_on(world, index))
        .unwrap_or_else(|links| panic!("the index carries {} links", links.len()));
    assert_eq!(
        envelope.sole().map(|s| &s.signer),
        Some(&world.host),
        "the link is not the publishing host's"
    );
    assert_eq!(
        (&link.revision, &link.verdicts),
        (
            &world.head,
            &verdicts
                .iter()
                .map(|v| v.envelope.digest())
                .collect::<Vec<_>>()
        ),
        "the link names another revision, or other verdicts than the landing's in its order"
    );

    // Attached beside the index before the first artifact's name.
    let writes = world.writes();
    let attached = writes
        .iter()
        .position(|w| matches!(w, Write::Attach { envelope: e, .. } if *e == envelope))
        .expect("the link was never attached");
    let named = writes
        .iter()
        .position(|w| matches!(w, Write::Name { .. }))
        .expect("nothing was named");
    assert!(
        attached < named,
        "the link was attached after the first name: {writes:?}"
    );

    // Recorded whole with the publish, and answered.
    let held = ok(
        timber_seams::DriveStore::published(&world.fakes.drive_store, None),
        "the drive store's publishes",
    );
    assert_eq!(held.len(), 1, "the drive store holds {held:?}");
    let kept = held[0]
        .link
        .as_ref()
        .expect("the drive store's publish holds no link");
    assert_eq!(
        kept.written(),
        envelope.written(),
        "the drive store's link is not the one beside the index, byte for byte"
    );
    assert_eq!(
        *link_of(&published),
        timber_core::Attached {
            kind: ClaimKind::Link,
            signer: world.host.clone(),
            envelope: envelope.digest(),
            on: index.clone(),
        },
        "the answer names another link"
    );
}

fn a_landing_with_no_verdict_linked(world: &FakeWorld) {
    world.land(&world.head, &[]);
    world.outputs(
        &world.head,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    let published = ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let (_, index) = version_of(&published);
    let [(_, link)] = <[_; 1]>::try_from(links_on(world, index))
        .unwrap_or_else(|links| panic!("the index carries {} links", links.len()));
    assert_eq!(link.revision, world.head, "the link names another revision");
    assert_eq!(link.verdicts, [], "a landing with no verdict linked one");
}

fn the_same_revision_linked_once(world: &FakeWorld) {
    passing(world, &world.head);
    let first = ok(
        one(world.publish(&world.ask(&world.head))),
        "the first publish",
    );
    let second = ok(
        one(world.publish(&world.ask(&world.head))),
        "the second publish",
    );
    let (_, index) = version_of(&second);
    assert_eq!(links_signed(world), 1, "the second publish signed a link");
    let links = links_on(world, index);
    assert_eq!(links.len(), 1, "the index carries {} links", links.len());
    assert_eq!(
        link_of(&first),
        link_of(&second),
        "the two answers name other links"
    );
    assert_eq!(link_of(&second).envelope, links[0].0.digest());
}

/// `world`'s head landed declaring `srv`, its landing naming the start as
/// the revision whose gate judged it, published whole.
fn judged_at_the_start(world: &FakeWorld) -> Publish {
    world.fakes.policy.declares_at(&world.head, srv());
    world
        .fakes
        .landing
        .land_judged(&world.main, &world.head, &world.start);
    ok(world.publish(&world.ask(&world.head)), "the publish")
}

/// The drive store holds the policy of the landing's own revision and no
/// other, and the publish answers it.
fn own_policy_recorded(world: &FakeWorld, publish: &Publish) {
    let policies = world.fakes.drive_store.policies_recorded();
    assert_eq!(policies.len(), 1, "{policies:?}");
    assert_eq!(
        policies[0].revision, world.head,
        "the policy recorded is another revision's"
    );
    assert_eq!(publish.policy.as_ref(), Ok(&policies[0]));
}

/// A landing whose own revision declares `lib` and `app`, and its judging
/// revision `lib` alone, both changed since their last release: `lib` is
/// versioned alone, under the declarations at the judging revision, after
/// the landing's own policy is recorded. It runs over a world of two
/// components of its own.
fn a_landing_that_adds_a_component(_: &FakeWorld) {
    let mut world = FakeWorld::two_components();
    world.head = world.repo().commit(
        &[("app/app.txt", "the app grows")],
        "feat: the app is declared",
    );
    world.repo().push();
    world.outputs(
        &world.head,
        &[("library", Outcome::Pass), ("server", Outcome::Pass)],
    );
    let mut lib_alone = two_components_declared();
    lib_alone.components.truncate(1);
    world
        .fakes
        .policy
        .declares_at_revision(&world.start, lib_alone);

    let publish = judged_at_the_start(&world);
    assert!(
        matches!(
            &publish.components[..],
            [(lib, Ok(Published::Version { .. }))] if lib.as_str() == "lib"
        ),
        "lib was not versioned alone: {publish:?}"
    );
    let declarations = ok(publish.declarations.clone(), "the declarations");
    assert_eq!(declarations.revision, world.start);
    assert!(declarations.named, "{declarations:?}");
    own_policy_recorded(&world, &publish);
    assert_eq!(world.records_given(), ["policy", "publish"]);
}

/// A landing whose judging revision holds no policy file: no component is
/// published, the declarations name the revision and the file it lacks,
/// and the landing's own policy is recorded.
fn a_judging_revision_with_no_policy_file(world: &FakeWorld) {
    world.fakes.policy.declares_at_revision(
        &world.start,
        Declarations {
            lacks: Some(POLICY_FILE.into()),
            ..Declarations::one_component()
        },
    );
    let publish = judged_at_the_start(world);
    assert_eq!(publish.components, [], "a component was published");
    let declarations = ok(publish.declarations.clone(), "the declarations");
    assert_eq!(declarations.revision, world.start);
    assert_eq!(declarations.declares, Declares::Lacks(POLICY_FILE.into()));
    own_policy_recorded(world, &publish);
    nothing_offered(world, "a judging revision with no policy file");
}

/// A landing whose judging revision's declarations are unreadable with
/// `bad file`: no component is published, those words are answered, no
/// refusal is recorded, and the landing's own policy is.
fn a_judging_revision_whose_declarations_cannot_be_read(world: &FakeWorld) {
    world.fakes.policy.fault(
        PolicyOp::Declarations,
        Fault::Unreadable("bad file".into()),
        Times::UntilHealed,
    );
    let publish = judged_at_the_start(world);
    assert_eq!(publish.components, [], "a component was published");
    match &publish.declarations {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.said.as_deref(), Some("bad file"), "{u:?}");
        }
        other => panic!("the declarations answered {other:?}"),
    }
    assert_eq!(world.fakes.drive_store.refusals_recorded(), []);
    own_policy_recorded(world, &publish);
    nothing_offered(
        world,
        "a judging revision whose declarations cannot be read",
    );
}

/// What the provenance beside `artifact` says, and its body.
fn provenance_on(world: &FakeWorld, artifact: &Digest) -> (Provenance, serde_json::Value) {
    ok(world.fakes.store.claims_of(artifact), "the claims")
        .iter()
        .filter_map(Claim::from_envelope)
        .find_map(|claim| Some((Provenance::of(&claim)?, claim.body)))
        .expect("the artifact carries a provenance")
}

/// The world's head landed, with a pass of the server's task on `a7d2`, one of
/// the site's on `b7e1` and then one on `c3d4`, the site's by `first` and
/// `second`, each with the file it made; the three in that order. The policy
/// lists [`MAKER`] alone for a result of either task, so one by any other
/// signer does not count.
fn two_sites(world: &FakeWorld, first: &str, second: &str) -> [Verdict; 3] {
    let head = &world.head;
    world.fakes.policy.signers(&[NamedSigner {
        id: SignerId::new(MAKER),
        verified_by: format!("{MAKER}'s key"),
        kinds: vec![ClaimKind::Verdict],
        checks: vec![Check::new("site:make"), Check::new("server:make")],
        root: None,
        machines: None,
        installations: None,
    }]);
    world.land(head, &[]);
    world.outputs(head, &[("site", Outcome::Pass), ("server", Outcome::Pass)]);
    [
        ("server:make", "a7d2", MAKER),
        ("site:make", "b7e1", first),
        ("site:make", "c3d4", second),
    ]
    .map(|(check, build, by)| world.made_file(head, check, build, &format!("{check} {build}"), by))
}

/// Of two passes that count, the one that the landing commit names is taken,
/// though the other was recorded first: its build and its file, which the
/// output's provenance names with the result, carried byte for byte.
fn a_publish_takes_the_named_result(world: &FakeWorld) {
    let [server, _, site] = two_sites(world, MAKER, MAKER);
    let named = [site, server];
    for verdict in &named {
        world.names_result(&world.head, verdict);
    }
    let published = ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let Published::Version { artifacts, .. } = &published else {
        panic!("{published:?}")
    };
    assert_eq!(artifacts.len(), named.len());
    for (artifact, named) in artifacts.iter().zip(&named) {
        assert_eq!(artifact.build, named.build);
        let (provenance, _) = provenance_on(world, &artifact.digest);
        assert_eq!(
            provenance.made_by,
            Some(MadeBy {
                check: named.check.clone(),
                from: Some(FromResult {
                    result: named.envelope.digest(),
                    file: named.files[0].clone(),
                }),
            })
        );
        let carried: Vec<&Envelope> = provenance.carried.iter().map(|c| &c.envelope).collect();
        assert_eq!(carried, [&named.envelope]);
    }
}

/// The refusal of the site, whose landing commit names the result at `named`:
/// it names the check and the digest, and says each of `why`, and nothing is
/// offered or built.
fn site_refused(world: &FakeWorld, revision: &Revision, named: &Digest, why: &[&str]) {
    let r = refused(
        one(world.publish(&world.ask(revision))),
        "a publish of a named result",
    );
    let words = format!("{} {}", r.why, r.said.unwrap_or_default());
    for part in ["site:make", named.as_str()].iter().chain(why) {
        assert!(words.contains(part), "{words:?} does not say {part:?}");
    }
    assert_eq!(world.writes(), [], "the store was offered something");
    assert_eq!(world.packs(), [], "an output was packed");
    assert_eq!(world.build_calls(), [], "the build was asked something");
}

/// A result named that the store lacks refuses the version, though recorded
/// passes that count are; and where nothing at all is recorded, no build of
/// the host's stands in its place.
fn a_named_result_that_the_store_lacks_refuses_the_version(world: &FakeWorld) {
    two_sites(world, MAKER, MAKER);
    let never = LandedResult {
        check: Check::new("site:make"),
        system: "x86_64-linux".into(),
        digest: Digest::of(b"a result never pushed"),
    };
    let landing = &world.fakes.landing;
    landing.names_result(&world.head, never.clone());
    site_refused(world, &world.head, &never.digest, &[]);

    let next = world.grow();
    world.land(&next, &[]);
    world.outputs(&next, &[("site", Outcome::Pass), ("server", Outcome::Pass)]);
    landing.names_result(&next, never.clone());
    site_refused(world, &next, &never.digest, &[]);
}

/// A result named whose signer the policy does not list for the check refuses
/// the version saying so, and the other pass, which counts, is not taken.
fn a_named_result_that_does_not_count_refuses_the_version(world: &FakeWorld) {
    let [_, _, named] = two_sites(world, MAKER, "laptop");
    world.names_result(&world.head, &named);
    let digest = named.envelope.digest();
    site_refused(world, &world.head, &digest, &["is not taken"]);
}

/// A pass named that says nothing of a file it made refuses the version.
fn a_named_result_that_pushed_no_file_refuses_the_version(world: &FakeWorld) {
    two_sites(world, MAKER, MAKER);
    let bare = world.verdict(
        &world.head,
        "site:make",
        &BuildId::new("d5f6"),
        Outcome::Pass,
        MAKER,
    );
    world.names_result(&world.head, &bare);
    let digest = bare.envelope.digest();
    site_refused(world, &world.head, &digest, &["made no file"]);
}

/// A landing that names no result publishes the first pass that counts, and
/// no provenance says a word of a check or a result.
fn a_landing_that_names_none_publishes_as_before(world: &FakeWorld) {
    let [_, first, _] = two_sites(world, MAKER, MAKER);
    let published = ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let Published::Version { artifacts, .. } = &published else {
        panic!("{published:?}")
    };
    assert_eq!(artifacts[0].build, first.build);
    for artifact in artifacts {
        let (provenance, body) = provenance_on(world, &artifact.digest);
        assert_eq!(provenance.made_by, None);
        let internal = &body["buildDefinition"]["internalParameters"];
        assert_eq!(internal.get("made_by"), None, "{body}");
    }
}

/// Each provenance, an output's and the notes', states the signer that the
/// publish signs as and that it was not confined, in one form whether the
/// signer is a computer's key or a workflow in a run.
fn each_provenance_states_the_signer_and_an_open_executor(world: &FakeWorld) {
    let studio = SignerId::new("studio");
    world.fakes.signer.by_key(&studio);
    let main = SignerId::new("main");
    world.fakes.signer.in_run(&main, Some(&world.main));
    let next = world.grow();
    for (revision, signer) in [(&world.head, &studio), (&next, &main)] {
        passing(world, revision);
        world.fakes.signer.hold(signer);
        let ask = timber_core::Ask {
            signer: signer.clone(),
            ..world.ask(revision)
        };
        let published = ok(one(world.publish(&ask)), "the publish");
        let Published::Version {
            artifacts, notes, ..
        } = &published
        else {
            panic!("{published:?}")
        };
        let notes = notes.as_ref().expect("the publish answered no notes");
        let each = artifacts.iter().map(|a| &a.digest).chain([&notes.digest]);
        let mut stated = 0;
        for artifact in each {
            let claims = ok(world.fakes.store.claims_of(artifact), "the claims");
            for claim in claims.iter().filter_map(Claim::from_envelope) {
                assert_eq!(claim.kind, ClaimKind::Provenance);
                assert_eq!(
                    claim.body["runDetails"]["builder"]["timber_executor"],
                    serde_json::json!({ "name": signer, "confined": false }),
                    "{artifact}"
                );
                stated += 1;
            }
        }
        assert_eq!(stated, OUTPUTS.len() + 1, "a claim states no executor");
    }
}
