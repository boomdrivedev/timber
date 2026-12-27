//! Whose result counts for a release, over records in sluice's form that
//! fresh keys sign: what a signed statement says, the landing it is for and
//! the signer that the policy lists decide it, and never the ref that holds
//! a record nor the words written around it
//! (a-claim-counts-only-through-a-signer-the-policy-names). The computer,
//! the policy and the world are [`super::computer`]'s.

use serde_json::{json, Value};
use timber_conformance::world::{FakeWorld, HOST, WHEN};
use timber_core::{
    apply, judge, After, Applied, ApplyAsk, Carried, Located, Promoted, Provenance, Published,
};
use timber_seams::{
    AskedOf, Asker, Cause, ChannelName, Check, Claim, ClaimKind, ComponentName, Digest, DriveStore,
    Envelope, Held, InstallationName, Manifest, Moved, NamedSigner, Outcome, Promotion, Read,
    Refusal, RequiredClaim, Satisfied, SeamError, SeamResult, Seams, Signature, SignerId, Standing,
    Store, Verdict, Verdicts, Why, IN_TOTO, REPOSITORY_COMPONENT,
};
use timber_verify::checks::{judged, Requiring};
use timber_verify::entries::SignerEntries;
use timber_verify::profiles::signer::host_key::{NAMESPACE, RESULT_NAMESPACE};

use super::computer::{holds, policy, seams, site, studios, under, Computer, ARCHIVE, STUDIO};
use super::followed::{beta, followed, published};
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
/// each of `claims` as counted by the policy at the world's head.
fn moved(world: &FakeWorld, seams: &Seams, version: &Published, claims: Vec<Digest>) {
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
        asked_by: Some(SignerId::new(HOST)),
        asker: Some(Asker::Ci),
        cause: Some(Cause::Publish {
            revision: world.head.clone(),
            index: index.clone(),
        }),
        policy: Satisfied {
            revision: world.head.clone(),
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
    moved(&world, &seams, &version, claims);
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
    let payload = claim.payload();
    let sig = by.sig(NAMESPACE, &payload).into_bytes();
    let signature = Signature {
        signer: SignerId::new(HOST),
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
            &world.main,
            (&[required], &publishers),
            &located,
            &[],
            &on_artifact,
        )
        .unwrap();
        assert_eq!(answer.is_ok(), holds, "{said}: {answer:?}");
    }
}

// Requirement: A replay counts only by a signer that the policy lists

/// How [`TEST`], which a channel requires of `studio` alone, stands at the
/// world's head by `results`.
fn stands(world: &FakeWorld, studio: &Computer, results: Vec<Verdict>) -> Standing {
    let policy = &world.fakes.policy;
    let (head, bound) = (&world.head, seams(world).signers);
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
        }],
        asked_of: AskedOf::Every,
    };
    let requiring = Requiring {
        signers: &bound,
        entries: &SignerEntries::at_head(policy, head, head).unwrap(),
        policy,
        required: &[required],
        read_at: head,
        revision: head,
        counted: &[],
    };
    let answered = Verdicts {
        verdicts: results,
        read: Read::Source,
    };
    let checks = judged(&requiring, |_| Ok(answered)).unwrap().unwrap();
    checks.standings[0].standing.clone()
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
        (&studio, STUDIO, of(TEST, "fail", true), false),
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
