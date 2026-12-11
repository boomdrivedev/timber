//! The drive's record rebuilt into the keeper from the store and git to
//! the same state, over the fakes and a real history.

use crate::world;

use crate::world::{build_of, output, store, World};
use timber_core::{
    answer_json, rebuild, Ask, Noted, Published, RebuildAsk, Rebuilt, RecordedAs, BOUND,
};
use timber_fakes::{Fault, LedgerOp, PolicyOp, StoreOp, Times};
use timber_seams::{
    Branch, Claim, ClaimKind, Digest, Envelope, Ledger, Name, Outcome, Publish, Record, Report,
    Revision, SeamError, SignerId, Store, Why,
};

/// Every publish the keeper holds, none where it holds none.
fn held(world: &World) -> Vec<Publish> {
    world.fakes.ledger.published(None).unwrap_or_default()
}

fn ask(world: &World, revision: &Revision) -> RebuildAsk {
    RebuildAsk {
        branch: world.main.clone(),
        revision: revision.clone(),
        store: store(),
    }
}

fn rebuilt(world: &World) -> Rebuilt {
    rebuild(
        &world.fakes.seams(),
        &world.history(),
        &ask(world, &world.head),
    )
    .unwrap_or_else(|not| panic!("the rebuild answered {not:?}"))
}

/// `web` published at the start on `branch`, which has landed it, its
/// site built there; then `lib` published at the head on `main`.
fn published_on(world: &World, branch: &Branch) {
    world.fakes.landing.land(branch, &world.start);
    world.fakes.build.made(
        &world.start,
        &output("site"),
        Report {
            build: build_of("site", &world.start),
            outcome: Outcome::Pass,
            files: vec!["dist/site.tar".into()],
        },
    );
    let web = world.publish_one(&Ask {
        branch: branch.clone(),
        revision: world.start.clone(),
        ..world.ask_for("web")
    });
    assert!(matches!(web, Ok(Published::Version { .. })), "{web:?}");
    let lib = world.publish_one(&world.ask_for("lib"));
    assert!(matches!(lib, Ok(Published::Version { .. })), "{lib:?}");
}

/// Both components published on `main`: `web` 0.1.0 at the start and
/// `lib` 0.2.0 at the head, and `lib-v0.1.0` claimed at the start with
/// no index in the store; every publish the keeper holds, by component.
fn published(world: &World) -> Vec<Publish> {
    published_on(world, &world.main.clone());
    let mut held = held(world);
    held.sort_by(|a, b| a.component.cmp(&b.component));
    held
}

fn versions(rebuilt: &Rebuilt) -> Vec<(&str, &str)> {
    rebuilt
        .entries
        .iter()
        .map(|(e, _)| (e.component.as_str(), e.version.as_str()))
        .collect()
}

fn store_ops_since(world: &World, since: usize) -> Vec<StoreOp> {
    world
        .fakes
        .store
        .calls()
        .split_off(since)
        .into_iter()
        .map(|c| c.op)
        .collect()
}

/// The first link the fake store holds beside `index`.
fn link_beside(world: &World, index: &Digest) -> Envelope {
    world
        .fakes
        .store
        .claims_of(index)
        .unwrap()
        .into_iter()
        .find(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == ClaimKind::Link))
        .unwrap_or_else(|| panic!("{index} carries no link"))
}

/// The links the fake store holds beside `index`, in the order attached.
fn links_beside(world: &World, index: &Digest) -> Vec<Envelope> {
    world
        .fakes
        .store
        .claims_of(index)
        .unwrap()
        .into_iter()
        .filter(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == ClaimKind::Link))
        .collect()
}

// Requirement: The record is rebuilt from the store and git

#[test]
fn a_rebuilt_publish_carries_the_link_beside_its_index() {
    let world = World::new();
    let published = world.publish_one(&world.ask_for("lib")).unwrap();
    let Published::Version { index, .. } = &published else {
        unreachable!()
    };
    let before = held(&world);
    world.fakes.ledger.deleted();

    let answer = rebuilt(&world);
    assert_eq!(versions(&answer), [("lib", "0.2.0")]);
    let link = answer.entries[0]
        .0
        .link
        .clone()
        .expect("the rebuilt publish holds no link");
    let beside = link_beside(&world, index);
    assert_eq!(link, beside);
    assert_eq!(link.payload, beside.payload);
    assert_eq!(link.signatures, beside.signatures);
    assert_eq!(held(&world), before, "the rebuilt record differs");
    let signs = world
        .fakes
        .signer
        .calls()
        .iter()
        .filter(|c| c.op == timber_fakes::SignerOp::Sign)
        .count();
    assert_eq!(signs, 4, "the rebuild signed something");
}

#[test]
fn a_version_published_before_links_is_rebuilt_with_none() {
    let world = World::new();
    let published = world::published_before_links(&world);
    let Published::Version { index, .. } = &published else {
        unreachable!()
    };
    assert_eq!(links_beside(&world, index), [], "the index carries a link");
    world.fakes.ledger.deleted();

    let answer = rebuilt(&world);
    assert_eq!(versions(&answer), [("lib", "0.2.0")]);
    assert_eq!(answer.entries[0].1, Ok(RecordedAs::Recorded));
    assert_eq!(answer.entries[0].0.link, None);
    let [kept] = <[_; 1]>::try_from(held(&world)).unwrap();
    assert_eq!(kept.link, None, "the rebuilt publish holds a link");
    assert_eq!(
        links_beside(&world, index),
        [],
        "the rebuild attached a link"
    );
}

#[test]
fn of_two_hosts_links_the_first_attached_is_rebuilt() {
    let world = World::new();
    world.fakes.signer.hold(&SignerId::new("laptop"));
    let laptops = Ask {
        signer: SignerId::new("laptop"),
        ..world.ask_for("lib")
    };
    let published = world.publish_one(&laptops).unwrap();
    world.fakes.signer.hold(&SignerId::new(world::HOST));
    world.publish_one(&world.ask_for("lib")).unwrap();
    let Published::Version { index, .. } = &published else {
        unreachable!()
    };
    let links = links_beside(&world, index);
    assert_eq!(links.len(), 2, "each host's link is not beside the index");
    world.fakes.ledger.deleted();

    let answer = rebuilt(&world);
    let link = answer.entries[0].0.link.clone().expect("no link rebuilt");
    assert_eq!(
        link, links[0],
        "the rebuild took another link than the first"
    );
    assert_eq!(
        link.sole().map(|s| s.signer.as_str()),
        Some("laptop"),
        "the rebuilt link is not laptop's"
    );
}

#[test]
fn a_publish_held_with_no_link_is_answered_held_and_left_as_it_is() {
    let world = World::new();
    world.publish_one(&world.ask_for("lib")).unwrap();
    let [publish] = <[_; 1]>::try_from(held(&world)).unwrap();
    assert!(publish.link.is_some(), "the publish holds no link");
    // As a publish recorded before links left it: no link, while its
    // index carries one.
    world.fakes.ledger.deleted();
    let unlinked = Publish {
        link: None,
        ..publish
    };
    world
        .fakes
        .ledger
        .record(&Record::Publish(unlinked.clone()))
        .unwrap();

    let answer = rebuilt(&world);
    assert_eq!(versions(&answer), [("lib", "0.2.0")]);
    assert_eq!(answer.entries[0].1, Ok(RecordedAs::Held));
    assert!(answer.entries[0].0.link.is_some(), "no link was rebuilt");
    assert_eq!(held(&world), [unlinked], "the held publish was changed");
}

#[test]
fn a_published_versions_publish_deleted_and_rebuilt_is_the_one_publish_recorded() {
    let world = World::new();
    let entries = published(&world);
    assert_eq!(entries.len(), 2, "{entries:?}");
    world.fakes.ledger.deleted();

    let answer = rebuilt(&world);
    assert_eq!(versions(&answer), [("lib", "0.2.0"), ("web", "0.1.0")]);
    for (entry, written) in &answer.entries {
        assert_eq!(*written, Ok(RecordedAs::Recorded), "{entry:?}");
    }
    let mut rebuilt: Vec<Publish> = answer.entries.iter().map(|(e, _)| e.clone()).collect();
    rebuilt.sort_by(|a, b| a.component.cmp(&b.component));
    assert_eq!(rebuilt, entries);
    let mut kept = held(&world);
    kept.sort_by(|a, b| a.component.cmp(&b.component));
    assert_eq!(kept, entries, "the rebuilt record differs");
    for entry in &rebuilt {
        assert_eq!(
            entry.link.as_ref(),
            Some(&link_beside(&world, &entry.index)),
            "{} {} was rebuilt with another link than its index carries",
            entry.component,
            entry.version
        );
    }
    let noted: Vec<Option<Noted>> = rebuilt.iter().map(|e| e.notes.clone()).collect();
    assert_eq!(
        noted,
        [
            Some(Noted {
                last: Some("lib-v0.1.0".into()),
                commits: vec![world.head.clone()],
            }),
            Some(Noted {
                last: None,
                commits: vec![world.start.clone()],
            }),
        ]
    );
    assert!(
        world
            .fakes
            .ledger
            .calls()
            .iter()
            .all(|c| c.op != LedgerOp::Append),
        "the rebuild appended a promotion"
    );

    let json = answer_json(&Ok::<_, SeamError>(answer));
    assert_eq!(json["answer"], "ok");
    let entries = &json["value"]["entries"];
    assert_eq!(entries[0]["answer"], "ok");
    assert_eq!(entries[0]["value"], "recorded");
    assert_eq!(entries[0]["entry"]["tag"], "lib-v0.2.0");
    assert_eq!(entries[1]["entry"]["tag"], "web-v0.1.0");
}

#[test]
fn a_version_published_before_notes_is_rebuilt_naming_no_notes() {
    let world = World::new();
    world::published_before_notes(&world);
    let before = held(&world);
    world.fakes.ledger.deleted();

    let answer = rebuilt(&world);
    assert_eq!(versions(&answer), [("lib", "0.2.0")]);
    assert_eq!(answer.entries[0].0.notes, None);
    assert_eq!(held(&world), before, "the rebuilt record differs");
}

#[test]
fn each_version_is_found_by_its_components_name_or_its_bare_tag() {
    let world = World::new();
    published(&world);
    world.fakes.ledger.deleted();
    let before = world.fakes.store.calls().len();
    assert_eq!(
        versions(&rebuilt(&world)),
        [("lib", "0.2.0"), ("web", "0.1.0")]
    );
    let resolved = world::resolved_since(&world.fakes.store, before);
    assert!(
        resolved.contains(&"lib:lib-v0.2.0".to_string())
            && resolved.contains(&"web:web-v0.1.0".to_string()),
        "{resolved:?}"
    );

    let undeclared = World::with_policy(world::UNDECLARED);
    undeclared.publish_one(&undeclared.ask()).unwrap();
    undeclared.fakes.ledger.deleted();
    let before = undeclared.fakes.store.calls().len();
    assert_eq!(versions(&rebuilt(&undeclared)), [("repository", "0.1.0")]);
    assert_eq!(
        world::resolved_since(&undeclared.fakes.store, before),
        ["v0.1.0"]
    );
}

#[test]
fn a_tag_claimed_with_no_name_in_the_store_gives_no_publish() {
    let world = World::new();
    published(&world);
    world.fakes.ledger.deleted();
    world.fakes.store.forget(&Name::new("web:web-v0.1.0"));

    let answer = rebuilt(&world);
    assert_eq!(
        versions(&answer),
        [("lib", "0.2.0")],
        "a version whose name the store does not hold was rebuilt"
    );
    let kept: Vec<(String, String)> = held(&world)
        .iter()
        .map(|p| (p.component.to_string(), p.version.to_string()))
        .collect();
    assert_eq!(kept, [("lib".to_string(), "0.2.0".to_string())]);
}

#[test]
fn a_tag_on_a_revision_the_branch_did_not_land_gives_no_publish() {
    let world = World::new();
    let release = Branch::new("release");
    published_on(&world, &release);
    world.fakes.ledger.deleted();
    assert!(
        world
            .fakes
            .store
            .contents()
            .names
            .contains_key(&Name::new("web:web-v0.1.0")),
        "the store names no index for the other branch's version"
    );

    let answer = rebuilt(&world);
    assert_eq!(
        versions(&answer),
        [("lib", "0.2.0")],
        "a version another branch landed was rebuilt for main"
    );
    assert!(held(&world).iter().all(|p| p.component.as_str() != "web"));
}

// Requirement: A rebuild writes only the record

#[test]
fn a_rebuild_of_a_revision_not_landed_is_refused_and_the_store_and_keeper_asked_nothing() {
    let world = World::new();
    let keeper = world.fakes.ledger.calls().len();
    let answer = rebuild(
        &world.fakes.seams(),
        &world.history(),
        &ask(&world, &world.start),
    );
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(
                r.why,
                Why::NotLanded {
                    branch: world.main.clone(),
                    revision: world.start.clone(),
                }
            );
            assert_eq!(r.source.profile, BOUND);
        }
        other => panic!("answered {other:?}"),
    }
    assert_eq!(world.fakes.store.calls(), [], "the store was asked");
    assert_eq!(
        world.fakes.ledger.calls().len(),
        keeper,
        "the keeper was asked"
    );
}

#[test]
fn the_store_is_asked_only_to_resolve_and_read_and_the_signer_nothing() {
    let world = World::new();
    published(&world);
    world.fakes.ledger.deleted();
    let (store, signer, build, policy) = (
        world.fakes.store.calls().len(),
        world.fakes.signer.calls().len(),
        world.fakes.build.calls().len(),
        world.fakes.policy.calls().len(),
    );
    let packs: Vec<usize> = world
        .fakes
        .projections
        .values()
        .map(|p| p.calls().len())
        .collect();

    rebuilt(&world);
    let ops = store_ops_since(&world, store);
    assert!(!ops.is_empty());
    assert!(
        ops.iter()
            .all(|op| matches!(op, StoreOp::Resolve | StoreOp::Read | StoreOp::ClaimsOf)),
        "the store was asked {ops:?}"
    );
    assert_eq!(
        world.fakes.signer.calls().len(),
        signer,
        "the signer was asked"
    );
    assert_eq!(
        world.fakes.build.calls().len(),
        build,
        "the build was asked"
    );
    let asked: Vec<PolicyOp> = world.fakes.policy.calls()[policy..]
        .iter()
        .map(|c| c.op)
        .collect();
    assert!(
        asked
            .iter()
            .all(|op| matches!(op, PolicyOp::Declarations | PolicyOp::Installations)),
        "the policy was asked {asked:?}"
    );
    let after: Vec<usize> = world
        .fakes
        .projections
        .values()
        .map(|p| p.calls().len())
        .collect();
    assert_eq!(after, packs, "a projection was asked");
}

// Requirement: A rebuild never rewrites what the record holds

#[test]
fn a_whole_record_rebuilt_answers_every_publish_held_and_records_nothing() {
    let world = World::new();
    published(&world);
    let records = world
        .fakes
        .ledger
        .calls()
        .iter()
        .filter(|c| c.op == LedgerOp::Record)
        .count();

    let answer = rebuilt(&world);
    assert_eq!(answer.entries.len(), 2);
    for (entry, written) in &answer.entries {
        assert_eq!(*written, Ok(RecordedAs::Held), "{entry:?}");
    }
    assert_eq!(
        world
            .fakes
            .ledger
            .calls()
            .iter()
            .filter(|c| c.op == LedgerOp::Record)
            .count(),
        records,
        "the keeper was asked to record"
    );
}

#[test]
fn a_publish_naming_another_index_is_refused_left_unchanged_and_the_others_recorded() {
    let world = World::new();
    let entries = published(&world);
    world.fakes.ledger.deleted();
    let other = Publish {
        index: Digest::of(b"another index"),
        ..entries[0].clone()
    };
    world
        .fakes
        .ledger
        .record(&Record::Publish(other.clone()))
        .unwrap();

    let answer = rebuilt(&world);
    match &answer.entries[0] {
        (entry, Err(SeamError::Refused(r))) => {
            assert_eq!(entry.tag, "lib-v0.2.0");
            let said = r.said.clone().unwrap_or_default();
            assert!(said.contains("lib 0.2.0"), "{said}");
        }
        other => panic!("the publish that disagrees answered {other:?}"),
    }
    assert_eq!(answer.entries[1].1, Ok(RecordedAs::Recorded));
    let mut kept = held(&world);
    kept.sort_by(|a, b| a.component.cmp(&b.component));
    assert_eq!(
        kept,
        [other, entries[1].clone()],
        "the publish was rewritten"
    );
}

// Requirement: A rebuild that cannot read is unreadable, and writes nothing

#[test]
fn a_store_that_cannot_be_reached_is_unreadable_with_its_words_and_records_nothing() {
    let world = World::new();
    published(&world);
    world.fakes.ledger.deleted();
    world.fakes.store.fault(
        StoreOp::Resolve,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );

    match rebuild(
        &world.fakes.seams(),
        &world.history(),
        &ask(&world, &world.head),
    ) {
        Err(SeamError::Unreadable(u)) => assert_eq!(u.said.as_deref(), Some("connection refused")),
        other => panic!("answered {other:?}"),
    }
    assert_eq!(held(&world), [], "a publish was recorded");
}

#[test]
fn a_name_at_bytes_is_unreadable_naming_the_tag_and_the_digest_and_records_nothing() {
    let world = World::new();
    let entries = published(&world);
    world.fakes.ledger.deleted();
    let store_handle = &world.fakes.store;
    let bytes = store_handle.put_bytes(b"not an index").unwrap().digest;
    let name = Name::new("web:web-v0.1.0");
    store_handle
        .name(&name, &bytes, Some(&entries[1].index))
        .unwrap();

    match rebuild(
        &world.fakes.seams(),
        &world.history(),
        &ask(&world, &world.head),
    ) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.what.contains("web-v0.1.0"), "{}", u.what);
            assert!(u.what.contains(bytes.as_str()), "{}", u.what);
            assert_eq!(u.source, store());
        }
        other => panic!("answered {other:?}"),
    }
    assert_eq!(
        held(&world),
        [],
        "the publish read before the bad one was recorded"
    );
}

// Requirement: A rebuild records each installation's reports the store holds and appends no promotion

/// `srv` of `lib` declared at the head following `lib`'s `stable`, and a
/// report of it on `index`, signed by a deployer and attached in the store
/// alone: its envelope.
fn attached_report(world: &World, index: &Digest) -> timber_seams::Envelope {
    let stable = timber_seams::ChannelId::new(
        Some(timber_seams::ComponentName::new("lib")),
        timber_seams::ChannelName::new("stable"),
    );
    world.fakes.policy.declares_at(
        &world.history().head(&world.main).unwrap(),
        timber_seams::DeclaredInstallation {
            name: timber_seams::InstallationName::new("srv"),
            channel: stable,
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: None,
            address: None,
        },
    );
    let report = timber_core::Reported {
        installation: timber_seams::InstallationName::new("srv"),
        component: timber_seams::ComponentName::new("lib"),
        channel: timber_seams::ChannelName::new("stable"),
        version: timber_seams::Version::new("0.2.0"),
        index: index.clone(),
        runs: index.clone(),
        converged_at: "2026-10-31T09:00:00Z".into(),
        at: 1_767_225_600,
    };
    let deployer = timber_fakes::FakeSigner::new();
    let id = timber_seams::SignerId::new("deployer");
    deployer.hold(&id);
    let envelope =
        timber_seams::Signer::sign(&deployer, &report.claim(world.head.clone()), &id).unwrap();
    world.fakes.store.attach(index, &envelope).unwrap();
    envelope
}

#[test]
fn a_report_attached_in_the_store_is_rebuilt_as_signed_and_no_chain_is_appended() {
    let world = World::new();
    let entries = published(&world);
    let lib = entries[0].index.clone();
    let envelope = attached_report(&world, &lib);
    world.fakes.ledger.deleted();

    let answer = rebuilt(&world);
    assert_eq!(answer.reports.len(), 1, "{:?}", answer.reports);
    assert_eq!(answer.reports[0].1, Ok(RecordedAs::Recorded));
    let kept = world.fakes.ledger.reports_recorded();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(
        kept[0].envelope, envelope,
        "the report is not the one attached"
    );
    assert_eq!(kept[0].index, lib);
    assert!(
        world
            .fakes
            .ledger
            .calls()
            .iter()
            .all(|c| c.op != LedgerOp::Append),
        "the rebuild appended a promotion"
    );

    let again = rebuilt(&world);
    assert_eq!(again.reports[0].1, Ok(RecordedAs::Held));
    assert_eq!(
        world.fakes.ledger.reports_recorded().len(),
        1,
        "recorded twice"
    );
}

#[test]
fn a_keeper_answered_as_last_read_makes_the_rebuild_unreadable_and_records_nothing() {
    let world = World::new();
    let entries = published(&world);
    attached_report(&world, &entries[0].index);
    world.fakes.ledger.deleted();
    let _ = world.fakes.ledger.reports(
        &timber_seams::InstallationName::new("srv"),
        &timber_seams::ComponentName::new("lib"),
    );
    world.fakes.ledger.unreachable("connection refused");

    match rebuild(
        &world.fakes.seams(),
        &world.history(),
        &ask(&world, &world.head),
    ) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.said.as_deref(), Some("connection refused"));
        }
        other => panic!("answered {other:?}"),
    }
    assert_eq!(held(&world), [], "a publish was recorded");
    assert!(world.fakes.ledger.reports_recorded().is_empty());
}

#[test]
fn a_keeper_answered_as_last_read_with_no_installation_declared_records_nothing() {
    let world = World::new();
    published(&world);
    world.fakes.ledger.deleted();
    world.fakes.ledger.read().unwrap();
    world.fakes.ledger.unreachable("connection refused");
    assert_eq!(
        timber_seams::Policy::installations(&world.fakes.policy, &world.head).unwrap_or_default(),
        [],
        "the policy declares an installation"
    );

    match rebuild(
        &world.fakes.seams(),
        &world.history(),
        &ask(&world, &world.head),
    ) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.said.as_deref(), Some("connection refused"));
            assert!(u.what.contains("as last read"), "{}", u.what);
        }
        other => panic!("answered {other:?}"),
    }
    assert_eq!(world.fakes.ledger.publishes_recorded(), []);
    assert!(world.fakes.ledger.refusals_recorded().is_empty());
}
