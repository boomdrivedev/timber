//! Whose result counts for a release, over records in sluice's form that
//! fresh keys sign: what a signed statement says, the landing it is for and
//! the signer that the policy lists decide it, and never the ref that holds
//! a record nor the words written around it
//! (a-claim-counts-only-through-a-signer-the-policy-names). The computer,
//! the policy and the world are [`super::computer`]'s.

use serde_json::{json, Value};
use timber_conformance::world::{FakeWorld, HOST, MAKER, WHEN};
use timber_core::{
    apply, cache_name, cache_name_at, judge, publish, sync, After, Applied, ApplyAsk, Carried,
    Located, Promoted, Provenance, Published, SyncAsk,
};
use timber_fakes::BuildOp;
use timber_seams::{
    AskedOf, Asker, BuildId, Cause, ChannelName, Check, Claim, ClaimKind, ComponentName, Digest,
    DriveStore, Envelope, Held, InstallationName, Manifest, Moved, NamedSigner, Outcome, Promotion,
    Read, Refusal, RequiredClaim, Revision, Satisfied, Seam, SeamError, SeamResult, Seams,
    Signature, SignerId, Source, Standing, Store, TestOutcome, TestResult, UnreadRecord, Verdict,
    Verdicts, Why, IN_TOTO, REPOSITORY_COMPONENT,
};
use timber_verify::checks::{judged, Requiring};
use timber_verify::entries::SignerEntries;
use timber_verify::profiles::signer::host_key::{NAMESPACE, RESULT_NAMESPACE};

use super::computer::{
    holds, lands, origin, policy, seams, site, studios, under, Computer, ARCHIVE, STUDIO,
};
use super::followed::{beta, followed, published};
use super::published::rendered;
use super::records;

/// Another commit, which never landed.
const ELSEWHERE: &str = "beef00";

/// The key of the archive built from `words`.
fn key(words: &str) -> String {
    Digest::of(words.as_bytes()).hex().to_string()
}

/// A pass of the archive's task on `key`.
fn pass(key: &str) -> Value {
    json!({ "check": ARCHIVE.1, "key": key, "outcome": "pass" })
}

/// A pass of it answered from an earlier run on `key`.
fn replay(key: &str) -> Value {
    json!({ "check": ARCHIVE.1, "key": key, "outcome": "pass", "replayed": true })
}

/// What the landing answers for the world's head, whose records are `own`,
/// where the remote holds `earlier` beside them.
fn read(world: &FakeWorld, own: &[records::Held], earlier: &[records::Held]) -> Vec<Verdict> {
    let all = [own, earlier].concat();
    records::verdicts("origin", world.head.as_str(), own, || Ok(all)).unwrap()
}

/// The head landed with `verdicts`, the cache entry of each held.
fn landed(world: &FakeWorld, verdicts: &[Verdict]) -> Seams {
    for verdict in verdicts {
        world.fakes.landing.verdict(&world.head, verdict.clone());
    }
    world.pushed(verdicts);
    world.outputs(&world.head, &[(ARCHIVE.0, Outcome::Pass)]);
    seams(world)
}

/// The key of the archive that a published version ships.
fn shipped(world: &FakeWorld, published: Published) -> String {
    let Published::Version { artifacts, .. } = published else {
        panic!("the head is a new version")
    };
    let claims = world.fakes.store.claims_of(&artifacts[0].digest).unwrap();
    let claim = claims
        .iter()
        .filter_map(Claim::from_envelope)
        .find(|claim| Provenance::of(claim).is_some())
        .expect("the archive's provenance");
    claim.build.unwrap().to_string()
}

/// A world whose policy lists `studio` by its key.
fn listing(studio: &Computer) -> FakeWorld {
    under(&policy(&studios(&studio.ssh(), "[\"verdict\"]", ARCHIVE.1)))
}

/// A policy that lists the host that publishes, and no signer of results.
fn no_results() -> String {
    format!(
        "[signers.{HOST}]\n\
         workflow = \"https://github.com/acme/cli/.github/workflows/timber.yml@refs/heads/main\"\n\
         kinds = [\"provenance\", \"promotion\"]\n\n\
         [acceptance]\n\
         require = [{{ kind = \"provenance\", signers = [\"{HOST}\"] }}]\n"
    )
}

// Requirement: Only a result that counts names the build a publish takes

/// The one pass that a listed signer made for the landing names the archive,
/// whatever is recorded beside it.
#[test]
fn a_publish_takes_the_archive_of_the_pass_that_counts() {
    let (studio, unlisted) = (Computer::new(), Computer::new());
    let world = listing(&studio);
    let head = world.head.as_str();
    let (its, other) = (key("the landing"), key("elsewhere"));
    let signed = |by: &Computer, name: &str, at: &str, result: Value| {
        by.record(name, RESULT_NAMESPACE, at, &[result])
    };
    let own = [
        signed(&unlisted, "a", head, pass(&other)),
        signed(&unlisted, "a", head, replay(&other)),
        signed(&studio, STUDIO, head, pass(&its)),
    ];
    let earlier = [signed(&studio, STUDIO, ELSEWHERE, pass(&other))];
    let seams = landed(&world, &read(&world, &own, &earlier));
    assert_eq!(shipped(&world, published(&world, &seams)), its);
}

/// `mini` is listed for [`TEST`] alone, and its pass is on the archive's key
/// and names a file: the archive is the one that `studio`'s pass of the
/// archive's own task names, and, where that names none, there is none to
/// take, whichever pass is recorded first.
#[test]
fn a_publish_takes_the_files_of_the_archives_own_task_alone() {
    let its = key("the landing");
    for (names, first) in [(true, 0), (true, 1), (false, 0), (false, 1)] {
        let (studio, mini) = (Computer::new(), Computer::new());
        let of = |by: &Computer, check: &str| studios(&by.ssh(), "[\"verdict\"]", check);
        let minis = of(&mini, TEST).replace("studio", "mini");
        let world = under(&policy(&format!("{}\n{minis}", of(&studio, ARCHIVE.1))));
        let store = &world.fakes.store;
        let entry = |bytes: &[u8]| {
            let digest = store.put_bytes(bytes).unwrap().digest;
            let name = cache_name_at(&BuildId::new(its.as_str()), &digest);
            store.name(&name, &digest, None).unwrap();
            digest
        };
        let (archive, other) = (entry(b"the archive"), entry(b"another file"));
        let named = |check: &str, digest: Option<&Digest>| {
            let mut result = json!({ "check": check, "key": its, "outcome": "pass" });
            if let Some(digest) = digest {
                result["files"] = json!({ format!("{its}.tar.gz"): digest.hex() });
            }
            result
        };
        let head = world.head.as_str();
        let archives = named(ARCHIVE.1, names.then_some(&archive));
        let mut own = vec![
            mini.record("mini", RESULT_NAMESPACE, head, &[named(TEST, Some(&other))]),
            studio.record(STUDIO, RESULT_NAMESPACE, head, &[archives]),
        ];
        own.rotate_left(first);
        for verdict in read(&world, &own, &[]) {
            world.fakes.landing.verdict(&world.head, verdict);
        }
        // Another run's bytes lie under the build's own name.
        let theirs = store.put_bytes(b"another run's").unwrap().digest;
        let own_name = cache_name(&BuildId::new(its.as_str()));
        store.name(&own_name, &theirs, None).unwrap();
        world.outputs(&world.head, &[(ARCHIVE.0, Outcome::Pass)]);
        let seams = seams(&world);
        if names {
            published(&world, &seams);
            assert_eq!(rendered(&world), [json!(archive)], "{first}");
            continue;
        }
        let ask = world.ask(&world.head);
        let mut answered = publish(&seams, &world.history(), &ask).unwrap();
        let said = refusal(answered.components.remove(0).1).said.unwrap();
        let words = format!("no trusted result of {} names the file", ARCHIVE.1);
        assert!(said.contains(&words), "{first}: {said}");
    }
}

/// Two listed signers' passes of two checks name one build and other files:
/// a sync, which is told of no output, takes neither, and one by a signer that
/// the policy does not list stops nothing.
#[test]
fn a_sync_takes_no_files_of_a_build_that_two_checks_name() {
    let its = key("the landing");
    for listed in [true, false] {
        let [studio, mini, unlisted] = [(); 3].map(|()| Computer::new());
        let of = |by: &Computer, check: &str| studios(&by.ssh(), "[\"verdict\"]", check);
        let minis = of(&mini, TEST).replace("studio", "mini");
        let world = under(&policy(&format!("{}\n{minis}", of(&studio, ARCHIVE.1))));
        let store = &world.fakes.store;
        let named = |check: &str, bytes: &[u8]| {
            let digest = store.put_bytes(bytes).unwrap().digest;
            let name = cache_name_at(&BuildId::new(its.as_str()), &digest);
            store.name(&name, &digest, None).unwrap();
            let files = json!({ format!("{its}.tar.gz"): digest.hex() });
            let result = json!({ "check": check, "key": its, "outcome": "pass", "files": files });
            (result, digest)
        };
        let ((archive, digest), (other, _)) = (named(ARCHIVE.1, b"its"), named(TEST, b"other"));
        let head = world.head.as_str();
        let by = if listed { &mini } else { &unlisted };
        let own = [
            by.record("mini", RESULT_NAMESPACE, head, &[other]),
            studio.record(STUDIO, RESULT_NAMESPACE, head, &[archive]),
        ];
        let seams = landed(&world, &read(&world, &own, &[]));
        let ask = SyncAsk {
            branch: world.main.clone(),
            revision: world.head.clone(),
            at: "checkout".into(),
        };
        let mut entries = sync(&seams, &world.history(), &ask).unwrap().entries;
        assert_eq!(entries.len(), 1);
        let answer = entries.remove(0).1;
        if listed {
            let said = refusal(answer).said.unwrap();
            assert!(said.contains(TEST) && said.contains(ARCHIVE.1), "{said}");
        } else {
            assert_eq!(answer.unwrap().digest, digest);
        }
    }
}

// Requirement: A record that cannot be read is never answered as none

/// The record under `name`'s ref for the world's head, of which nothing reads.
fn unread(world: &FakeWorld, name: &str) -> UnreadRecord {
    let source = Source::new(Seam::Landing, "sluice");
    let path = format!("{}/x/broken.json", world.head);
    UnreadRecord {
        signer: SignerId::new(name),
        of_revision: true,
        why: records::record(&source, "origin", name, &path, b"no record").unwrap_err(),
    }
}

/// The ref of `name`, which points at no commit and so holds nothing of any
/// revision.
fn stray(name: &str) -> UnreadRecord {
    let source = Source::new(Seam::Landing, "sluice");
    UnreadRecord {
        signer: SignerId::new(name),
        of_revision: false,
        why: records::no_commit(&source, "origin", name),
    }
}

/// A record of the landing's own that cannot be read, under any signer's name,
/// stops neither its publish nor its sync, where a pass counts.
#[test]
fn a_record_that_cannot_be_read_stops_no_publish_beside_a_pass_that_counts() {
    for name in [STUDIO, "forge", HOST, "a"] {
        let studio = Computer::new();
        let world = listing(&studio);
        let head = world.head.as_str();
        let its = key("its");
        let own = [studio.record(STUDIO, RESULT_NAMESPACE, head, &[pass(&its)])];
        let seams = landed(&world, &read(&world, &own, &[]));
        world
            .fakes
            .landing
            .unread(&world.head, unread(&world, name));
        let ask = SyncAsk {
            branch: world.main.clone(),
            revision: world.head.clone(),
            at: "checkout".into(),
        };
        let synced = sync(&seams, &world.history(), &ask).unwrap();
        let [(build, Ok(_))] = synced.entries.as_slice() else {
            panic!("{name}: {:?}", synced.entries)
        };
        assert_eq!(build.as_str(), its);
        assert_eq!(shipped(&world, published(&world, &seams)), its);
    }
}

/// Where no pass counts, the publish is refused, and the refusal names each
/// record of the landing's own that could not be read, and a ref that points
/// at no commit: beside a failure, a pass
/// by a signer that the policy does not list, a pass of another task, and
/// nothing.
#[test]
fn a_refusal_with_no_pass_that_counts_names_each_record_that_cannot_be_read() {
    let (its, failed) = (key("its"), "fail");
    for beside in ["a failure", "an unlisted pass", "another task", "nothing"] {
        let (studio, unlisted) = (Computer::new(), Computer::new());
        let world = listing(&studio);
        let head = world.head.as_str();
        let of = |check: &str, outcome: &str| {
            let result = json!({ "check": check, "key": its, "outcome": outcome });
            let by = if outcome == failed {
                &studio
            } else {
                &unlisted
            };
            vec![by.record("a", RESULT_NAMESPACE, head, &[result])]
        };
        let own = match beside {
            "a failure" => of(ARCHIVE.1, failed),
            "an unlisted pass" => of(ARCHIVE.1, "pass"),
            "another task" => of(TEST, "pass"),
            _ => vec![],
        };
        let seams = landed(&world, &read(&world, &own, &[]));
        for name in [STUDIO, "b"] {
            world
                .fakes
                .landing
                .unread(&world.head, unread(&world, name));
        }
        world.fakes.landing.unread(&world.head, stray("c"));
        let ask = world.ask(&world.head);
        let mut answered = publish(&seams, &world.history(), &ask).unwrap();
        let said = refusal(answered.components.remove(0).1).said.unwrap();
        for name in [STUDIO, "b"] {
            let record = format!("refs/sluice/runs/{name}:{head}/x/broken.json");
            assert!(said.contains(&record), "{beside}: {said}");
        }
        let named = "refs/sluice/runs/c; it said: it points at no commit";
        assert!(said.contains(named), "{beside}: {said}");
    }
}

/// A landing with no result, where a ref of any name points at no commit, is
/// built and published as one with nothing beside it, where the policy lists
/// no signer of results.
#[test]
fn a_ref_that_points_at_no_commit_stops_no_build_of_a_landing_with_no_result() {
    for name in [STUDIO, "b"] {
        let world = under(&no_results());
        let seams = landed(&world, &[]);
        world.fakes.landing.unread(&world.head, stray(name));
        let version = published(&world, &seams);
        let (_, _, provenance) = provenance(&world, &version);
        assert_eq!(provenance.carried, [], "{name}");
        let calls = world.build_calls();
        let ensures = calls.iter().filter(|call| call.op == BuildOp::Ensure);
        assert_eq!(ensures.count(), 1, "{name}: {calls:?}");
    }
}

/// Where the policy lists a signer of results, nothing is built in place of a
/// result, so the landing is refused unchecked and the refusal names the ref.
#[test]
fn a_ref_that_points_at_no_commit_is_named_where_results_are_signed() {
    for name in [STUDIO, "b"] {
        let world = listing(&Computer::new());
        let seams = landed(&world, &[]);
        world.fakes.landing.unread(&world.head, stray(name));
        let ask = world.ask(&world.head);
        let mut answered = publish(&seams, &world.history(), &ask).unwrap();
        let refused = refusal(answered.components.remove(0).1);
        assert!(matches!(refused.why, Why::Unchecked { .. }), "{refused:?}");
        let said = refused.said.unwrap();
        let named = format!("refs/sluice/runs/{name}; it said: it points at no commit");
        assert!(said.contains(&named), "{name}: {said}");
        assert!(world.build_calls().is_empty(), "{:?}", world.build_calls());
    }
}

/// A file under the tested commit that is no record could be the pass that is
/// sought, so it stops the build whatever ref is beside it.
#[test]
fn a_stray_ref_beside_a_file_that_is_no_record_is_refused_naming_both() {
    let world = listing(&Computer::new());
    let seams = landed(&world, &[]);
    let landing = &world.fakes.landing;
    landing.unread(&world.head, unread(&world, STUDIO));
    landing.unread(&world.head, stray("b"));
    let ask = world.ask(&world.head);
    let mut answered = publish(&seams, &world.history(), &ask).unwrap();
    let said = refusal(answered.components.remove(0).1).said.unwrap();
    let file = format!("refs/sluice/runs/{STUDIO}:{}/x/broken.json", world.head);
    let stray = "refs/sluice/runs/b; it said: it points at no commit";
    for named in [file.as_str(), stray] {
        assert!(said.contains(named), "{named}: {said}");
    }
    assert!(world.build_calls().is_empty(), "{:?}", world.build_calls());
}

/// A record at the version's revision that cannot be read leaves a required
/// check unreadable where it is under a name that the check gives, unless the
/// channel's move counted a pass of it.
#[test]
fn a_record_that_cannot_be_read_leaves_a_check_that_names_its_signer_unreadable() {
    let studio = Computer::new();
    let world = under(&testing(&studio));
    let result = json!({ "check": TEST, "key": key("its"), "outcome": "pass" });
    let own = studio.record(STUDIO, RESULT_NAMESPACE, world.head.as_str(), &[result]);
    let passes = read(&world, &[own], &[]);
    let counted = [passes[0].envelope.digest()];
    for (name, counted, stops) in [
        (STUDIO, &[][..], true),
        (STUDIO, &counted[..], false),
        ("a", &[][..], false),
    ] {
        let record = unread(&world, name);
        let answered = Verdicts {
            verdicts: passes.clone(),
            unread: vec![record.clone()],
            lacking: None,
            read: Read::Source,
        };
        let standing = standing(&world, &studio, answered, counted);
        if stops {
            assert_eq!(standing, Err(record.why));
        } else {
            assert!(
                matches!(standing, Ok(Standing::Passed { .. })),
                "{standing:?}"
            );
        }
    }
}

// Requirement: An earlier pass counts only through a listed signer's replay

/// The policy that lists `studio` and `mini` for the archive's task, and
/// requires its pass of `mini` alone.
fn asking_mini(studio: &Computer, mini: &Computer) -> String {
    let of = |by: &Computer| studios(&by.ssh(), "[\"verdict\"]", ARCHIVE.1);
    let minis = of(mini).replace("[signers.studio]", "[signers.mini]");
    let text = policy(&format!("{}\n{minis}", of(studio)));
    let required = "signers = [\"forge\", \"studio\"]";
    assert_eq!(text.matches(required).count(), 1);
    text.replace(required, "signers = [\"mini\"]")
}

/// `studio` made the archive for the landing, and `mini`, whose pass `beta`
/// requires, made it for another commit on the same key and system. The
/// version carries `mini`'s pass, and `beta` moves by it, only where a signer
/// that the policy lists for the check signed the replay that answers with it.
/// Every other verdict of the archive is carried, counted or not.
#[test]
fn an_earlier_pass_moves_a_channel_only_through_a_listed_signers_replay() {
    let its = key("the landing");
    for (replayed_by, moves) in [("nobody", false), ("unlisted", false), (STUDIO, true)] {
        let (studio, mini, unlisted) = (Computer::new(), Computer::new(), Computer::new());
        let world = under(&asking_mini(&studio, &mini));
        let head = world.head.as_str();
        let signed = |by: &Computer, name: &str, at: &str, result: Value| {
            by.record(name, RESULT_NAMESPACE, at, &[result])
        };
        let mut own = vec![
            signed(&studio, STUDIO, head, pass(&its)),
            signed(&unlisted, "a", head, pass(&its)),
        ];
        match replayed_by {
            "unlisted" => own.push(signed(&unlisted, STUDIO, head, replay(&its))),
            STUDIO => own.push(signed(&studio, STUDIO, head, replay(&its))),
            _ => {}
        }
        let earlier = signed(&mini, "mini", ELSEWHERE, pass(&its));
        let minis = earlier.record.envelope.digest();
        let seams = landed(&world, &read(&world, &own, &[earlier]));
        let version = published(&world, &seams);

        let (_, _, provenance) = provenance(&world, &version);
        let carried: Vec<Digest> = provenance
            .carried
            .iter()
            .map(|carried| carried.envelope.digest())
            .collect();
        let mut expected: Vec<Digest> = own[..2]
            .iter()
            .map(|held| held.record.envelope.digest())
            .collect();
        expected.extend(moves.then(|| minis.clone()));
        assert_eq!(carried, expected, "replayed by {replayed_by}");

        let answer = followed_by_beta(&world, &seams, &version);
        if moves {
            let Ok(After::Promoted(Promoted::Moved { policy, .. })) = answer else {
                panic!("beta did not move: {answer:?}")
            };
            assert!(policy.claims.contains(&minis), "{policy:?}");
        } else {
            let refusal = refusal(answer);
            let Why::Wanting { check, .. } = &refusal.why else {
                panic!("refused for another reason: {refusal:?}")
            };
            assert_eq!(check, &Some(Check::new(ARCHIVE.1)));
        }
    }
}

/// The policy that judges lists the maker of the archive alone, whose pass
/// names it, and the landing brings `studio` and `mini`, of whom `beta` requires `mini`'s pass of the archive's
/// task. A replay by a signer whom the landing itself lists is signed by none
/// that the judging policy lists, as one by a key that nobody lists is, so
/// `mini`'s pass of another commit is not carried and `beta` stays. Its pass
/// for the landing itself moves `beta`.
#[test]
fn a_landing_that_lists_more_signers_carries_no_earlier_pass_of_theirs() {
    let its = key("the landing");
    for (replayed_by, moves) in [("unlisted", false), (STUDIO, false), ("nobody", true)] {
        let (studio, mini, unlisted) = (Computer::new(), Computer::new(), Computer::new());
        let publishers = no_results();
        let of = |by: &Computer| studios(&by.ssh(), "[\"verdict\"]", ARCHIVE.1);
        let brought = format!(
            "{publishers}\n{}\n{}\n[channels.beta]\n\
             require = [{{ kind = \"verdict\", check = \"{}\", signers = [\"mini\"] }}]\n",
            of(&studio),
            of(&mini).replace("[signers.studio]", "[signers.mini]"),
            ARCHIVE.1,
        );
        let world = under(&publishers);
        holds(&world, &world.head, &brought);
        world.fakes.policy.makers(&[NamedSigner {
            id: SignerId::new(MAKER),
            verified_by: format!("{MAKER}'s key"),
            kinds: vec![ClaimKind::Verdict],
            checks: vec![Check::new(ARCHIVE.1)],
            root: None,
            installations: None,
            machines: None,
        }]);
        let head = world.head.as_str();
        let signed = |by: &Computer, name: &str, at: &str, result: Value| {
            by.record(name, RESULT_NAMESPACE, at, &[result])
        };
        let minis = |at: &str| signed(&mini, "mini", at, pass(&its));
        let mut own = vec![signed(&studio, STUDIO, head, pass(&its))];
        let mut earlier = vec![];
        match replayed_by {
            "unlisted" => own.push(signed(&unlisted, STUDIO, head, replay(&its))),
            STUDIO => own.push(signed(&studio, STUDIO, head, replay(&its))),
            _ => own.push(minis(head)),
        }
        if !moves {
            earlier.push(minis(ELSEWHERE));
        }
        let mut verdicts = read(&world, &own, &earlier);
        assert_eq!(verdicts.len(), 2, "replayed by {replayed_by}");
        let build = BuildId::new(its.as_str());
        verdicts.push(world.verdict(&world.head, ARCHIVE.1, &build, Outcome::Pass, MAKER));
        let seams = landed(&world, &verdicts);
        let version = published(&world, &seams);

        let (_, _, provenance) = provenance(&world, &version);
        let carried = provenance.carried.iter().map(|c| c.signer.as_str());
        let expected: &[&str] = if moves {
            &[STUDIO, "mini", MAKER]
        } else {
            &[STUDIO, MAKER]
        };
        assert_eq!(
            carried.collect::<Vec<_>>(),
            expected,
            "replayed by {replayed_by}"
        );

        let answer = followed_by_beta(&world, &seams, &version);
        if moves {
            let moved = matches!(answer, Ok(After::Promoted(Promoted::Moved { .. })));
            assert!(moved, "{answer:?}");
        } else {
            let refusal = refusal(answer);
            let Why::Wanting { check, .. } = &refusal.why else {
                panic!("refused for another reason: {refusal:?}")
            };
            assert_eq!(check, &Some(Check::new(ARCHIVE.1)));
        }
    }
}

// Requirement: A change cannot name the key that its own results count by

/// The one archive of `version`, and its envelopes.
fn archive_of(world: &FakeWorld, version: &Published) -> (Digest, Vec<Envelope>) {
    let Published::Version { artifacts, .. } = version else {
        panic!("the head is a new version")
    };
    let digest = artifacts[0].digest.clone();
    let claims = world.fakes.store.claims_of(&digest).unwrap();
    (digest, claims)
}

/// The first move of `beta`, to `version`, as main's CI job signs it, naming
/// each of `claims` as counted by the policy at `policy_at`.
fn moved(
    world: &FakeWorld,
    seams: &Seams,
    version: &Published,
    policy_at: &Revision,
    claims: Vec<Digest>,
) {
    let Published::Version { version, index, .. } = version else {
        panic!("the head is a new version")
    };
    let promotion = Promotion {
        channel: ChannelName::new("beta"),
        component: ComponentName::new(REPOSITORY_COMPONENT),
        to: Moved {
            version: version.clone(),
            index: index.clone(),
        },
        from: None,
        predecessor: None,
        asker: Asker::Ci,
        cause: Some(Cause::Publish {
            revision: world.head.clone(),
            index: index.clone(),
        }),
        executor: None,
        policy: Satisfied {
            revision: policy_at.clone(),
            claims,
        },
        at: WHEN,
    };
    let claim = promotion.claim(world.head.clone());
    let envelope = seams.signers[0].sign(&claim, &SignerId::new(HOST)).unwrap();
    let drive_store = &world.fakes.drive_store;
    drive_store.append(&beta(), &envelope, None).unwrap();
}

/// An apply of what `beta` is at to the installation that follows it.
fn applied(world: &FakeWorld, seams: &Seams) -> SeamResult<Applied> {
    world.fakes.policy.declares_at(&world.head, site());
    let ask = ApplyAsk {
        branch: world.main.clone(),
        component: None,
        installation: InstallationName::new("site"),
        signer: SignerId::new(HOST),
        at: WHEN,
    };
    apply(seams, &world.history(), &ask)
}

/// The refusal that `answer` is.
fn refusal<T: std::fmt::Debug>(answer: SeamResult<T>) -> Refusal {
    match answer {
        Err(SeamError::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    }
}

/// `beta`'s answer to the policy's move on the world's version.
fn followed_by_beta(world: &FakeWorld, seams: &Seams, version: &Published) -> SeamResult<After> {
    let Published::Version { version, .. } = version else {
        panic!("the head is a new version")
    };
    followed(world, seams, version.as_str(), None)
}

/// A landing gives `studio` another key, and a move names the result that
/// the new key signed as counted. An apply holds the result to the judging
/// revision's policy all the same, whatever the move names.
#[test]
fn an_apply_holds_a_result_that_its_move_names_to_the_judging_policy() {
    let (before, after) = (Computer::new(), Computer::new());
    let world = listing(&before);
    let swapped = policy(&studios(&after.ssh(), "[\"verdict\"]", ARCHIVE.1));
    holds(&world, &world.head, &swapped);
    // The key that the publish takes counts by the policy it is judged by.
    let its = key("the landing");
    let head = world.head.as_str();
    let by = |key: &Computer| key.record(STUDIO, RESULT_NAMESPACE, head, &[pass(&its)]);
    let verdicts = read(&world, &[by(&before), by(&after)], &[]);
    let seams = landed(&world, &verdicts);
    let version = published(&world, &seams);
    let (_, attached) = archive_of(&world, &version);
    let mut claims: Vec<Digest> = attached.iter().map(Envelope::digest).collect();
    claims.push(verdicts[1].envelope.digest());
    moved(&world, &seams, &version, &world.head, claims);
    let refusal = refusal(applied(&world, &seams));
    assert!(matches!(refusal.why, Why::Wanting { .. }), "{refusal:?}");
    let said = refusal.said.unwrap();
    assert!(said.contains(" of 0.2.0 lacks "), "{said}");
    let judging = world.start.as_str();
    let named = format!("NOT the key listed for {STUDIO} in the policy at {judging}");
    assert!(said.contains(&named), "{said}");
}

// Requirement: A carried result counts only in a provenance that counts

/// A check that makes no output, which each version requires of `studio`.
const TEST: &str = "cli:test";

/// The policy that requires a pass of [`TEST`] too.
fn testing(studio: &Computer) -> String {
    let checks = format!("{}\", \"{TEST}", ARCHIVE.1);
    let text = policy(&studios(&studio.ssh(), "[\"verdict\"]", &checks));
    let (rest, end) = text.rsplit_once("]\n").unwrap();
    assert_eq!(end, "");
    format!("{rest}  {{ kind = \"verdict\", check = \"{TEST}\", signers = [\"studio\"] }},\n]\n")
}

/// The provenance on `version`'s archive, and its claim.
fn provenance(world: &FakeWorld, version: &Published) -> (Digest, Claim, Provenance) {
    let (digest, attached) = archive_of(world, version);
    let mut claims = attached.iter().filter_map(Claim::from_envelope);
    let read = |claim: Claim| Provenance::of(&claim).map(|p| (claim, p));
    let (claim, provenance) = claims.find_map(read).expect("the archive's provenance");
    (digest, claim, provenance)
}

/// `provenance` with `result` carried beside what it carries, in an envelope
/// that `by` signed for the host.
fn carrying(claim: &Claim, provenance: &Provenance, result: Carried, by: &Computer) -> Envelope {
    let mut provenance = provenance.clone();
    provenance.carried.push(result);
    let build = claim.build.clone().unwrap();
    let claim = provenance.claim(claim.subject.clone(), claim.revision.clone(), build);
    signed_by(&claim, HOST, by)
}

/// `claim` of the world's repository and its one component, as `by` signs it
/// for timber, under the name `signer`.
fn signed_by(claim: &Claim, signer: &str, by: &Computer) -> Envelope {
    let component = ComponentName::new(REPOSITORY_COMPONENT);
    let claim = claim.clone().naming(&origin(), Some(&component));
    let payload = claim.payload();
    let sig = by.sig(NAMESPACE, &payload).into_bytes();
    let signature = Signature {
        signer: SignerId::new(signer),
        keyid: String::new(),
        sig,
        material: None,
    };
    Envelope::signed(IN_TOTO, payload, signature)
}

/// A pass of [`TEST`] that `studio` signed is on the archive in a provenance
/// that no listed signer made: whichever result it holds, it is none of the
/// version's.
#[test]
fn a_result_counts_only_in_a_provenance_that_a_listed_signer_made() {
    let failed = |check: &str| json!({ "check": check, "key": key("x"), "outcome": "fail" });
    let its = key("the landing");
    for result in [
        json!({ "check": TEST, "key": its, "outcome": "pass" }),
        failed(TEST),
        failed(ARCHIVE.1),
    ] {
        let (studio, unlisted) = (Computer::new(), Computer::new());
        let world = under(&testing(&studio));
        let head = world.head.as_str();
        let own = [studio.record(STUDIO, RESULT_NAMESPACE, head, &[pass(&its)])];
        let seams = landed(&world, &read(&world, &own, &[]));
        let version = published(&world, &seams);
        let (archive, claim, provenance) = provenance(&world, &version);
        let record = studio.record(STUDIO, RESULT_NAMESPACE, ELSEWHERE, &[result]);
        let labelled = Carried {
            check: Check::new(TEST),
            envelope: record.record.envelope,
            ..provenance.carried[0].clone()
        };
        let envelope = carrying(&claim, &provenance, labelled, &unlisted);
        world.fakes.store.attach(&archive, &envelope).unwrap();
        let refusal = refusal(followed_by_beta(&world, &seams, &version));
        let Why::Wanting { check, .. } = &refusal.why else {
            panic!("refused for another reason: {refusal:?}")
        };
        assert_eq!(check, &Some(Check::new(TEST)));
    }
}

/// `text` with `press` listed for a provenance by the key of `by`, and, where
/// it is `named`, in the provenance that each version requires.
fn with_press(text: &str, by: &Computer, named: bool) -> String {
    let press = format!(
        "[signers.press]\nssh = \"{}\"\nkinds = [\"provenance\"]\n\n[acceptance]",
        by.ssh()
    );
    let text = text.replace("[acceptance]", &press);
    let required = format!("signers = [\"{HOST}\"]");
    assert_eq!(text.matches(&required).count(), 1);
    let by_both = format!("signers = [\"{HOST}\", \"press\"]");
    text.replace(&required, if named { &by_both } else { &required })
}

/// `beta`'s answer to a version whose pass of [`TEST`] is in a provenance that
/// `by` signed, where the policy `judging` judged its landing, which brought
/// the policy `landed`; and the world.
fn vouched_by(
    studio: &Computer,
    by: &Computer,
    judging: &str,
    brought: &str,
) -> (FakeWorld, SeamResult<After>) {
    let world = under(judging);
    holds(&world, &world.head, brought);
    let head = world.head.as_str();
    let its = key("the landing");
    let own = [studio.record(STUDIO, RESULT_NAMESPACE, head, &[pass(&its)])];
    let seams = landed(&world, &read(&world, &own, &[]));
    let version = published(&world, &seams);
    let (archive, claim, provenance) = provenance(&world, &version);
    let tested = json!({ "check": TEST, "key": its, "outcome": "pass" });
    let record = studio.record(STUDIO, RESULT_NAMESPACE, head, &[tested]);
    let labelled = Carried {
        check: Check::new(TEST),
        envelope: record.record.envelope,
        ..provenance.carried[0].clone()
    };
    let envelope = carrying(&claim, &provenance, labelled, by);
    world.fakes.store.attach(&archive, &envelope).unwrap();
    let answer = followed_by_beta(&world, &seams, &version);
    (world, answer)
}

/// A signer whom the policy lists for a provenance vouches for a result only
/// where `[acceptance]` names it for one, at the revision whose policy judged
/// the landing: a landing that lists one, or names one, adds nobody.
#[test]
fn a_provenance_vouches_only_by_a_signer_that_the_judging_acceptance_names() {
    let (studio, press) = (Computer::new(), Computer::new());
    let text = testing(&studio);
    let listed = with_press(&text, &press, false);
    let named = with_press(&text, &press, true);
    for (judging, brought, counts) in [
        (&text, &listed, false),
        (&text, &named, false),
        (&listed, &listed, false),
        (&listed, &named, false),
        (&named, &named, true),
        (&named, &text, false),
    ] {
        let (world, answer) = vouched_by(&studio, &press, judging, brought);
        if counts {
            assert!(matches!(answer, Ok(After::Promoted(_))), "{answer:?}");
            continue;
        }
        let refusal = refusal(answer);
        let Why::Wanting { check, .. } = &refusal.why else {
            panic!("refused for another reason: {refusal:?}")
        };
        assert_eq!(check, &Some(Check::new(TEST)));
        let said = refusal.said.unwrap_or_default();
        assert!(said.contains(world.start.as_str()), "{said}");
    }
}

/// A landing that gives a named publisher another key, as one that renames
/// its publishing workflow does, has a version that counts: the publisher is
/// told by its entry at the head, and no longer by the one it had.
#[test]
fn a_landing_that_renames_its_publisher_has_a_version_that_counts() {
    let [studio, before, after] = [(); 3].map(|()| Computer::new());
    let text = testing(&studio);
    let old = with_press(&text, &before, true);
    let new = with_press(&text, &after, true);
    let (_, answer) = vouched_by(&studio, &after, &old, &new);
    assert!(matches!(answer, Ok(After::Promoted(_))), "{answer:?}");
    let (_, answer) = vouched_by(&studio, &before, &old, &new);
    assert!(matches!(refusal(answer).why, Why::Wanting { .. }));
}

// Requirement: A move names no policy older than its version's landing

/// A move that names the policy at its version's own landing, or at a later
/// one, is applied; one that names an older landing's is refused naming both.
#[test]
fn a_move_names_no_policy_older_than_its_versions_landing() {
    for named in ["the older", "its own", "the later"] {
        let studio = Computer::new();
        let world = listing(&studio);
        world.fakes.landing.land(&world.main, &world.start);
        let head = world.head.as_str();
        let own = [studio.record(STUDIO, RESULT_NAMESPACE, head, &[pass(&key("its"))])];
        let verdicts = read(&world, &own, &[]);
        let seams = landed(&world, &verdicts);
        let version = published(&world, &seams);
        let text = policy(&studios(&studio.ssh(), "[\"verdict\"]", ARCHIVE.1));
        let later = lands(&world, &world.head, &text, "site/later.html");
        world.fakes.policy.declares_at(&later, site());
        let (_, attached) = archive_of(&world, &version);
        let mut claims: Vec<Digest> = attached.iter().map(Envelope::digest).collect();
        claims.push(verdicts[0].envelope.digest());
        let at = match named {
            "the older" => &world.start,
            "its own" => &world.head,
            _ => &later,
        };
        moved(&world, &seams, &version, at, claims);
        let answer = applied(&world, &seams);
        if named != "the older" {
            assert!(answer.is_ok(), "{named}: {answer:?}");
            continue;
        }
        let said = refusal(answer).why.to_string();
        for revision in [&world.start, &world.head] {
            assert!(said.contains(revision.as_str()), "{said}");
        }
    }
}

/// The head's version, under a policy that lists `studio`, with each claim of
/// it that a move names as counted.
fn counted_by(studio: &Computer) -> (FakeWorld, Seams, Published, Vec<Digest>) {
    let world = listing(studio);
    let head = world.head.as_str();
    let own = [studio.record(STUDIO, RESULT_NAMESPACE, head, &[pass(&key("its"))])];
    let verdicts = read(&world, &own, &[]);
    let seams = landed(&world, &verdicts);
    let version = published(&world, &seams);
    let (_, attached) = archive_of(&world, &version);
    let mut claims: Vec<Digest> = attached.iter().map(Envelope::digest).collect();
    claims.push(verdicts[0].envelope.digest());
    (world, seams, version, claims)
}

/// Another clone landed a commit and moved `beta` by its policy: an apply reads
/// the newest landing, so a clone whose own `main` is behind it runs the move.
#[test]
fn a_move_by_a_newer_landing_is_applied_where_the_clones_main_is_behind_it() {
    let studio = Computer::new();
    let (world, seams, version, claims) = counted_by(&studio);
    let text = policy(&studios(&studio.ssh(), "[\"verdict\"]", ARCHIVE.1));
    let newer = lands(&world, &world.head, &text, "site/later.html");
    world.fakes.policy.declares_at(&newer, site());
    let git = git2::Repository::open(&world.repo().path).unwrap();
    let back = git2::Oid::from_str(world.head.as_str()).unwrap();
    let main = format!("refs/heads/{}", world.main);
    git.reference(&main, back, true, "the clone is behind")
        .unwrap();
    moved(&world, &seams, &version, &newer, claims);
    let answer = applied(&world, &seams);
    assert!(answer.is_ok(), "{answer:?}");
}

/// A move names the policy at a commit that the clone does not hold: the
/// refusal names it, says that the clone is behind and gives the command that
/// brings it up to date.
#[test]
fn a_move_whose_policy_the_clone_does_not_hold_is_refused_as_the_clones_being_behind() {
    let (world, seams, version, claims) = counted_by(&Computer::new());
    let ahead = Revision::new("d".repeat(40));
    moved(&world, &seams, &version, &ahead, claims);
    let said = refusal(applied(&world, &seams)).why.to_string();
    let command = "`git switch main && git pull --ff-only origin main`";
    for words in [ahead.as_str(), "this clone is behind", command] {
        assert!(said.contains(words), "{said}");
    }
}

// Requirement: A claim counts only for the artifact that its statement names

/// `beta` requires a test by `studio`, which counts only where its signed
/// statement names the archive that it is on.
#[test]
fn a_test_counts_only_for_the_artifact_that_its_statement_names() {
    for its_own in [false, true] {
        let studio = Computer::new();
        let text = policy(&studios(
            &studio.ssh(),
            "[\"verdict\", \"test\"]",
            ARCHIVE.1,
        ));
        let (rest, _) = text.rsplit_once("]\n").unwrap();
        let test = "{ kind = \"test\", signers = [\"studio\"] }";
        let world = under(&format!("{rest}  {test},\n]\n"));
        let head = world.head.as_str();
        let result = pass(&key("the landing"));
        let own = [studio.record(STUDIO, RESULT_NAMESPACE, head, &[result])];
        let seams = landed(&world, &read(&world, &own, &[]));
        let version = published(&world, &seams);
        let (archive, _) = archive_of(&world, &version);
        let about = if its_own {
            archive.clone()
        } else {
            Digest::of(b"another artifact")
        };
        let test = TestResult {
            result: TestOutcome::Passed,
            suite: None,
            installation: None,
        };
        let claim = test.claim(about, Revision::new(head), None);
        let envelope = signed_by(&claim, STUDIO, &studio);
        world.fakes.store.attach(&archive, &envelope).unwrap();
        let answer = followed_by_beta(&world, &seams, &version);
        assert_eq!(answer.is_ok(), its_own, "{answer:?}");
        if !its_own {
            let refusal = refusal(answer);
            let wanting = matches!(
                refusal.why,
                Why::Wanting {
                    kind: ClaimKind::Test,
                    ..
                }
            );
            assert!(wanting, "{refusal:?}");
        }
    }
}

/// A consumer's layout requires a pass of [`TEST`] by `studio`, and holds the
/// version only where a result that says so is in a provenance that counts.
#[test]
fn a_layout_holds_a_version_only_on_a_result_that_says_its_check_passed() {
    let its = key("the landing");
    let of = |check: &str, outcome: &str| json!({ "check": check, "key": its, "outcome": outcome });
    for (result, outcome, by_host, holds) in [
        (of(TEST, "fail"), Outcome::Fail, true, false),
        (of(TEST, "fail"), Outcome::Pass, true, false),
        (of(ARCHIVE.1, "pass"), Outcome::Pass, true, false),
        (of(TEST, "pass"), Outcome::Pass, false, false),
        (of(TEST, "pass"), Outcome::Pass, true, true),
    ] {
        let said = format!("{result} carried as {outcome:?}, by the host {by_host}");
        let (studio, host, unlisted) = (Computer::new(), Computer::new(), Computer::new());
        let world = under(&testing(&studio));
        let head = world.head.as_str();
        let own = [studio.record(STUDIO, RESULT_NAMESPACE, head, &[pass(&its)])];
        let seams = landed(&world, &read(&world, &own, &[]));
        let version = published(&world, &seams);
        let (archive, claim, provenance) = provenance(&world, &version);
        let record = studio.record(STUDIO, RESULT_NAMESPACE, head, &[result]);
        let labelled = Carried {
            check: Check::new(TEST),
            outcome,
            envelope: record.record.envelope,
            ..provenance.carried[0].clone()
        };
        let by = if by_host { &host } else { &unlisted };
        let on_artifact = [carrying(&claim, &provenance, labelled, by)];
        let Published::Version { index, .. } = &version else {
            panic!("the head is a new version")
        };
        let Held::Manifest(Manifest::Index(meta)) = world.fakes.store.read(index).unwrap() else {
            panic!("{index} is an index")
        };
        let artifacts = meta.artifacts().to_vec();
        let located = Located {
            index: index.clone(),
            artifact: artifacts
                .iter()
                .find(|a| a.digest == archive)
                .unwrap()
                .clone(),
            artifacts,
            revision: meta.revision().cloned(),
        };
        let listed = |by: &Computer, kinds: &[ClaimKind], checks: &[&str]| NamedSigner {
            id: SignerId::new(STUDIO),
            verified_by: by.ssh(),
            kinds: kinds.to_vec(),
            checks: checks.iter().map(|c| Check::new(*c)).collect(),
            root: None,
            installations: None,
            machines: None,
        };
        let required = RequiredClaim {
            kind: ClaimKind::Verdict,
            check: Some(Check::new(TEST)),
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![listed(&studio, &[ClaimKind::Verdict], &[TEST])],
            asked_of: AskedOf::Every,
        };
        let publishers = [listed(&host, &[ClaimKind::Provenance], &[])];
        let answer = judge(
            &seams,
            (&world.main, None),
            (&[required], &publishers),
            &located,
            &[],
            &on_artifact,
            &timber_core::Publisher::of(&seams, &located.index),
        )
        .unwrap();
        assert_eq!(answer.is_ok(), holds, "{said}: {answer:?}");
    }
}

// Requirement: A replay counts only by a signer that the policy lists

/// How [`TEST`], which a channel requires of `studio` alone, stands at the
/// world's head by `results`.
fn stands(world: &FakeWorld, studio: &Computer, results: Vec<Verdict>) -> Standing {
    let answered = Verdicts {
        verdicts: results,
        unread: vec![],
        lacking: None,
        read: Read::Source,
    };
    standing(world, studio, answered, &[]).unwrap()
}

/// How it stands over what the landing `answered`, where the channel's move
/// `counted` those claims already.
fn standing(
    world: &FakeWorld,
    studio: &Computer,
    answered: Verdicts,
    counted: &[Digest],
) -> SeamResult<Standing> {
    let policy = &world.fakes.policy;
    let (head, seams) = (&world.head, seams(world));
    let required = RequiredClaim {
        kind: ClaimKind::Check,
        check: Some(Check::new(TEST)),
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![NamedSigner {
            id: SignerId::new(STUDIO),
            verified_by: studio.ssh(),
            kinds: vec![ClaimKind::Verdict],
            checks: vec![Check::new(TEST)],
            root: None,
            installations: None,
            machines: None,
        }],
        asked_of: AskedOf::Every,
    };
    let requiring = Requiring {
        signers: &seams.signers,
        entries: &SignerEntries::at_head(policy, head, head).unwrap(),
        policy,
        repository: &timber_core::names::own(&seams),
        required: &[required],
        read_at: head,
        revision: head,
        counted,
    };
    let checks = judged(&requiring, |_| Ok(answered))?.unwrap();
    Ok(checks.standings[0].standing.clone())
}

/// A pass of an earlier commit meets a channel's check only where a listed
/// signer signed the replay that says it stands for this one, on the pass's
/// own check, key and system.
#[test]
fn an_earlier_pass_meets_a_check_only_through_a_listed_signers_replay() {
    let (studio, mini, unlisted) = (Computer::new(), Computer::new(), Computer::new());
    let world = under(&testing(&studio));
    let minis = studios(&mini.ssh(), "[\"verdict\"]", TEST).replace("studio", "mini");
    holds(
        &world,
        &world.head,
        &format!("{}\n{minis}", testing(&studio)),
    );
    let old = key("an older tree");
    let of = |check: &str, outcome: &str, replayed: bool| {
        let mut result = json!({ "check": check, "key": old, "outcome": outcome });
        if replayed {
            result["replayed"] = json!(true);
        }
        result
    };
    let head = world.head.as_str();
    let earlier = [studio.record(
        STUDIO,
        RESULT_NAMESPACE,
        ELSEWHERE,
        &[of(TEST, "pass", false)],
    )];
    for (by, name, replayed, meets) in [
        (&unlisted, "a", of(TEST, "pass", true), false),
        (&unlisted, STUDIO, of(TEST, "pass", true), false),
        (&studio, STUDIO, of(ARCHIVE.1, "pass", true), false),
        (&studio, STUDIO, of(TEST, "pass", true), true),
        // The two may be by two signers, and the check names one of them.
        (&mini, "mini", of(TEST, "pass", true), true),
    ] {
        let said = replayed.to_string();
        let own = [by.record(name, RESULT_NAMESPACE, head, &[replayed])];
        let standing = stands(&world, &studio, read(&world, &own, &earlier));
        let passed = matches!(standing, Standing::Passed { .. });
        assert_eq!(passed, meets, "{name}: {said}: {standing:?}");
    }
}
