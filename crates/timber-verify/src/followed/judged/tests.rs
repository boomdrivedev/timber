//! The followed-moves requirements on what a move that is ordered counts
//! on. The review's and the key service's scenarios take the real
//! signers: the example channels under `tests/channels/`, whose records
//! the binary crate's stand-in instance and a member's device signed, and
//! a key service's signature made here with a P-256 key.

use p256::ecdsa::signature::Signer as _;
use serde_json::json;
use timber_seams::{
    Branch, BuildId, Cause, ChannelName, Check, ClaimKind, Outcome, PromotionPolicy, Ran,
    Signature, SignerId, IN_TOTO,
};

use super::super::world::{absent, revision, why, World, POLICY};
use super::super::{moves_told_by, Bytes, Followed};
use super::*;
use crate::profiles::signer::host_key::pae;
use crate::profiles::signer::kms::Kms;
use crate::provenance::{Carried, Provenance};

const GATE: &str = "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";

fn channel(name: &str) -> ChannelId {
    ChannelId::new(Some(ComponentName::new("shop")), ChannelName::new(name))
}

/// [`POLICY`] with `more` tables.
fn with(more: &str) -> String {
    format!("{POLICY}\n{more}")
}

/// [`POLICY`] whose `stable` moves by itself to what `beta` held.
fn stable_auto() -> String {
    with("[channels.shop.stable]\npolicy = \"auto\"\npromotes_from = \"beta\"\n")
}

/// `stable` followed under [`stable_auto`], moved to 0.2.0 once its
/// requirements held, with no move of `beta` given; and the version.
fn stable_moved() -> (World, Digest, super::super::world::Published) {
    let mut world = World::under(&stable_auto());
    world.records.channel = ChannelName::new("stable");
    let two = world.accepted("0.2.0", 2);
    let mut promotion = world.promotion("stable", &two, None);
    promotion.cause = Some(Cause::Requirements(vec![]));
    let claim = world.moves(&promotion, &two.revision, "main");
    (world, claim, two)
}

fn said<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
    match answer {
        Err(SeamError::Refused(refused)) => refused.said.unwrap_or_default(),
        other => panic!("answered {other:?}, not refused"),
    }
}

#[test]
fn a_channel_whose_every_move_counts_is_answered_with_what_met_the_policy() {
    let mut world = World::empty();
    let record = world.lands(POLICY, None);
    let one = world.accepted("0.1.0", 1);
    let two = world.accepted("0.2.0", 2);
    let first = world.moved("beta", &one, None);
    let second = world.moved("beta", &two, Some((&first, &one)));
    let followed = world.followed().unwrap();
    assert_eq!(followed.record, record);
    let told: Vec<_> = followed
        .moves
        .iter()
        .map(|told| (&told.claim, told.version.as_ref(), told.index.as_ref()))
        .collect();
    assert_eq!(
        told,
        [&one, &two]
            .iter()
            .zip([&first, &second])
            .map(|(to, claim)| (claim, Some(&to.to.version), Some(&to.to.index)))
            .collect::<Vec<_>>()
    );
    for (told, provenance) in followed.moves.iter().zip(&world.records.claims) {
        let claim = Claim::from_envelope(provenance).unwrap();
        let verdict = &Provenance::of(&claim).unwrap().carried[0].envelope;
        let mut met = told.answer.clone().unwrap().claims;
        met.sort();
        let mut expected = vec![provenance.digest(), verdict.digest()];
        expected.sort();
        assert_eq!(met, expected);
    }
}

#[test]
fn a_ci_move_of_a_manual_channel_is_refused_naming_its_cause() {
    let mut world = World::under(POLICY);
    world.records.channel = ChannelName::new("stable");
    let one = world.accepted("0.1.0", 1);
    world.moved("beta", &one, None);
    let claim = world.moved("stable", &one, None);
    match why(world.answer(&claim)) {
        Why::CauseUnfit {
            channel: named,
            cause,
            policy,
            ..
        } => {
            assert_eq!(named, channel("stable"));
            assert!(matches!(cause, Some(Cause::Publish { .. })), "{cause:?}");
            assert_eq!(policy, PromotionPolicy::Manual);
        }
        other => panic!("refused {other:?}"),
    }
}

#[test]
fn a_ci_move_made_in_a_run_on_another_branch_is_refused_naming_the_run() {
    let mut world = World::under(POLICY);
    let one = world.accepted("0.1.0", 1);
    let dev = Branch::new("dev");
    world.signer.in_run(&SignerId::new("main"), Some(&dev));
    let claim = world.moved("beta", &one, None);
    assert_eq!(
        why(world.answer(&claim)),
        Why::MoveRun {
            signer: SignerId::new("main"),
            branch: Branch::new("main"),
            ran: Some(Ran {
                branch: Some(dev),
                revision: one.revision,
            }),
        }
    );
}

#[test]
fn a_claim_missing_refuses_the_move_naming_the_artifact_and_the_claim() {
    let mut world = World::under(POLICY);
    let one = world.publishes("0.1.0", 1);
    let provenance = world.provenance(&one, "main", None);
    world.records.claims.push(provenance);
    let claim = world.moved("beta", &one, None);
    let answer = world.answer(&claim);
    assert!(matches!(
        why(answer.clone()),
        Why::Wanting { kind: ClaimKind::Verdict, check: Some(check), .. }
            if check == Check::new("cli:test")
    ));
    assert!(said(answer).contains(one.artifact.as_str()));
}

/// The records of the example channel `case`, checked by the signers a
/// follower binds under the example's own trusted root.
fn example(case: &str, change: impl FnOnce(&mut Records)) -> Followed {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/channels")
        .join(case);
    let text = |file: &str| std::fs::read_to_string(folder.join(file)).unwrap();
    let mut records: Records = serde_json::from_str(&text("records.json")).unwrap();
    change(&mut records);
    let trusted = sigstore_trust_root::TrustedRoot::from_json(&text("sigstore.json")).unwrap();
    let root = crate::profiles::signer::workflow::Root::new(trusted, "the example's instance");
    super::super::moves(&records, &root, 0).unwrap()
}

fn is_review(envelope: &Envelope) -> bool {
    Claim::from_envelope(envelope).is_some_and(|claim| claim.kind == ClaimKind::Review)
}

#[test]
fn a_members_review_counts_under_the_root_file_that_the_record_names() {
    let mut review = None;
    let followed = example("a-members-review", |records| {
        review = records.claims.iter().find(|e| is_review(e)).cloned();
        let policy = &records.policies[0];
        let landing = timber_seams::PolicyLanding::of(&Claim::from_envelope(policy).unwrap());
        assert_eq!(landing.unwrap().roots[0].name, "acme");
    });
    let met = followed.moves[0].answer.clone().unwrap().claims;
    assert!(met.contains(&review.unwrap().digest()), "{met:?}");

    let without = example("a-members-review", |records| {
        records.claims.retain(|envelope| !is_review(envelope));
    });
    assert!(matches!(
        why(without.moves[0].answer.clone()),
        Why::Wanting { kind: ClaimKind::Review, signers, .. } if signers == [SignerId::new("chuck")]
    ));
}

#[test]
fn a_persons_move_is_refused_and_the_policys_move_after_it_counts() {
    let mut world = World::under(POLICY);
    let one = world.accepted("0.1.0", 1);
    let two = world.accepted("0.2.0", 2);
    let mut promotion = world.promotion("beta", &one, None);
    promotion.asker = Some(Asker::Person);
    promotion.cause = None;
    let first = world.moves(&promotion, &one.revision, "chuck");
    let second = world.moved("beta", &two, Some((&first, &one)));
    match why(world.answer(&first)) {
        Why::NoSignedHead { what } => assert!(what.contains(first.as_str()), "{what}"),
        other => panic!("refused {other:?}"),
    }
    assert!(world.answer(&second).is_ok());
}

#[test]
fn a_move_that_names_no_askers_kind_is_refused_as_every_check_refuses_it() {
    let mut world = World::under(POLICY);
    let one = world.accepted("0.1.0", 1);
    let mut promotion = world.promotion("beta", &one, None);
    promotion.asker = None;
    promotion.cause = None;
    let claim = world.moves(&promotion, &one.revision, "main");
    assert!(matches!(
        why(world.answer(&claim)),
        Why::NoAskersKind { .. }
    ));
}

/// `stable` moves by itself once `production`, which follows `beta`, ran
/// the version for a day.
#[test]
fn a_soak_is_refused_naming_the_installation_and_the_signed_head() {
    let soaking = with(
        "[signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"report\"]\n\n\
         [installations.shop.production]\nchannel = \"beta\"\n\n\
         [channels.shop.stable]\npolicy = \"auto\"\npromotes_from = \"beta\"\nrequire = [\n  \
         { kind = \"report\", installation = \"production\", soak_time = \"24h\", signers = [\"deployer\"] },\n]\n",
    );
    let (mut world, claim, two) = stable_moved();
    world.moved("beta", &two, None);
    world.records.policies.clear();
    world.lands(&soaking, None);
    match why(world.answer(&claim)) {
        Why::NoSignedHead { what } => assert!(what.contains("production"), "{what}"),
        other => panic!("refused {other:?}"),
    }
}

#[test]
fn a_bound_channels_version_counts_where_the_bound_channels_move_counts() {
    let (mut world, claim, two) = stable_moved();
    world.moved("beta", &two, None);
    assert!(world.answer(&claim).is_ok());
    let followed = world.followed().unwrap();
    assert_eq!(followed.moves.len(), 1, "beta's move is none of stable's");
}

/// `stable`'s move to what `beta` held, given, followed under `policy`.
fn stable_under(policy: &str) -> (World, Digest) {
    let (mut world, claim, two) = stable_moved();
    world.moved("beta", &two, None);
    world.records.policies.clear();
    world.lands(policy, None);
    (world, claim)
}

/// [`stable_under`] the policy that `stable_auto` is, its one channel's
/// table holding the lines `keys`.
fn stable_naming(keys: &str) -> (World, Digest) {
    stable_under(&stable_auto().replace("promotes_from = \"beta\"\n", keys))
}

/// A publisher's policy by the name that a key had is read as made: its
/// channel is bound as the publisher's timber binds it, so a move counts
/// where the bound channel held the version, and only there
/// (timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it).
#[test]
fn renamed_key_of_a_followed_policy_binds_as_the_publishers_timber_does() {
    let (world, claim) = stable_naming("bound_to = \"beta\"\n");
    assert!(world.followed().is_ok(), "{:?}", world.followed().err());
    assert!(world.answer(&claim).is_ok());

    let (mut world, claim) = stable_naming("bound_to = \"beta\"\n[cache]\nkeep_days = 14\n");
    world.records.moves.pop();
    assert_eq!(
        why(world.answer(&claim)),
        Why::NeverHeld {
            channel: channel("stable"),
            bound_to: channel("beta"),
        }
    );
}

/// A key that no timber of the publisher's in force would read refuses the
/// followed policy whole: an unknown one, and the new name beside the old.
#[test]
fn renamed_key_of_a_followed_policy_lets_no_unknown_key_through() {
    for (keys, named) in [
        ("bound_to = \"beta\"\naprovers = []\n", "aprovers"),
        (
            "bound_to = \"beta\"\npromotes_from = \"beta\"\n",
            "promotes_from",
        ),
    ] {
        let (world, _) = stable_naming(keys);
        match world.followed() {
            Err(SeamError::Unreadable(u)) => {
                let said = u.said.unwrap_or_default();
                assert!(said.contains(named), "{said}");
                assert_eq!(said.lines().count(), 1, "{said}");
            }
            other => panic!("answered {other:?}, not unreadable"),
        }
    }
}

/// `bound_to`, which only a channel's table names, is refused of a followed
/// policy where its own table is read: every move is judged by what
/// `[acceptance]` requires, so none counts.
#[test]
fn renamed_key_of_a_followed_policy_under_acceptance_makes_the_acceptance_unreadable() {
    let mut world =
        World::under(&POLICY.replace("[acceptance]\n", "[acceptance]\nbound_to = \"beta\"\n"));
    let one = world.accepted("0.1.0", 1);
    let claim = world.moved("beta", &one, None);
    match world.answer(&claim) {
        Err(SeamError::Unreadable(u)) => {
            let said = u.said.unwrap_or_default();
            assert!(said.contains("[acceptance] names bound_to"), "{said}");
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// The check of a followed channel does not read `[layout]`, so `bound_to`
/// there changes nothing of its answer.
#[test]
fn renamed_key_of_a_followed_policy_under_layout_changes_no_answer() {
    let layout = "[layout]\nrequire = [{ kind = \"provenance\", signers = [\"main\"] }]\n";
    let answer = |more: &str| {
        let (world, claim) = stable_under(&format!("{}{layout}{more}", stable_auto()));
        world.answer(&claim)
    };
    let named = answer("bound_to = \"beta\"\n");
    assert!(named.is_ok(), "{named:?}");
    assert_eq!(named, answer(""));
}

#[test]
fn a_bound_channels_move_that_is_not_given_is_named_with_the_index() {
    let (world, claim, two) = stable_moved();
    let answer = world.answer(&claim);
    assert_eq!(
        why(answer.clone()),
        Why::NeverHeld {
            channel: channel("stable"),
            bound_to: channel("beta"),
        }
    );
    assert!(said(answer).contains(two.to.index.as_str()));
}

#[test]
fn a_bound_channels_forged_move_is_named_with_its_signer() {
    let (mut world, claim, two) = stable_moved();
    let promotion = world.promotion("beta", &two, None);
    let forged = world.moves(&promotion, &two.revision, "mallory");
    let answer = world.answer(&claim);
    assert!(matches!(why(answer.clone()), Why::NeverHeld { .. }));
    let said = said(answer);
    assert!(said.contains(forged.as_str()), "{said}");
    assert!(said.contains("mallory"), "{said}");
}

/// A bound channel's move that this check refuses for want of a signed
/// head held nothing here.
#[test]
fn a_bound_channels_move_by_a_person_holds_nothing_here() {
    let (mut world, claim, two) = stable_moved();
    let mut promotion = world.promotion("beta", &two, None);
    promotion.asker = Some(Asker::Person);
    promotion.cause = None;
    let persons = world.moves(&promotion, &two.revision, "chuck");
    let answer = world.answer(&claim);
    assert!(matches!(why(answer.clone()), Why::NeverHeld { .. }));
    assert!(said(answer).contains(persons.as_str()));
}

/// The version's revision is the one its index names, which the signed
/// move holds by its digest.
#[test]
fn a_move_that_names_another_revision_than_its_index_is_refused_naming_both() {
    let mut world = World::under(POLICY);
    let one = world.accepted("0.1.0", 1);
    let named = revision(9);
    let claim = {
        let promotion = world.promotion("beta", &one, None);
        world.moves(&promotion, &named, "main")
    };
    assert_eq!(
        why(world.answer(&claim)),
        Why::MoveRevision {
            named,
            revision: one.revision,
        }
    );
}

#[test]
fn an_index_not_given_is_absent_naming_its_digest() {
    let mut world = World::under(POLICY);
    let one = world.accepted("0.1.0", 1);
    let claim = world.moved("beta", &one, None);
    world.records.indexes.clear();
    let what = absent(world.answer(&claim));
    assert!(what.contains(one.to.index.as_str()), "{what}");
}

#[test]
fn an_index_of_other_bytes_is_refused_naming_both_digests() {
    let mut world = World::under(POLICY);
    let one = world.accepted("0.1.0", 1);
    let claim = world.moved("beta", &one, None);
    let other = b"another index".to_vec();
    let answered = Digest::of(&other);
    let expected = one.to.index;
    world.records.indexes.insert(expected.clone(), Bytes(other));
    assert_eq!(
        why(world.answer(&claim)),
        Why::OtherBytes { expected, answered }
    );
}

#[test]
fn another_versions_claims_leave_the_version_with_no_build_record() {
    let mut world = World::under(POLICY);
    let one = world.accepted("0.1.0", 1);
    let two = world.publishes("0.2.0", 1);
    assert_eq!(one.revision, two.revision);
    let claim = world.moved("beta", &two, None);
    match why(world.answer(&claim)) {
        Why::BuildRecord { artifact, .. } => assert_eq!(artifact, two.artifact),
        other => panic!("refused {other:?}"),
    }
}

/// The forge's verdict is a P-256 signature, which the key service's
/// signer cannot tell from its own, and the policy lists a key service's
/// key beside the forge.
#[test]
fn a_workflows_claim_beside_a_key_services_key_counts() {
    let followed = example("moves-that-count", |records| {
        let policy = records
            .files
            .values()
            .find(|Bytes(bytes)| bytes.starts_with(b"[[component]]"));
        let text = String::from_utf8(policy.unwrap().0.clone()).unwrap();
        assert!(text.contains(GATE), "{text}");
        assert!(text.contains("signers = [\"gate\", \"forge\"]"), "{text}");
    });
    assert!(followed.moves.iter().all(|told| told.answer.is_ok()));
}

#[test]
fn a_verdict_under_a_key_services_key_is_unreadable_naming_the_key() {
    let asking = POLICY
        .replace(
            "[acceptance]",
            &format!(
                "[signers.gate]\nkms = \"{GATE}\"\nkinds = [\"verdict\"]\nchecks = [\"cli:test\"]\n\n[acceptance]"
            ),
        )
        .replace("signers = [\"forge\"]", "signers = [\"gate\"]");
    let mut world = World::under(&asking);
    world.signer.not_read(GATE);
    let one = world.publishes("0.1.0", 1);
    let build = BuildId::new("build of 0.1.0");
    let payload = Claim {
        subject: Digest::of(build.as_str().as_bytes()),
        kind: ClaimKind::Verdict,
        revision: one.revision.clone(),
        build: Some(build.clone()),
        body: json!({ "check": "cli:test", "outcome": "pass" }),
    }
    .payload();
    let key = p256::ecdsa::SigningKey::from_bytes(&[7; 32].into()).unwrap();
    let sig: p256::ecdsa::Signature = key.sign(&pae(IN_TOTO, &payload));
    let envelope = Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer: SignerId::new("gate"),
            keyid: String::new(),
            sig: sig.to_der().as_bytes().to_vec(),
            material: None,
        },
    );
    let claim = Claim::from_envelope(&world.provenance(&one, "main", None)).unwrap();
    let mut provenance = Provenance::of(&claim).unwrap();
    provenance.carried.push(Carried {
        found: crate::provenance::Found {
            seam: Seam::Landing,
            revision: one.revision.clone(),
            at: "the gate's record".into(),
        },
        check: Check::new("cli:test"),
        build: build.clone(),
        outcome: Outcome::Pass,
        signer: SignerId::new("gate"),
        envelope,
    });
    let provenance = provenance.claim(one.artifact.clone(), one.revision.clone(), build);
    let provenance = world.signed(&provenance, "main");
    world.records.claims.push(provenance);
    world.moved("beta", &one, None);
    let signers: [Box<dyn Signer>; 2] = [Box::new(world.signer.clone()), Box::new(Kms)];
    let followed = moves_told_by(&world.records, &signers).unwrap();
    match &followed.moves[0].answer {
        Err(SeamError::Unreadable(unreadable)) => {
            let words = format!("{unreadable:?}");
            assert!(words.contains("gate") && words.contains(GATE), "{words}");
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

// Requirement: A followed channel reads in either form

/// A channel whose first policy record, move, index and claims are in one
/// form and its second ones in the other: both moves count, oldest first.
#[test]
fn claim_form_a_channel_that_changes_form_counts_both_moves() {
    use timber_fakes::Form::{Before, Stays};
    for (first_as, second_as) in [(Before, Stays), (Stays, Before), (Stays, Stays)] {
        let mut world = World::empty();
        world.form = first_as;
        let record = world.lands(POLICY, None);
        let one = world.accepted("0.1.0", 1);
        let first = world.moved("beta", &one, None);
        world.form = second_as;
        let later = world.lands(&stable_auto(), Some(&record));
        let two = world.accepted("0.2.0", 2);
        let second = world.moved("beta", &two, Some((&first, &one)));

        let followed = world.followed().unwrap();
        assert_eq!(followed.record, later);
        let told: Vec<_> = followed.moves.iter().map(|told| &told.claim).collect();
        assert_eq!(told, [&first, &second], "{first_as:?} then {second_as:?}");
        for (told, provenance) in followed.moves.iter().zip(&world.records.claims) {
            let met = told.answer.clone().unwrap().claims;
            assert!(met.contains(&provenance.digest()), "{met:?}");
            assert_eq!(met.len(), 2, "the provenance and the verdict it carries");
        }
    }
}

/// An index of the type that stays which names no component under the name
/// that stays is unreadable, naming that annotation, though it names one
/// under the name of before.
#[test]
fn claim_form_an_index_that_lacks_an_annotation_is_unreadable_naming_it() {
    use crate::index::Names;
    let mut world = World::under(POLICY);
    world.form = timber_fakes::Form::Stays;
    let mut one = world.accepted("0.1.0", 1);
    let held = world.records.indexes.remove(&one.to.index).unwrap();
    let mut index: serde_json::Value = serde_json::from_slice(&held.0).unwrap();
    let annotations = index["annotations"].as_object_mut().unwrap();
    let component = annotations.remove(Names::TIMBER.component).unwrap();
    annotations.insert(Names::BEFORE.component.into(), component);
    let bytes = serde_json::to_vec(&index).unwrap();
    one.to.index = Digest::of(&bytes);
    world
        .records
        .indexes
        .insert(one.to.index.clone(), Bytes(bytes));
    let claim = world.moved("beta", &one, None);
    match world.answer(&claim) {
        Err(SeamError::Unreadable(u)) => {
            let said = u.said.unwrap_or_default();
            assert!(said.contains(Names::TIMBER.component), "{said}");
        }
        other => panic!("an index with no component answered {other:?}"),
    }
}
