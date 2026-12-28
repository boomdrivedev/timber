//! Each channel an `after` makes moved to what the installations it comes
//! after last reported, over the fakes, two versions of `lib` published
//! in the test, each carrying the gate's acceptance, and `stable`
//! promoted between them.

use crate::world;
use crate::world::{required_check, version_of, World, E2E, TOOLS};
use serde_json::{json, Value};
use timber_core::after::{follow, After, FollowAsk, Follows};
use timber_core::{Newest, PromoteAsk, Promoted, Published, Reported, To};
use timber_fakes::{DriveStoreOp, FakeSigner, SignerOp, StoreOp};
use timber_seams::{
    Act, AgentRules, Approvers, AskedOf, Audience, Branch, ChannelId, ChannelName, Claim,
    ClaimKind, ComponentName, DeclaredInstallation, Digest, DriveStore, InstallationName,
    NamedSigner, Promotion, Required, RequiredClaim, SeamError, SeamResult, Signer, SignerId,
    Store, Version, Why,
};

/// The identity the host signs promotions as, which the policy names
/// for acceptance and promotion.
pub(crate) const GATE: &str = "gate";

/// The signer each channel an `after` makes lets claim a report.
pub(crate) const DEPLOYER: &str = "deployer";

/// 2026-01-01T00:00:00Z, the moment the first promotion is asked at.
pub(crate) const AT: u64 = 1_767_225_600;

pub(crate) const HOUR: u64 = 3_600;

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

pub(crate) fn gate() -> NamedSigner {
    named(GATE, &[ClaimKind::Acceptance, ClaimKind::Promotion])
}

fn deployer() -> NamedSigner {
    named(DEPLOYER, &[ClaimKind::Report])
}

fn lib() -> ComponentName {
    ComponentName::new("lib")
}

pub(crate) fn of(channel: &str) -> ChannelId {
    ChannelId::new(Some(lib()), ChannelName::new(channel))
}

fn inst(name: &str) -> InstallationName {
    InstallationName::new(name)
}

/// A channel's policy: `more`, bound to `stable`, promoted by
/// `promoters`, a person's move of it signed by `members`, or by the
/// promoters where none is given.
pub(crate) fn bound(
    more: Vec<RequiredClaim>,
    promoters: &[NamedSigner],
    members: &[&str],
) -> Required {
    Required::Channel {
        claims: more,
        bound_to: Some(ChannelName::new("stable")),
        promoted_by: promoters.to_vec(),
        approvers: Approvers::NoneNamed(if members.is_empty() {
            promoters.to_vec()
        } else {
            members.iter().map(|a| named(a, &[])).collect()
        }),
    }
}

/// Two published versions of `lib` and their indexes.
pub(crate) struct Two {
    pub(crate) world: World,
    pub(crate) first: Digest,
    pub(crate) second: Digest,
}

/// `lib` published at `start` as 0.1.0 and at the head as 0.2.0 by the
/// gate, main's CI job, in a run on `main`, each index carrying the
/// gate's acceptance; `stable` promoted by the gate and asked for by
/// `desk`; `srv` declared at the head, following `stable`; and the host's
/// signer holding the gate's identity, signing in a run on `main`.
fn two() -> Two {
    two_built(GATE)
}

/// [`two`], 0.2.0 published by `second_by` instead, which signs in no
/// run where it is not the gate.
fn two_built(second_by: &str) -> Two {
    two_built_as(second_by, &world::store().profile)
}

/// [`two`], each publish recorded as made into the store `name`, which
/// the fakes open as their bound store, where the bytes went.
pub(crate) fn two_recorded_as(name: &str) -> Two {
    two_built_as(GATE, name)
}

/// [`two_built`], each publish recorded as made into the store `name`.
fn two_built_as(second_by: &str, name: &str) -> Two {
    let world = World::new();
    world.fakes.stores.bind(name, world.fakes.store.clone());
    world.fakes.landing.land(&world.main, &world.start);
    for o in ["lib-pack", "lib-docs"] {
        world.fakes.build.made(
            &world.start,
            &timber_seams::OutputName::new(o),
            timber_seams::Report {
                build: world::build_of(o, &world.start),
                outcome: timber_seams::Outcome::Pass,
                files: vec![format!("dist/{o}.tar")],
            },
        );
    }
    world.fakes.signer.hold(&SignerId::new(GATE));
    world
        .fakes
        .signer
        .in_run(&SignerId::new(GATE), Some(&world.main));
    let by_gate = timber_core::Ask {
        signer: SignerId::new(GATE),
        store: timber_seams::Source::new(timber_seams::Seam::Store, name),
        ..world.ask_for("lib")
    };
    let at_start = timber_core::Ask {
        revision: world.start.clone(),
        ..by_gate.clone()
    };
    let first = index_of(&world.publish_one(&at_start).unwrap(), "0.1.0");
    world.fakes.signer.hold(&SignerId::new(second_by));
    let by_second = timber_core::Ask {
        signer: SignerId::new(second_by),
        ..by_gate
    };
    let second = index_of(&world.publish_one(&by_second).unwrap(), "0.2.0");
    world.fakes.signer.hold(&SignerId::new(GATE));
    for index in [&first, &second] {
        attach(&world, index, GATE, ClaimKind::Acceptance, json!({}));
    }
    world.fakes.policy.require(
        Audience::Channel(of("stable")),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![gate()],
            approvers: Approvers::NoneNamed(vec![world::chuck()]),
        },
    );
    declares(&world, "srv");
    Two {
        world,
        first,
        second,
    }
}

/// `name` declared at the head, following `stable`, with no target.
fn declares(world: &World, name: &str) {
    world.fakes.policy.declares_at(
        &world.head,
        DeclaredInstallation {
            name: inst(name),
            channel: of("stable"),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: None,
            setup: vec![],
            address: None,
            agents: AgentRules::default(),
        },
    );
}

/// `channel` made by an `after` naming `installations`, each report by
/// the deployer, its policy `required`.
pub(crate) fn after(world: &World, channel: &str, installations: &[&str], required: Required) {
    let installations: Vec<InstallationName> = installations.iter().map(|e| inst(e)).collect();
    world
        .fakes
        .policy
        .after(&of(channel), &installations, &[deployer()], required);
}

fn index_of(published: &Published, version: &str) -> Digest {
    let (v, index) = version_of(published);
    assert_eq!(v.as_str(), version);
    index.clone()
}

/// A claim of `kind` about `index` by `signer`, attached to it.
fn attach(world: &World, index: &Digest, signer: &str, kind: ClaimKind, body: Value) {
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

/// `stable` moved to `to` at `at` by a person's move, `chuck` asking and
/// signing on their own device.
pub(crate) fn move_to(world: &World, to: To, at: u64) {
    let promoted = world.chuck_moves(&PromoteAsk {
        branch: Branch::new("main"),
        component: Some(lib()),
        channel: ChannelName::new("stable"),
        to,
        from: None,
        at,
    });
    assert!(promoted.is_ok(), "{promoted:?}");
}

/// `stable` moved to `version` at `index` at `at` by a person's move
/// `chuck` signed, appended at the head of its chain, the first move of
/// one it holds none of, as a host holding the
/// drive store's credential appends it, with no check: a person's move of a
/// channel bound to no other counts at no check where the version was
/// built away from main's runs, and a channel bound to `stable` reads its
/// chain for the versions it held.
fn appended_unchecked(world: &World, (version, index): (&str, &Digest), at: u64) {
    let chain = match world.fakes.drive_store.chain(&of("stable")) {
        Ok(chain) => chain.claims,
        Err(SeamError::Absent(_)) => vec![],
        Err(not) => panic!("stable's chain answered {not:?}"),
    };
    let last = chain.last();
    let before = last.map(|e| Promotion::of(&Claim::from_envelope(e).unwrap()).unwrap());
    let promotion = Promotion {
        channel: ChannelName::new("stable"),
        component: lib(),
        to: timber_seams::Moved {
            version: Version::new(version),
            index: index.clone(),
        },
        from: before.map(|p| p.to),
        predecessor: last.map(timber_seams::Envelope::digest),
        asked_by: None,
        asker: Some(timber_seams::Asker::Person),
        cause: None,
        executor: None,
        policy: timber_seams::Satisfied {
            revision: world.head.clone(),
            claims: vec![],
        },
        at,
    };
    let device = FakeSigner::new();
    device.hold(&SignerId::new(world::CHUCK));
    let envelope = device
        .sign(
            &promotion.claim(world.head.clone()),
            &SignerId::new(world::CHUCK),
        )
        .unwrap();
    DriveStore::append(
        &world.fakes.drive_store,
        &of("stable"),
        &envelope,
        promotion.predecessor.as_ref(),
    )
    .unwrap();
}

pub(crate) fn to(version: &str) -> To {
    To::Version(Version::new(version))
}

/// A report of `installation` of `lib` running `version` at `index`, from
/// an apply at `at`, signed by `signer`, recorded through the drive store and
/// attached to the index, as an apply makes it.
pub(crate) fn report(
    world: &World,
    signer: &str,
    installation: &str,
    (version, index): (&str, &Digest),
    at: u64,
) -> Newest {
    let theirs = FakeSigner::new();
    let id = SignerId::new(signer);
    theirs.hold(&id);
    let report = Reported {
        installation: inst(installation),
        component: lib(),
        channel: ChannelName::new("stable"),
        version: Version::new(version),
        index: index.clone(),
        runs: index.clone(),
        converged_at: "2025-12-31T00:00:00Z".into(),
        at,
        credentials: Default::default(),
    };
    // The revision the index names, as an apply's report names it.
    let revision = if version == "0.1.0" {
        world.start.clone()
    } else {
        world.head.clone()
    };
    let envelope = theirs.sign(&report.claim(revision), &id).unwrap();
    timber_seams::DriveStore::record(
        &world.fakes.drive_store,
        &timber_seams::Record::Report(timber_seams::InstallationReport {
            installation: report.installation.clone(),
            component: report.component.clone(),
            channel: report.channel.clone(),
            index: index.clone(),
            envelope: envelope.clone(),
        }),
    )
    .unwrap();
    world.fakes.store.attach(index, &envelope).unwrap();
    Newest {
        claim: envelope.digest(),
        report,
    }
}

/// The policy's move on the installations' reports, asked at `at`.
pub(crate) fn followed(world: &World, at: u64) -> SeamResult<Follows> {
    followed_over(world, &world.fakes.seams(), at)
}

/// [`followed`] over `seams`.
pub(crate) fn followed_over(
    world: &World,
    seams: &timber_seams::Seams,
    at: u64,
) -> SeamResult<Follows> {
    follow(
        seams,
        &world.history(),
        &FollowAsk {
            branch: Branch::new("main"),
            component: Some(lib()),
            signer: SignerId::new(GATE),
            at,
        },
    )
}

/// The one channel's answer of `follows`, which must name `channel`.
pub(crate) fn only(follows: SeamResult<Follows>, channel: &str) -> SeamResult<After> {
    let follows = follows.expect("follow answered");
    assert_eq!(follows.channels.len(), 1, "{follows:?}");
    let (id, answer) = follows.channels.into_iter().next().unwrap();
    assert_eq!(id, of(channel));
    answer
}

/// The version and index a move answered `Moved` went to.
pub(crate) fn moved_to(answer: &SeamResult<After>) -> (Version, Digest) {
    match answer {
        Ok(After::Promoted(Promoted::Moved { to, .. })) => (to.version.clone(), to.index.clone()),
        other => panic!("answered {other:?}, not moved"),
    }
}

pub(crate) fn chain_of(world: &World, channel: &ChannelId) -> Vec<Promotion> {
    match world.fakes.drive_store.chain(channel) {
        Ok(chain) => chain
            .claims
            .iter()
            .map(|e| Promotion::of(&Claim::from_envelope(e).unwrap()).unwrap())
            .collect(),
        Err(SeamError::Absent(_)) => vec![],
        Err(not) => panic!("the chain of {channel} answered {not:?}"),
    }
}

fn refused(answer: SeamResult<After>) -> Why {
    match answer {
        Err(SeamError::Refused(r)) => r.why,
        other => panic!("answered {other:?}, not refused"),
    }
}

/// The appends and signatures made since `before`, the counts of each
/// fake's calls.
pub(crate) fn written_since(world: &World, before: (usize, usize)) -> (usize, usize) {
    (
        world.fakes.drive_store.calls()[before.0..]
            .iter()
            .filter(|c| c.op == DriveStoreOp::Append)
            .count(),
        world.fakes.signer.calls()[before.1..]
            .iter()
            .filter(|c| c.op == SignerOp::Sign)
            .count(),
    )
}

pub(crate) fn counts(world: &World) -> (usize, usize) {
    (
        world.fakes.drive_store.calls().len(),
        world.fakes.signer.calls().len(),
    )
}

// Requirement: The policy's move on reports moves each channel an after
// makes

#[test]
fn a_move_on_reports_to_a_version_built_elsewhere_is_refused_naming_its_build_record() {
    let Two {
        world,
        first,
        second,
    } = two_built("laptop");
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + HOUR);
    moved_to(&only(followed(&world, AT + HOUR), "second"));

    appended_unchecked(&world, ("0.2.0", &second), AT + 2 * HOUR);
    report(&world, DEPLOYER, "srv", ("0.2.0", &second), AT + 3 * HOUR);
    let before = counts(&world);
    let Why::BuildRecord {
        artifact,
        branch,
        revision,
        why,
    } = refused(only(followed(&world, AT + 3 * HOUR), "second"))
    else {
        panic!("second's move to a version built elsewhere was refused for another reason")
    };
    let Ok(timber_seams::Held::Manifest(timber_seams::Manifest::Index(meta))) =
        world.fakes.store.read(&second)
    else {
        panic!("0.2.0's index is not held")
    };
    assert_eq!(artifact, meta.artifacts()[0].digest);
    assert_eq!(
        (branch, revision, why),
        (
            Branch::new("main"),
            world.head.clone(),
            timber_seams::Unbuilt::NoProvenance
        )
    );
    assert_eq!(written_since(&world, before), (0, 0));
    let chain = chain_of(&world, &of("second"));
    let indexes: Vec<&Digest> = chain.iter().map(|p| &p.to.index).collect();
    assert_eq!(
        indexes,
        [&first],
        "second moved to a version built elsewhere"
    );
}

#[test]
fn no_channel_an_after_makes_answers_none_and_reads_no_report() {
    let Two { world, first, .. } = two();
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + HOUR);
    let before = world.fakes.store.calls().len();
    assert_eq!(
        followed(&world, AT + HOUR),
        Ok(Follows { channels: vec![] })
    );
    assert!(
        world.fakes.store.calls()[before..]
            .iter()
            .all(|c| c.op != StoreOp::ClaimsOf),
        "a report was read"
    );
}

// Requirement: A refusal of the policy's whole move is recorded

#[test]
fn a_head_that_did_not_land_is_refused_and_recorded_naming_no_channel() {
    let Two { world, .. } = two();
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    let later = world.repo.touch("feat: lib again", &["crates/lib"]);
    let (before, refusals) = (
        counts(&world),
        world.fakes.drive_store.refusals_recorded().len(),
    );

    let Err(SeamError::Refused(r)) = followed(&world, 1) else {
        panic!("a head that did not land was followed")
    };
    assert_eq!(
        r.why,
        Why::NotLanded {
            branch: Branch::new("main"),
            revision: later.clone(),
        }
    );
    let recorded = world.fakes.drive_store.refusals_recorded()[refusals..].to_vec();
    let [recorded] = <[_; 1]>::try_from(recorded).unwrap();
    assert_eq!(recorded.act, Act::Promote);
    assert_eq!(recorded.branch, Some(Branch::new("main")));
    assert_eq!(recorded.revision, Some(later));
    assert_eq!(recorded.component, Some(lib()));
    assert_eq!(recorded.channel, None);
    assert_eq!(written_since(&world, before), (0, 0));
    assert!(chain_of(&world, &of("second")).is_empty());
}

// Requirement: A channel whose installations disagree is held

#[test]
fn two_installations_that_disagree_hold_the_channel_naming_each_and_nothing_is_written() {
    let Two {
        world,
        first,
        second,
    } = two();
    declares(&world, "us");
    declares(&world, "asia");
    after(&world, "eu", &["us", "asia"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    move_to(&world, to("0.2.0"), AT + HOUR);
    let us = report(&world, DEPLOYER, "us", ("0.2.0", &second), AT + 2 * HOUR);
    let asia = report(&world, DEPLOYER, "asia", ("0.1.0", &first), AT + 2 * HOUR);
    let before = counts(&world);
    let answer = only(followed(&world, AT + 3 * HOUR), "eu");
    assert_eq!(
        answer,
        Ok(After::Held {
            reports: vec![(inst("us"), Ok(us)), (inst("asia"), Ok(asia))],
        })
    );
    assert_eq!(written_since(&world, before), (0, 0));
    assert!(chain_of(&world, &of("eu")).is_empty());
}

#[test]
fn reports_the_drive_store_answers_as_last_read_hold_the_channel_unreadable_naming_the_drive_store()
{
    let Two { world, first, .. } = two();
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + HOUR);
    // The drive store answered srv's reports once; then its source stops
    // answering, and it answers them as last read.
    world
        .fakes
        .drive_store
        .reports(&inst("srv"), &lib())
        .unwrap();
    world.fakes.drive_store.unreachable("not connected");
    let before = counts(&world);

    let answer = only(followed(&world, AT + HOUR), "second");
    let Ok(After::Held { reports }) = answer else {
        panic!("answered {answer:?}, not held")
    };
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert_eq!(reports[0].0, inst("srv"));
    match &reports[0].1 {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, timber_seams::Seam::DriveStore, "{u:?}");
            assert_eq!(u.said.as_deref(), Some("not connected"));
            assert!(u.what.contains("as last read"), "{}", u.what);
        }
        other => panic!("srv's newest report answered {other:?}"),
    }
    assert_eq!(written_since(&world, before), (0, 0));
}

// Requirement: Each reader counts an installation's reports through its
// own signers

/// `eu` after `us`, whose reports count through `deployer` alone, which
/// names `named`, and `deployer`'s report that `us` runs 0.1.0: what the
/// policy's move answers for `eu`, and the index reported.
fn eu_after_us_by_a_deployer_naming(named: &str) -> (SeamResult<After>, Digest) {
    let Two { world, first, .. } = two();
    declares(&world, "us");
    let reporter = NamedSigner {
        installations: Some(vec![named.into()]),
        ..deployer()
    };
    world.fakes.policy.after(
        &of("eu"),
        &[inst("us")],
        &[reporter],
        bound(vec![], &[gate()], &[]),
    );
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "us", ("0.1.0", &first), AT + HOUR);
    (only(followed(&world, AT + HOUR), "eu"), first)
}

#[test]
fn an_after_counts_its_installations_signers() {
    let (answer, _) = eu_after_us_by_a_deployer_naming("lib.eu");
    let Ok(After::Held { reports }) = answer else {
        panic!("answered {answer:?}, not held")
    };
    let [(us, Err(SeamError::Absent(a)))] = &reports[..] else {
        panic!("us answered {reports:?}, not absent")
    };
    assert_eq!(*us, inst("us"));
    assert!(
        a.what.contains("installation us of lib")
            && a.what
                .ends_with("the policy lets no signer claim a report of it"),
        "{}",
        a.what
    );

    let (answer, first) = eu_after_us_by_a_deployer_naming("lib.us");
    assert_eq!(moved_to(&answer), (Version::new("0.1.0"), first));
}

// Requirement: The policy's move is checked as every move is

#[test]
fn a_report_by_a_signer_that_may_not_report_counts_for_nothing_and_holds_the_channel() {
    let Two { world, first, .. } = two();
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    report(&world, "desk", "srv", ("0.1.0", &first), AT + HOUR);
    let answer = only(followed(&world, AT + HOUR), "second");
    let Ok(After::Held { reports }) = answer else {
        panic!("answered {answer:?}, not held")
    };
    assert!(matches!(&reports[..], [(e, Err(SeamError::Absent(_)))] if *e == inst("srv")));
    assert!(chain_of(&world, &of("second")).is_empty());
}

#[test]
fn the_policys_refused_move_on_reports_is_recorded_naming_the_policys_revision_and_the_index() {
    let Two { world, first, .. } = two();
    let review = wanted(ClaimKind::Review, vec![named("desk", &[ClaimKind::Review])]);
    after(
        &world,
        "second",
        &["srv"],
        bound(vec![review], &[gate()], &[]),
    );
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + HOUR);
    let before = world.fakes.drive_store.refusals_recorded().len();
    let answer = only(followed(&world, AT + HOUR), "second");
    let words = answer.as_ref().unwrap_err().to_string();
    refused(answer);
    let refusals = world.fakes.drive_store.refusals_recorded();
    assert_eq!(refusals.len(), before + 1, "{refusals:?}");
    let refusal = refusals.last().unwrap();
    assert_eq!(refusal.act, Act::Promote);
    assert_eq!(refusal.branch, Some(Branch::new("main")));
    assert_eq!(
        refusal.revision,
        Some(world.history().head(&world.main).unwrap()),
        "the refusal does not name the revision the policy was read at"
    );
    assert_eq!(refusal.component, Some(lib()));
    assert_eq!(refusal.channel, Some(ChannelName::new("second")));
    assert_eq!(refusal.version, Some(Version::new("0.1.0")));
    assert_eq!(refusal.index, Some(first));
    assert_eq!(refusal.words, words);
}

// Requirement: The policy's move is signed by one of the channel's promoters

#[test]
fn a_host_that_is_not_a_promoter_is_refused_naming_both_and_reads_no_report() {
    let Two { world, first, .. } = two();
    after(
        &world,
        "second",
        &["srv"],
        bound(vec![], &[named(DEPLOYER, &[ClaimKind::Promotion])], &[]),
    );
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + HOUR);
    let before = (counts(&world), world.fakes.store.calls().len());
    let why = refused(only(followed(&world, AT + HOUR), "second"));
    assert_eq!(
        why,
        Why::NotPromoter {
            channel: of("second"),
            signer: SignerId::new(GATE),
            promoters: vec![SignerId::new(DEPLOYER)],
        }
    );
    assert_eq!(
        why.to_string(),
        "gate may not promote lib/second; its promoters are deployer"
    );
    assert_eq!(written_since(&world, before.0), (0, 0));
    assert!(
        world.fakes.store.calls()[before.1..]
            .iter()
            .all(|c| c.op != StoreOp::ClaimsOf),
        "a report was read"
    );
}

// Requirement: Each channel is answered on its own

#[test]
fn two_channels_after_srv_one_moves_and_the_other_is_refused_naming_the_review() {
    let Two { world, first, .. } = two();
    let review = wanted(ClaimKind::Review, vec![named("desk", &[ClaimKind::Review])]);
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    after(
        &world,
        "third",
        &["srv"],
        bound(vec![review], &[gate()], &[]),
    );
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + HOUR);
    let follows = followed(&world, AT + HOUR).unwrap();
    let channels: Vec<&ChannelId> = follows.channels.iter().map(|(c, _)| c).collect();
    assert_eq!(channels, [&of("second"), &of("third")]);
    assert_eq!(moved_to(&follows.channels[0].1).1, first);
    assert!(
        matches!(
            &follows.channels[1].1,
            Err(SeamError::Refused(r)) if matches!(r.why, Why::Wanting { kind: ClaimKind::Review, .. })
        ),
        "{:?}",
        follows.channels[1].1
    );
    assert_eq!(chain_of(&world, &of("second")).len(), 1);
    assert!(chain_of(&world, &of("third")).is_empty());
}

// Requirement: A channel wanting a requirement waits

/// `eu`, after `us` with no soak time and requiring a passed test of
/// `smoke` on `us`, waits on `us`'s report naming the version and the
/// test, since `us` may yet pass it; nothing is signed, appended or
/// recorded (stable-moves-once-every-requirement-of-its-policy-holds).
#[test]
fn eu_wanting_the_smoke_check_on_us_waits_on_reports_naming_the_version_and_the_test() {
    let Two { world, first, .. } = two();
    declares(&world, "us");
    let smoke = RequiredClaim {
        installation: Some(inst("us")),
        suite: Some(timber_seams::Suite::new("smoke")),
        ..wanted(ClaimKind::Test, vec![named(DEPLOYER, &[ClaimKind::Test])])
    };
    after(
        &world,
        "eu",
        &["us"],
        bound(vec![smoke.clone()], &[gate()], &[]),
    );
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "us", ("0.1.0", &first), AT + HOUR);
    let before = counts(&world);
    let answer = only(followed(&world, AT + HOUR), "eu");
    assert_eq!(
        answer,
        Ok(After::Waits {
            waits: timber_seams::Waits {
                version: Version::new("0.1.0"),
                index: first,
                wanting: smoke,
                ran: None,
                checks: vec![],
            },
            unknown_keys: vec![]
        })
    );
    assert_eq!(written_since(&world, before), (0, 0));
    assert!(world.fakes.drive_store.refusals_recorded().is_empty());
    assert!(chain_of(&world, &of("eu")).is_empty());
}

/// `eu`, after `us` and requiring the checks `cli:test-tools` and
/// `cli:test-e2e`, waits on `us`'s report naming the version and the one
/// check not recorded at its revision, since it may yet pass; nothing is
/// signed, appended or recorded.
#[test]
fn eu_waits_on_its_checks_on_reports() {
    let Two { world, first, .. } = two();
    declares(&world, "us");
    let checks = [TOOLS, E2E].map(required_check);
    after(
        &world,
        "eu",
        &["us"],
        bound(checks.to_vec(), &[gate()], &[]),
    );
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "us", ("0.1.0", &first), AT + HOUR);
    world.checked(
        &world.start,
        TOOLS,
        timber_seams::Outcome::Pass,
        world::FORGE,
    );
    let before = counts(&world);
    let Ok(After::Waits { waits, .. }) = only(followed(&world, AT + HOUR), "eu") else {
        panic!("eu did not wait")
    };
    assert_eq!(waits.version, Version::new("0.1.0"));
    assert_eq!(
        waits.to_string(),
        format!("waits for 0.1.0 ({first}): check cli:test-e2e missing (counted from forge)")
    );
    assert_eq!(written_since(&world, before), (0, 0));
    assert!(world.fakes.drive_store.refusals_recorded().is_empty());
    assert!(chain_of(&world, &of("eu")).is_empty());
}

// Requirement: Follow prints one line for each channel its answer names

#[test]
fn each_channel_and_each_held_report_is_in_the_one_form_naming_it() {
    let Two { world, second, .. } = two();
    declares(&world, "us");
    declares(&world, "asia");
    after(&world, "eu", &["us", "asia"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.2.0"), AT);
    let us = report(&world, DEPLOYER, "us", ("0.2.0", &second), AT + HOUR);
    let follows = followed(&world, AT + HOUR).unwrap();
    let value = serde_json::to_value(&follows).unwrap();
    let channel = &value["channels"][0];
    assert_eq!(channel["channel"], json!(of("eu")));
    assert_eq!(channel["answer"], "ok");
    assert_eq!(channel["value"]["after"], "held");
    let reports = &channel["value"]["reports"];
    assert_eq!(reports[0]["installation"], "us");
    assert_eq!(reports[0]["answer"], "ok");
    assert_eq!(reports[0]["value"]["claim"], json!(us.claim));
    assert_eq!(reports[1]["installation"], "asia");
    assert_eq!(reports[1]["answer"], "absent");
}

#[test]
fn a_move_on_reports_judges_the_index_they_name_and_resolves_no_name() {
    let Two { world, second, .. } = two();
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    move_to(&world, to("0.2.0"), AT + HOUR);
    report(&world, DEPLOYER, "srv", ("0.2.0", &second), AT + 2 * HOUR);
    let before = world.fakes.store.calls().len();
    let answer = only(followed(&world, AT + 2 * HOUR), "second");
    assert_eq!(moved_to(&answer), (Version::new("0.2.0"), second.clone()));
    assert!(
        !world.fakes.store.calls()[before..]
            .iter()
            .any(|c| c.op == StoreOp::Resolve
                && !c.given["name"]
                    .as_str()
                    .unwrap_or_default()
                    .starts_with("channel/")),
        "the move on reports resolved a version's name"
    );
}

/// The policy's move on a publish, `timber follow <version>`: each channel
/// that follows each publish moved by the host's signer as one of its
/// promoters, naming `ci` and the publish.
pub(crate) mod on_publish {
    use crate::world::{build_of, required_check, version_of, World, E2E, HOST, LANDING, TOOLS};
    use timber_core::{follow_publish, After, FollowPublish, Promoted, PublishFollowed, Published};
    use timber_fakes::{DriveStoreOp, Fault, PolicyOp, Recording, SignerOp, StoreOp, Times};
    use timber_seams::{
        channel_name, Act, Approvers, AskedOf, Asker, Audience, Branch, Cause, ChannelId,
        ChannelName, Check, Claim, ClaimKind, ComponentName, Digest, DriveStore, NamedSigner,
        Outcome, Promotion, Required, RequiredClaim, SeamError, SeamResult, SignerId, Store,
        Version, Why,
    };

    /// The moment every move here is made at.
    const AT: u64 = 1_767_225_600;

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

    /// The host, whose key stands for main's CI job, as a promoter.
    pub(crate) fn host() -> NamedSigner {
        named(HOST, &[ClaimKind::Provenance, ClaimKind::Promotion], &[])
    }

    pub(crate) fn of(component: &str, name: &str) -> ChannelId {
        ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
    }

    fn beta() -> ChannelId {
        of("lib", "beta")
    }

    fn tested() -> RequiredClaim {
        RequiredClaim {
            kind: ClaimKind::Verdict,
            check: Some(Check::new("test")),
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![named(LANDING, &[ClaimKind::Verdict], &["test"])],
            asked_of: AskedOf::Built,
        }
    }

    fn reviewed() -> RequiredClaim {
        RequiredClaim {
            kind: ClaimKind::Review,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![named("reviewer", &[ClaimKind::Review], &[])],
            asked_of: AskedOf::Built,
        }
    }

    /// `channel` follows each publish, taking prereleases where
    /// `prereleases`, requires `claims` and is promoted by `promoters`.
    pub(crate) fn follows(
        world: &World,
        channel: &ChannelId,
        prereleases: bool,
        claims: Vec<RequiredClaim>,
        promoters: Vec<NamedSigner>,
    ) {
        world.fakes.policy.require(
            Audience::Channel(channel.clone()),
            Required::Channel {
                claims,
                bound_to: None,
                approvers: Approvers::NoneNamed(promoters.clone()),
                promoted_by: promoters,
            },
        );
        world.fakes.policy.auto(channel, prereleases);
    }

    /// `world`'s `lib` published at its head, each output's build
    /// carrying the landing's passing `test` and its task's passing
    /// verdict, the claims each version requires the host's provenance
    /// and the verdict of `test`.
    fn published_in(world: World) -> (World, Published) {
        for o in ["lib-pack", "lib-docs"] {
            world.verdict("test", &build_of(o, &world.head), Outcome::Pass, LANDING);
        }
        world.tasks_passed(&["lib-pack", "lib-docs"]);
        world.fakes.policy.require(
            Audience::Acceptance,
            Required::Acceptance {
                claims: vec![
                    RequiredClaim {
                        kind: ClaimKind::Provenance,
                        check: None,
                        installation: None,
                        suite: None,
                        soak_time: None,
                        signers: vec![named(HOST, &[ClaimKind::Provenance], &[])],
                        asked_of: AskedOf::Every,
                    },
                    tested(),
                ],
            },
        );
        world.pushed(&["lib-pack", "lib-docs"]);
        let published = world.publish_one(&world.ask_for("lib")).unwrap();
        (world, published)
    }

    /// `lib` published, `beta` following each publish under no claim of
    /// its own, the host its promoter.
    pub(crate) fn beta_world() -> (World, Published) {
        let (world, published) = published_in(World::new());
        follows(&world, &beta(), false, vec![], vec![host()]);
        (world, published)
    }

    /// [`beta_world`], `lib`'s publish recorded as made into the store
    /// `name`, which the fakes open as their bound store, where the bytes
    /// went.
    fn beta_world_recorded_as(name: &str) -> (World, Published) {
        let world = World::new();
        world.fakes.stores.bind(name, world.fakes.store.clone());
        for o in ["lib-pack", "lib-docs"] {
            world.verdict("test", &build_of(o, &world.head), Outcome::Pass, LANDING);
        }
        world.tasks_passed(&["lib-pack", "lib-docs"]);
        world.fakes.policy.require(
            Audience::Acceptance,
            Required::Acceptance {
                claims: vec![
                    RequiredClaim {
                        kind: ClaimKind::Provenance,
                        check: None,
                        installation: None,
                        suite: None,
                        soak_time: None,
                        signers: vec![named(HOST, &[ClaimKind::Provenance], &[])],
                        asked_of: AskedOf::Every,
                    },
                    tested(),
                ],
            },
        );
        world.pushed(&["lib-pack", "lib-docs"]);
        let ask = timber_core::Ask {
            store: timber_seams::Source::new(timber_seams::Seam::Store, name),
            ..world.ask_for("lib")
        };
        let published = world.publish_one(&ask).unwrap();
        follows(&world, &beta(), false, vec![], vec![host()]);
        (world, published)
    }

    fn followed(world: &World, version: &str) -> SeamResult<PublishFollowed> {
        follow_publish(
            &world.fakes.seams(),
            &world.history(),
            &FollowPublish {
                branch: Branch::new("main"),
                component: Some(ComponentName::new("lib")),
                version: Version::new(version),
                signer: SignerId::new(HOST),
                at: AT,
            },
        )
    }

    /// Each channel's answer, by channel.
    fn channels(answer: SeamResult<PublishFollowed>) -> Vec<(ChannelId, SeamResult<After>)> {
        answer.expect("the policy's move answered").channels
    }

    fn moved(answer: &SeamResult<After>) -> bool {
        matches!(answer, Ok(After::Promoted(Promoted::Moved { .. })))
    }

    fn refusal(answer: &SeamResult<After>) -> &timber_seams::Refusal {
        match answer {
            Err(SeamError::Refused(r)) => r,
            other => panic!("the channel was not refused: {other:?}"),
        }
    }

    fn named_at(world: &World, channel: &ChannelId) -> Option<Digest> {
        world.fakes.store.resolve(&channel_name(channel)).ok()
    }

    fn chain_of(world: &World, channel: &ChannelId) -> Vec<Promotion> {
        match world.fakes.drive_store.chain(channel) {
            Ok(chain) => chain
                .claims
                .iter()
                .map(|e| Promotion::of(&Claim::from_envelope(e).unwrap()).unwrap())
                .collect(),
            Err(SeamError::Absent(_)) => vec![],
            Err(not) => panic!("the chain of {channel} answered {not:?}"),
        }
    }

    /// The writes and signs the fakes were asked since `before`.
    fn writes_since(world: &World, before: (usize, usize, usize)) -> Vec<String> {
        let mut writes: Vec<String> = world.fakes.store.calls()[before.0..]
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
            .collect();
        writes.extend(
            world.fakes.drive_store.calls()[before.1..]
                .iter()
                .filter(|c| c.op == DriveStoreOp::Append)
                .map(|c| format!("drive store {:?}", c.op)),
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
            world.fakes.drive_store.calls().len(),
            world.fakes.signer.calls().len(),
        )
    }

    // Requirement: A check reads the channel's policy at the governed
    // branch's landed head

    /// A claim that `beta` asks from a revision landed after `0.2.0`'s
    /// publish refuses its move, the answer naming the later revision as
    /// the one the channel's policy was read at; the claim added to
    /// `[acceptance]` there is not asked.
    #[test]
    fn a_channels_claim_landed_after_the_publish_refuses_the_policys_move() {
        let (world, _) = beta_world();
        let later = world.next("chore: ask a review");
        let held = timber_seams::Policy::policy_for(
            &world.fakes.policy,
            &world.head,
            &Audience::Acceptance,
        );
        let mut claims = held.unwrap().claims().to_vec();
        claims.push(reviewed());
        let acceptance = Required::Acceptance { claims };
        world
            .fakes
            .policy
            .require_at(&later, Audience::Acceptance, acceptance);
        let answer = followed(&world, "0.2.0").unwrap();
        assert_eq!(answer.policy_at, later);
        assert!(moved(&answer.channels[0].1), "{answer:?}");

        let (world, _) = beta_world();
        let later = world.next("chore: ask a review");
        world.fakes.policy.require_at(
            &later,
            Audience::Channel(beta()),
            Required::Channel {
                claims: vec![reviewed()],
                bound_to: None,
                promoted_by: vec![host()],
                approvers: Approvers::NoneNamed(vec![host()]),
            },
        );
        let answer = followed(&world, "0.2.0").unwrap();
        assert_eq!(answer.policy_at, later);
        let [(channel, refused)] = <[_; 1]>::try_from(answer.channels).unwrap();
        assert_eq!(channel, beta());
        assert!(
            matches!(
                refusal(&refused).why,
                Why::Wanting {
                    kind: ClaimKind::Review,
                    ..
                }
            ),
            "{refused:?}"
        );
        assert_eq!(chain_of(&world, &beta()), vec![]);
    }

    #[test]
    fn an_unreadable_channels_answer_moves_nothing() {
        let (world, _) = beta_world();
        world.fakes.policy.fault(
            PolicyOp::Channels,
            Fault::Unreadable("the policy cannot be read".into()),
            Times::UntilHealed,
        );
        let before = counts(&world);
        let Err(SeamError::Unreadable(u)) = followed(&world, "0.2.0") else {
            panic!("an unreadable channels answer moved a channel")
        };
        assert_eq!(u.said.as_deref(), Some("the policy cannot be read"));
        assert_eq!(writes_since(&world, before), Vec::<String>::new());
    }

    #[test]
    fn a_refusal_the_drive_store_cannot_record_carries_its_words_beside() {
        let (world, _) = beta_world();
        world.fakes.policy.require(
            Audience::Channel(beta()),
            Required::Channel {
                claims: vec![reviewed()],
                bound_to: None,
                promoted_by: vec![host()],
                approvers: Approvers::NoneNamed(vec![host()]),
            },
        );
        world.fakes.drive_store.fault_recording(
            Recording::Refusal,
            Fault::Unreadable("disk full".into()),
            Times::UntilHealed,
        );
        let answer = channels(followed(&world, "0.2.0"));
        let r = refusal(&answer[0].1);
        assert!(matches!(r.why, Why::Wanting { .. }), "{r:?}");
        assert!(
            r.unrecorded
                .as_deref()
                .is_some_and(|u| u.contains("disk full")),
            "{r:?}"
        );
    }

    /// The policy's move of `version` over `seams`, of `component` or of
    /// none named.
    fn followed_over(
        world: &World,
        seams: &timber_seams::Seams,
        component: Option<&str>,
        version: &str,
    ) -> SeamResult<PublishFollowed> {
        follow_publish(
            seams,
            &world.history(),
            &FollowPublish {
                branch: Branch::new("main"),
                component: component.map(ComponentName::new),
                version: Version::new(version),
                signer: SignerId::new(HOST),
                at: AT,
            },
        )
    }

    /// The one refusal the drive store recorded since `before` refusals.
    fn one_refusal_since(world: &World, before: usize) -> timber_seams::ActRefused {
        let recorded = world.fakes.drive_store.refusals_recorded();
        let [one] = <[_; 1]>::try_from(recorded[before..].to_vec()).unwrap_or_else(|all| {
            panic!("the drive store recorded other than one refusal: {all:?}")
        });
        one
    }

    // Requirement: A refusal of the policy's whole move is recorded

    #[test]
    fn a_version_whose_revision_did_not_land_is_refused_and_recorded_naming_no_channel() {
        let (world, _) = beta_world();
        let later = world.repo.touch("feat: lib again", &["crates/lib"]);
        let landing = timber_fakes::FakeLanding::new();
        landing.land(&world.main, &later);
        let mut seams = world.fakes.seams();
        seams.landing = Box::new(landing);
        let (before, refusals) = (
            counts(&world),
            world.fakes.drive_store.refusals_recorded().len(),
        );

        let Err(SeamError::Refused(r)) = followed_over(&world, &seams, Some("lib"), "0.2.0") else {
            panic!("a version whose revision did not land was followed")
        };
        assert_eq!(
            r.why,
            Why::NotLanded {
                branch: Branch::new("main"),
                revision: world.head.clone(),
            }
        );
        assert!(r.unrecorded.is_none(), "{r:?}");
        let recorded = one_refusal_since(&world, refusals);
        assert_eq!(recorded.act, Act::Promote);
        assert_eq!(recorded.branch, Some(Branch::new("main")));
        assert_eq!(recorded.revision, Some(later));
        assert_eq!(recorded.component, Some(ComponentName::new("lib")));
        assert_eq!(recorded.version, Some(Version::new("0.2.0")));
        assert_eq!(recorded.channel, None);
        assert!(
            recorded.words.contains(world.head.as_str()),
            "{}",
            recorded.words
        );
        assert_eq!(writes_since(&world, before), Vec::<String>::new());
        assert!(chain_of(&world, &beta()).is_empty());
    }

    // Requirement: A move the policy has made already appends nothing

    #[test]
    fn a_second_policys_move_to_the_version_beta_is_at_signs_and_appends_nothing() {
        let (world, published) = beta_world();
        let (_, index) = version_of(&published);
        let answer = channels(followed(&world, "0.2.0"));
        let Ok(After::Promoted(Promoted::Moved { claim, .. })) = &answer[0].1 else {
            panic!("beta was not moved: {answer:?}")
        };
        let chain = world.fakes.drive_store.chain(&beta()).unwrap().claims;
        assert_eq!(chain[0].digest(), *claim);
        assert!(world
            .fakes
            .store
            .claims_of(index)
            .unwrap()
            .contains(&chain[0]));
        assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));

        // Again, the chain at the version: there, nothing signed or
        // appended, the store brought to the promotion chain.
        let before = counts(&world);
        let again = channels(followed(&world, "0.2.0"));
        assert!(
            matches!(again[0].1, Ok(After::Promoted(Promoted::There { .. }))),
            "{again:?}"
        );
        let writes = writes_since(&world, before);
        assert!(
            writes.iter().all(|w| w.starts_with("store Name")),
            "{writes:?}"
        );
    }

    // Requirement: The policy's move and the drive store learn a channel
    // through the answer

    #[test]
    fn the_policys_move_over_a_fake_policy_moves_edge_in_a_history_holding_no_policy_file() {
        use crate::common::{self, Fixture};
        use timber_fakes::Fakes;
        use timber_seams::{
            Artifact, ArtifactMeta, Ecosystem, EcosystemName, IndexMeta, Manifest, Name, Signer,
            REPOSITORY_COMPONENT,
        };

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
        fakes
            .signer
            .in_run(&SignerId::new(HOST), Some(&Branch::new("main")));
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
            body: serde_json::json!({}),
        };
        let provenance = fakes
            .signer
            .sign(&provenance, &SignerId::new(HOST))
            .unwrap();
        fakes.store.attach(&artifact, &provenance).unwrap();

        let edge = ChannelId::new(None, ChannelName::new("edge"));
        fakes.policy.require(
            Audience::Acceptance,
            Required::Acceptance {
                claims: vec![RequiredClaim {
                    kind: ClaimKind::Provenance,
                    check: None,
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: vec![named(HOST, &[ClaimKind::Provenance], &[])],
                    asked_of: AskedOf::Every,
                }],
            },
        );
        fakes.policy.require(
            Audience::Channel(edge.clone()),
            Required::Channel {
                claims: vec![],
                bound_to: None,
                promoted_by: vec![host()],
                approvers: Approvers::NoneNamed(vec![host()]),
            },
        );
        fakes.policy.auto(&edge, false);

        let answer = follow_publish(
            &fakes.seams(),
            &history,
            &FollowPublish {
                branch: Branch::new("main"),
                component: None,
                version: Version::new("0.1.0"),
                signer: SignerId::new(HOST),
                at: AT,
            },
        )
        .expect("the policy's move answered");
        assert_eq!(answer.index, index);
        assert_eq!(answer.policy_at, head);
        let [(channel, moved_edge)] = <[_; 1]>::try_from(answer.channels).unwrap();
        assert_eq!(channel, edge);
        assert!(moved(&moved_edge), "{moved_edge:?}");
        assert_eq!(fakes.store.resolve(&channel_name(&edge)), Ok(index));
        let chain = fakes.drive_store.chain(&edge).unwrap().claims;
        let [made] = <[_; 1]>::try_from(chain).unwrap();
        let made = Promotion::of(&Claim::from_envelope(&made).unwrap()).unwrap();
        assert_eq!(made.asked_by, Some(SignerId::new(HOST)));
        assert_eq!(made.asker, Some(Asker::Ci));
        assert!(
            fakes
                .policy
                .calls()
                .iter()
                .all(|c| c.given["revision"] == head.as_str()),
            "the policy was read at another revision than the landed head"
        );
    }

    // Requirement: The policy's move on a publish moves each auto channel
    // bound to another along what it held

    /// `channel` bound to `to` of `lib`, auto where `auto`, manual
    /// otherwise, requiring `claims` and promoted by the host.
    fn bound_to(
        world: &World,
        channel: &ChannelId,
        to: &str,
        auto: bool,
        claims: Vec<RequiredClaim>,
    ) {
        world.fakes.policy.require(
            Audience::Channel(channel.clone()),
            Required::Channel {
                claims,
                bound_to: Some(ChannelName::new(to)),
                approvers: Approvers::NoneNamed(vec![host()]),
                promoted_by: vec![host()],
            },
        );
        if auto {
            world.fakes.policy.auto(channel, false);
        }
    }

    /// The one promotion of `channel`'s chain.
    fn the_one_move(world: &World, channel: &ChannelId) -> Promotion {
        let chain = chain_of(world, channel);
        let [made] = <[_; 1]>::try_from(chain)
            .unwrap_or_else(|all| panic!("{channel}'s chain holds other than one move: {all:?}"));
        made
    }

    /// An auto `stable` bound to `beta` moves in the same run as `beta`,
    /// after it, to the same index, each promotion naming `ci` and the
    /// publish as its cause
    /// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers,
    /// a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
    #[test]
    fn an_auto_stable_bound_to_beta_moves_after_beta_in_one_run() {
        let (world, published) = beta_world();
        let (_, index) = version_of(&published);
        let stable = of("lib", "stable");
        bound_to(&world, &stable, "beta", true, vec![]);
        let answer = channels(followed(&world, "0.2.0"));
        let order: Vec<&ChannelId> = answer.iter().map(|(c, _)| c).collect();
        assert_eq!(order, [&beta(), &stable]);
        assert!(answer.iter().all(|(_, a)| moved(a)), "{answer:?}");
        for channel in [beta(), stable] {
            let made = the_one_move(&world, &channel);
            assert_eq!(&made.to.index, index, "{channel}");
            assert_eq!(made.asker, Some(Asker::Ci), "{channel}");
            assert!(
                matches!(&made.cause, Some(Cause::Publish { index: i, .. }) if i == index),
                "{channel}: {made:?}"
            );
            assert_eq!(
                named_at(&world, &channel).as_ref(),
                Some(index),
                "{channel}"
            );
        }
    }

    /// An auto channel bound to another moves after it whatever the
    /// channels answer's order: `apex`, listed before `beta`, moves after
    /// it.
    #[test]
    fn an_auto_channel_moves_after_the_channel_it_is_bound_to_whatever_the_answers_order() {
        let (world, _) = beta_world();
        let apex = of("lib", "apex");
        bound_to(&world, &apex, "beta", true, vec![]);
        let answer = channels(followed(&world, "0.2.0"));
        let order: Vec<&ChannelId> = answer.iter().map(|(c, _)| c).collect();
        assert_eq!(order, [&beta(), &apex]);
        assert!(answer.iter().all(|(_, a)| moved(a)), "{answer:?}");
    }

    /// An auto `stable` that requires a review the version lacks is
    /// refused naming it, while `beta` moves.
    #[test]
    fn an_auto_stable_wanting_a_claim_is_refused_naming_it_while_beta_moves() {
        let (world, _) = beta_world();
        let stable = of("lib", "stable");
        bound_to(&world, &stable, "beta", true, vec![reviewed()]);
        let answer = channels(followed(&world, "0.2.0"));
        assert_eq!(answer[0].0, beta());
        assert!(moved(&answer[0].1), "{answer:?}");
        assert_eq!(answer[1].0, stable);
        let r = refusal(&answer[1].1);
        assert!(
            matches!(
                &r.why,
                Why::Wanting {
                    kind: ClaimKind::Review,
                    ..
                }
            ),
            "{r:?}"
        );
        assert!(chain_of(&world, &stable).is_empty());
    }

    /// `beta` moves, and an auto `stable` bound to it, requiring a soak of
    /// `staging` that no report started, waits naming the version and the
    /// soak, with no refusal recorded and no promotion appended
    /// (a-soak-counts-the-versions-after-it).
    #[test]
    fn beta_moves_and_stable_wanting_staging_s_soak_waits_recording_nothing() {
        let (world, published) = beta_world();
        let (_, index) = version_of(&published);
        world.fakes.policy.declares_at(
            &world.head,
            timber_seams::DeclaredInstallation {
                name: timber_seams::InstallationName::new("staging"),
                channel: beta(),
                waits: false,
                approvers: vec![],
                target: None,
                applied_by: None,
                setup: vec![],
                address: None,
                agents: timber_seams::AgentRules::default(),
            },
        );
        let soak = RequiredClaim {
            kind: ClaimKind::Report,
            check: None,
            installation: Some(timber_seams::InstallationName::new("staging")),
            suite: None,
            soak_time: Some(timber_seams::SoakTime::parse("48h").unwrap()),
            signers: vec![named("deployer", &[ClaimKind::Report], &[])],
            asked_of: AskedOf::Every,
        };
        let stable = of("lib", "stable");
        bound_to(&world, &stable, "beta", true, vec![soak.clone()]);
        let answer = channels(followed(&world, "0.2.0"));
        assert_eq!(answer[0].0, beta());
        assert!(moved(&answer[0].1), "{answer:?}");
        assert_eq!(
            answer[1],
            (
                stable.clone(),
                Ok(After::Waits {
                    waits: timber_seams::Waits {
                        version: Version::new("0.2.0"),
                        index: index.clone(),
                        wanting: soak,
                        ran: None,
                        checks: vec![],
                    },
                    unknown_keys: vec![]
                })
            )
        );
        assert!(world.fakes.drive_store.refusals_recorded().is_empty());
        assert!(chain_of(&world, &stable).is_empty());
    }

    /// `beta` moves, and an auto `stable` bound to it, requiring two checks
    /// that no one recorded at the version's revision, waits naming the
    /// version and both, with no refusal recorded and no promotion
    /// appended.
    #[test]
    fn stable_waits_on_its_checks_as_beta_moves_on_a_publish() {
        let (world, published) = beta_world();
        let (_, index) = version_of(&published);
        let stable = of("lib", "stable");
        let checks = [TOOLS, E2E].map(required_check);
        bound_to(&world, &stable, "beta", true, checks.to_vec());
        let answer = channels(followed(&world, "0.2.0"));
        assert_eq!(answer[0].0, beta());
        assert!(moved(&answer[0].1), "{answer:?}");
        let (channel, Ok(After::Waits { waits, .. })) = &answer[1] else {
            panic!("stable did not wait: {answer:?}")
        };
        assert_eq!(*channel, stable);
        assert_eq!(waits.version, Version::new("0.2.0"));
        assert_eq!(
            waits.to_string(),
            format!(
                "waits for 0.2.0 ({index}): check cli:test-tools missing (counted from forge), check cli:test-e2e missing (counted from forge)"
            )
        );
        assert!(world.fakes.drive_store.refusals_recorded().is_empty());
        assert!(chain_of(&world, &stable).is_empty());
    }

    /// A version `beta` is refused leaves an auto `stable` bound to it
    /// unanswered, with no promotion and no refusal recorded of it, as a
    /// channel that takes no prerelease is left out of a prerelease's
    /// answer.
    #[test]
    fn a_version_beta_refuses_leaves_an_auto_stable_unanswered() {
        let (world, _) = beta_world();
        world.fakes.policy.require(
            Audience::Channel(beta()),
            Required::Channel {
                claims: vec![reviewed()],
                bound_to: None,
                promoted_by: vec![host()],
                approvers: Approvers::NoneNamed(vec![host()]),
            },
        );
        let stable = of("lib", "stable");
        bound_to(&world, &stable, "beta", true, vec![]);
        let refusals = world.fakes.drive_store.refusals_recorded().len();
        let answer = channels(followed(&world, "0.2.0"));
        let [(channel, beta_answer)] = <[_; 1]>::try_from(answer).unwrap();
        assert_eq!(channel, beta());
        refusal(&beta_answer);
        assert!(chain_of(&world, &stable).is_empty());
        let recorded = world.fakes.drive_store.refusals_recorded()[refusals..].to_vec();
        assert!(
            recorded
                .iter()
                .all(|r| r.channel != Some(ChannelName::new("stable"))),
            "{recorded:?}"
        );
    }

    /// An auto `lts` bound to a manual `stable` that never held the
    /// version is unanswered; once a person moved `stable` to it, the next
    /// policy's move moves `lts` to it.
    #[test]
    fn an_auto_lts_bound_to_a_manual_stable_moves_once_stable_held_the_version() {
        let (world, published) = beta_world();
        let (_, index) = version_of(&published);
        let (stable, lts) = (of("lib", "stable"), of("lib", "lts"));
        bound_to(&world, &stable, "beta", false, vec![]);
        // `chuck`, who signs `stable`'s move below, is its approver.
        world.fakes.policy.require(
            Audience::Channel(stable.clone()),
            Required::Channel {
                claims: vec![],
                bound_to: Some(ChannelName::new("beta")),
                approvers: Approvers::NoneNamed(vec![crate::world::chuck()]),
                promoted_by: vec![host()],
            },
        );
        bound_to(&world, &lts, "stable", true, vec![]);

        let answer = channels(followed(&world, "0.2.0"));
        let order: Vec<&ChannelId> = answer.iter().map(|(c, _)| c).collect();
        assert_eq!(order, [&beta()], "{answer:?}");
        assert!(chain_of(&world, &lts).is_empty());

        super::appended_unchecked(&world, ("0.2.0", index), AT + 60);
        let answer = channels(followed(&world, "0.2.0"));
        let order: Vec<&ChannelId> = answer.iter().map(|(c, _)| c).collect();
        assert_eq!(order, [&beta(), &lts], "{answer:?}");
        assert!(moved(&answer[1].1), "{answer:?}");
        assert_eq!(&the_one_move(&world, &lts).to.index, index);
    }

    /// A manual `lts` bound to `stable` is unanswered by the policy's
    /// move, though `stable` held the version.
    #[test]
    fn a_manual_lts_bound_to_stable_is_unanswered() {
        let (world, published) = beta_world();
        let (_, index) = version_of(&published);
        let (stable, lts) = (of("lib", "stable"), of("lib", "lts"));
        bound_to(&world, &stable, "beta", false, vec![]);
        bound_to(&world, &lts, "stable", false, vec![]);
        super::appended_unchecked(&world, ("0.2.0", index), AT - 60);

        let answer = channels(followed(&world, "0.2.0"));
        let order: Vec<&ChannelId> = answer.iter().map(|(c, _)| c).collect();
        assert_eq!(order, [&beta()], "{answer:?}");
        assert!(chain_of(&world, &lts).is_empty());
    }

    /// An auto `rc` bound to `alpha`, which takes prereleases, follows
    /// `alpha` to a prerelease, which `beta`, taking releases alone, does
    /// not take (the-version-is-derived-from-history-after-the-landing).
    #[test]
    fn an_auto_rc_bound_to_alpha_follows_it_to_a_prerelease() {
        let (world, published) =
            published_in(World::with_head(crate::world::POLICY, "chore: lib tidied"));
        let (version, index) = version_of(&published);
        let (alpha, rc) = (of("lib", "alpha"), of("lib", "rc"));
        follows(&world, &alpha, true, vec![], vec![host()]);
        follows(&world, &beta(), false, vec![], vec![host()]);
        bound_to(&world, &rc, "alpha", true, vec![]);

        let answer = channels(followed(&world, version.as_str()));
        let order: Vec<&ChannelId> = answer.iter().map(|(c, _)| c).collect();
        assert_eq!(order, [&alpha, &rc], "{answer:?}");
        assert!(answer.iter().all(|(_, a)| moved(a)), "{answer:?}");
        assert_eq!(&the_one_move(&world, &rc).to.index, index);
        assert!(chain_of(&world, &beta()).is_empty());
    }

    /// `beta`'s name in the store at a version before, whose attached
    /// claim, made by `signer` naming `asker` as its kind, none where it
    /// names none, moves `beta` to it, the drive store holding none of `beta`:
    /// that claim. The policy's move, `ci`, names the publish of that
    /// version as its cause and is signed in a run on the governed branch.
    fn beta_attached(world: &World, signer: &str, asker: Option<Asker>) -> timber_seams::Envelope {
        let before = world
            .fakes
            .store
            .put_bytes(b"the version before")
            .unwrap()
            .digest;
        let theirs = timber_fakes::FakeSigner::new();
        theirs.hold(&SignerId::new(signer));
        let cause = (asker == Some(Asker::Ci)).then(|| {
            theirs.in_run(&SignerId::new(signer), Some(&world.main));
            Cause::Publish {
                revision: world.start.clone(),
                index: before.clone(),
            }
        });
        let promotion = Promotion {
            channel: ChannelName::new("beta"),
            component: ComponentName::new("lib"),
            to: timber_seams::Moved {
                version: Version::new("0.1.0"),
                index: before.clone(),
            },
            from: None,
            predecessor: None,
            asked_by: Some(SignerId::new(signer)),
            asker,
            cause,
            executor: None,
            policy: timber_seams::Satisfied {
                revision: world.start.clone(),
                claims: vec![],
            },
            at: AT - 3_600,
        };
        let envelope = timber_seams::Signer::sign(
            &theirs,
            &promotion.claim(world.start.clone()),
            &SignerId::new(signer),
        )
        .unwrap();
        world.fakes.store.attach(&before, &envelope).unwrap();
        world
            .fakes
            .store
            .name(&channel_name(&beta()), &before, None)
            .unwrap();
        assert!(chain_of(world, &beta()).is_empty());
        envelope
    }

    #[test]
    fn a_following_channels_chain_from_before_the_drives_store_is_brought_first() {
        let (world, _) = beta_world();
        let attached = beta_attached(&world, HOST, Some(Asker::Ci));
        let answer = channels(followed(&world, "0.2.0"));
        assert!(moved(&answer[0].1), "{answer:?}");
        let chain = world.fakes.drive_store.chain(&beta()).unwrap().claims;
        assert_eq!(chain.len(), 2);
        assert_eq!(chain[0], attached);
        let made = Promotion::of(&Claim::from_envelope(&chain[1]).unwrap()).unwrap();
        assert_eq!(made.predecessor, Some(attached.digest()));
    }

    #[test]
    fn the_policys_move_refused_after_the_walk_brings_none_of_the_chain() {
        let (world, _) = beta_world();
        world.fakes.policy.require(
            Audience::Channel(beta()),
            Required::Channel {
                claims: vec![reviewed()],
                bound_to: None,
                promoted_by: vec![host()],
                approvers: Approvers::NoneNamed(vec![host()]),
            },
        );
        beta_attached(&world, HOST, Some(Asker::Ci));
        let answer = channels(followed(&world, "0.2.0"));
        assert!(
            !matches!(refusal(&answer[0].1).why, Why::NoAskersKind { .. }),
            "{answer:?}"
        );
        assert!(chain_of(&world, &beta()).is_empty());
    }

    // Requirement: A check finds the version's index by its record first

    /// Whether `store` was asked to read `index` since `before`.
    fn read_of(store: &timber_fakes::FakeStore, before: usize, index: &Digest) -> bool {
        store.calls()[before..]
            .iter()
            .any(|c| c.op == StoreOp::Read && c.given["digest"] == serde_json::json!(index))
    }

    #[test]
    fn timber_follow_names_the_index_its_record_names_and_reads_it_in_that_store() {
        let (world, published) = beta_world_recorded_as("first");
        let (_, index) = version_of(&published);
        let second = timber_fakes::FakeStore::named("second");
        let mut seams = world.fakes.seams();
        seams.store = Box::new(second.clone());
        let before = world.fakes.store.calls().len();
        let answer = followed_over(&world, &seams, Some("lib"), "0.2.0").unwrap();
        assert_eq!(&answer.index, index);
        assert!(moved(&answer.channels[0].1), "{:?}", answer.channels);
        assert!(
            read_of(&world.fakes.store, before, index),
            "the index was not read in first"
        );
        assert!(
            !second.calls().iter().any(|c| c.op == StoreOp::Read
                || (c.op == StoreOp::Resolve
                    && c.given["name"].as_str().is_some_and(|n| n.contains("-v")))),
            "second was asked of the version: {:?}",
            second.calls()
        );
    }

    #[test]
    fn a_channel_is_refused_naming_a_recorded_store_that_serves_no_index() {
        let (world, published) = beta_world_recorded_as("first");
        let (_, index) = version_of(&published);
        let mut seams = world.fakes.seams();
        let stores = timber_fakes::FakeStores::new(world.fakes.store.clone());
        stores.bind("first", timber_fakes::FakeStore::named("first"));
        seams.stores = Box::new(stores);
        let refusals = world.fakes.drive_store.refusals_recorded().len();
        let answer = followed_over(&world, &seams, Some("lib"), "0.2.0").unwrap();
        assert_eq!(&answer.index, index);
        let r = refusal(&answer.channels[0].1);
        assert_eq!(
            r.why,
            Why::Unserved {
                store: "first".into(),
                index: index.clone(),
            }
        );
        let one = one_refusal_since(&world, refusals);
        assert_eq!(one.act, Act::Promote);
        assert_eq!(one.channel, Some(ChannelName::new("beta")));
        assert!(chain_of(&world, &beta()).is_empty());
    }
}

/// The policy's move through the drive store first, over the two versions
/// [`two`] publishes: each move held at the head of `beta`'s chain before
/// the store is asked to move the name, naming the head before it as its
/// predecessor, and refused where another move was appended between its
/// read of the chain and its append.
mod drive_store_first {
    use super::{gate, of, two, Two, AT, GATE};
    use crate::world::World;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use timber_core::{follow_publish, After, FollowPublish, Promoted, PublishFollowed};
    use timber_fakes::{FakeDriveStore, FakeSigner, FakeStore, StoreOp};
    use timber_seams::{
        channel_name, Act, Approvers, Asker, Audience, Branch, Chain, ChannelId, ChannelName,
        Claim, ClaimKind, ComponentName, Digest, DriveStore, Envelope, Moved, Promotion, Required,
        Satisfied, SeamError, SeamResult, Seams, Signer, SignerId, Store, Version, Why,
    };

    /// A drive store that counts the store's calls at each append the core
    /// asks, and, where it holds a rival, appends it at the chain's head
    /// the first time the chain is read, as another mover's would be.
    struct Watched {
        inner: FakeDriveStore,
        store: FakeStore,
        rival: Option<Envelope>,
        read: Cell<bool>,
        appends: Rc<RefCell<Vec<usize>>>,
    }

    impl DriveStore for Watched {
        fn append(&self, c: &ChannelId, p: &Envelope, d: Option<&Digest>) -> SeamResult<Digest> {
            self.appends.borrow_mut().push(self.store.calls().len());
            self.inner.append(c, p, d)
        }
        fn chain(&self, c: &ChannelId) -> SeamResult<Chain> {
            let answer = self.inner.chain(c);
            if let Some(rival) = &self.rival {
                if !self.read.replace(true) {
                    let head = answer.as_ref().ok().and_then(|ch| ch.claims.last());
                    self.inner
                        .append(c, rival, head.map(Envelope::digest).as_ref())
                        .unwrap();
                }
            }
            answer
        }
        fn record(&self, r: &timber_seams::Record) -> SeamResult<()> {
            self.inner.record(r)
        }
        fn published(&self, c: Option<&ComponentName>) -> SeamResult<Vec<timber_seams::Publish>> {
            self.inner.published(c)
        }
        fn reports(
            &self,
            e: &timber_seams::InstallationName,
            c: &ComponentName,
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
        fn place(&self, envelope: &Digest) -> SeamResult<timber_seams::Placed> {
            self.inner.place(envelope)
        }

        fn tree(&self) -> SeamResult<timber_seams::domain::Tree> {
            self.inner.tree()
        }

        fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<timber_seams::domain::Root>>> {
            self.inner.roots(sizes)
        }
        fn read(&self) -> SeamResult<timber_seams::Read> {
            self.inner.read()
        }
    }

    fn beta() -> ChannelId {
        of("beta")
    }

    /// [`two`]'s world, `beta` following each publish under no claim of
    /// its own, the gate's signer its promoter.
    fn beta_follows() -> Two {
        let two = two();
        two.world.fakes.policy.require(
            Audience::Channel(beta()),
            Required::Channel {
                claims: vec![],
                bound_to: None,
                promoted_by: vec![gate()],
                approvers: Approvers::NoneNamed(vec![gate()]),
            },
        );
        two.world.fakes.policy.auto(&beta(), false);
        two
    }

    /// The world's seams, the drive store watched, holding `rival` where one
    /// is given; and the store's call counts at each append.
    fn watched(world: &World, rival: Option<Envelope>) -> (Seams, Rc<RefCell<Vec<usize>>>) {
        let appends = Rc::new(RefCell::new(Vec::new()));
        let mut seams = world.fakes.seams();
        seams.drive_store = Box::new(Watched {
            inner: world.fakes.drive_store.clone(),
            store: world.fakes.store.clone(),
            rival,
            read: Cell::new(false),
            appends: appends.clone(),
        });
        (seams, appends)
    }

    /// The policy's move of `version` over `seams`, signed as the gate.
    fn followed(world: &World, seams: &Seams, version: &str) -> SeamResult<PublishFollowed> {
        follow_publish(
            seams,
            &world.history(),
            &FollowPublish {
                branch: Branch::new("main"),
                component: Some(ComponentName::new("lib")),
                version: Version::new(version),
                signer: SignerId::new(GATE),
                at: AT,
            },
        )
    }

    /// `beta`'s one answer of `answer`.
    fn beta_answer(answer: SeamResult<PublishFollowed>) -> SeamResult<After> {
        let answer = answer.expect("the policy's move answered");
        let [(channel, answer)] = <[_; 1]>::try_from(answer.channels).unwrap();
        assert_eq!(channel, beta());
        answer
    }

    fn promotions(world: &World) -> Vec<(Envelope, Promotion)> {
        world
            .fakes
            .drive_store
            .chain(&beta())
            .map(|c| c.claims)
            .unwrap_or_default()
            .into_iter()
            .map(|e| {
                let p = Promotion::of(&Claim::from_envelope(&e).unwrap()).unwrap();
                (e, p)
            })
            .collect()
    }

    /// Whether the store was asked to write anything of a move, an attach
    /// or a name, among `calls`.
    fn writes_a_move(calls: &[timber_fakes::Call<StoreOp>]) -> bool {
        calls
            .iter()
            .any(|c| matches!(c.op, StoreOp::Attach | StoreOp::Name))
    }

    /// Whether `calls` move the store's name of `beta`.
    fn names_beta(calls: &[timber_fakes::Call<StoreOp>]) -> bool {
        let name = serde_json::json!(channel_name(&beta()));
        calls
            .iter()
            .any(|c| c.op == StoreOp::Name && c.given["name"] == name)
    }

    // Requirement: A following channel moves through the promotion chain first

    #[test]
    fn each_move_is_held_by_the_drive_store_before_the_name_and_the_second_names_the_first() {
        let Two {
            world,
            first,
            second,
        } = beta_follows();
        let (seams, appends) = watched(&world, None);

        for (version, index) in [("0.1.0", &first), ("0.2.0", &second)] {
            let before = world.fakes.store.calls().len();
            let answer = beta_answer(followed(&world, &seams, version));
            assert!(
                matches!(answer, Ok(After::Promoted(Promoted::Moved { .. }))),
                "beta was not moved to {version}: {answer:?}"
            );
            let at = *appends
                .borrow()
                .last()
                .expect("the drive store was asked to append");
            let calls = world.fakes.store.calls();
            assert!(
                !writes_a_move(&calls[before..at]),
                "the store was written before the drive store held the move to {version}"
            );
            assert!(
                names_beta(&calls[at..]),
                "the store was not asked to move beta to {version} after the drive store held it"
            );
            assert_eq!(
                world.fakes.store.resolve(&channel_name(&beta())),
                Ok(index.clone())
            );
            let (held, _) = promotions(&world).pop().unwrap();
            assert!(
                world.fakes.store.claims_of(index).unwrap().contains(&held),
                "the move to {version} is not attached to its index"
            );
        }
        assert_eq!(
            appends.borrow().len(),
            2,
            "the drive store was asked other than two appends"
        );

        let [(one, made_first), (_, made_second)] = <[_; 2]>::try_from(promotions(&world)).unwrap();
        assert_eq!((made_first.from, made_first.predecessor), (None, None));
        assert_eq!(made_second.predecessor, Some(one.digest()));
        assert_eq!(
            made_second.from,
            Some(Moved {
                version: Version::new("0.1.0"),
                index: first,
            })
        );
        assert_eq!(made_second.asker, Some(Asker::Ci));
    }

    #[test]
    fn a_predecessor_no_longer_the_head_is_refused_naming_the_head_and_nothing_is_retried() {
        let Two { world, second, .. } = beta_follows();
        let rival_signer = FakeSigner::new();
        rival_signer.hold(&SignerId::new("rival"));
        let rival = Promotion {
            channel: ChannelName::new("beta"),
            component: ComponentName::new("lib"),
            to: Moved {
                version: Version::new("0.1.0"),
                index: Digest::of(b"another version"),
            },
            from: None,
            predecessor: None,
            asked_by: Some(SignerId::new("rival")),
            asker: Some(Asker::Person),
            cause: None,
            executor: None,
            policy: Satisfied {
                revision: world.head.clone(),
                claims: vec![],
            },
            at: AT,
        };
        let rival = rival_signer
            .sign(&rival.claim(world.head.clone()), &SignerId::new("rival"))
            .unwrap();
        let (seams, appends) = watched(&world, Some(rival.clone()));
        let refusals = world.fakes.drive_store.refusals_recorded().len();
        let before = world.fakes.store.calls().len();

        let answer = beta_answer(followed(&world, &seams, "0.2.0"));
        let Err(SeamError::Refused(r)) = answer else {
            panic!("a move after another was answered {answer:?}")
        };
        let given = world
            .fakes
            .drive_store
            .calls()
            .into_iter()
            .rfind(|c| c.op == timber_fakes::DriveStoreOp::Append)
            .expect("the move was appended");
        let made: Envelope = serde_json::from_value(given.given["promotion"].clone()).unwrap();
        assert_eq!(
            r.why,
            Why::NotHead {
                head: Some(rival.digest()),
                promotion: made.digest(),
            }
        );
        assert_ne!(made, rival, "the rival's append was the move's");
        assert_eq!(appends.borrow().len(), 1, "the append was retried");
        assert!(
            !writes_a_move(&world.fakes.store.calls()[before..]),
            "the store was written for a refused move"
        );
        assert!(world.fakes.store.resolve(&channel_name(&beta())).is_err());
        assert!(
            !world
                .fakes
                .store
                .claims_of(&second)
                .unwrap()
                .iter()
                .filter_map(Claim::from_envelope)
                .any(|c| c.kind == ClaimKind::Promotion),
            "a refused promotion was attached"
        );
        let recorded = world.fakes.drive_store.refusals_recorded()[refusals..].to_vec();
        let [recorded] = <[_; 1]>::try_from(recorded).unwrap();
        assert_eq!(recorded.act, Act::Promote);
        assert_eq!(recorded.channel, Some(ChannelName::new("beta")));
    }
}

/// The policy's move on requirements over the fakes: each auto channel
/// bound to another moved to the newest version its bound channel held
/// whose every requirement holds, as of the act's moment
/// (stable-moves-once-every-requirement-of-its-policy-holds,
/// a-soak-counts-the-versions-after-it).
pub(crate) mod on_requirements {
    use super::*;
    use timber_seams::{Cause, Envelope, Moved, SoakTime, Suite, TestOutcome, TestResult};

    const DAY: u64 = 24 * HOUR;

    /// A published version of `lib`: its version, index and revision.
    #[derive(Clone, Debug)]
    pub(crate) struct Held {
        pub(crate) version: String,
        pub(crate) index: Digest,
        pub(crate) revision: timber_seams::Revision,
    }

    impl Held {
        fn moved(&self) -> Moved {
            Moved {
                version: Version::new(&self.version),
                index: self.index.clone(),
            }
        }
    }

    /// [`two`]'s world with `more` versions of `lib` published after
    /// 0.2.0, each one feature on, by the gate in a run on `main`: every
    /// version, oldest first.
    pub(crate) fn grown(more: usize) -> (World, Vec<Held>) {
        let Two {
            world,
            first,
            second,
        } = two();
        let mut held = vec![
            Held {
                version: "0.1.0".into(),
                index: first,
                revision: world.start.clone(),
            },
            Held {
                version: "0.2.0".into(),
                index: second,
                revision: world.head.clone(),
            },
        ];
        for n in 0..more {
            let revision = world.next(&format!("feat: lib grows again, {n}"));
            let published = world
                .publish_one(&timber_core::Ask {
                    revision: revision.clone(),
                    signer: SignerId::new(GATE),
                    ..world.ask_for("lib")
                })
                .unwrap();
            let (version, index) = version_of(&published);
            held.push(Held {
                version: version.to_string(),
                index: index.clone(),
                revision,
            });
        }
        (world, held)
    }

    /// `name` declared at `main`'s head as it is now, following `channel`.
    fn declared_on(world: &World, name: &str, channel: &str) {
        let head = world.history().head(&world.main).unwrap();
        world.fakes.policy.declares_at(
            &head,
            DeclaredInstallation {
                name: inst(name),
                channel: of(channel),
                waits: false,
                approvers: vec![],
                target: None,
                applied_by: None,
                setup: vec![],
                address: None,
                agents: AgentRules::default(),
            },
        );
    }

    /// `channel` moved to `to` at `at` by the policy's move, appended at
    /// the head of its chain unchecked, as a host holding the drive store's
    /// credential appends it; its envelope.
    pub(crate) fn moved_on(world: &World, channel: &str, to: &Held, at: u64) -> Envelope {
        let chain = match world.fakes.drive_store.chain(&of(channel)) {
            Ok(chain) => chain.claims,
            Err(SeamError::Absent(_)) => vec![],
            Err(not) => panic!("{channel}'s chain answered {not:?}"),
        };
        let last = chain.last();
        let before = last.map(|e| Promotion::of(&Claim::from_envelope(e).unwrap()).unwrap());
        let promotion = Promotion {
            channel: ChannelName::new(channel),
            component: lib(),
            to: to.moved(),
            from: before.map(|p| p.to),
            predecessor: last.map(Envelope::digest),
            asked_by: Some(SignerId::new(GATE)),
            asker: Some(timber_seams::Asker::Ci),
            cause: Some(Cause::Publish {
                revision: to.revision.clone(),
                index: to.index.clone(),
            }),
            executor: None,
            policy: timber_seams::Satisfied {
                revision: world.head.clone(),
                claims: vec![],
            },
            at,
        };
        let gate = FakeSigner::new();
        gate.hold(&SignerId::new(GATE));
        gate.in_run(&SignerId::new(GATE), Some(&world.main));
        let envelope = gate
            .sign(&promotion.claim(to.revision.clone()), &SignerId::new(GATE))
            .unwrap();
        DriveStore::append(
            &world.fakes.drive_store,
            &of(channel),
            &envelope,
            promotion.predecessor.as_ref(),
        )
        .unwrap();
        envelope
    }

    /// `installation`, following `channel`, reported it runs `version`,
    /// its target converged at `converged` and its apply five minutes
    /// before, signed by the deployer, recorded through the drive store and
    /// attached beside the index, as an apply makes it.
    fn ran(
        world: &World,
        installation: &str,
        channel: &str,
        version: &Held,
        converged: u64,
    ) -> Newest {
        let deployer = FakeSigner::new();
        deployer.hold(&SignerId::new(DEPLOYER));
        let report = Reported {
            installation: inst(installation),
            component: lib(),
            channel: ChannelName::new(channel),
            version: Version::new(&version.version),
            index: version.index.clone(),
            runs: version.index.clone(),
            converged_at: timber_seams::utc(converged),
            at: converged - 300,
            credentials: Default::default(),
        };
        let envelope = deployer
            .sign(
                &report.claim(version.revision.clone()),
                &SignerId::new(DEPLOYER),
            )
            .unwrap();
        DriveStore::record(
            &world.fakes.drive_store,
            &timber_seams::Record::Report(timber_seams::InstallationReport {
                installation: inst(installation),
                component: lib(),
                channel: ChannelName::new(channel),
                index: version.index.clone(),
                envelope: envelope.clone(),
            }),
        )
        .unwrap();
        world.fakes.store.attach(&version.index, &envelope).unwrap();
        Newest {
            claim: envelope.digest(),
            report,
        }
    }

    /// A soak of `installation` for `soak_time` by the deployer.
    fn soak_of(installation: &str, soak_time: &str) -> RequiredClaim {
        RequiredClaim {
            installation: Some(inst(installation)),
            soak_time: Some(SoakTime::parse(soak_time).unwrap()),
            ..wanted(ClaimKind::Report, vec![deployer()])
        }
    }

    /// A passed test of `suite` on `installation` by `qa`.
    fn test_of(suite: &str, installation: &str) -> RequiredClaim {
        RequiredClaim {
            installation: Some(inst(installation)),
            suite: Some(Suite::new(suite)),
            asked_of: AskedOf::Built,
            ..wanted(ClaimKind::Test, vec![named("qa", &[ClaimKind::Test])])
        }
    }

    /// `qa`'s test of `suite` on `installation` that passed, attached to
    /// `version`'s index; its envelope's digest.
    fn passed(world: &World, version: &Held, suite: &str, installation: &str) -> Digest {
        let qa = FakeSigner::new();
        qa.hold(&SignerId::new("qa"));
        let claim = TestResult {
            result: TestOutcome::Passed,
            suite: Some(Suite::new(suite)),
            installation: Some(inst(installation)),
        }
        .claim(version.index.clone(), version.revision.clone(), None);
        let envelope = qa.sign(&claim, &SignerId::new("qa")).unwrap();
        world.fakes.store.attach(&version.index, &envelope).unwrap();
        envelope.digest()
    }

    /// `stable` auto, bound to `beta`, requiring `claims` and promoted by
    /// the gate; `beta` following each publish, the gate its promoter, so
    /// each move that [`moved_on`] makes of it counts; `staging` declared
    /// following `beta`.
    pub(crate) fn stable_on(world: &World, claims: Vec<RequiredClaim>, auto: bool) {
        world.fakes.policy.require(
            Audience::Channel(of("beta")),
            Required::Channel {
                claims: vec![],
                bound_to: None,
                promoted_by: vec![gate()],
                approvers: Approvers::NoneNamed(vec![gate()]),
            },
        );
        world.fakes.policy.auto(&of("beta"), false);
        world.fakes.policy.require(
            Audience::Channel(of("stable")),
            Required::Channel {
                claims,
                bound_to: Some(ChannelName::new("beta")),
                promoted_by: vec![gate()],
                approvers: Approvers::NoneNamed(vec![gate()]),
            },
        );
        if auto {
            world.fakes.policy.auto(&of("stable"), false);
        }
        declared_on(world, "staging", "beta");
    }

    /// `stable` auto behind `beta` on an hour's soak of `staging`, which has
    /// run `version` since [`AT`].
    pub(crate) fn soaked(world: &World, version: &Held) {
        stable_on(world, vec![soak_of("staging", "1h")], true);
        a_day_apart(world, std::slice::from_ref(version));
    }

    /// `beta` moved to each of `versions` a day apart from [`AT`], and
    /// `staging` reporting each converged as `beta` moved to it: the
    /// promotions' envelopes and the reports.
    fn a_day_apart(world: &World, versions: &[Held]) -> (Vec<Envelope>, Vec<Newest>) {
        let mut moves = Vec::new();
        let mut reports = Vec::new();
        for (day, version) in versions.iter().enumerate() {
            let at = AT + day as u64 * DAY;
            moves.push(moved_on(world, "beta", version, at - HOUR));
            reports.push(ran(world, "staging", "beta", version, at));
        }
        (moves, reports)
    }

    /// `eu` made by an `after` of `installations`, naming `soak_time`,
    /// requiring `claims` of its own, bound to `stable`, which follows each
    /// publish, so each move that [`moved_on`] makes of it counts; each
    /// installation declared following `stable`.
    fn eu_after(
        world: &World,
        installations: &[&str],
        soak_time: &str,
        claims: Vec<RequiredClaim>,
    ) {
        world.fakes.policy.auto(&of("stable"), false);
        for installation in installations {
            declared_on(world, installation, "stable");
        }
        let installations: Vec<InstallationName> = installations.iter().map(|i| inst(i)).collect();
        world.fakes.policy.after_soaking(
            &of("eu"),
            &installations,
            &SoakTime::parse(soak_time).unwrap(),
            &[deployer()],
            bound(claims, &[gate()], &[]),
        );
    }

    pub(crate) fn the_one(follows: SeamResult<Follows>, channel: &str) -> SeamResult<After> {
        let follows = follows.expect("follow answered");
        follows
            .channels
            .into_iter()
            .find(|(c, _)| *c == of(channel))
            .unwrap_or_else(|| panic!("{channel} is not answered"))
            .1
    }

    pub(crate) fn cause_of(world: &World, channel: &str) -> Option<Cause> {
        chain_of(world, &of(channel)).pop().and_then(|p| p.cause)
    }

    /// `stable`, auto, bound to `beta` and requiring a soak of `staging`
    /// for 48h, moves to 0.1.0 on Wednesday's run, the newest version
    /// `beta` held whose soak holds: 0.1.0 ran from Monday, 0.2.0 from
    /// Tuesday and 0.3.0 from Wednesday.
    #[test]
    fn stable_moves_one_soak_behind_beta() {
        let (world, held) = grown(1);
        stable_on(&world, vec![soak_of("staging", "48h")], true);
        let (moves, reports) = a_day_apart(&world, &held);
        let answer = the_one(followed(&world, AT + 2 * DAY), "stable");
        assert_eq!(
            moved_to(&answer),
            (Version::new("0.1.0"), held[0].index.clone())
        );
        assert_eq!(
            cause_of(&world, "stable"),
            Some(Cause::Requirements(vec![
                moves[0].digest(),
                reports[0].claim.clone()
            ]))
        );
        let made = chain_of(&world, &of("stable")).pop().unwrap();
        assert_eq!(made.asker, Some(timber_seams::Asker::Ci));
        assert!(made.policy.claims.contains(&reports[0].claim), "{made:?}");
    }

    /// Thursday's run, `staging` reporting 0.4.0, moves `stable` from 0.1.0
    /// to 0.2.0.
    #[test]
    fn thursdays_run_moves_stable_one_version_on() {
        let (world, held) = grown(2);
        stable_on(&world, vec![soak_of("staging", "48h")], true);
        a_day_apart(&world, &held[..3]);
        moved_to(&the_one(followed(&world, AT + 2 * DAY), "stable"));
        a_day_apart_from(&world, &held[3], AT + 3 * DAY);
        let answer = the_one(followed(&world, AT + 3 * DAY), "stable");
        assert_eq!(
            moved_to(&answer),
            (Version::new("0.2.0"), held[1].index.clone())
        );
        assert_eq!(chain_of(&world, &of("stable")).len(), 2);
    }

    /// `beta` moved to `version` an hour before `at`, which `staging`
    /// reports converged at `at`.
    fn a_day_apart_from(world: &World, version: &Held, at: u64) {
        moved_on(world, "beta", version, at - HOUR);
        ran(world, "staging", "beta", version, at);
    }

    /// `stable` at 0.2.0, `beta` moved back from 0.2.0 to 0.1.0, whose soak
    /// holds, and `beta` holding nothing newer than 0.2.0: `stable` is
    /// there already, never moved back on its requirements.
    #[test]
    fn a_version_older_than_the_one_stable_is_at_moves_nothing() {
        let (world, held) = grown(0);
        stable_on(&world, vec![soak_of("staging", "1h")], true);
        a_day_apart(&world, &held);
        moved_on(&world, "stable", &held[1], AT + DAY);
        moved_on(&world, "beta", &held[0], AT + DAY + HOUR);
        ran(&world, "staging", "beta", &held[0], AT + DAY + 2 * HOUR);
        let before = counts(&world);
        let answer = the_one(followed(&world, AT + 2 * DAY), "stable");
        assert!(
            matches!(answer, Ok(After::Promoted(Promoted::There { .. }))),
            "{answer:?}"
        );
        assert_eq!(written_since(&world, before), (0, 0));
    }

    /// A manual `stable` is no move on requirements: it is not answered.
    #[test]
    fn a_manual_channel_is_no_move_on_requirements() {
        let (world, held) = grown(0);
        stable_on(&world, vec![soak_of("staging", "1h")], false);
        a_day_apart(&world, &held);
        let follows = followed(&world, AT + 3 * DAY).unwrap();
        assert!(
            !follows.channels.iter().any(|(c, _)| *c == of("stable")),
            "{follows:?}"
        );
    }

    /// `staging` has run 0.3.0 for 20h: `stable` waits naming 0.3.0, the
    /// soak of `staging`, 48h and 20h, and nothing is appended or
    /// recorded.
    #[test]
    fn stable_waits_on_stagings_soak() {
        let (world, held) = grown(1);
        stable_on(&world, vec![soak_of("staging", "48h")], true);
        for version in &held {
            moved_on(&world, "beta", version, AT - HOUR);
        }
        ran(&world, "staging", "beta", &held[2], AT);
        let before = counts(&world);
        let answer = the_one(followed(&world, AT + 20 * HOUR), "stable");
        assert_eq!(
            answer,
            Ok(After::Waits {
                waits: timber_seams::Waits {
                    version: Version::new("0.3.0"),
                    index: held[2].index.clone(),
                    wanting: soak_of("staging", "48h"),
                    ran: Some(20 * HOUR),
                    checks: vec![],
                },
                unknown_keys: vec![]
            })
        );
        assert_eq!(written_since(&world, before), (0, 0));
        assert!(world.fakes.drive_store.refusals_recorded().is_empty());
    }

    /// `stable` requiring a review no version `beta` held carries waits on
    /// the move on requirements naming the newest version and the review,
    /// and the key that its judging revision's policy was read without, and
    /// no refusal is recorded.
    #[test]
    fn stable_waits_on_a_review_recording_no_refusal() {
        let (world, held) = grown(0);
        let review = wanted(ClaimKind::Review, vec![named("desk", &[ClaimKind::Review])]);
        stable_on(&world, vec![review.clone()], true);
        a_day_apart(&world, &held);
        let landing = &world.fakes.landing;
        landing.land_judged(&world.main, &world.head, &world.start);
        let keys = crate::world::misspelled(&world.fakes.policy, &world.start);
        let answer = the_one(followed(&world, AT + 2 * DAY), "stable");
        let Ok(After::Waits {
            waits,
            unknown_keys,
        }) = answer
        else {
            panic!("stable answered {answer:?}")
        };
        assert_eq!(
            (waits.version, waits.wanting),
            (Version::new("0.2.0"), review)
        );
        assert_eq!(unknown_keys, keys);
        assert!(world.fakes.drive_store.refusals_recorded().is_empty());
    }

    /// `stable` wants a review, on which it would wait, and 0.2.0's
    /// provenance names a policy other than the one it is judged by: it is
    /// refused naming the provenance, since no later claim mends it.
    #[test]
    fn stable_never_waits_on_a_version_whose_provenance_names_another_policy() {
        let (world, held) = grown(0);
        let review = wanted(ClaimKind::Review, vec![named("desk", &[ClaimKind::Review])]);
        let gates = named(GATE, &[ClaimKind::Provenance]);
        let provenance = wanted(ClaimKind::Provenance, vec![gates]);
        stable_on(&world, vec![review, provenance], true);
        a_day_apart(&world, &held);
        let Ok(timber_seams::Held::Manifest(timber_seams::Manifest::Index(meta))) =
            world.fakes.store.read(&held[1].index)
        else {
            panic!("no index under {}", held[1].index)
        };
        let artifact = &meta.artifacts()[0].digest;
        let another = Digest::of(b"another policy");
        let dependency = json!({ "name": "policy", "digest": { "sha256": another.hex() } });
        let claim = Claim {
            subject: artifact.clone(),
            kind: ClaimKind::Provenance,
            revision: held[1].revision.clone(),
            build: None,
            body: json!({ "buildDefinition": { "resolvedDependencies": [dependency] } }),
        };
        let gate = SignerId::new(GATE);
        let envelope = world.fakes.signer.sign(&claim, &gate).unwrap();
        world.fakes.store.attach(artifact, &envelope).unwrap();
        let answer = the_one(followed(&world, AT + 2 * DAY), "stable");
        let why = refused(answer);
        assert!(
            matches!(
                why,
                Why::Wanting {
                    kind: ClaimKind::Provenance,
                    ..
                }
            ),
            "{why:?}"
        );
    }

    /// `eu`, after `us` with a soak time of 1h and requiring a passed test
    /// of `smoke` on `us`, moves to 0.2.0 once `us` has run it for two
    /// hours and its index carries that test.
    #[test]
    fn eu_moves_on_uss_soak_and_smoke_check() {
        let (world, held) = grown(0);
        eu_after(&world, &["us"], "1h", vec![test_of("smoke", "us")]);
        moved_on(&world, "stable", &held[1], AT - HOUR);
        let report = ran(&world, "us", "stable", &held[1], AT);
        let smoke = passed(&world, &held[1], "smoke", "us");
        let answer = the_one(followed(&world, AT + 2 * HOUR), "eu");
        assert_eq!(
            moved_to(&answer),
            (Version::new("0.2.0"), held[1].index.clone())
        );
        let stables = chain_of(&world, &of("stable"));
        let Some(Cause::Requirements(cause)) = cause_of(&world, "eu") else {
            panic!("eu's move names another cause")
        };
        assert_eq!(cause.len(), 3, "{cause:?}");
        assert_eq!(&cause[1..], [smoke, report.claim]);
        assert_eq!(stables.len(), 1);
    }

    /// `eu`, which soaks for 1h, is no move on reports: `us` reported
    /// 0.2.0 ten minutes ago, and `eu` waits naming the soak of `us`.
    #[test]
    fn a_channel_that_soaks_is_no_move_on_reports() {
        let (world, held) = grown(0);
        eu_after(&world, &["us"], "1h", vec![]);
        moved_on(&world, "stable", &held[1], AT - HOUR);
        ran(&world, "us", "stable", &held[1], AT);
        let answer = the_one(followed(&world, AT + 600), "eu");
        assert_eq!(
            answer,
            Ok(After::Waits {
                waits: timber_seams::Waits {
                    version: Version::new("0.2.0"),
                    index: held[1].index.clone(),
                    wanting: soak_of("us", "1h"),
                    ran: Some(600),
                    checks: vec![],
                },
                unknown_keys: vec![]
            })
        );
        assert!(chain_of(&world, &of("eu")).is_empty());
    }

    /// `us` reported 0.1.0 two hours ago and 0.2.0 ten minutes ago: `eu`
    /// moves to 0.1.0, whose soak holds, and not to 0.2.0.
    #[test]
    fn a_soak_of_the_version_before_the_newest() {
        let (world, held) = grown(0);
        eu_after(&world, &["us"], "1h", vec![]);
        moved_on(&world, "stable", &held[0], AT - 3 * HOUR);
        moved_on(&world, "stable", &held[1], AT - HOUR);
        ran(&world, "us", "stable", &held[0], AT - 2 * HOUR);
        ran(&world, "us", "stable", &held[1], AT - 600);
        let answer = the_one(followed(&world, AT), "eu");
        assert_eq!(
            moved_to(&answer),
            (Version::new("0.1.0"), held[0].index.clone())
        );
    }

    /// `us` has run 0.1.0 or later for two hours and last reported 0.2.0,
    /// while `asia` has run 0.1.0 for two hours: `eu`, after both, moves to
    /// 0.1.0, whose soak holds on both.
    #[test]
    fn two_installations_that_disagree_each_soaked() {
        let (world, held) = grown(0);
        eu_after(&world, &["us", "asia"], "1h", vec![]);
        moved_on(&world, "stable", &held[0], AT - 3 * HOUR);
        moved_on(&world, "stable", &held[1], AT - HOUR);
        ran(&world, "us", "stable", &held[0], AT - 2 * HOUR);
        ran(&world, "us", "stable", &held[1], AT - 600);
        ran(&world, "asia", "stable", &held[0], AT - 2 * HOUR);
        let answer = the_one(followed(&world, AT), "eu");
        assert_eq!(
            moved_to(&answer),
            (Version::new("0.1.0"), held[0].index.clone())
        );
    }

    /// `eu`, which soaks, at 0.2.0, follows `us` back to 0.1.0 at once,
    /// when `us`'s channel is moved back and `us` reports 0.1.0, its cause
    /// `us`'s report (a-soak-counts-the-versions-after-it).
    #[test]
    fn eu_follows_us_back_at_once() {
        let (world, held) = grown(0);
        eu_after(&world, &["us"], "1h", vec![]);
        moved_on(&world, "stable", &held[0], AT - 4 * HOUR);
        moved_on(&world, "stable", &held[1], AT - 3 * HOUR);
        ran(&world, "us", "stable", &held[1], AT - 2 * HOUR);
        let answer = the_one(followed(&world, AT), "eu");
        assert_eq!(
            moved_to(&answer),
            (Version::new("0.2.0"), held[1].index.clone())
        );
        moved_on(&world, "stable", &held[0], AT + HOUR);
        let back = ran(&world, "us", "stable", &held[0], AT + HOUR + 600);
        let answer = the_one(followed(&world, AT + HOUR + 900), "eu");
        assert_eq!(
            moved_to(&answer),
            (Version::new("0.1.0"), held[0].index.clone())
        );
        assert_eq!(
            cause_of(&world, "eu"),
            Some(Cause::Reports(vec![back.claim]))
        );
    }

    /// `eu`, after `us` with no soak time, moves on `us`'s reports, but its
    /// own soak of `us` for 2h is judged as a soak on a move forward: `eu`
    /// waits naming 0.2.0 and the soak while `us` has run 0.2.0 ten
    /// minutes, signing, appending and recording nothing; moves to 0.2.0
    /// once `us` has run it three hours; and follows `us` back to 0.1.0 at
    /// once, the soak judged as `us`'s report on a move back
    /// (a-soak-counts-the-versions-after-it).
    #[test]
    fn a_canary_on_reports_waits_on_a_soak_of_its_own_and_follows_back_at_once() {
        let (world, held) = grown(0);
        world.fakes.policy.auto(&of("stable"), false);
        declared_on(&world, "us", "stable");
        world.fakes.policy.after(
            &of("eu"),
            &[inst("us")],
            &[deployer()],
            bound(vec![soak_of("us", "2h")], &[gate()], &[]),
        );
        moved_on(&world, "stable", &held[0], AT - 4 * HOUR);
        moved_on(&world, "stable", &held[1], AT - HOUR);
        ran(&world, "us", "stable", &held[1], AT);
        let before = counts(&world);
        let answer = the_one(followed(&world, AT + 600), "eu");
        assert_eq!(
            answer,
            Ok(After::Waits {
                waits: timber_seams::Waits {
                    version: Version::new("0.2.0"),
                    index: held[1].index.clone(),
                    wanting: soak_of("us", "2h"),
                    ran: Some(600),
                    checks: vec![],
                },
                unknown_keys: vec![]
            })
        );
        assert_eq!(written_since(&world, before), (0, 0));
        assert!(world.fakes.drive_store.refusals_recorded().is_empty());
        assert!(chain_of(&world, &of("eu")).is_empty());

        let answer = the_one(followed(&world, AT + 3 * HOUR), "eu");
        assert_eq!(
            moved_to(&answer),
            (Version::new("0.2.0"), held[1].index.clone())
        );

        moved_on(&world, "stable", &held[0], AT + 4 * HOUR);
        let back = ran(&world, "us", "stable", &held[0], AT + 4 * HOUR + 600);
        let answer = the_one(followed(&world, AT + 4 * HOUR + 900), "eu");
        assert_eq!(
            moved_to(&answer),
            (Version::new("0.1.0"), held[0].index.clone())
        );
        assert_eq!(
            cause_of(&world, "eu"),
            Some(Cause::Reports(vec![back.claim]))
        );
    }

    /// `stable`'s move on a passed test of e2e on staging and a soak of
    /// staging names `ci` and as its cause `beta`'s promotion to the
    /// version, the test and the report that started the soak, in the
    /// policy's order.
    #[test]
    fn stables_cause_names_betas_promotion_the_test_and_the_report() {
        let (world, held) = grown(0);
        stable_on(
            &world,
            vec![test_of("e2e", "staging"), soak_of("staging", "1h")],
            true,
        );
        let promotion = moved_on(&world, "beta", &held[1], AT - HOUR);
        let report = ran(&world, "staging", "beta", &held[1], AT);
        let test = passed(&world, &held[1], "e2e", "staging");
        let answer = the_one(followed(&world, AT + 2 * HOUR), "stable");
        assert_eq!(
            moved_to(&answer),
            (Version::new("0.2.0"), held[1].index.clone())
        );
        let made = chain_of(&world, &of("stable")).pop().unwrap();
        assert_eq!(made.asker, Some(timber_seams::Asker::Ci));
        assert_eq!(
            made.cause,
            Some(Cause::Requirements(vec![
                promotion.digest(),
                test,
                report.claim
            ]))
        );
    }
}

// Requirement: The policy's move states its executor

/// Each move that the policy makes, on a publish, on reports and on
/// requirements, states in its signed body the signer that made it as its
/// executor, and that it was open
/// (a-channels-policy-says-which-executors-it-trusts).
#[test]
fn each_policys_move_states_an_open_executor() {
    let open = Some(timber_seams::Executor::open(&SignerId::new(GATE)));
    let stated = |world: &World, channel: &str| {
        let made = chain_of(world, &of(channel)).pop();
        made.unwrap_or_else(|| panic!("{channel} did not move"))
            .executor
    };

    let Two { world, first, .. } = two();
    world.fakes.policy.require(
        Audience::Channel(of("beta")),
        Required::Channel {
            claims: vec![],
            bound_to: None,
            promoted_by: vec![gate()],
            approvers: Approvers::NoneNamed(vec![gate()]),
        },
    );
    world.fakes.policy.auto(&of("beta"), false);
    let on_publish = timber_core::follow_publish(
        &world.fakes.seams(),
        &world.history(),
        &timber_core::FollowPublish {
            branch: Branch::new("main"),
            component: Some(lib()),
            version: Version::new("0.2.0"),
            signer: SignerId::new(GATE),
            at: AT,
        },
    );
    assert!(on_publish.is_ok(), "{on_publish:?}");
    assert_eq!(stated(&world, "beta"), open, "on a publish");

    after(&world, "eu", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + HOUR);
    followed(&world, AT + HOUR).unwrap();
    assert_eq!(stated(&world, "eu"), open, "on reports");

    let (world, held) = on_requirements::grown(0);
    on_requirements::soaked(&world, &held[0]);
    followed(&world, AT + 2 * HOUR).unwrap();
    assert_eq!(stated(&world, "stable"), open, "on requirements");
}

// Requirement: The policy's move on requirements moves each auto channel
// bound to another

/// `eu`, bound to `stable`, moved there by the gate's key, revoked since
/// with no head of the ledger before it: another promoter moves it on its
/// requirements anew, to the version that it is at, and with the key
/// standing it is there already.
#[test]
fn a_move_on_requirements_moves_from_a_head_that_counts_for_nothing_to_its_version_anew() {
    for revoked in [true, false] {
        let Two { world, second, .. } = two();
        let other = named("other", &[ClaimKind::Promotion]);
        world.fakes.policy.require(
            Audience::Channel(of("eu")),
            bound(vec![], &[gate(), other.clone()], &[world::CHUCK]),
        );
        world.fakes.policy.auto(&of("eu"), false);
        move_to(&world, to("0.2.0"), AT);
        let (gate, domain) = (SignerId::new(GATE), world::acme().domain);
        let held = timber_seams::Member {
            key: timber_seams::domain::KeyLine::new(format!("the key of {GATE}")),
            ..timber_fakes::person(Digest::of(b"the machine gate").as_str())
        };
        world.fakes.signer.by_key(&gate);
        world.fakes.policy.pins("acme", domain.clone());
        let machine = timber_seams::keys::PrincipalKind::Machine;
        world.fakes.keys.holds_as(&domain, &held, machine, 12);
        let answer = only(followed(&world, AT + HOUR), "eu");
        assert_eq!(moved_to(&answer), (Version::new("0.2.0"), second.clone()));
        if revoked {
            world.fakes.keys.revokes(&domain, &held.key, 28);
        }
        world.fakes.signer.hold(&other.id);
        world.fakes.signer.in_run(&other.id, Some(&world.main));
        let answer = only(
            follow(
                &world.fakes.seams(),
                &world.history(),
                &FollowAsk {
                    branch: Branch::new("main"),
                    component: Some(lib()),
                    signer: other.id.clone(),
                    at: AT + 2 * HOUR,
                },
            ),
            "eu",
        );
        let chain = chain_of(&world, &of("eu"));
        if revoked {
            assert_eq!(moved_to(&answer), (Version::new("0.2.0"), second));
            assert_eq!(chain.len(), 2, "{chain:?}");
            assert_eq!(chain[1].asked_by, Some(other.id));
        } else {
            assert!(
                matches!(
                    answer,
                    Ok(After::Promoted(timber_core::Promoted::There { .. }))
                ),
                "{answer:?}"
            );
            assert_eq!(chain.len(), 1, "{chain:?}");
        }
    }
}
