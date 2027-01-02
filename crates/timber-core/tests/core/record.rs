//! The drive's record rebuilt into the drive store from the store and git, over
//! the fakes and a real history: one property over every record the
//! drive store can hold of what was published, and the rebuild's refusals
//! (every-record-is-readable-with-no-timber-process-running,
//! timbers-records-are-events-of-its-store-for-each-drive). Everything
//! kept deleted and rebuilt, a claimed version with no index, a rebuild
//! asking the store only to read, a store it cannot read, a link rebuilt
//! and a publish held with no link are the conformance suite's
//! scenarios.

use proptest::prelude::*;
use proptest::test_runner::Config;

use crate::world::{self, build_of, output, store, World, HOST};
use timber_core::{publish, rebuild, Ask, Published, RebuildAsk, RecordedAs, Reported, BOUND};
use timber_fakes::{DriveStoreOp, FakeSigner};
use timber_seams::{
    AgentRules, Branch, ChannelId, ChannelName, ComponentName, DeclaredInstallation, Digest,
    DriveStore, Envelope, InstallationName, InstallationReport, Name, Outcome, Publish, Record,
    Report, Revision, SeamError, Signer, SignerId, Store, Version, Why,
};

/// Every publish the drive store holds, none where it holds none.
fn held(world: &World) -> Vec<Publish> {
    world.fakes.drive_store.published(None).unwrap_or_default()
}

fn ask(world: &World, revision: &Revision) -> RebuildAsk {
    RebuildAsk {
        branch: world.main.clone(),
        revision: revision.clone(),
        store: store(),
    }
}

/// The site built and passing at the start.
fn site_built(world: &World) {
    world.fakes.build.made(
        &world.start,
        &output("site"),
        Report {
            build: build_of("site", &world.start),
            outcome: Outcome::Pass,
            files: vec!["dist/site.tar".into()],
        },
    );
}

/// `web` published at the start on `main`, which has landed it too, then
/// `lib` at the head.
fn published(world: &World) {
    world.fakes.landing.land(&world.main, &world.start);
    world.fakes.landing.land(&world.main, &world.head);
    site_built(world);
    let web = world.publish_one(&Ask {
        revision: world.start.clone(),
        ..world.ask_for("web")
    });
    assert!(matches!(web, Ok(Published::Version { .. })), "{web:?}");
    let lib = world.publish_one(&world.ask_for("lib"));
    assert!(matches!(lib, Ok(Published::Version { .. })), "{lib:?}");
}

/// What the drive store holds of one publish or report when a rebuild starts.
#[derive(Clone, Copy, Debug)]
enum Holds {
    Nothing,
    /// As its publisher recorded it.
    Kept,
    /// As its publisher recorded it but for its link, which it holds none of.
    NoLink,
    /// As its publisher recorded it but for its notes' text, which a store
    /// holds with a stand-in for each path of a person's computer.
    OtherText,
    /// Naming another index than the store's.
    Other,
}

fn holds() -> impl Strategy<Value = Holds> {
    prop_oneof![
        Just(Holds::Nothing),
        Just(Holds::Kept),
        Just(Holds::NoLink),
        Just(Holds::OtherText),
        Just(Holds::Other),
    ]
}

/// A world whose publishers left three versions, each kept as its
/// publisher recorded it: `web` 0.1.0 published at the start on
/// `release` alone, the default branch then, by a publisher that signed no link, whose index carries no
/// link; `lib` 0.2.0 at the head on `main` with an index that names no notes;
/// and `lib` 0.3.0 at the revision after it on `main` by two hosts in turn,
/// its index carrying both links; and a deployer's report of `srv`,
/// which `main` declares there, attached beside 0.3.0 in the store alone.
struct Kept {
    world: World,
    release: Branch,
    next: Revision,
    publishes: Vec<Publish>,
    report: InstallationReport,
}

fn kept() -> Kept {
    let world = World::new();
    let release = Branch::new("release");
    world.fakes.landing.land(&release, &world.start);
    world.fakes.landing.defaults_to(&release);
    site_built(&world);
    let mut before_links = world.fakes.seams();
    before_links.store = Box::new(world::BeforeLinks(world.fakes.store.clone()));
    let web = publish(
        &before_links,
        &world.history(),
        &Ask {
            branch: release.clone(),
            revision: world.start.clone(),
            ..world.ask_for("web")
        },
    )
    .unwrap();
    assert!(
        matches!(web.components[0].1, Ok(Published::Version { .. })),
        "{web:?}"
    );
    world.fakes.landing.defaults_to(&world.main);
    world::published_before_notes(&world);
    let next = world.next("feat: lib grows again");
    let laptop = SignerId::new("laptop");
    for signer in [&laptop, &SignerId::new(HOST)] {
        world.fakes.signer.hold(signer);
        let lib = world.publish_one(&Ask {
            revision: next.clone(),
            signer: signer.clone(),
            ..world.ask_for("lib")
        });
        assert!(lib.is_ok(), "{lib:?}");
    }

    let mut publishes = held(&world);
    publishes.sort_by(|a, b| (&a.component, &a.version).cmp(&(&b.component, &b.version)));
    let tags: Vec<&str> = publishes.iter().map(|p| p.tag.as_str()).collect();
    assert_eq!(tags, ["lib-v0.2.0", "lib-v0.3.0", "web-v0.1.0"]);
    publishes[2].link = None;

    let stable = ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("stable"));
    world.fakes.policy.declares_at(
        &next,
        DeclaredInstallation {
            name: InstallationName::new("srv"),
            channel: stable,
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: None,
            setup: vec![],
            address: None,
            agents: AgentRules::default(),
        },
    );
    let index = publishes[1].index.clone();
    let reported = Reported {
        installation: InstallationName::new("srv"),
        component: ComponentName::new("lib"),
        channel: ChannelName::new("stable"),
        version: Version::new("0.3.0"),
        index: index.clone(),
        runs: index.clone(),
        converged_at: "2026-10-31T09:00:00Z".into(),
        at: 1_767_225_600,
        credentials: Default::default(),
    };
    let deployer = FakeSigner::new();
    let id = SignerId::new("deployer");
    deployer.hold(&id);
    let envelope: Envelope = deployer.sign(&reported.claim(next.clone()), &id).unwrap();
    world.fakes.store.attach(&index, &envelope).unwrap();
    let report = InstallationReport {
        installation: reported.installation,
        component: reported.component,
        channel: reported.channel,
        index,
        envelope,
    };
    Kept {
        world,
        release,
        next,
        publishes,
        report,
    }
}

/// Publishes sorted by component and version.
fn sorted(mut publishes: Vec<Publish>) -> Vec<Publish> {
    publishes.sort_by(|a, b| (&a.component, &a.version).cmp(&(&b.component, &b.version)));
    publishes
}

/// Whatever the drive store holds of what was published, a rebuild for a
/// branch records each publish of that branch the store and git give
/// that it lacks, exactly as its publisher recorded it, its link the
/// first beside its index and none where the index carries none; it
/// answers one it holds as it is held, link or none, and refuses one it
/// holds naming another index, left as it is; it records nothing of
/// another branch, nor a version whose revision that branch did not land;
/// it records the report beside a version it rebuilds as signed, once;
/// and it appends nothing to the drive store
/// (every-record-is-readable-with-no-timber-process-running,
/// timbers-records-are-events-of-its-store-for-each-drive,
/// every-publish-signs-a-link-to-its-landing,
/// publish-refuses-a-revision-that-has-not-landed). Each case reads a
/// real history, so fewer cases run than proptest's default.
#[test]
fn a_rebuild_gives_back_each_publish_and_report_as_kept_and_rewrites_nothing_held() {
    let Kept {
        world,
        release,
        next,
        publishes,
        report,
    } = kept();
    let drive_store = &world.fakes.drive_store;
    proptest!(Config::with_cases(32), |(
        on_main in any::<bool>(),
        kept in prop::array::uniform3(holds()),
        report_kept in any::<bool>(),
    )| {
        drive_store.deleted();
        let mut expected = Vec::new();
        let (branch, revision) = if on_main {
            (&world.main, &next)
        } else {
            (&release, &world.start)
        };
        for (publish, holds) in publishes.iter().zip(kept) {
            let holding = match holds {
                Holds::Nothing => None,
                Holds::Kept => Some(publish.clone()),
                Holds::NoLink => Some(Publish { link: None, ..publish.clone() }),
                Holds::OtherText => Some(Publish {
                    notes: publish.notes.clone().map(|notes| timber_seams::VersionNotes {
                        text: "read <path>\n".into(),
                        ..notes
                    }),
                    ..publish.clone()
                }),
                Holds::Other => Some(Publish { index: Digest::of(b"another index"), ..publish.clone() }),
            };
            if let Some(holding) = &holding {
                drive_store.record(&Record::Publish(holding.clone())).unwrap();
            }
            if holding.is_some() || publish.branch == *branch {
                expected.push(holding.unwrap_or_else(|| publish.clone()));
            }
        }
        if report_kept {
            drive_store.record(&Record::Report(report.clone())).unwrap();
        }
        let appended = drive_store.calls().iter().filter(|c| c.op == DriveStoreOp::Append).count();

        let answer = rebuild(
            &world.fakes.seams(),
            &world.history(),
            &RebuildAsk { branch: branch.clone(), revision: revision.clone(), store: store() },
        )
        .unwrap_or_else(|not| panic!("the rebuild answered {not:?}"));

        let rebuilt: Vec<(&Publish, &Holds)> = publishes
            .iter()
            .zip(&kept)
            .filter(|(p, _)| p.branch == *branch)
            .collect();
        prop_assert_eq!(answer.entries.len(), rebuilt.len());
        for ((entry, written), (publish, holds)) in answer.entries.iter().zip(rebuilt) {
            prop_assert_eq!(entry, publish);
            match holds {
                Holds::Nothing => prop_assert_eq!(written, &Ok(RecordedAs::Recorded)),
                Holds::Kept | Holds::NoLink | Holds::OtherText => prop_assert_eq!(written, &Ok(RecordedAs::Held)),
                Holds::Other => prop_assert!(
                    matches!(written, Err(SeamError::Refused(_))),
                    "{} held at another index answered {:?}", entry.tag, written
                ),
            }
        }
        prop_assert_eq!(sorted(held(&world)), sorted(expected));

        if on_main {
            let written = if report_kept { RecordedAs::Held } else { RecordedAs::Recorded };
            prop_assert_eq!(&answer.reports, &vec![(report.clone(), Ok(written))]);
        } else {
            prop_assert!(answer.reports.is_empty(), "{:?}", answer.reports);
        }
        let reports = drive_store.reports_recorded();
        if on_main || report_kept {
            prop_assert_eq!(reports, vec![report.clone()]);
        } else {
            prop_assert!(reports.is_empty(), "{:?}", reports);
        }
        prop_assert_eq!(
            drive_store.calls().iter().filter(|c| c.op == DriveStoreOp::Append).count(),
            appended,
            "the rebuild appended a promotion"
        );
    });
}

#[test]
fn a_rebuild_of_a_revision_not_landed_is_refused_and_the_store_and_drive_store_asked_nothing() {
    let world = World::new();
    let drive_store = world.fakes.drive_store.calls().len();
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
        world.fakes.drive_store.calls().len(),
        drive_store,
        "the drive store was asked"
    );
}

#[test]
fn a_name_at_bytes_is_unreadable_naming_the_tag_and_the_digest_and_records_nothing() {
    let world = World::new();
    published(&world);
    let web = held(&world)
        .into_iter()
        .find(|p| p.component.as_str() == "web")
        .expect("web's publish");
    world.fakes.drive_store.deleted();
    let store_handle = &world.fakes.store;
    let bytes = store_handle.put_bytes(b"not an index").unwrap().digest;
    let name = Name::new("web:web-v0.1.0");
    store_handle.name(&name, &bytes, Some(&web.index)).unwrap();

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

#[test]
fn a_drive_store_answered_as_last_read_makes_the_rebuild_unreadable_and_records_nothing() {
    let world = World::new();
    published(&world);
    world.fakes.drive_store.deleted();
    world.fakes.drive_store.read().unwrap();
    world.fakes.drive_store.unreachable("connection refused");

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
    assert_eq!(world.fakes.drive_store.publishes_recorded(), []);
    assert!(world.fakes.drive_store.refusals_recorded().is_empty());
}

// Requirement: An older policy is read without the keys that timber does
// not know

/// The head's policy with a key that timber does not know makes a rebuild
/// unreadable, and nothing is recorded; once a later revision mends it, the
/// rebuild of the older one records every publish and names the key once,
/// though a version published there reads the same policy for its notes.
#[test]
fn unknown_key_asked_of_a_rebuild_is_refused_at_the_head_and_named_below_it() {
    let world = World::new();
    published(&world);
    let kept = sorted(held(&world));
    world.fakes.drive_store.deleted();
    let keys = world::misspelled(&world.fakes.policy, &world.head);
    let answer = rebuild(
        &world.fakes.seams(),
        &world.history(),
        &ask(&world, &world.head),
    );
    assert!(
        matches!(answer, Err(SeamError::Unreadable(_))),
        "{answer:?}"
    );
    assert_eq!(held(&world), []);

    world.next("fix: the key");
    let rebuilt = rebuild(
        &world.fakes.seams(),
        &world.history(),
        &ask(&world, &world.head),
    )
    .unwrap();
    assert_eq!(rebuilt.unknown_keys, keys);
    assert_eq!(sorted(held(&world)), kept);
    let json = serde_json::to_value(&rebuilt).unwrap();
    assert_eq!(json["unknown_keys"][0]["key"], "aprovers", "{json}");
}
