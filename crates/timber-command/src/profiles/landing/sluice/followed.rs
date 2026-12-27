//! sluice 0.135.0's landing, as sluice's pool recorded it: both Linux
//! verdicts read through this landing's one reader, carried whole by a
//! publish in the provenance of the archive each names, found by the
//! digests its link names, and each told as the pool's through the
//! workflow identity profile, as at main's CI job
//! (every-publish-signs-a-link-to-its-landing,
//! each-check-of-a-move-works-out-the-acceptance,
//! a-claim-counts-only-through-a-signer-the-policy-names,
//! timber-signs-in-a-ci-job-by-its-workflow-identity). Every seam but the
//! signers is a fake; the workflow identity verifies under Sigstore's
//! public-good root, as the pinned crates carry it, and reaches nothing.

use std::collections::BTreeMap;

use timber_conformance::fakes::named;
use timber_conformance::world::{one_component_declared, FakeWorld, FILE, HOST};
use timber_core::{
    follow_publish, publish, uncounted, After, Promoted, Provenance, Published, PublishedArtifact,
    Recorded,
};
use timber_seams::{
    Approvers, AskedOf, Audience, Branch, BuildTask, ChannelId, ChannelName, Check, Claim,
    ClaimKind, Component, ComponentName, Declarations, Ecosystem, Envelope, Link, Made,
    NamedSigner, Outcome, OutputName, Ran, Required, RequiredClaim, Revision, Seam, SeamError,
    SeamResult, Seams, SignedAs, Signer, SignerId, Source, Store, Verdict, Why,
    REPOSITORY_COMPONENT,
};

use super::fixtures::{SLUICE_ARM64, SLUICE_X64};
use super::{as_written, records};
use crate::profiles::signer::workflow::{Instance, Workflow};

/// The combination that landed as c04db597 on sluice's main.
const COMBINATION: &str = "5307e627d375c13ea6f473bd1393a643affd32b2";

/// sluice's two archives, each made by its own task on its own system.
const X64: (&str, &str) = ("sluice-x86_64-linux.tar.gz", "cli:dist-x86_64-linux");
const ARM64: (&str, &str) = ("sluice-aarch64-linux.tar.gz", "cli:dist-aarch64-linux");

/// The pool's signer as sluice's `.config/timber.toml` lists it at
/// c04db597: its workflow on main, claiming the archives' verdicts.
fn forge() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("forge"),
        verified_by:
            "https://github.com/boomdrivedev/sluice/.github/workflows/sluice.yml@refs/heads/main"
                .into(),
        kinds: vec![ClaimKind::Verdict],
        checks: vec![Check::new(X64.1), Check::new(ARM64.1)],
        root: None,
        installations: None,
    }
}

/// The verdicts sluice's pool recorded for the combination, each record
/// read from `refs/sluice/runs/forge` by the reader every publish reads
/// it with.
fn landed_verdicts() -> Vec<Verdict> {
    let source = Source::new(Seam::Landing, "sluice");
    let held = |system: &str, file: &str, bytes: &str| {
        let path = format!("{COMBINATION}/{system}/{file}");
        records::Held {
            signer: "forge".into(),
            record: records::record(&source, "origin", "forge", &path, bytes.as_bytes()).unwrap(),
            path,
        }
    };
    let under = [
        held("linux-x64", "4a273cee9eb3422e.json", SLUICE_X64),
        held("linux-arm64", "2dfdd7a9cfa05c0c.json", SLUICE_ARM64),
    ];
    records::verdicts("origin", COMBINATION, &under, || {
        panic!("no result of the combination was replayed")
    })
    .unwrap()
}

/// sluice's component as its policy file declares it: the repository's,
/// its two archives packed as `file`, each made by its task.
fn sluices_archives() -> Declarations {
    let mut declared = one_component_declared();
    let archives = [X64, ARM64].map(|(output, _)| OutputName::new(output));
    declared.components[0].outputs = archives.to_vec();
    declared.tasks = BTreeMap::from(
        [X64, ARM64].map(|(output, task)| (OutputName::new(output), BuildTask::new(task))),
    );
    declared.projections.insert(
        ComponentName::new(REPOSITORY_COMPONENT),
        archives
            .iter()
            .map(|a| (a.clone(), Ecosystem::new(FILE)))
            .collect(),
    );
    declared
}

/// sluice's site, its own component since 4e7aaee: one archive, made by
/// its own task.
const SITE: (&str, &str) = ("site.tar.gz", "site:archive");

/// sluice's two components as its policy file declares them at 4e7aaee:
/// the archives' component, the repository's as the world published it,
/// and `site`, whose archive the site's task makes. The pool's signer
/// claims the verdict of all three tasks there ([`sluices_forge`]).
fn sluices_two_components() -> Declarations {
    let mut declared = sluices_archives();
    let site = ComponentName::new("site");
    let output = OutputName::new(SITE.0);
    declared.components.push(Component {
        name: site.clone(),
        outputs: vec![output.clone()],
        paths: vec!["site/**".into()],
        prefix: "site-v".into(),
    });
    declared
        .tasks
        .insert(output.clone(), BuildTask::new(SITE.1));
    declared
        .projections
        .insert(site, BTreeMap::from([(output, Ecosystem::new(FILE))]));
    declared
}

/// The pool's signer as sluice's policy lists it at 4e7aaee, claiming
/// the site's task's verdict beside the archives'.
fn sluices_forge() -> NamedSigner {
    let mut forge = forge();
    forge.checks.push(Check::new(SITE.1));
    forge
}

/// The pool's verdict of `task`, which each version requires.
fn verdict_of(task: &str) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new(task)),
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![forge()],
        asked_of: AskedOf::Built,
    }
}

pub(super) fn beta() -> ChannelId {
    ChannelId::new(None, ChannelName::new("beta"))
}

/// main's provenance of every artifact, the host's identity standing for
/// main's CI job, through which a check tells each archive's output.
fn mains_provenance() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        signers: vec![named(&SignerId::new(HOST))],
        asked_of: AskedOf::Every,
        ..verdict_of(X64.1)
    }
}

/// The world's head landed with `verdicts`, its archives built at it and
/// the cache entry of each passing verdict's build pushed; each version
/// requiring the pool's verdict of each archive's task, as sluice's
/// `[acceptance]` does, beside `more`; `beta` following each publish,
/// promoted by the host, whose identity stands for main's CI job.
fn sluices_landing(verdicts: &[Verdict], more: Vec<RequiredClaim>) -> FakeWorld {
    let world = FakeWorld::new();
    world.fakes.policy.declares(sluices_archives());
    let head = world.head.clone();
    world.land(&head, verdicts);
    world.pushed(verdicts);
    world.outputs(&head, &[(X64.0, Outcome::Pass), (ARM64.0, Outcome::Pass)]);
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: more
                .into_iter()
                .chain([verdict_of(X64.1), verdict_of(ARM64.1)])
                .collect(),
        },
    );
    let host = named(&SignerId::new(HOST));
    world.fakes.policy.require(
        Audience::Channel(beta()),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![host.clone()],
            approvers: Approvers::NoneNamed(vec![host]),
        },
    );
    world.fakes.policy.auto(&beta(), false);
    world
}

/// The world's seams, the workflow identity bound verify-only beside the
/// host's signer, as every host binds it.
fn seams(world: &FakeWorld) -> Seams {
    let mut seams = world.seams();
    seams
        .signers
        .push(Box::new(Workflow::verifying(Instance::public_good())));
    seams
}

/// The world's head published over `seams`: the one version.
pub(super) fn published(world: &FakeWorld, seams: &Seams) -> Published {
    let mut answered = publish(seams, &world.history(), &world.ask(&world.head))
        .expect("the publish")
        .components;
    assert_eq!(answered.len(), 1, "{answered:?}");
    answered.remove(0).1.expect("the version published")
}

/// `beta`'s answer to the policy's move on `version` of `component`, or
/// of the one component.
pub(super) fn followed(
    world: &FakeWorld,
    seams: &Seams,
    version: &str,
    component: Option<&str>,
) -> SeamResult<After> {
    let ask = world.follow_ask(version, component);
    let mut answered = follow_publish(seams, &world.history(), &ask)
        .expect("the policy's move")
        .channels;
    assert_eq!(answered.len(), 1, "{answered:?}");
    let (channel, after) = answered.remove(0);
    assert_eq!(channel, beta());
    after
}

/// The provenance on `artifact` and each verdict it carries.
fn provenance_on(world: &FakeWorld, artifact: &PublishedArtifact) -> Provenance {
    let claims: Vec<Envelope> = world.fakes.store.claims_of(&artifact.digest).unwrap();
    let mut provenances = claims
        .iter()
        .filter_map(Claim::from_envelope)
        .filter_map(|c| Provenance::of(&c));
    let provenance = provenances.next().expect("a provenance");
    assert!(provenances.next().is_none(), "two provenances");
    provenance
}

// Requirement: verify tells a bundle a signature carries whole

/// Each of the pool's records of sluice's landing is told by the workflow
/// identity as `forge`'s, in a run on main at the revision its
/// certificate names, from the bundle each verdict carries as sluice
/// wrote it, reaching nothing.
#[test]
fn each_pool_record_of_sluices_landing_is_forges_run_on_main() {
    let verdicts = landed_verdicts();
    let read: Vec<(&str, &str, Outcome, &str)> = verdicts
        .iter()
        .map(|v| {
            (
                v.check.as_str(),
                &v.build.as_str()[..8],
                v.outcome,
                v.signer.as_str(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            (X64.1, "e0fb1cfe", Outcome::Pass, "forge"),
            (ARM64.1, "058360f0", Outcome::Pass, "forge"),
        ]
    );
    let workflow = Workflow::verifying(Instance::public_good());
    for verdict in &verdicts {
        assert_eq!(
            workflow.verify(&verdict.envelope, &[forge()], SignedAs::Claim),
            Ok(Made {
                signer: SignerId::new("forge"),
                expired: false,
                ran: Some(Ran {
                    branch: Some(Branch::new("main")),
                    revision: Revision::new("c158d1305a6a15e24221dcad57532bcf96f30869"),
                }),
                member: None,
            })
        );
    }
}

/// The pool's workflow, whose signature on its own record is good, is given as
/// a policy would list it, and none for a payload that it did not sign.
#[test]
fn a_pool_records_workflow_is_given_as_a_policy_lists_it() {
    let workflow = Workflow::verifying(Instance::public_good());
    let envelope = &landed_verdicts()[0].envelope;
    let given = workflow.listing_of(envelope, SignedAs::Result);
    assert_eq!(given, Some(forge().verified_by));
    let mut changed = envelope.clone();
    changed.payload.push(b' ');
    assert_eq!(workflow.listing_of(&changed, SignedAs::Result), None);
}

/// A policy that lists nobody of the pool's name is given the lines that
/// would name its workflow, and one that lists another workflow under that
/// name is given none.
#[test]
fn a_refusal_gives_the_line_that_would_name_a_pools_workflow() {
    let bound: Vec<Box<dyn Signer>> = vec![Box::new(Workflow::verifying(Instance::public_good()))];
    let verdict = &landed_verdicts()[0];
    let at = Revision::new("4f2a9c1");
    let why = |signers: &[NamedSigner]| {
        let result = Recorded::from(verdict);
        uncounted(&bound, (&at, signers), None, result)
            .unwrap()
            .to_string()
    };
    let identity = forge().verified_by;
    let unlisted = why(&[]);
    let line = format!(
        "It was made by {identity}: read that workflow and who may change it first. To name it, \
         write under [signers.forge]: workflow = \"{identity}\", kinds = [\"verdict\"], \
         checks = [\"{}\"]",
        X64.1
    );
    assert!(unlisted.contains(&line), "{unlisted}");
    let another = NamedSigner {
        verified_by: identity.replace("sluice.yml", "other.yml"),
        ..forge()
    };
    let other = why(&[another]);
    assert!(
        other.contains("NOT the workflow listed for forge"),
        "{other}"
    );
    assert!(!other.contains("write under"), "{other}");
}

/// A bundle carried beside a payload other than its own envelope's tells
/// nothing of that payload: refused, saying so.
#[test]
fn a_bundle_carried_beside_another_payload_is_refused() {
    let [x64, arm64] = <[Verdict; 2]>::try_from(landed_verdicts()).unwrap();
    let swapped = Envelope {
        payload: arm64.envelope.payload,
        ..x64.envelope
    };
    let refused =
        Workflow::verifying(Instance::public_good()).verify(&swapped, &[forge()], SignedAs::Claim);
    let Err(SeamError::Refused(refusal)) = refused else {
        panic!("not refused: {refused:?}")
    };
    let said = refusal.said.unwrap_or_default();
    assert!(
        said.contains("holds another envelope than the one it signs"),
        "{said}"
    );
}

// Requirement: A publish carries each verdict it counted, found by its
// link's digests

/// A publish of sluice's landing carries each pool verdict whole, as
/// sluice wrote it, in the provenance of the archive whose build it
/// names, and its link names each by a digest that finds it there.
#[test]
fn a_publish_carries_each_verdict_whole_and_its_link_names_each() {
    let verdicts = landed_verdicts();
    let world = sluices_landing(&verdicts, vec![mains_provenance()]);
    let seams = seams(&world);
    let Published::Version {
        index, artifacts, ..
    } = published(&world, &seams)
    else {
        panic!("the head is a new version")
    };

    for (artifact, (record, verdict)) in artifacts
        .iter()
        .zip([SLUICE_X64, SLUICE_ARM64].iter().zip(&verdicts))
    {
        let [carried] = <[_; 1]>::try_from(provenance_on(&world, artifact).carried)
            .expect("one verdict carried");
        assert_eq!(carried.check, verdict.check);
        assert_eq!(carried.build, artifact.build);
        assert_eq!(carried.signer, SignerId::new("forge"));
        assert_eq!(as_written(&carried.envelope), record.as_bytes());
    }

    let links: Vec<Link> = world
        .fakes
        .store
        .claims_of(&index)
        .unwrap()
        .iter()
        .filter_map(Claim::from_envelope)
        .filter_map(|c| Link::of(&c))
        .collect();
    let [link] = <[Link; 1]>::try_from(links).expect("one link");
    let carried: Vec<Envelope> = artifacts
        .iter()
        .flat_map(|a| provenance_on(&world, a).carried)
        .map(|c| c.envelope)
        .collect();
    assert_eq!(link.verdicts.len(), 2);
    for (named, verdict) in link.verdicts.iter().zip(&verdicts) {
        assert_eq!(named, &verdict.envelope.digest());
        let found = carried.iter().find(|e| e.digest() == *named);
        assert_eq!(found, Some(&verdict.envelope));
    }
}

// Requirement: A verdict counts only carried in the artifact's provenance

/// A version published with no verdict carries none, and the policy's
/// move refuses it, naming its first archive and the first verdict it
/// lacks.
#[test]
fn a_version_whose_archives_carry_no_verdict_is_refused_naming_the_archive_and_the_check() {
    let world = sluices_landing(&[], vec![mains_provenance()]);
    let seams = seams(&world);
    // Published where the policy listed no signer of results, since one that
    // lists one refuses it.
    let signers = timber_seams::Policy::signers(&world.fakes.policy, &world.head).unwrap();
    world.fakes.policy.signers_at(&world.head, &[]);
    let Published::Version {
        version, artifacts, ..
    } = published(&world, &seams)
    else {
        panic!("the head is a new version")
    };
    world.fakes.policy.signers_at(&world.head, &signers);
    assert!(provenance_on(&world, &artifacts[0]).carried.is_empty());
    let refusal = match followed(&world, &seams, version.as_str(), None) {
        Err(SeamError::Refused(refusal)) => refusal,
        other => panic!("beta was not refused: {other:?}"),
    };
    let Why::Wanting { kind, check, .. } = &refusal.why else {
        panic!("refused for another reason: {refusal:?}")
    };
    assert_eq!(
        (kind, check.as_ref()),
        (&ClaimKind::Verdict, Some(&Check::new(X64.1)))
    );
    let said = refusal.said.unwrap_or_default();
    assert!(said.contains(artifacts[0].digest.as_str()), "{said}");
    assert!(
        said.contains("lacks verdict of cli:dist-x86_64-linux"),
        "{said}"
    );
}

// Requirement: A verdict of an output's task is asked of that output's
// artifact alone

/// sluice 0.135.0's version moves to `beta`: each archive is told by
/// main's counted provenance as its output, and is asked the pool's
/// verdict of its own task alone, which it carries; the notes, rendered,
/// are asked no verdict
/// (the-policy-names-the-artifacts-each-claim-is-asked-of,
/// each-check-of-a-move-works-out-the-acceptance).
#[test]
fn beta_counts_each_archives_own_verdict_and_takes_sluices_version() {
    let verdicts = landed_verdicts();
    let world = sluices_landing(&verdicts, vec![mains_provenance()]);
    let seams = seams(&world);
    let Published::Version {
        version,
        index,
        artifacts,
        ..
    } = published(&world, &seams)
    else {
        panic!("the head is a new version")
    };
    let Ok(After::Promoted(Promoted::Moved { to, policy, .. })) =
        followed(&world, &seams, version.as_str(), None)
    else {
        panic!("beta did not move")
    };
    assert_eq!(to.index, index);
    // Both Linux verdicts of the pool are among the claims that satisfied
    // the policy, and so is main's provenance of each archive.
    for verdict in &verdicts {
        assert!(
            policy.claims.contains(&verdict.envelope.digest()),
            "the verdict of {} did not count",
            verdict.check
        );
    }
    for artifact in &artifacts {
        let provenance = world
            .fakes
            .store
            .claims_of(&artifact.digest)
            .unwrap()
            .into_iter()
            .find(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == ClaimKind::Provenance))
            .expect("a provenance");
        assert!(
            policy.claims.contains(&provenance.digest()),
            "the provenance of {} did not count",
            artifact.output
        );
    }
}

// Requirement: A verdict of another component's task is asked of no
// artifact

/// The archives of sluice 0.135.0's landing move to `beta` under sluice's
/// two components, whose `[acceptance]` requires the pool's verdict of
/// the site's task beside each archive's: the site is another
/// component's output, so that verdict is asked of no archive. Run
/// 50249723410 refused sluice 1.1.0 wanting it
/// (the-policy-names-the-artifacts-each-claim-is-asked-of).
#[test]
fn beta_takes_sluices_archives_asking_them_no_verdict_of_the_sites_task() {
    let verdicts = landed_verdicts();
    let world = sluices_landing(&verdicts, vec![mains_provenance()]);
    let seams = seams(&world);
    let Published::Version { version, index, .. } = published(&world, &seams) else {
        panic!("the head is a new version")
    };
    world.fakes.policy.declares(sluices_two_components());
    world.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: std::iter::once(mains_provenance())
                .chain([X64.1, ARM64.1, SITE.1].map(|task| RequiredClaim {
                    signers: vec![sluices_forge()],
                    ..verdict_of(task)
                }))
                .collect(),
        },
    );
    let followed = followed(&world, &seams, version.as_str(), Some(REPOSITORY_COMPONENT));
    let Ok(After::Promoted(Promoted::Moved { to, .. })) = followed else {
        panic!("beta did not move: {followed:?}")
    };
    assert_eq!(to.index, index);
}

/// A policy that asks no provenance tells no archive's output, so each
/// built artifact, the notes among them, is asked every verdict, as the
/// stricter reading: the first archive lacks the other's.
#[test]
fn with_no_provenance_asked_each_archive_is_asked_every_verdict() {
    let verdicts = landed_verdicts();
    let world = sluices_landing(&verdicts, vec![]);
    let seams = seams(&world);
    let Published::Version {
        version, artifacts, ..
    } = published(&world, &seams)
    else {
        panic!("the head is a new version")
    };
    let refusal = match followed(&world, &seams, version.as_str(), None) {
        Err(SeamError::Refused(refusal)) => refusal,
        other => panic!("beta was not refused: {other:?}"),
    };
    let said = refusal.said.unwrap_or_default();
    assert!(said.contains(artifacts[0].digest.as_str()), "{said}");
    assert!(
        said.contains("lacks verdict of cli:dist-aarch64-linux"),
        "{said}"
    );
}
