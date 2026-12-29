//! Every group of the suite over the fakes: one test per group, each run
//! with the runner and reported as any profile is
//! (every-profile-passes-the-one-conformance-suite).

use timber_conformance::core::{
    after, apply, cache, check, copy, follow, layouts, naming, promotion, publish, record, status,
    verify, version, version_stores,
};
use timber_conformance::fakes::{
    named, FakeAdaptersRig, FakeBindingRig, FakeBuildRig, FakeDomainRig, FakeDriveStoreRig,
    FakeKeysRig, FakeLandingRig, FakePolicyRig, FakeProjectionRig, FakeSignerRig, FakeStoreRig,
    FakeTargetRig, WORDS,
};
use timber_conformance::seams::drive_store::DriveStoreRig;
use timber_conformance::seams::store::{self, StoreRig, BYTES};
use timber_conformance::seams::{
    adapters, binding, build, domain, drive_store, keys, landing, policy, projection, signer,
    target,
};
use timber_conformance::world::FakeWorld;
use timber_conformance::{run, Report, Rig, Scenario};
use timber_seams::{ChannelId, Digest, DriveStore, Envelope, SeamError, SignedAs};

#[test]
fn the_fake_shared_history_answers_as_the_git_command() {
    timber_conformance::shared::answers_as_git(&timber_fakes::FakeSharedHistory);
}

#[test]
fn the_fake_merges_as_the_git_command() {
    timber_conformance::merge::merges_as_git(&timber_fakes::FakeTreeMerge::default());
}

#[test]
fn the_fake_store_keeps_the_stores_contract() {
    run(store::GROUP, &store::scenarios(), &|| {
        Box::new(FakeStoreRig::new())
    })
    .assert();
}

#[test]
fn the_fake_build_keeps_the_builds_contract() {
    run(build::GROUP, &build::scenarios(), &|| {
        Box::new(FakeBuildRig::new())
    })
    .assert();
}

#[test]
fn the_fake_landing_keeps_the_landings_contract() {
    run(landing::GROUP, &landing::scenarios(), &|| {
        Box::new(FakeLandingRig::new())
    })
    .assert();
}

#[test]
fn a_fake_landing_recording_no_verdicts_keeps_the_landings_contract() {
    let report = run(landing::GROUP, &landing::scenarios(), &|| {
        Box::new(FakeLandingRig::recording_none())
    });
    report.assert();
    let not: Vec<(&str, &[u16], &str)> = report
        .not_applicable
        .iter()
        .map(|n| (n.scenario, n.cites, n.why.as_str()))
        .collect();
    assert_eq!(
        not,
        [
            (
                "verdicts as the landing recorded them",
                [78].as_slice(),
                "the landing records no verdicts"
            ),
            (
                "two signers, each by its own name",
                [104].as_slice(),
                "the landing records no verdicts"
            ),
            (
                "results recorded at a revision",
                [78, 104].as_slice(),
                "the landing records no verdicts"
            ),
            (
                "the judging revision as the landing named it",
                [77].as_slice(),
                "the landing names no judging revision"
            ),
            (
                "the signed results a landing names",
                [77, 78].as_slice(),
                "the landing names no signed result"
            ),
            (
                "the recent landings that name results",
                [59, 77].as_slice(),
                "the landing names no signed result"
            ),
            (
                "a landing that says nothing after one that names its results",
                [77, 78].as_slice(),
                "the landing names no signed result"
            ),
            (
                "a signed result read from its bytes",
                [78].as_slice(),
                "the landing names no signed result"
            ),
            (
                "the command that makes a result again",
                [78].as_slice(),
                "the landing names no signed result"
            ),
        ],
        "{report}"
    );
}

#[test]
fn the_fake_signer_keeps_the_signers_contract() {
    run(signer::GROUP, &signer::scenarios(), &|| {
        Box::new(FakeSignerRig::new())
    })
    .assert();
}

#[test]
fn the_fake_signer_keeps_the_signers_contract_as_a_scripted_member() {
    run(signer::GROUP, &signer::scenarios(), &|| {
        Box::new(FakeSignerRig::member())
    })
    .assert();
}

/// The fake signer tells a scripted member's signature as made by that
/// member, through a listing that carries its root, and every other
/// identity's with no member.
#[test]
fn the_fake_signer_keeps_the_signers_contract_telling_each_member() {
    use timber_conformance::fakes::{member, root};
    use timber_fakes::FakeSigner;
    use timber_seams::{Claim, ClaimKind, Revision, Signer, SignerId};

    let fake = FakeSigner::new();
    let promotion = Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Promotion,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: serde_json::json!({}),
    };
    let (chuck, desk) = (SignerId::new("chuck"), SignerId::new("desk"));
    let (mbr, acme) = (
        timber_fakes::person(
            "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f",
        ),
        root("acme"),
    );

    fake.member(&chuck, &mbr, &acme);
    fake.hold(&chuck);
    let by_chuck = fake.sign(&promotion, &chuck).unwrap();
    let made = fake
        .verify(&by_chuck, &[member(&chuck, &mbr, &acme)], SignedAs::Claim)
        .unwrap();
    assert_eq!(
        (made.signer, made.expired, made.ran, made.member),
        (chuck.clone(), false, None, Some(mbr.clone()))
    );
    assert!(
        fake.verify(
            &by_chuck,
            &[member(&chuck, &mbr, &root("globex"))],
            SignedAs::Claim
        )
        .is_err(),
        "a member's signature verified through a listing under another root"
    );
    assert!(
        fake.verify(&by_chuck, &[named(&chuck)], SignedAs::Claim)
            .is_err(),
        "a member's signature verified through a listing that carries no root"
    );

    fake.hold(&desk);
    let by_desk = fake.sign(&promotion, &desk).unwrap();
    let made = fake
        .verify(&by_desk, &[named(&desk)], SignedAs::Claim)
        .unwrap();
    assert_eq!((made.signer, made.member), (desk, None));
}

#[test]
fn the_fake_policy_keeps_the_policys_contract() {
    run(policy::GROUP, &policy::scenarios(), &|| {
        Box::new(FakePolicyRig::new())
    })
    .assert();
}

/// The scenarios a projection group's report names not applicable.
fn inapplicable(report: &Report) -> Vec<(&str, &str)> {
    report
        .not_applicable
        .iter()
        .map(|n| (n.scenario, n.why.as_str()))
        .collect()
}

#[test]
fn the_fake_projection_keeps_a_projections_contract() {
    let report = run(projection::GROUP, &projection::scenarios(), &|| {
        Box::new(FakeProjectionRig::new())
    });
    report.assert();
    assert_eq!(
        inapplicable(&report),
        [
            (
                "a projection that packs no cache entries",
                "the projection packs cache entries"
            ),
            ("no manifest, none", "the ecosystem has a manifest")
        ],
        "{report}"
    );
}

#[test]
fn a_fake_projection_packing_no_cache_entries_keeps_a_projections_contract() {
    let report = run(projection::GROUP, &projection::scenarios(), &|| {
        Box::new(FakeProjectionRig::packing_no_cache_entries())
    });
    report.assert();
    assert_eq!(
        inapplicable(&report),
        [
            (
                "a cache entry packed with no version",
                "the projection packs no cache entries"
            ),
            (
                "a layout of the build identities given",
                "the projection packs no cache entries"
            ),
            ("no manifest, none", "the ecosystem has a manifest")
        ],
        "{report}"
    );
}

#[test]
fn the_fake_target_keeps_a_targets_contract() {
    let report = run(target::GROUP, &target::scenarios(), &|| {
        Box::new(FakeTargetRig::new())
    });
    report.assert();
    assert_eq!(
        inapplicable(&report),
        [(
            "applied where no marker is held",
            "the target holds a marker of what it applied, so the group runs \"converged and \
             reported\" in its stead (119)"
        )],
        "{report}"
    );
}

#[test]
fn a_fake_target_holding_no_marker_keeps_a_targets_contract() {
    let report = run(target::GROUP, &target::scenarios(), &|| {
        Box::new(FakeTargetRig::holding_no_marker())
    });
    report.assert();
    assert_eq!(
        inapplicable(&report),
        [(
            "converged and reported",
            "the target holds no marker of what it applied, so what an installation runs is \
             unread, and the group runs \"applied where no marker is held\" in its stead (119)"
        )],
        "{report}"
    );
}

/// A fake target told to read the foreign key beside its own breaks each
/// scenario of the group that holds a target to refuse it, "a table with a
/// key the target does not read" and "the settings that name outputs", each
/// for a reason that names the key
/// (timber-keeps-no-credential,
/// every-profile-passes-the-one-conformance-suite).
#[test]
fn a_target_that_reads_a_key_not_its_own_fails_the_target_group() {
    let report = run(target::GROUP, &target::scenarios(), &|| {
        let rig = FakeTargetRig::new();
        rig.target.reads(
            FakeTargetRig::READS
                .into_iter()
                .chain([FakeTargetRig::FOREIGN]),
        );
        Box::new(rig)
    });
    let failed: Vec<&str> = report.failures.iter().map(|f| f.scenario).collect();
    assert_eq!(
        failed,
        [
            "a table with a key the target does not read",
            "the settings that name outputs"
        ],
        "{report}"
    );
    for failure in &report.failures {
        assert!(
            failure.why.contains(FakeTargetRig::FOREIGN),
            "{}: {}",
            failure.scenario,
            failure.why
        );
    }
}

/// The fake drive store, made unreachable as one whose source is gone
/// is: a chain it answered before answered as last read, and every other
/// operation unreadable with the words.
struct KeptDriveStoreRig(FakeDriveStoreRig);

impl Rig for KeptDriveStoreRig {
    fn profile(&self) -> String {
        self.0.profile()
    }
}

impl DriveStoreRig for KeptDriveStoreRig {
    fn drive_store(&self) -> &dyn DriveStore {
        self.0.drive_store()
    }

    fn promotion(&self, channel: &ChannelId, n: u32) -> Envelope {
        self.0.promotion(channel, n)
    }

    fn fork(&self, channel: &ChannelId) -> [Envelope; 2] {
        self.0.fork(channel)
    }

    fn unreachable(&self) -> String {
        self.0.drive_store.unreachable(WORDS);
        WORDS.into()
    }

    fn repository(&self) -> timber_seams::RepositoryName {
        self.0.repository()
    }

    fn record_beside(
        &self,
        repository: &timber_seams::RepositoryName,
        record: &timber_seams::Record,
    ) -> timber_seams::SeamResult<()> {
        self.0.record_beside(repository, record)
    }

    fn now(&self) -> u64 {
        self.0.now()
    }
}

#[test]
fn the_fake_drive_store_keeps_the_drive_stores_contract() {
    let report = run(drive_store::GROUP, &drive_store::scenarios(), &|| {
        Box::new(KeptDriveStoreRig(FakeDriveStoreRig::new()))
    });
    assert!(report.not_applicable.is_empty(), "{report:?}");
    report.assert();
}

#[test]
fn the_fakes_bound_keep_the_bindings_contract() {
    run(binding::GROUP, &binding::scenarios(), &|| {
        Box::new(FakeBindingRig::new())
    })
    .assert();
}

#[test]
fn the_core_publishes_over_the_fakes() {
    run(publish::GROUP, &publish::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

#[test]
fn the_core_reads_each_version_where_its_record_names_over_the_fakes() {
    run(version_stores::GROUP, &version_stores::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

#[test]
fn the_core_verifies_over_the_fakes() {
    run(verify::GROUP, &verify::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

#[test]
fn the_core_versions_over_the_fakes() {
    run(version::GROUP, &version::scenarios(), &|| {
        Box::new(FakeWorld::two_components())
    })
    .assert();
}

#[test]
fn the_core_copies_over_the_fakes() {
    run(copy::GROUP, &copy::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

#[test]
fn the_core_follows_the_policy_over_the_fakes() {
    run(follow::GROUP, &follow::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

#[test]
fn the_core_checks_each_move_over_the_fakes() {
    run(check::GROUP, &check::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

#[test]
fn the_core_promotes_over_the_fakes() {
    run(promotion::GROUP, &promotion::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

#[test]
fn the_core_keeps_the_cache_over_the_fakes() {
    run(cache::GROUP, &cache::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

#[test]
fn the_core_renders_layouts_over_the_fakes() {
    run(layouts::GROUP, &layouts::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

#[test]
fn the_core_names_what_a_publish_offers_over_the_fakes() {
    run(naming::GROUP, &naming::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

#[test]
fn the_core_rebuilds_the_record_over_the_fakes() {
    run(record::GROUP, &record::scenarios(), &|| {
        Box::new(FakeWorld::two_components())
    })
    .assert();
}

#[test]
fn the_core_answers_status_over_the_fakes() {
    run(status::GROUP, &status::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

// Requirement: A seam's group runs over any profile of that seam

fn puts(rig: &dyn StoreRig) {
    rig.store().put_bytes(BYTES).unwrap();
}

fn reads(rig: &dyn StoreRig) {
    let answer = rig.store().read(&Digest::of(BYTES));
    assert!(matches!(answer, Err(SeamError::Absent(_))), "{answer:?}");
}

#[test]
fn one_scenarios_store_is_not_the_nexts() {
    let scenarios: Vec<Scenario<dyn StoreRig>> = vec![
        Scenario {
            name: "puts",
            plays: None,
            cites: &[66],
            run: puts,
        },
        Scenario {
            name: "reads what the first put",
            plays: None,
            cites: &[72],
            run: reads,
        },
    ];
    run(store::GROUP, &scenarios, &|| Box::new(FakeStoreRig::new())).assert();
}

#[test]
fn the_core_applies_over_the_fakes() {
    run(apply::GROUP, &apply::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

#[test]
fn the_core_reports_and_follows_the_reports_over_the_fakes() {
    run(after::GROUP, &after::scenarios(), &|| {
        Box::new(FakeWorld::new())
    })
    .assert();
}

/// The fake signer tells the run a scripted identity signs in, none for
/// an identity no test scripted, and a run a test forged.
#[test]
fn the_fake_signer_keeps_the_signers_contract_telling_each_run() {
    use timber_fakes::FakeSigner;
    use timber_seams::{Branch, Claim, ClaimKind, Digest, Ran, Revision, Signer, SignerId};

    let fake = FakeSigner::new();
    let provenance = Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Provenance,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: serde_json::json!({}),
    };
    let (main, desk) = (SignerId::new("main"), SignerId::new("desk"));
    let on = |branch: &str| Ran {
        branch: Some(Branch::new(branch)),
        revision: Revision::new("4f2a9c1"),
    };

    fake.in_run(&main, Some(&Branch::new("main")));
    fake.hold(&main);
    let by_main = fake.sign(&provenance, &main).unwrap();
    let made = fake
        .verify(&by_main, &[named(&main)], SignedAs::Claim)
        .unwrap();
    assert_eq!((made.signer, made.ran), (main.clone(), Some(on("main"))));

    fake.hold(&desk);
    let by_desk = fake.sign(&provenance, &desk).unwrap();
    let made = fake
        .verify(&by_desk, &[named(&desk)], SignedAs::Claim)
        .unwrap();
    assert_eq!((made.signer, made.ran), (desk, None));

    let forged = FakeSigner::forge_run(&by_main, Some(&on("dev")));
    let made = fake
        .verify(&forged, &[named(&main)], SignedAs::Claim)
        .unwrap();
    assert_eq!((made.signer, made.ran), (main.clone(), Some(on("dev"))));

    fake.in_run(&main, None);
    fake.hold(&main);
    let on_no_branch = fake.sign(&provenance, &main).unwrap();
    let made = fake
        .verify(&on_no_branch, &[named(&main)], SignedAs::Claim)
        .unwrap();
    assert_eq!(
        made.ran,
        Some(Ran {
            branch: None,
            revision: Revision::new("4f2a9c1")
        })
    );
    fake.in_no_run(&main);
    let in_no_run = fake.sign(&provenance, &main).unwrap();
    assert_eq!(
        fake.verify(&in_no_run, &[named(&main)], SignedAs::Claim)
            .unwrap()
            .ran,
        None
    );
}

#[test]
fn the_fake_maker_keeps_the_adapters_contract() {
    run(adapters::GROUP, &adapters::scenarios(), &|| {
        Box::new(FakeAdaptersRig::new())
    })
    .assert();
}

#[test]
fn the_fake_trust_domain_ledger_keeps_the_ledgers_contract() {
    let report = run(domain::GROUP, &domain::scenarios(), &|| {
        Box::new(FakeDomainRig::new())
    });
    assert_eq!(report.profile, "fake");
    assert_eq!(report.not_applicable, [], "{report}");
    report.assert();
}

#[test]
fn the_keys_group_passes_over_the_fake() {
    let report = run(keys::GROUP, &keys::scenarios(), &|| {
        Box::new(FakeKeysRig::new())
    });
    assert_eq!(report.profile, "fake");
    assert_eq!(report.not_applicable, [], "{report}");
    report.assert();
}

/// The fake ledger of a trust domain records every call, each with what
/// it was given and what it answered: two appends, each after the head it
/// read, and two reads that answer the same two entries; and a read that
/// a test scripts unreadable, which answers the test's words (seam-fakes:
/// The fake ledger of a trust domain keeps its entries in memory).
mod domain_ledger {
    use serde_json::json;
    use timber_fakes::{DomainOp, FakeDomainLedger, Fault, Times};
    use timber_seams::domain::{KeyEvent, Ledger as _};
    use timber_seams::SeamError;

    fn event(name: &str) -> KeyEvent {
        KeyEvent::Unmapped { name: name.into() }
    }

    #[test]
    fn two_entries_appended_and_read_twice_are_each_a_call_recorded() {
        let ledger = FakeDomainLedger::new();
        let one = ledger.append(None, &event("v2.One")).unwrap();
        let two = ledger.append(Some(&one.head()), &event("v2.Two")).unwrap();
        let first = ledger.entries().unwrap();
        let second = ledger.entries().unwrap();
        assert_eq!(first, [one.clone(), two.clone()]);
        assert_eq!(first, second, "the second read answered otherwise");
        assert_eq!((one.number, two.number), (1, 2));
        assert_ne!(one.leaf, two.leaf);

        let calls = ledger.calls();
        let ops: Vec<DomainOp> = calls.iter().map(|call| call.op).collect();
        assert_eq!(
            ops,
            [
                DomainOp::Append,
                DomainOp::Append,
                DomainOp::Entries,
                DomainOp::Entries
            ]
        );
        assert_eq!(
            calls[0].given,
            json!({ "after": null, "event": event("v2.One") })
        );
        assert_eq!(
            calls[1].given,
            json!({ "after": one.head(), "event": event("v2.Two") })
        );
        assert_eq!(calls[0].answer, Ok(json!(one)));
        assert_eq!(calls[1].answer, Ok(json!(two)));
        for read in &calls[2..] {
            assert_eq!(read.given, json!({}));
            assert_eq!(read.answer, Ok(json!(first)));
        }
    }

    #[test]
    fn entries_scripted_unreadable_answer_the_tests_words_and_are_recorded() {
        let ledger = FakeDomainLedger::new();
        ledger.fault(
            DomainOp::Entries,
            Fault::Unreadable("the disk is gone".into()),
            Times::Once,
        );
        let answer = ledger.entries();
        let Err(SeamError::Unreadable(unreadable)) = &answer else {
            panic!("the scripted ledger answered {answer:?}");
        };
        assert_eq!(unreadable.said.as_deref(), Some("the disk is gone"));
        let calls = ledger.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].op, DomainOp::Entries);
        assert_eq!(calls[0].answer, answer.map(|_| json!(null)));
    }
}

/// The keys made in software, through weir-sign's signer of a person's
/// act: a plain key gives a signature weir-sign's check takes and marks no
/// touch, a security key that no one touches one it refuses for its
/// user-presence flag, and a key made to give no signature refuses with
/// the test's words and signs nothing (seam-fakes: The fakes make a
/// person's key in software).
mod software_keys {
    use std::path::Path;

    use timber_fakes::{SoftKey, SoftKeys, SoftType};
    use weir_sign::{verify, Key, Keys, Refusal, SignError, Touch, TYPES};

    const NAMESPACE: &str = "timber-key";
    const ACT: &[u8] = b"timber-key/1\ndomain-made\n";

    #[test]
    fn a_plain_key_signs_with_no_touch_and_an_untouched_security_key_is_refused_for_its_flag() {
        let keys = SoftKeys::new();
        let plain = SoftKey::new(SoftType::Plain, 7);
        keys.add("plain", plain.clone());
        let signer = keys.signer(&Key::at("plain")).unwrap();
        assert_eq!(signer.public_key(), &plain.public_key());
        let signature = signer.sign(NAMESPACE, ACT).unwrap();
        assert_eq!(
            verify(NAMESPACE, &plain.public_key(), ACT, &signature),
            Ok(Touch::No)
        );
        assert!(matches!(
            verify("boom", &plain.public_key(), ACT, &signature),
            Err(Refusal::Namespace { .. })
        ));
        for (made, kind) in [
            (SoftType::Ed25519Sk, TYPES[0]),
            (SoftType::EcdsaSk, TYPES[1]),
        ] {
            let untouched = SoftKey::new(made, 7);
            keys.add(kind, untouched.clone());
            assert_eq!(untouched.line().as_str().split(' ').next(), Some(kind));
            let signer = keys.signer(&Key::at(kind)).unwrap();
            let signature = signer.sign(NAMESPACE, ACT).unwrap();
            assert_eq!(
                verify(NAMESPACE, &untouched.public_key(), ACT, &signature),
                Err(Refusal::NotPresent),
                "{kind}"
            );
        }
        let asked: Vec<String> = keys
            .asked()
            .iter()
            .map(|a| a.key.display().to_string())
            .collect();
        assert_eq!(asked, ["plain", TYPES[0], TYPES[1]]);
    }

    #[test]
    fn a_key_that_gives_no_signature_refuses_with_the_tests_words() {
        let keys = SoftKeys::new();
        keys.add(
            "silent",
            SoftKey::new(SoftType::Ed25519Sk, 9).silent("no touch came"),
        );
        let signer = keys.signer(&Key::at("silent")).unwrap();
        match signer.sign(NAMESPACE, ACT) {
            Err(SignError::NotSigned { why, .. }) => assert_eq!(why, "no touch came"),
            other => panic!("the silent key answered {other:?}"),
        }
    }

    #[test]
    fn a_plain_keys_type_says_no_touch_and_a_key_with_no_public_half_is_refused() {
        let keys = SoftKeys::new();
        keys.add("plain", SoftKey::new(SoftType::Plain, 3));
        let signer = keys.signer(&Key::at("plain")).unwrap();
        assert_eq!(
            weir_sign::check_key_type(signer.public_key()),
            Ok(Touch::No)
        );
        drop(signer);
        match keys.signer(&Key::at("nowhere")) {
            Err(SignError::PublicKey { path, .. }) => assert_eq!(path, Path::new("nowhere.pub")),
            Err(other) => panic!("a key with no public half was refused as {other:?}"),
            Ok(_) => panic!("a key with no public half was given a signer"),
        }
        assert!(keys.asked().is_empty(), "a refused key was asked to sign");
    }
}

/// An identity scripted as listed by a key is told as one, and what it signs
/// as made by it in no run.
#[test]
fn a_scripted_key_is_told_as_one() {
    use timber_fakes::FakeSigner;
    use timber_seams::{Branch, Claim, ClaimKind, Revision, Signer, SignerId};

    let (fake, studio) = (FakeSigner::new(), SignerId::new("studio"));
    fake.in_run(&studio, Some(&Branch::new("main")));
    fake.by_key(&studio);
    fake.hold(&studio);
    assert!(fake.lists_a_key(&named(&studio)));
    let promotion = Claim {
        subject: Digest::of(b"an index"),
        kind: ClaimKind::Promotion,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: serde_json::json!({}),
    };
    let signed = fake.sign(&promotion, &studio).unwrap();
    let made = fake
        .verify(&signed, &[named(&studio)], SignedAs::Claim)
        .unwrap();
    assert_eq!((made.signer, made.ran), (studio, None));
}

/// The listing of an identity that no test scripted names no key, whether or
/// not it signs in a run.
#[test]
fn an_identity_not_scripted_is_no_key() {
    use timber_fakes::FakeSigner;
    use timber_seams::{Branch, Signer, SignerId};

    let (fake, desk, main) = (
        FakeSigner::new(),
        SignerId::new("desk"),
        SignerId::new("main"),
    );
    fake.by_key(&SignerId::new("studio"));
    fake.in_run(&main, Some(&Branch::new("main")));
    fake.in_no_run(&desk);
    for id in [desk, main] {
        assert!(!fake.lists_a_key(&named(&id)), "{id}");
    }
}

/// A landing scripted with a signed result names it for the revision it is
/// of, and for no other, and gives the result back as it was signed.
#[test]
fn a_landing_scripted_with_a_result_names_it() {
    use timber_fakes::form::{run, signed_by};
    use timber_fakes::FakeLanding;
    use timber_seams::{
        Branch, Check, LandedResult, LandedResults, Landing, Revision, SignedResult,
    };

    let landing = FakeLanding::new();
    let main = Branch::new("main");
    let [first, second] = ["4f2a9c1", "7b0e3d9"].map(Revision::new);
    let statement = serde_json::to_vec(&run("c0ffee", "darwin-arm64", &[])).unwrap();
    let signed = SignedResult {
        envelope: signed_by("forge", statement),
        system: "darwin-arm64".into(),
        checks: vec![],
    };
    let bytes = landing.signed(&signed);
    assert_eq!(Digest::of(&bytes), signed.envelope.digest());
    let result = LandedResult {
        check: Check::new("site:release"),
        system: signed.system.clone(),
        digest: signed.envelope.digest(),
    };
    landing.land(&main, &first);
    landing.land(&main, &second);
    landing.names_result(&second, result.clone());
    let answer = |revision: &Revision| landing.results_of(revision, None).unwrap();
    assert_eq!(answer(&second), LandedResults::Named(vec![result]));
    assert_eq!(answer(&first), LandedResults::Before);
    assert_eq!(landing.read_result(&bytes), Ok(signed));
}
