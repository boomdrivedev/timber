//! Each channel an `after` makes moved to what the environments it comes
//! after last reported, over the fakes, two versions of `lib` published
//! in the test, each carrying the gate's acceptance, and `stable`
//! promoted between them.

use crate::world;
use crate::world::{version_of, World};
use serde_json::{json, Value};
use timber_core::after::{follow, After, FollowAsk, Follows};
use timber_core::{promote, Asked, Newest, PromoteAsk, Promoted, Published, Reported, To};
use timber_fakes::{FakeSigner, LedgerOp, SignerOp, StoreOp};
use timber_seams::{
    Act, Approvers, AskedOf, Audience, Branch, ChannelId, ChannelName, Claim, ClaimKind,
    ComponentName, DeclaredEnvironment, Digest, EnvironmentName, Ledger, NamedSigner, Promotion,
    Required, RequiredClaim, SeamError, SeamResult, Signer, SignerId, Store, Version, Why,
};

/// The identity the host signs promotions as, which the policy names
/// for acceptance and promotion.
const GATE: &str = "gate";

/// The signer each channel an `after` makes lets claim a report.
const DEPLOYER: &str = "deployer";

/// 2026-01-01T00:00:00Z, the moment the first promotion is asked at.
const AT: u64 = 1_767_225_600;

const HOUR: u64 = 3_600;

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

fn gate() -> NamedSigner {
    named(GATE, &[ClaimKind::Acceptance, ClaimKind::Promotion])
}

fn deployer() -> NamedSigner {
    named(DEPLOYER, &[ClaimKind::Report])
}

fn lib() -> ComponentName {
    ComponentName::new("lib")
}

fn of(channel: &str) -> ChannelId {
    ChannelId::new(Some(lib()), ChannelName::new(channel))
}

fn env(name: &str) -> EnvironmentName {
    EnvironmentName::new(name)
}

/// A channel's policy: `more`, bound to `stable`, promoted by
/// `promoters`, asked by `approvers`.
fn bound(more: Vec<RequiredClaim>, promoters: &[NamedSigner], approvers: &[&str]) -> Required {
    Required::Channel {
        claims: more,
        bound_to: Some(ChannelName::new("stable")),
        promoted_by: promoters.to_vec(),
        approvers: if approvers.is_empty() {
            Approvers::NoneNamed(promoters.to_vec())
        } else {
            Approvers::Named(approvers.iter().map(|a| named(a, &[])).collect())
        },
    }
}

/// Two published versions of `lib` and their indexes.
struct Two {
    world: World,
    first: Digest,
    second: Digest,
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
    let world = World::new();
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
            approvers: Approvers::Named(vec![world::chuck()]),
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
        DeclaredEnvironment {
            name: env(name),
            channel: of("stable"),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: None,
        },
    );
}

/// `channel` made by an `after` naming `environments`, each report by
/// the deployer, its policy `required`.
fn after(world: &World, channel: &str, environments: &[&str], required: Required) {
    let environments: Vec<EnvironmentName> = environments.iter().map(|e| env(e)).collect();
    world
        .fakes
        .policy
        .after(&of(channel), &environments, &[deployer()], required);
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
fn move_to(world: &World, to: To, at: u64) {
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
/// `chuck` signed, appended at the head of its chain as a host holding the
/// keeper's credential appends it, with no check: a person's move of a
/// channel bound to no other counts at no check where the version was
/// built away from main's runs, and a channel bound to `stable` reads its
/// chain for the versions it held.
fn appended_unchecked(world: &World, (version, index): (&str, &Digest), at: u64) {
    let chain = world.fakes.ledger.chain(&of("stable")).unwrap().claims;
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
    Ledger::append(
        &world.fakes.ledger,
        &of("stable"),
        &envelope,
        promotion.predecessor.as_ref(),
    )
    .unwrap();
}

fn to(version: &str) -> To {
    To::Version(Version::new(version))
}

/// A report of `environment` of `lib` running `version` at `index`, from
/// an apply at `at`, signed by `signer`, recorded through the keeper and
/// attached to the index, as an apply makes it.
fn report(
    world: &World,
    signer: &str,
    environment: &str,
    (version, index): (&str, &Digest),
    at: u64,
) -> Newest {
    let theirs = FakeSigner::new();
    let id = SignerId::new(signer);
    theirs.hold(&id);
    let report = Reported {
        environment: env(environment),
        component: lib(),
        channel: ChannelName::new("stable"),
        version: Version::new(version),
        index: index.clone(),
        runs: index.clone(),
        converged_at: "2025-12-31T00:00:00Z".into(),
        at,
    };
    // The revision the index names, as an apply's report names it.
    let revision = if version == "0.1.0" {
        world.start.clone()
    } else {
        world.head.clone()
    };
    let envelope = theirs.sign(&report.claim(revision), &id).unwrap();
    timber_seams::Ledger::record(
        &world.fakes.ledger,
        &timber_seams::Record::Report(timber_seams::EnvironmentReport {
            environment: report.environment.clone(),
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

/// The policy's move on the environments' reports, asked at `at`.
fn followed(world: &World, at: u64) -> SeamResult<Follows> {
    follow(
        &world.fakes.seams(),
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
fn only(follows: SeamResult<Follows>, channel: &str) -> SeamResult<After> {
    let follows = follows.expect("follow answered");
    assert_eq!(follows.channels.len(), 1, "{follows:?}");
    let (id, answer) = follows.channels.into_iter().next().unwrap();
    assert_eq!(id, of(channel));
    answer
}

/// The version and index a move answered `Moved` went to.
fn moved_to(answer: &SeamResult<After>) -> (Version, Digest) {
    match answer {
        Ok(After::Promoted(Promoted::Moved { to, .. })) => (to.version.clone(), to.index.clone()),
        other => panic!("answered {other:?}, not moved"),
    }
}

fn chain_of(world: &World, channel: &ChannelId) -> Vec<Promotion> {
    match world.fakes.ledger.chain(channel) {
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
fn written_since(world: &World, before: (usize, usize)) -> (usize, usize) {
    (
        world.fakes.ledger.calls()[before.0..]
            .iter()
            .filter(|c| c.op == LedgerOp::Append)
            .count(),
        world.fakes.signer.calls()[before.1..]
            .iter()
            .filter(|c| c.op == SignerOp::Sign)
            .count(),
    )
}

fn counts(world: &World) -> (usize, usize) {
    (
        world.fakes.ledger.calls().len(),
        world.fakes.signer.calls().len(),
    )
}

// Requirement: The policy's move on reports moves each channel an after
// makes

#[test]
fn second_follows_srv_forward_to_each_version_srv_last_reported() {
    let Two {
        world,
        first,
        second,
    } = two();
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + HOUR);
    let answer = only(followed(&world, AT + HOUR), "second");
    assert_eq!(moved_to(&answer), (Version::new("0.1.0"), first.clone()));

    move_to(&world, to("0.2.0"), AT + 2 * HOUR);
    report(&world, DEPLOYER, "srv", ("0.2.0", &second), AT + 3 * HOUR);
    let answer = only(followed(&world, AT + 3 * HOUR), "second");
    let Ok(After::Promoted(Promoted::Moved { to, from, .. })) = &answer else {
        panic!("answered {answer:?}, not moved")
    };
    assert_eq!(to.index, second);
    assert_eq!(from.as_ref().map(|f| &f.index), Some(&first));
    let chain = chain_of(&world, &of("second"));
    let indexes: Vec<&Digest> = chain.iter().map(|p| &p.to.index).collect();
    assert_eq!(indexes, [&first, &second]);
    assert!(chain[1].predecessor.is_some());
}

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
fn a_channel_at_what_its_environments_last_reported_is_there_and_nothing_is_appended() {
    let Two { world, first, .. } = two();
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + HOUR);
    assert_eq!(
        moved_to(&only(followed(&world, AT + HOUR), "second")).1,
        first
    );
    let before = counts(&world);
    let answer = only(followed(&world, AT + 2 * HOUR), "second");
    assert!(
        matches!(&answer, Ok(After::Promoted(Promoted::There { at, .. })) if at.index == first),
        "{answer:?}"
    );
    assert_eq!(written_since(&world, before), (0, 0));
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
    let (before, refusals) = (counts(&world), world.fakes.ledger.refusals_recorded().len());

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
    let recorded = world.fakes.ledger.refusals_recorded()[refusals..].to_vec();
    let [recorded] = <[_; 1]>::try_from(recorded).unwrap();
    assert_eq!(recorded.act, Act::Promote);
    assert_eq!(recorded.branch, Some(Branch::new("main")));
    assert_eq!(recorded.revision, Some(later));
    assert_eq!(recorded.component, Some(lib()));
    assert_eq!(recorded.channel, None);
    assert_eq!(written_since(&world, before), (0, 0));
    assert!(chain_of(&world, &of("second")).is_empty());
}

// Requirement: The channel follows its environments back

#[test]
fn second_follows_srv_back_with_a_promotion_naming_its_predecessor() {
    let Two {
        world,
        first,
        second,
    } = two();
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    move_to(&world, to("0.2.0"), AT + HOUR);
    report(&world, DEPLOYER, "srv", ("0.2.0", &second), AT + 2 * HOUR);
    moved_to(&only(followed(&world, AT + 2 * HOUR), "second"));

    move_to(&world, To::Back, AT + 3 * HOUR);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + 4 * HOUR);
    let answer = only(followed(&world, AT + 4 * HOUR), "second");
    let Ok(After::Promoted(Promoted::Moved {
        to,
        from,
        predecessor,
        ..
    })) = &answer
    else {
        panic!("answered {answer:?}, not moved")
    };
    assert_eq!(to.index, first);
    assert_eq!(from.as_ref().map(|f| &f.index), Some(&second));
    let chain = world.fakes.ledger.chain(&of("second")).unwrap().claims;
    assert_eq!(chain.len(), 2, "second's chain holds other than both moves");
    assert_eq!(predecessor.as_ref(), Some(&chain[0].digest()));
}

// Requirement: The channel is never moved ahead of what was last
// reported

#[test]
fn an_older_report_of_a_newer_version_never_carries_the_channel_ahead() {
    let Two {
        world,
        first,
        second,
    } = two();
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    move_to(&world, to("0.2.0"), AT + HOUR);
    report(&world, DEPLOYER, "srv", ("0.2.0", &second), AT + 2 * HOUR);
    move_to(&world, To::Back, AT + 3 * HOUR);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + 4 * HOUR);
    let answer = only(followed(&world, AT + 4 * HOUR), "second");
    assert_eq!(moved_to(&answer), (Version::new("0.1.0"), first.clone()));
    let chain = chain_of(&world, &of("second"));
    assert!(
        chain.iter().all(|p| p.to.index != second),
        "second was moved to 0.2.0, which srv last reported before 0.1.0"
    );
}

/// `channel` asked to move `to` by a person.
fn asked(world: &World, channel: &str, to: To) -> SeamResult<Asked> {
    promote(
        &world.fakes.seams(),
        &world.history(),
        &PromoteAsk {
            branch: Branch::new("main"),
            component: Some(lib()),
            channel: ChannelName::new(channel),
            to,
            from: None,
            at: AT + 5 * HOUR,
        },
    )
}

#[test]
fn an_asked_move_of_second_ahead_of_srvs_newest_report_is_refused_and_nothing_is_read_or_written() {
    let Two {
        world,
        first,
        second,
    } = two();
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    move_to(&world, to("0.2.0"), AT + HOUR);
    report(&world, DEPLOYER, "srv", ("0.2.0", &second), AT + 2 * HOUR);
    move_to(&world, To::Back, AT + 3 * HOUR);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + 4 * HOUR);
    moved_to(&only(followed(&world, AT + 4 * HOUR), "second"));

    // 0.2.0's index carries srv's older report, the gate's acceptance and
    // the gate as second's promoter, so only the asking refuses it.
    for ask in [to("0.2.0"), to("0.1.0"), To::Back] {
        let before = counts(&world);
        let answer = asked(&world, "second", ask.clone());
        let Err(SeamError::Refused(refusal)) = answer else {
            panic!("asking second {ask:?} answered {answer:?}, not refused")
        };
        assert_eq!(
            refusal.why,
            Why::MovesOnReports {
                channel: of("second"),
                after: vec![env("srv")],
            }
        );
        assert_eq!(
            refusal.why.to_string(),
            "lib/second comes after srv, and the policy's move moves it on their reports; \
             no person's move may move it"
        );
        assert_eq!(written_since(&world, before), (0, 0));
        assert!(
            world.fakes.ledger.calls()[before.0..]
                .iter()
                .all(|c| c.op != LedgerOp::Chain),
            "a chain was read for an asking refused"
        );
    }
    let chain = chain_of(&world, &of("second"));
    let indexes: Vec<&Digest> = chain.iter().map(|p| &p.to.index).collect();
    assert_eq!(indexes, [&first], "second's chain moved at an asking");
}

// Requirement: A channel whose environments disagree is held

#[test]
fn two_environments_that_disagree_hold_the_channel_naming_each_and_nothing_is_written() {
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
            reports: vec![(env("us"), Ok(us)), (env("asia"), Ok(asia))],
        })
    );
    assert_eq!(written_since(&world, before), (0, 0));
    assert!(chain_of(&world, &of("eu")).is_empty());
}

#[test]
fn an_environment_with_no_report_holds_the_channel_naming_its_absent_answer() {
    let Two { world, second, .. } = two();
    declares(&world, "us");
    declares(&world, "asia");
    after(&world, "eu", &["us", "asia"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.2.0"), AT);
    let us = report(&world, DEPLOYER, "us", ("0.2.0", &second), AT + HOUR);
    let answer = only(followed(&world, AT + 2 * HOUR), "eu");
    let Ok(After::Held { reports }) = answer else {
        panic!("answered {answer:?}, not held")
    };
    assert_eq!(reports[0], (env("us"), Ok(us)));
    assert_eq!(reports[1].0, env("asia"));
    assert!(
        matches!(&reports[1].1, Err(SeamError::Absent(a)) if a.what.contains("environment asia of lib")),
        "{:?}",
        reports[1].1
    );
    assert!(chain_of(&world, &of("eu")).is_empty());
}

#[test]
fn reports_the_keeper_answers_as_last_read_hold_the_channel_unreadable_naming_the_keeper() {
    let Two { world, first, .. } = two();
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + HOUR);
    // The keeper answered srv's reports once; then its source stops
    // answering, and it answers them as last read.
    world.fakes.ledger.reports(&env("srv"), &lib()).unwrap();
    world.fakes.ledger.unreachable("not connected");
    let before = counts(&world);

    let answer = only(followed(&world, AT + HOUR), "second");
    let Ok(After::Held { reports }) = answer else {
        panic!("answered {answer:?}, not held")
    };
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert_eq!(reports[0].0, env("srv"));
    match &reports[0].1 {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, timber_seams::Seam::Ledger, "{u:?}");
            assert_eq!(u.said.as_deref(), Some("not connected"));
            assert!(u.what.contains("as last read"), "{}", u.what);
        }
        other => panic!("srv's newest report answered {other:?}"),
    }
    assert_eq!(written_since(&world, before), (0, 0));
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
    assert!(matches!(&reports[..], [(e, Err(SeamError::Absent(_)))] if *e == env("srv")));
    assert!(chain_of(&world, &of("second")).is_empty());
}

#[test]
fn a_claim_the_channels_line_wants_refuses_it_naming_the_claim_and_nothing_is_written() {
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
    let before = counts(&world);
    assert_eq!(
        refused(only(followed(&world, AT + HOUR), "second")),
        Why::Wanting {
            kind: ClaimKind::Review,
            check: None,
            environment: None,
            signers: vec![SignerId::new("desk")],
        }
    );
    assert_eq!(written_since(&world, before), (0, 0));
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
    let before = world.fakes.ledger.refusals_recorded().len();
    let answer = only(followed(&world, AT + HOUR), "second");
    let words = answer.as_ref().unwrap_err().to_string();
    refused(answer);
    let refusals = world.fakes.ledger.refusals_recorded();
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

// Requirement: The policy's move names main's CI job and its cause

#[test]
fn the_move_names_the_hosts_signer_as_who_asked_whatever_approvers_and_counts_the_report() {
    let Two { world, first, .. } = two();
    after(
        &world,
        "second",
        &["srv"],
        bound(vec![], &[gate()], &["desk"]),
    );
    move_to(&world, to("0.1.0"), AT);
    let srv = report(&world, DEPLOYER, "srv", ("0.1.0", &first), AT + HOUR);
    moved_to(&only(followed(&world, AT + 2 * HOUR), "second"));
    let chain = chain_of(&world, &of("second"));
    assert_eq!(chain.len(), 1);
    assert_eq!(chain[0].asked_by, Some(SignerId::new(GATE)));
    assert_eq!(chain[0].asker, Some(timber_seams::Asker::Ci));
    assert_eq!(
        chain[0].cause,
        Some(timber_seams::Cause::Reports(vec![srv.claim.clone()]))
    );
    assert_eq!(chain[0].at, AT + 2 * HOUR);
    assert!(
        chain[0].policy.claims.contains(&srv.claim),
        "srv's report is not among the claims counted: {:?}",
        chain[0].policy.claims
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

// Requirement: Follow prints one line for each channel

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
    assert_eq!(reports[0]["environment"], "us");
    assert_eq!(reports[0]["answer"], "ok");
    assert_eq!(reports[0]["value"]["claim"], json!(us.claim));
    assert_eq!(reports[1]["environment"], "asia");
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
mod on_publish {
    use crate::world::{build_of, version_of, World, HOST, LANDING};
    use timber_core::{
        follow_publish, following, After, FollowPublish, Promoted, PublishFollowed, Published,
    };
    use timber_fakes::{Fault, LedgerOp, PolicyOp, Recording, SignerOp, StoreOp, Times};
    use timber_seams::{
        channel_name, Act, Approvers, AskedOf, Asker, Audience, Branch, Cause, ChannelId,
        ChannelName, Check, Claim, ClaimKind, ComponentName, Digest, Ledger, NamedSigner, Outcome,
        Promotion, Required, RequiredClaim, SeamError, SeamResult, SignerId, Store, Version, Why,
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
        }
    }

    /// The host, whose key stands for main's CI job, as a promoter.
    fn host() -> NamedSigner {
        named(HOST, &[ClaimKind::Provenance, ClaimKind::Promotion], &[])
    }

    fn of(component: &str, name: &str) -> ChannelId {
        ChannelId::new(Some(ComponentName::new(component)), ChannelName::new(name))
    }

    fn beta() -> ChannelId {
        of("lib", "beta")
    }

    fn tested() -> RequiredClaim {
        RequiredClaim {
            kind: ClaimKind::Verdict,
            check: Some(Check::new("test")),
            environment: None,
            signers: vec![named(LANDING, &[ClaimKind::Verdict], &["test"])],
            asked_of: AskedOf::Built,
        }
    }

    fn reviewed() -> RequiredClaim {
        RequiredClaim {
            kind: ClaimKind::Review,
            check: None,
            environment: None,
            signers: vec![named("reviewer", &[ClaimKind::Review], &[])],
            asked_of: AskedOf::Built,
        }
    }

    /// `channel` follows each publish, taking prereleases where
    /// `prereleases`, requires `claims` and is promoted by `promoters`.
    fn follows(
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
        world.fakes.policy.follows(channel, prereleases);
    }

    /// `world`'s `lib` published at its head, each output's build
    /// carrying the landing's passing `test`, the claims each version
    /// requires the host's provenance and that verdict.
    fn published_in(world: World) -> (World, Published) {
        for o in ["lib-pack", "lib-docs"] {
            world.verdict("test", &build_of(o, &world.head), Outcome::Pass, LANDING);
        }
        world.fakes.policy.require(
            Audience::Acceptance,
            Required::Acceptance {
                claims: vec![
                    RequiredClaim {
                        kind: ClaimKind::Provenance,
                        check: None,
                        environment: None,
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
    fn beta_world() -> (World, Published) {
        let (world, published) = published_in(World::new());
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
        match world.fakes.ledger.chain(channel) {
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
                    StoreOp::PutBytes | StoreOp::PutArtifact | StoreOp::Attach | StoreOp::Name
                )
            })
            .map(|c| format!("store {:?}", c.op))
            .collect();
        writes.extend(
            world.fakes.ledger.calls()[before.1..]
                .iter()
                .filter(|c| c.op == LedgerOp::Append)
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

    #[test]
    fn beta_moves_on_the_policys_move_naming_ci_and_the_publish_and_stable_does_not() {
        let (world, published) = beta_world();
        let (_, index) = version_of(&published);
        world.fakes.policy.require(
            Audience::Channel(of("lib", "stable")),
            Required::Channel {
                claims: vec![],
                bound_to: Some(ChannelName::new("beta")),
                promoted_by: vec![host()],
                approvers: Approvers::NoneNamed(vec![host()]),
            },
        );
        let answer = followed(&world, "0.2.0").unwrap();
        assert_eq!(&answer.index, index);
        assert_eq!(answer.revision, world.head);
        assert_eq!(answer.policy_at, world.head);
        assert_eq!(answer.channels.len(), 1, "{:?}", answer.channels);
        assert_eq!(answer.channels[0].0, beta());
        assert!(moved(&answer.channels[0].1), "{:?}", answer.channels);
        assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));
        assert_eq!(named_at(&world, &of("lib", "stable")), None);

        let [made] = <[Promotion; 1]>::try_from(chain_of(&world, &beta())).unwrap();
        assert_eq!(made.asked_by, Some(SignerId::new(HOST)));
        assert_eq!(made.asker, Some(Asker::Ci));
        assert_eq!(
            made.cause,
            Some(Cause::Publish {
                revision: world.head.clone(),
                index: index.clone(),
            })
        );
        assert_eq!(made.to.index, *index);
        assert_eq!((made.from, made.predecessor), (None, None));
        // Each output's provenance and verdict, and the notes' provenance.
        assert_eq!(made.policy.claims.len(), 5, "{:?}", made.policy.claims);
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
        let held = world.fakes.store.claims_of(index).unwrap();
        assert!(
            held.iter()
                .filter_map(Claim::from_envelope)
                .all(|c| c.kind != ClaimKind::Acceptance),
            "an acceptance was attached"
        );
    }

    #[test]
    fn the_answer_names_the_index_the_name_resolves_to_and_reads_nothing_before() {
        let (world, _) = beta_world();
        let before = world.fakes.store.calls().len();
        followed(&world, "0.2.0").unwrap();
        assert_eq!(world.fakes.store.calls()[before].op, StoreOp::Resolve);
    }

    #[test]
    fn a_version_never_offered_is_absent_naming_its_tag_and_nothing_is_written() {
        let (world, _) = beta_world();
        let before = counts(&world);
        let Err(SeamError::Absent(a)) = followed(&world, "9.9.9") else {
            panic!("a version never offered was moved")
        };
        assert!(a.what.contains("lib-v9.9.9"), "{}", a.what);
        assert_eq!(writes_since(&world, before), Vec::<String>::new());
    }

    #[test]
    fn two_components_beta_only_the_published_ones_moves() {
        let (world, published) = beta_world();
        let (_, index) = version_of(&published);
        follows(&world, &of("web", "beta"), false, vec![], vec![host()]);
        let seams = world.fakes.seams();
        let landed = crate::common::landed(&world.head);
        let lib: Vec<ChannelId> = following(
            &seams,
            &landed,
            &ComponentName::new("lib"),
            &Version::new("0.2.0"),
        )
        .unwrap()
        .into_iter()
        .map(|c| c.channel)
        .collect();
        assert_eq!(lib, [beta()]);

        let answer = channels(followed(&world, "0.2.0"));
        assert_eq!(answer.len(), 1, "{answer:?}");
        assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));
        assert_eq!(named_at(&world, &of("web", "beta")), None);
        assert!(chain_of(&world, &of("web", "beta")).is_empty());
    }

    #[test]
    fn a_channel_whose_promoters_exclude_the_host_is_refused_naming_both_and_others_move() {
        let (world, published) = beta_world();
        let (_, index) = version_of(&published);
        let edge = of("lib", "edge");
        follows(
            &world,
            &edge,
            false,
            vec![],
            vec![named("release", &[ClaimKind::Promotion], &[])],
        );
        let answer = channels(followed(&world, "0.2.0"));
        let edge_answer = &answer.iter().find(|(c, _)| *c == edge).unwrap().1;
        assert_eq!(
            refusal(edge_answer).why,
            Why::NotPromoter {
                channel: edge.clone(),
                signer: SignerId::new(HOST),
                promoters: vec![SignerId::new("release")],
            }
        );
        assert!(moved(&answer.iter().find(|(c, _)| *c == beta()).unwrap().1));
        assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));
        assert_eq!(named_at(&world, &edge), None);
        assert!(chain_of(&world, &edge).is_empty());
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
    fn a_prerelease_moves_the_channel_that_takes_prereleases_alone() {
        let world = World::with_head(crate::world::POLICY, "chore: lib tidies");
        let (world, published) = published_in(world);
        let (version, index) = version_of(&published);
        assert!(version.as_str().contains('-'), "{version} is no prerelease");
        follows(&world, &of("lib", "alpha"), true, vec![], vec![host()]);
        follows(&world, &beta(), false, vec![], vec![host()]);
        let answer = channels(followed(&world, version.as_str()));
        assert_eq!(
            answer
                .iter()
                .map(|(c, a)| (c.clone(), moved(a)))
                .collect::<Vec<_>>(),
            [(of("lib", "alpha"), true)]
        );
        assert_eq!(named_at(&world, &of("lib", "alpha")).as_ref(), Some(index));
        assert!(chain_of(&world, &beta()).is_empty());
    }

    #[test]
    fn a_release_moves_both_the_channel_that_takes_prereleases_and_the_one_that_does_not() {
        let (world, published) = beta_world();
        let (_, index) = version_of(&published);
        follows(&world, &of("lib", "alpha"), true, vec![], vec![host()]);
        let answer = channels(followed(&world, "0.2.0"));
        assert_eq!(
            answer
                .iter()
                .map(|(c, a)| (c.clone(), moved(a)))
                .collect::<Vec<_>>(),
            [(of("lib", "alpha"), true), (beta(), true)]
        );
        assert_eq!(named_at(&world, &of("lib", "alpha")).as_ref(), Some(index));
        assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));
    }

    #[test]
    fn betas_approvers_have_no_say_in_the_policys_move() {
        let (world, _) = published_in(World::new());
        world.fakes.policy.require(
            Audience::Channel(beta()),
            Required::Channel {
                claims: vec![],
                bound_to: None,
                promoted_by: vec![host()],
                approvers: Approvers::Named(vec![named("desk", &[ClaimKind::Promotion], &[])]),
            },
        );
        world.fakes.policy.follows(&beta(), false);
        let answer = channels(followed(&world, "0.2.0"));
        assert!(moved(&answer[0].1), "{answer:?}");
        assert_eq!(chain_of(&world, &beta())[0].asker, Some(Asker::Ci));
    }

    #[test]
    fn a_channel_requiring_a_review_the_version_lacks_is_refused_and_recorded_as_a_promotion() {
        let (world, published) = beta_world();
        let (_, index) = version_of(&published);
        follows(
            &world,
            &of("lib", "alpha"),
            true,
            vec![reviewed()],
            vec![host()],
        );
        let before = world.fakes.ledger.refusals().unwrap_or_default().len();
        let answer = channels(followed(&world, "0.2.0"));
        let alpha = &answer
            .iter()
            .find(|(c, _)| *c == of("lib", "alpha"))
            .unwrap()
            .1;
        let r = refusal(alpha);
        assert_eq!(
            r.why,
            Why::Wanting {
                kind: ClaimKind::Review,
                check: None,
                environment: None,
                signers: vec![SignerId::new("reviewer")],
            }
        );
        assert!(r.unrecorded.is_none(), "{r:?}");
        assert!(moved(&answer.iter().find(|(c, _)| *c == beta()).unwrap().1));
        assert_eq!(named_at(&world, &of("lib", "alpha")), None);

        let refusals = world.fakes.ledger.refusals().unwrap();
        let [recorded] = <[_; 1]>::try_from(refusals[before..].to_vec()).unwrap();
        assert_eq!(recorded.act, Act::Promote);
        assert_eq!(recorded.channel, Some(ChannelName::new("alpha")));
        assert_eq!(recorded.component, Some(ComponentName::new("lib")));
        assert_eq!(recorded.version, Some(Version::new("0.2.0")));
        assert_eq!(recorded.revision, Some(world.head.clone()));
        assert_eq!(recorded.index.as_ref(), Some(index));
        assert!(recorded.words.contains("review"), "{}", recorded.words);
        assert!(!refusals.iter().any(|r| r.act == Act::Accept));
    }

    #[test]
    fn a_claim_each_version_requires_wanting_refuses_every_channel_naming_the_first_output() {
        let (world, published) = beta_world();
        let lint = RequiredClaim {
            check: Some(Check::new("lint")),
            ..tested()
        };
        world.fakes.policy.require(
            Audience::Acceptance,
            Required::Acceptance {
                claims: vec![lint.clone()],
            },
        );
        let first = match &published {
            Published::Version { artifacts, .. } => artifacts[0].digest.clone(),
            other => panic!("unchanged: {other:?}"),
        };
        let before = counts(&world);
        let answer = channels(followed(&world, "0.2.0"));
        let r = refusal(&answer[0].1);
        assert_eq!(
            r.why,
            Why::Wanting {
                kind: ClaimKind::Verdict,
                check: Some(Check::new("lint")),
                environment: None,
                signers: vec![SignerId::new(LANDING)],
            }
        );
        let said = r.said.as_deref().unwrap_or_default();
        assert!(said.contains(first.as_str()), "{said}");
        assert_eq!(writes_since(&world, before), Vec::<String>::new());
    }

    #[test]
    fn a_refusal_the_keeper_cannot_record_carries_its_words_beside() {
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
        world.fakes.ledger.fault_recording(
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

    /// The one refusal the keeper recorded since `before` refusals.
    fn one_refusal_since(world: &World, before: usize) -> timber_seams::ActRefused {
        let recorded = world.fakes.ledger.refusals_recorded();
        let [one] = <[_; 1]>::try_from(recorded[before..].to_vec())
            .unwrap_or_else(|all| panic!("the keeper recorded other than one refusal: {all:?}"));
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
        let (before, refusals) = (counts(&world), world.fakes.ledger.refusals_recorded().len());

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

    #[test]
    fn several_components_and_none_named_is_refused_and_recorded_naming_no_channel() {
        let (world, _) = beta_world();
        let seams = world.fakes.seams();
        let (before, refusals) = (counts(&world), world.fakes.ledger.refusals_recorded().len());

        let Err(SeamError::Refused(r)) = followed_over(&world, &seams, None, "0.2.0") else {
            panic!("several components and none named were followed")
        };
        assert_eq!(
            r.why,
            Why::WhichComponent {
                declared: vec![ComponentName::new("lib"), ComponentName::new("web")],
            }
        );
        let recorded = one_refusal_since(&world, refusals);
        assert_eq!(recorded.act, Act::Promote);
        assert_eq!(recorded.revision, Some(world.head.clone()));
        assert_eq!((recorded.component, recorded.channel), (None, None));
        assert_eq!(recorded.version, Some(Version::new("0.2.0")));
        assert_eq!(writes_since(&world, before), Vec::<String>::new());
    }

    #[test]
    fn a_version_never_offered_records_no_refusal() {
        let (world, _) = beta_world();
        let refusals = world.fakes.ledger.refusals_recorded().len();
        assert!(matches!(
            followed(&world, "9.9.9"),
            Err(SeamError::Absent(_))
        ));
        assert_eq!(world.fakes.ledger.refusals_recorded().len(), refusals);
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
        let chain = world.fakes.ledger.chain(&beta()).unwrap().claims;
        assert_eq!(chain[0].digest(), *claim);
        assert!(world
            .fakes
            .store
            .claims_of(index)
            .unwrap()
            .contains(&chain[0]));
        assert_eq!(named_at(&world, &beta()).as_ref(), Some(index));

        // Again, the chain at the version: there, nothing signed or
        // appended, the store brought to the ledger.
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

    // Requirement: The policy's move and the ledger learn a channel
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
                    environment: None,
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
        fakes.policy.follows(&edge, false);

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
        let chain = fakes.ledger.chain(&edge).unwrap().claims;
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

    /// `beta`'s name in the store at a version before, whose attached
    /// claim, made by `signer` naming `asker` as its kind, none where it
    /// names none, moves `beta` to it, the keeper holding none of `beta`:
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
        let chain = world.fakes.ledger.chain(&beta()).unwrap().claims;
        assert_eq!(chain.len(), 2);
        assert_eq!(chain[0], attached);
        let made = Promotion::of(&Claim::from_envelope(&chain[1]).unwrap()).unwrap();
        assert_eq!(made.predecessor, Some(attached.digest()));
    }

    #[test]
    fn an_attached_claim_no_signer_of_its_kind_made_refuses_the_move_and_brings_nothing() {
        let (world, _) = beta_world();
        beta_attached(&world, "stranger", Some(Asker::Ci));
        let before = counts(&world);
        let answer = channels(followed(&world, "0.2.0"));
        let r = refusal(&answer[0].1);
        assert_eq!(
            r.why,
            Why::NotPromoter {
                channel: beta(),
                signer: SignerId::new("stranger"),
                promoters: vec![SignerId::new(HOST)],
            }
        );
        assert!(
            r.said
                .as_deref()
                .is_some_and(|s| s.contains("does not count")),
            "{r:?}"
        );
        assert_eq!(writes_since(&world, before), Vec::<String>::new());
        assert!(chain_of(&world, &beta()).is_empty());
    }

    #[test]
    fn an_attached_persons_move_by_a_promoter_who_is_no_approver_refuses_the_move() {
        let (world, _) = published_in(World::new());
        world.fakes.policy.require(
            Audience::Channel(beta()),
            Required::Channel {
                claims: vec![],
                bound_to: None,
                promoted_by: vec![host()],
                approvers: Approvers::Named(vec![named("ops", &[ClaimKind::Promotion], &[])]),
            },
        );
        world.fakes.policy.follows(&beta(), false);
        beta_attached(&world, HOST, Some(Asker::Person));
        let answer = channels(followed(&world, "0.2.0"));
        assert_eq!(
            refusal(&answer[0].1).why,
            Why::NotApprover {
                channel: beta(),
                asker: SignerId::new(HOST),
                approvers: vec![SignerId::new("ops")],
            }
        );
        assert!(chain_of(&world, &beta()).is_empty());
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

    #[test]
    fn an_attached_claim_that_names_no_askers_kind_refuses_the_move_and_brings_nothing() {
        let (world, _) = beta_world();
        let attached = beta_attached(&world, HOST, None);
        let before = counts(&world);
        let answer = channels(followed(&world, "0.2.0"));
        let r = refusal(&answer[0].1);
        assert_eq!(
            r.why,
            Why::NoAskersKind {
                channel: beta(),
                claim: attached.digest(),
                signer: Some(SignerId::new(HOST)),
            }
        );
        let words = r.why.to_string();
        assert!(
            words.contains(attached.digest().as_str())
                && words.contains(HOST)
                && words.contains("names no asker's kind"),
            "{words}"
        );
        assert!(
            r.said
                .as_deref()
                .is_some_and(|s| s.contains(attached.digest().as_str())),
            "{r:?}"
        );
        assert_eq!(writes_since(&world, before), Vec::<String>::new());
        assert!(chain_of(&world, &beta()).is_empty());
        assert_eq!(
            world.fakes.store.resolve(&channel_name(&beta())).ok(),
            Some(Claim::from_envelope(&attached).unwrap().subject),
            "beta was moved"
        );
    }

    // Requirement: A move the policy makes counts only on the version's
    // build record

    /// `lib` published at its head by `signer`, a host key the claims each
    /// version requires let claim provenance beside the host, each
    /// output's build carrying the landing's passing `test`; `beta`
    /// following each publish, the host its promoter, holding its
    /// identity again.
    fn published_by(signer: &str) -> (World, Published) {
        let world = World::new();
        for o in ["lib-pack", "lib-docs"] {
            world.verdict("test", &build_of(o, &world.head), Outcome::Pass, LANDING);
        }
        world.fakes.policy.require(
            Audience::Acceptance,
            Required::Acceptance {
                claims: vec![
                    RequiredClaim {
                        kind: ClaimKind::Provenance,
                        check: None,
                        environment: None,
                        signers: vec![
                            named(HOST, &[ClaimKind::Provenance], &[]),
                            named(signer, &[ClaimKind::Provenance], &[]),
                        ],
                        asked_of: AskedOf::Every,
                    },
                    tested(),
                ],
            },
        );
        world.pushed(&["lib-pack", "lib-docs"]);
        world.fakes.signer.hold(&SignerId::new(signer));
        let ask = timber_core::Ask {
            signer: SignerId::new(signer),
            ..world.ask_for("lib")
        };
        let published = world.publish_one(&ask).unwrap();
        world.fakes.signer.hold(&SignerId::new(HOST));
        follows(&world, &beta(), false, vec![], vec![host()]);
        (world, published)
    }

    /// Each output's digest and then the notes', in the index's order.
    fn artifacts_of(published: &Published) -> (Vec<Digest>, Digest) {
        match published {
            Published::Version {
                artifacts,
                notes: Some(notes),
                ..
            } => (
                artifacts.iter().map(|a| a.digest.clone()).collect(),
                notes.digest.clone(),
            ),
            other => panic!("no version with notes: {other:?}"),
        }
    }

    /// The provenance attached to `artifact` signed again by the host,
    /// main's CI job, in a run on `main` at `revision`, and attached.
    fn built_by_host(world: &World, artifact: &Digest, revision: &timber_seams::Revision) {
        let claim = world
            .fakes
            .store
            .claims_of(artifact)
            .unwrap()
            .iter()
            .filter_map(Claim::from_envelope)
            .find(|c| c.kind == ClaimKind::Provenance)
            .expect("a provenance on the artifact");
        let host = timber_fakes::FakeSigner::new();
        host.hold(&SignerId::new(HOST));
        let envelope = timber_seams::Signer::sign(&host, &claim, &SignerId::new(HOST)).unwrap();
        let ran = timber_seams::Ran {
            branch: Some(world.main.clone()),
            revision: revision.clone(),
        };
        let envelope = timber_fakes::FakeSigner::forge_run(&envelope, Some(&ran));
        world.fakes.store.attach(artifact, &envelope).unwrap();
    }

    #[test]
    fn a_version_built_on_a_laptop_moves_nothing_naming_the_first_artifact() {
        let (world, published) = published_by("laptop");
        let (outputs, _) = artifacts_of(&published);
        let before = counts(&world);
        let refusals = world.fakes.ledger.refusals_recorded().len();
        let answer = channels(followed(&world, "0.2.0"));
        assert_eq!(answer.len(), 1, "{answer:?}");
        let r = refusal(&answer[0].1);
        assert_eq!(
            r.why,
            Why::BuildRecord {
                artifact: outputs[0].clone(),
                branch: Branch::new("main"),
                revision: world.head.clone(),
                why: timber_seams::Unbuilt::NoProvenance,
            }
        );
        assert!(
            r.why
                .to_string()
                .contains("no promoter's provenance made in a run"),
            "{}",
            r.why
        );
        assert_eq!(writes_since(&world, before), Vec::<String>::new());
        assert_eq!(named_at(&world, &beta()), None);
        assert_eq!(chain_of(&world, &beta()), vec![]);
        let recorded = world.fakes.ledger.refusals_recorded()[refusals..].to_vec();
        let [recorded] = <[_; 1]>::try_from(recorded).unwrap();
        assert_eq!(recorded.act, Act::Promote);
    }

    #[test]
    fn a_build_record_made_at_another_revision_moves_nothing_naming_it() {
        let (world, published) = published_by("laptop");
        let (outputs, notes) = artifacts_of(&published);
        built_by_host(&world, &outputs[0], &world.start);
        for artifact in outputs[1..].iter().chain([&notes]) {
            built_by_host(&world, artifact, &world.head);
        }
        let answer = channels(followed(&world, "0.2.0"));
        assert_eq!(
            refusal(&answer[0].1).why,
            Why::BuildRecord {
                artifact: outputs[0].clone(),
                branch: Branch::new("main"),
                revision: world.head.clone(),
                why: timber_seams::Unbuilt::OtherRevision {
                    signer: SignerId::new(HOST),
                    ran: timber_seams::Ran {
                        branch: Some(Branch::new("main")),
                        revision: world.start.clone(),
                    },
                },
            }
        );
        assert_eq!(chain_of(&world, &beta()), vec![]);
    }

    #[test]
    fn notes_built_by_another_signer_move_nothing_naming_the_notes() {
        let (world, published) = published_by("laptop");
        let (outputs, notes) = artifacts_of(&published);
        for artifact in &outputs {
            built_by_host(&world, artifact, &world.head);
        }
        let answer = channels(followed(&world, "0.2.0"));
        let Why::BuildRecord { artifact, why, .. } = refusal(&answer[0].1).why.clone() else {
            panic!("the move was refused for another reason: {answer:?}")
        };
        assert_eq!(
            (artifact, why),
            (notes.clone(), timber_seams::Unbuilt::NoProvenance)
        );
        assert_eq!(chain_of(&world, &beta()), vec![]);

        built_by_host(&world, &notes, &world.head);
        let answer = channels(followed(&world, "0.2.0"));
        assert!(moved(&answer[0].1), "{answer:?}");
    }

    // Requirement: A move is told before it is appended

    /// What `beta`'s refused move left: signed, then nothing appended,
    /// attached or moved, and one refusal of the act `promote` recorded.
    fn told_and_refused(world: &World, before: (usize, usize, usize), refusals: usize) {
        assert_eq!(writes_since(world, before), ["signer Sign"]);
        assert_eq!(chain_of(world, &beta()), vec![]);
        assert_eq!(named_at(world, &beta()), None);
        let recorded = world.fakes.ledger.refusals_recorded()[refusals..].to_vec();
        let [recorded] = <[_; 1]>::try_from(recorded).unwrap();
        assert_eq!(recorded.act, Act::Promote);
        assert_eq!(recorded.channel, Some(ChannelName::new("beta")));
    }

    #[test]
    fn a_host_signing_as_a_name_whose_key_it_does_not_hold_moves_nothing_once_signed() {
        let (world, _) = beta_world();
        world.fakes.signer.stray(&SignerId::new(HOST));
        let (before, refusals) = (counts(&world), world.fakes.ledger.refusals_recorded().len());
        let answer = channels(followed(&world, "0.2.0"));
        assert_eq!(
            refusal(&answer[0].1).why,
            Why::NotPromoter {
                channel: beta(),
                signer: SignerId::new(HOST),
                promoters: vec![SignerId::new(HOST)],
            }
        );
        told_and_refused(&world, before, refusals);
    }

    #[test]
    fn the_policys_move_signed_in_a_run_on_another_branch_moves_nothing_once_signed() {
        let (world, _) = beta_world();
        let dev = Branch::new("dev");
        world.fakes.signer.in_run(&SignerId::new(HOST), Some(&dev));
        let (before, refusals) = (counts(&world), world.fakes.ledger.refusals_recorded().len());
        let answer = channels(followed(&world, "0.2.0"));
        assert_eq!(
            refusal(&answer[0].1).why,
            Why::MoveRun {
                signer: SignerId::new(HOST),
                branch: Branch::new("main"),
                ran: Some(timber_seams::Ran {
                    branch: Some(dev),
                    revision: world.head.clone(),
                }),
            }
        );
        told_and_refused(&world, before, refusals);
    }
}

/// The policy's move through the ledger first, over the two versions
/// [`two`] publishes: each move held at the head of `beta`'s chain before
/// the store is asked to move the name, naming the head before it as its
/// predecessor, and refused where another move was appended between its
/// read of the chain and its append.
mod ledger_first {
    use super::{gate, of, two, Two, AT, GATE};
    use crate::world::World;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use timber_core::{follow_publish, After, FollowPublish, Promoted, PublishFollowed};
    use timber_fakes::{FakeLedger, FakeSigner, FakeStore, StoreOp};
    use timber_seams::{
        channel_name, Act, Approvers, Asker, Audience, Branch, Chain, ChannelId, ChannelName,
        Claim, ClaimKind, ComponentName, Digest, Envelope, Ledger, Moved, Promotion, Required,
        Satisfied, SeamError, SeamResult, Seams, Signer, SignerId, Store, Version, Why,
    };

    /// A ledger that counts the store's calls at each append the core
    /// asks, and, where it holds a rival, appends it at the chain's head
    /// the first time the chain is read, as another mover's would be.
    struct Watched {
        inner: FakeLedger,
        store: FakeStore,
        rival: Option<Envelope>,
        read: Cell<bool>,
        appends: Rc<RefCell<Vec<usize>>>,
    }

    impl Ledger for Watched {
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
            e: &timber_seams::EnvironmentName,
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
        fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
            self.inner.sync()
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
        two.world.fakes.policy.follows(&beta(), false);
        two
    }

    /// The world's seams, the ledger watched, holding `rival` where one
    /// is given; and the store's call counts at each append.
    fn watched(world: &World, rival: Option<Envelope>) -> (Seams, Rc<RefCell<Vec<usize>>>) {
        let appends = Rc::new(RefCell::new(Vec::new()));
        let mut seams = world.fakes.seams();
        seams.ledger = Box::new(Watched {
            inner: world.fakes.ledger.clone(),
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
            .ledger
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

    // Requirement: A following channel moves through the ledger first

    #[test]
    fn each_move_is_held_by_the_ledger_before_the_name_and_the_second_names_the_first() {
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
                .expect("the ledger was asked to append");
            let calls = world.fakes.store.calls();
            assert!(
                !writes_a_move(&calls[before..at]),
                "the store was written before the ledger held the move to {version}"
            );
            assert!(
                names_beta(&calls[at..]),
                "the store was not asked to move beta to {version} after the ledger held it"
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
            "the ledger was asked other than two appends"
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
        let refusals = world.fakes.ledger.refusals_recorded().len();
        let before = world.fakes.store.calls().len();

        let answer = beta_answer(followed(&world, &seams, "0.2.0"));
        let Err(SeamError::Refused(r)) = answer else {
            panic!("a move after another was answered {answer:?}")
        };
        assert_eq!(
            r.why,
            Why::NotHead {
                head: Some(rival.digest())
            }
        );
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
        let recorded = world.fakes.ledger.refusals_recorded()[refusals..].to_vec();
        let [recorded] = <[_; 1]>::try_from(recorded).unwrap();
        assert_eq!(recorded.act, Act::Promote);
        assert_eq!(recorded.channel, Some(ChannelName::new("beta")));
    }
}
