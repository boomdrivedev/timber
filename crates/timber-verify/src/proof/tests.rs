//! The check of a proof over records that the fake signers sign, with a
//! reader's policy written here.

use p256::ecdsa::signature::Signer as _;
use timber_seams::{
    Address, Asker, Cause, Misnamed, Origin, Signature, TestOutcome, TestResult, Why, IN_TOTO,
};

use super::*;
use crate::followed::world::{absent, why, Published, World, POLICY, SHOP};
use crate::followed::Bytes;
use crate::profiles::signer::host_key::{pae, HostKey, NAMESPACE};
use crate::profiles::signer::person::Persons;

const SITE: &str = "https://github.com/acme/site";

/// Lines beside [`POLICY`], by which `beta` asks for a review by ada.
const REVIEW: &str = r#"
[signers.ada]
workflow = "https://github.com/acme/shop/.github/workflows/review.yml@refs/heads/main"
kinds = ["review"]

[channels.shop.beta]
policy = "auto"
require = [{ kind = "review", signers = ["ada"] }]
"#;

/// The publisher's records, and what the reader gives beside them.
struct Case {
    world: World,
    policy: String,
    channel: &'static str,
    repository: &'static str,
    component: &'static str,
    /// The move last taken, by its signed payload's digest.
    from: Option<Digest>,
    /// The signer asked after the fake, none where the fake is all.
    then: Option<fn() -> Box<dyn Signer>>,
    /// The files beside the policy.
    beside: BTreeMap<String, Vec<u8>>,
    /// The files that the reader has.
    had: Vec<Had>,
}

impl Case {
    fn new() -> Case {
        Case {
            world: World::empty(),
            policy: POLICY.into(),
            channel: "beta",
            repository: SHOP,
            component: "shop",
            from: None,
            then: None,
            beside: BTreeMap::new(),
            had: Vec::new(),
        }
    }

    /// `beta` moved to 1.0.0 and to 1.1.0, each with every claim that
    /// [`POLICY`] asks.
    fn moved() -> (Case, [Published; 2], [Digest; 2]) {
        let mut case = Case::new();
        let one = case.world.accepted("1.0.0", 1);
        let two = case.world.accepted("1.1.0", 2);
        let first = case.world.moved("beta", &one, None);
        let second = case.world.moved("beta", &two, Some((&first, &one)));
        (case, [one, two], [first, second])
    }

    /// `beta` moved to 1.0.0 alone, whose claims the test gives.
    fn bare() -> (Case, Published) {
        let mut case = Case::new();
        let one = case.world.publishes("1.0.0", 1);
        case.world.moved("beta", &one, None);
        (case, one)
    }

    /// The proof of `version` with every move of the world.
    fn proof(&self, version: &Published) -> Proof {
        let records = &self.world.records;
        let index = &version.to.index;
        let of_it = |envelope: &&Envelope| {
            Claim::from_envelope(envelope)
                .is_none_or(|c| c.subject == version.artifact || c.subject == *index)
        };
        Proof::new(
            BTreeMap::from([(index.clone(), records.indexes[index].clone())]),
            BTreeMap::from([(version.artifact.clone(), Bytes(version.manifest.clone()))]),
            records.claims.iter().filter(of_it).cloned().collect(),
            records.moves.clone(),
        )
    }

    fn checks(&self, proof: &Proof) -> SeamResult<Checked> {
        let text = self.policy.clone().into_bytes();
        let policy = Given::read("policy.toml", text, &|path| {
            Ok(self.beside.get(path.trim_start_matches("./")).cloned())
        })?;
        self.checks_by(proof, &policy)
    }

    fn checks_by(&self, proof: &Proof, policy: &Given) -> SeamResult<Checked> {
        let mut signers: Vec<Box<dyn Signer>> = vec![Box::new(self.world.signer.clone())];
        signers.extend(self.then.map(|then| then()));
        let anchors = Anchors {
            policy,
            repository: &Address::parse(self.repository).unwrap(),
            component: &ComponentName::new(self.component),
            channel: &ChannelName::new(self.channel),
            branch: &Branch::new("main"),
            taken: self.from.as_ref().map_or(Taken::First, Taken::Move),
            files: &self.had,
        };
        told_by(proof, &anchors, signers)
    }

    fn checked(&self, version: &Published) -> SeamResult<Checked> {
        self.checks(&self.proof(version))
    }

    /// The move whose envelope has the digest `claim`, as a reader remembers
    /// it: by its signed payload.
    fn remembered(&self, claim: &Digest) -> Digest {
        let mut moves = self.world.records.moves.iter();
        let taken = moves.find(|envelope| envelope.digest() == *claim);
        taken.unwrap().payload_digest()
    }

    /// A test of `version`'s file that passed, signed as `signer` and given.
    fn tested(&mut self, version: &Published, signer: &str) {
        let passed = TestResult {
            result: TestOutcome::Passed,
            suite: None,
            installation: None,
        };
        let claim = passed.claim(version.artifact.clone(), version.revision.clone(), None);
        let signed = self.world.signed(&claim, signer);
        self.world.records.claims.push(signed);
    }

    /// The build record of `version`, by main, given.
    fn built(&mut self, version: &Published) {
        let record = self.world.provenance(version, "main", Some("forge"));
        self.world.records.claims.push(record);
    }
}

/// What a refusal in words says.
fn said<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
    match answer {
        Err(SeamError::Refused(refused)) => refused.said.unwrap_or_default(),
        other => panic!("answered {other:?}, not refused"),
    }
}

fn refusal(answer: &Answer) -> &str {
    match answer {
        Answer::Refused { why } => why,
        other => panic!("answered {other:?}, not refused"),
    }
}

fn unchecked(answer: &Answer) -> &str {
    match answer {
        Answer::NotChecked { why } => why,
        other => panic!("answered {other:?}, not as not checked"),
    }
}

/// The word of each thing not checked.
fn kinds(checked: &Checked) -> Vec<UnshownKind> {
    checked.not_checked.iter().map(|what| what.kind).collect()
}

/// The answers of the claims of `kind`.
fn of_kind(checked: &Checked, kind: ClaimKind) -> Vec<&Answer> {
    let of = checked.claims.iter().filter(|told| told.kind == kind);
    of.map(|told| &told.answer).collect()
}

// The moves.

#[test]
fn moves_in_any_order_begin_at_the_one_whose_predecessor_lacks() {
    let (mut case, [_, two], [_, second]) = Case::moved();
    let three = case.world.accepted("1.2.0", 3);
    case.world.moved("beta", &three, Some((&second, &two)));
    // An installation that runs 1.1.0 gets the moves from it on.
    let begins = case.world.records.moves.split_off(1);
    case.world.records.moves = begins.into_iter().rev().collect();
    case.from = Some(case.remembered(&second));
    let checked = case.checked(&three).unwrap();
    assert!(checked.holds, "{checked:?}");
    assert_eq!(checked.start.version, two.to.version);
    assert!(checked.start.compared && !checked.start.first);
    let earlier: Vec<&Digest> = checked.earlier.iter().map(|told| &told.claim).collect();
    assert_eq!(earlier, [&second]);
}

#[test]
fn moves_that_lack_the_one_last_taken_are_refused_naming_it_and_those_held() {
    let (mut case, [_, two], [first, second]) = Case::moved();
    let other = Digest::of(b"a move of another day");
    case.from = Some(other.clone());
    let said = said(case.checked(&two));
    for named in [&other, &case.remembered(&first), &case.remembered(&second)] {
        assert!(said.contains(named.as_str()), "{said}");
    }
}

/// The move that the reader last took is the first of the proof, one between
/// or the last, which is the same version again.
#[test]
fn moves_hold_the_one_last_taken_at_any_place() {
    let (mut case, [_, two], [first, second]) = Case::moved();
    let three = case.world.accepted("1.2.0", 3);
    let third = case.world.moved("beta", &three, Some((&second, &two)));
    for taken in [&first, &second, &third] {
        case.from = Some(case.remembered(taken));
        let checked = case.checked(&three).unwrap();
        assert!(checked.holds && checked.start.compared, "{checked:?}");
        assert_eq!(checked.last_move, case.remembered(&third));
        assert_eq!(checked.last.claim, third);
    }
}

/// Whoever hands a proof on can write its last envelope another way, and the
/// signature still verifies. The reader remembers the same move, so the next
/// proof, which holds it as its signer made it, is taken.
#[test]
fn moves_last_taken_from_an_envelope_altered_on_the_way_are_held_by_the_next_proof() {
    let (mut case, [_, two], [_, second]) = Case::moved();
    let mut proof = case.proof(&two);
    let mut written = proof.moves[1].written().to_vec();
    written.insert(1, b' ');
    proof.moves[1] = Envelope::read(&written).unwrap();
    let altered = case.checks(&proof).unwrap();
    assert!(altered.holds);
    assert_ne!(altered.last.claim, second);
    assert_eq!(altered.last_move, case.checked(&two).unwrap().last_move);

    let three = case.world.accepted("1.2.0", 3);
    case.world.moved("beta", &three, Some((&second, &two)));
    case.from = Some(altered.last_move);
    assert!(case.checked(&three).unwrap().start.compared);
}

/// A version runs again since its channel went back to it. The proof of the
/// version between holds the first move to it, and not the one that went back.
#[test]
fn moves_of_an_old_proof_after_a_way_back_are_refused() {
    let (mut case, [one, two], [_, second]) = Case::moved();
    let old = case.proof(&two);
    let mut back = case.world.promotion("beta", &one, Some((&second, &two)));
    back.cause = None;
    let third = case.world.moves(&back, &one.revision, "main");
    case.from = Some(case.remembered(&third));
    let said = said(case.checks(&old));
    assert!(
        said.contains(case.from.as_ref().unwrap().as_str()),
        "{said}"
    );
}

#[test]
fn moves_with_none_given_as_last_taken_say_so_and_hold() {
    let (case, [_, two], _) = Case::moved();
    let checked = case.checked(&two).unwrap();
    assert!(checked.holds && checked.start.first && !checked.start.compared);
}

#[test]
fn moves_with_the_middle_one_taken_out_are_refused_naming_it() {
    let (mut case, [_, two], [_, second]) = Case::moved();
    let three = case.world.accepted("1.2.0", 3);
    let third = case.world.moved("beta", &three, Some((&second, &two)));
    case.world.records.moves.remove(1);
    let lacks = Why::NoPredecessor {
        of: third,
        missing: second,
    };
    assert_eq!(why(case.checked(&three)), lacks);
}

/// The first move lacks its predecessor, as it may, and so does a later one:
/// the move last taken says which of them is the gap.
#[test]
fn moves_with_a_gap_after_a_cut_start_are_refused_naming_the_gap() {
    let (mut case, [_, two], [_, second]) = Case::moved();
    let three = case.world.accepted("1.2.0", 3);
    let third = case.world.moved("beta", &three, Some((&second, &two)));
    let four = case.world.accepted("1.3.0", 4);
    let fourth = case.world.moved("beta", &four, Some((&third, &three)));
    // The second and the fourth are left.
    case.world.records.moves.remove(2);
    case.world.records.moves.remove(0);
    case.from = Some(case.remembered(&second));
    let lacks = Why::NoPredecessor {
        of: fourth,
        missing: third,
    };
    assert_eq!(why(case.checked(&four)), lacks);
}

/// A channel that has moved before is applied two times at the same move. The
/// proof of the first apply holds the way from the move that the reader last
/// took, and the one of the second holds the last move alone, which is the one
/// that the reader took by then.
#[test]
fn moves_of_a_version_applied_again_are_the_last_one_alone_and_count() {
    let (mut case, [_, two], [first, _]) = Case::moved();
    case.from = Some(case.remembered(&first));
    let once = case.checked(&two).unwrap();
    assert!(once.holds && once.start.compared, "{once:?}");

    case.world.records.moves.remove(0);
    case.from = Some(once.last_move.clone());
    let again = case.checked(&two).unwrap();
    assert!(again.holds && again.start.compared, "{again:?}");
    assert!(!again.start.first && again.earlier.is_empty());
    assert_eq!(again.last_move, once.last_move);

    // It is no proof for one who took another move.
    case.from = Some(Digest::of(b"another"));
    assert!(said(case.checked(&two)).contains(once.last_move.as_str()));
}

/// The reader saved the move and their deploy failed after: the same proof is
/// read again from the move that is its last, whatever it holds before.
#[test]
fn moves_that_end_with_the_one_last_taken_count() {
    let (mut case, [_, two], [_, second]) = Case::moved();
    case.from = Some(case.remembered(&second));
    assert!(case.checked(&two).unwrap().holds);
}

/// Nothing that the last move is judged by goes unasked for want of the move
/// before it.
#[test]
fn moves_of_one_alone_are_judged_as_any() {
    let (mut case, [_, two], _) = Case::moved();
    case.world.records.moves.remove(0);
    case.world.records.claims.clear();
    assert!(refusal(&case.checked(&two).unwrap().last.answer).contains("provenance"));
}

#[test]
fn moves_that_fork_are_refused() {
    let (mut case, [one, two], [first, _]) = Case::moved();
    let three = case.world.accepted("1.2.0", 3);
    case.world.moved("beta", &three, Some((&first, &one)));
    assert!(matches!(why(case.checked(&two)), Why::Fork { .. }));
}

#[test]
fn moves_of_another_channel_are_refused_naming_both() {
    let (mut case, [_, two], _) = Case::moved();
    case.policy = format!("{POLICY}\n[channels.shop.stable]\npolicy = \"auto\"\n");
    case.channel = "stable";
    let Why::OtherChannel { names, asked, .. } = why(case.checked(&two)) else {
        panic!("not refused for its channel");
    };
    assert_eq!(
        (names.name.as_str(), asked.name.as_str()),
        ("beta", "stable")
    );
}

#[test]
fn moves_of_another_component_are_refused() {
    let (mut case, [_, two], _) = Case::moved();
    let site = POLICY.replace("name = \"shop\"", "name = \"site\"");
    case.policy = site;
    case.component = "site";
    assert!(matches!(why(case.checked(&two)), Why::OtherChannel { .. }));
}

#[test]
fn moves_before_the_last_of_another_repository_are_refused_naming_both() {
    let mut case = Case::new();
    let one = case.world.accepted("1.0.0", 1);
    case.world.signer.at(Address::parse(SITE));
    let first = case.world.moved("beta", &one, None);
    case.world.signer.at(Address::parse(SHOP));
    let two = case.world.accepted("1.1.0", 2);
    case.world.moved("beta", &two, Some((&first, &one)));
    let Why::Misnamed(misnamed) = why(case.checked(&two)) else {
        panic!("not refused for its names");
    };
    let Misnamed::Repository { named, read_for } = misnamed.why else {
        panic!("{misnamed:?}");
    };
    assert_eq!((named.as_str(), read_for.as_str()), (SITE, SHOP));
}

/// `beta` moved to 1.0.0 of the repository at [`SITE`], which then had the
/// address [`SHOP`], and to 1.1.0 there.
fn renamed() -> (Case, Published, [Digest; 2]) {
    let mut case = Case::new();
    case.world.signer.at(Address::parse(SITE));
    let one = case.world.accepted("1.0.0", 1);
    let first = case.world.moved("beta", &one, None);
    case.world.signer.at(Address::parse(SHOP));
    let two = case.world.accepted("1.1.0", 2);
    let second = case.world.moved("beta", &two, Some((&first, &one)));
    (case, two, [first, second])
}

/// The proof begins with the first move under the new address, and its reader
/// takes it as their first. One that holds a move of the earlier address is
/// refused, since nothing shows that it was the same repository's.
#[test]
fn moves_after_a_new_address_begin_there() {
    let (mut case, two, [first, _]) = renamed();
    assert!(matches!(why(case.checked(&two)), Why::Misnamed(_)));
    let old = case.world.records.moves.remove(0);
    let checked = case.checked(&two).unwrap();
    assert!(checked.holds && !checked.start.compared, "{checked:?}");
    case.from = Some(old.payload_digest());
    assert!(said(case.checked(&two)).contains(case.from.as_ref().unwrap().as_str()));
    assert_eq!(old.digest(), first);
}

#[test]
fn moves_of_a_channel_that_the_policy_lacks_are_absent() {
    let (mut case, [_, two], _) = Case::moved();
    case.channel = "nightly";
    assert!(absent(case.checked(&two)).contains("nightly"));
}

// The last move.

#[test]
fn last_move_counts_and_names_the_claims_that_met_the_policy() {
    let (case, [_, two], [_, second]) = Case::moved();
    let proof = case.proof(&two);
    let checked = case.checks(&proof).unwrap();
    assert!(checked.holds, "{checked:?}");
    assert_eq!(checked.last.answer, Answer::Counts);
    assert_eq!(
        (&checked.last.claim, &checked.version),
        (&second, &two.to.version)
    );
    assert!(checked.last.met.contains(&proof.claims[0].digest()));
    assert_eq!(checked.last.met.len(), 2, "the record and the verdict");
}

#[test]
fn last_move_is_refused_naming_a_review_that_the_proof_lacks() {
    let (mut case, [_, two], _) = Case::moved();
    case.policy = format!("{POLICY}{REVIEW}");
    let checked = case.checked(&two).unwrap();
    assert!(!checked.holds);
    assert!(refusal(&checked.last.answer).contains("review"));
}

/// What a move says of its asker is no person's yes: its key is.
#[test]
fn last_move_of_a_person_that_a_workflow_signed_does_not_count() {
    let mut case = Case::new();
    let one = case.world.accepted("1.0.0", 1);
    let mut promotion = case.world.promotion("beta", &one, None);
    (promotion.asker, promotion.cause) = (Asker::Person, None);
    case.world.moves(&promotion, &one.revision, "main");
    let checked = case.checked(&one).unwrap();
    assert!(unchecked(&checked.last.answer).contains("the key of main is a person's"));
    assert!(!checked.holds);
}

/// The proof of `1.1.0`, whose last move the key `studio` signed at `at`,
/// told now by the policy that lists the key until `ends`.
fn told_with_a_key_that_ends(ends: &str, at: u64, asker: Asker) -> Checked {
    let key = ssh_key::PrivateKey::from(ssh_key::private::Ed25519Keypair::from_seed(&[9; 32]));
    let mut case = Case::new();
    case.policy = format!(
        "{POLICY}\n[signers.studio]\nssh = 'valid-before=\"{ends}\" {}'\n\
         kinds = [\"promotion\"]\n",
        key.public_key().to_openssh().unwrap()
    );
    let one = case.world.accepted("1.0.0", 1);
    let first = case.world.moved("beta", &one, None);
    let two = case.world.accepted("1.1.0", 2);
    let mut promotion = case.world.promotion("beta", &two, Some((&first, &one)));
    promotion.at = at;
    if asker == Asker::Person {
        (promotion.asker, promotion.cause) = (asker, None);
    }
    case.world.moves(&promotion, &two.revision, "studio");
    let unsigned = case.world.records.moves.pop().unwrap();
    let signed = pae(IN_TOTO, &unsigned.payload);
    let sig = key.sign(NAMESPACE, ssh_key::HashAlg::Sha512, &signed);
    let sig = sig.unwrap().to_pem(ssh_key::LineEnding::LF).unwrap();
    case.world.records.moves.push(unsigned.changed(|held| {
        held.signatures[0].sig = sig.into_bytes();
        held.signatures[0].material = None;
    }));
    case.then = Some(|| Box::new(HostKey::at(NOW)));
    case.checked(&two).unwrap()
}

/// 2026-12-29T00:00:00Z.
const NOW: i64 = 1_798_502_400;

/// A key whose time is over makes no last move, whether its time was over
/// before the moment that the move gives itself or only before today: that
/// moment is the signer's own word, and no file shows when it signed.
#[test]
fn last_move_by_a_key_whose_time_is_over_is_refused_naming_the_key() {
    let at = 1_797_897_600;
    for asker in [Asker::Ci, Asker::Person] {
        for ends in ["20261201Z", "20261225Z"] {
            let checked = told_with_a_key_that_ends(ends, at, asker);
            let why = refusal(&checked.last.answer);
            assert!(why.contains("[signers.studio] has ended"), "{ends}: {why}");
            assert_eq!(checked.last.signer, Some(SignerId::new("studio")));
            assert!(!checked.holds);
        }
        // One that stands is answered as it was, never as ended.
        let checked = told_with_a_key_that_ends("20270101Z", at, asker);
        assert!(!unchecked(&checked.last.answer).contains("ended"));
    }
}

/// An earlier move by such a key is told as any other, and refuses nothing.
#[test]
fn told_earlier_move_by_a_key_whose_time_is_over_refuses_nothing() {
    let mut case = Case::new();
    case.world.signer.expire(&SignerId::new("left"));
    case.policy = format!(
        "{POLICY}\n[signers.left]\nworkflow = \
         \"https://github.com/acme/shop/.github/workflows/left.yml@refs/heads/main\"\n\
         kinds = [\"promotion\"]\n"
    );
    let one = case.world.publishes("1.0.0", 1);
    let promotion = case.world.promotion("beta", &one, None);
    let first = case.world.moves(&promotion, &one.revision, "left");
    let two = case.world.accepted("1.1.0", 2);
    case.world.moved("beta", &two, Some((&first, &one)));
    let checked = case.checked(&two).unwrap();
    assert_eq!(checked.earlier[0].signer, Some(SignerId::new("left")));
    assert!(checked.holds, "{checked:?}");
}

/// The signed result decides, and never the words that a build record puts
/// beside it.
#[test]
fn claims_with_a_failed_result_under_words_of_a_pass_are_refused() {
    let mut case = Case::new();
    case.world.came_to = Outcome::Fail;
    let one = case.world.accepted("1.0.0", 1);
    case.world.moved("beta", &one, None);
    let checked = case.checked(&one).unwrap();
    let verdict = refusal(of_kind(&checked, ClaimKind::Verdict)[0]);
    assert!(verdict.contains("does not say that cli:test"), "{verdict}");
    refusal(&checked.last.answer);
}

#[test]
fn last_move_to_another_index_than_the_proofs_is_refused_naming_both() {
    let (case, [one, two], _) = Case::moved();
    let said = said(case.checked(&one));
    assert!(said.contains(one.to.index.as_str()) && said.contains(two.to.index.as_str()));
}

#[test]
fn last_move_whose_index_has_other_bytes_is_refused() {
    let (case, [_, two], _) = Case::moved();
    let mut proof = case.proof(&two);
    for bytes in proof.indexes.values_mut() {
        bytes.0.push(b' ');
    }
    assert!(matches!(why(case.checks(&proof)), Why::OtherBytes { .. }));
}

#[test]
fn last_move_is_refused_under_a_policy_that_lists_none_of_the_signers() {
    let (mut case, [_, two], _) = Case::moved();
    case.policy = POLICY
        .replace("[signers.main]", "[signers.other]")
        .replace("signers = [\"main\"]", "signers = [\"other\"]");
    let checked = case.checked(&two).unwrap();
    refusal(&checked.last.answer);
    assert_eq!(checked.last.signer, None);
    assert!(checked.last.met.is_empty() && !checked.holds);
}

// The files.

#[test]
fn files_are_told_by_the_sha_256_that_their_manifests_name() {
    let (case, [_, two], _) = Case::moved();
    let checked = case.checked(&two).unwrap();
    let file = File {
        name: EcosystemName::new("shop"),
        digest: two.file.clone(),
    };
    assert_eq!(checked.files, [file]);
    assert_eq!(checked.notes, None);
}

/// An index that names something beside the file, of `ecosystem`: what the
/// proof's files are told as.
fn files_beside(ecosystem: &str) -> SeamResult<(Vec<File>, Option<Digest>)> {
    let (case, [_, two], _) = Case::moved();
    let mut proof = case.proof(&two);
    let held = index::read(&proof.indexes[&two.to.index].0).unwrap();
    let manifest = b"what the index names beside the file".to_vec();
    let digest = Digest::of(&manifest);
    proof.manifests.insert(digest.clone(), Bytes(manifest));
    let kind = timber_seams::Ecosystem::new(ecosystem);
    let name = EcosystemName::new("beside");
    let meta = timber_seams::ArtifactMeta::new(kind, name, held.version().clone()).unwrap();
    let mut artifacts = held.artifacts().to_vec();
    artifacts.push(timber_seams::Artifact { digest, meta });
    let index = IndexMeta::new(held.component().clone(), held.version().clone(), artifacts);
    files(&proof, &index.unwrap())
}

#[test]
fn files_that_are_no_plain_file_are_refused_by_name_and_notes_are_told() {
    let not = said(files_beside("npm"));
    assert!(
        not.contains("npm beside") && not.contains("no plain file"),
        "{not}"
    );
    let (files, notes) = files_beside("notes").unwrap();
    let digest = Digest::of(b"what the index names beside the file");
    assert_eq!((files.len(), notes), (1, Some(digest)));
}

/// A name that stands for two files tells the bytes of neither.
#[test]
fn files_of_one_name_are_refused_naming_it() {
    let (case, [_, two], _) = Case::moved();
    let mut proof = case.proof(&two);
    let held = index::read(&proof.indexes[&two.to.index].0).unwrap();
    let mut other = two.manifest.clone();
    other.push(b' ');
    let digest = Digest::of(&other);
    proof.manifests.insert(digest.clone(), Bytes(other));
    let mut artifacts = held.artifacts().to_vec();
    let meta = artifacts[0].meta.clone();
    artifacts.push(timber_seams::Artifact { digest, meta });
    let index = IndexMeta::new(held.component().clone(), held.version().clone(), artifacts);
    let not = said(files(&proof, &index.unwrap()));
    assert!(not.contains("two files shop"), "{not}");
}

#[test]
fn files_whose_manifest_has_other_bytes_are_refused() {
    let (case, [_, two], _) = Case::moved();
    let mut proof = case.proof(&two);
    for bytes in proof.manifests.values_mut() {
        let text = String::from_utf8(bytes.0.clone()).unwrap();
        let other = Digest::of(b"other bytes");
        bytes.0 = text.replace(two.file.hex(), other.hex()).into_bytes();
    }
    assert!(matches!(why(case.checks(&proof)), Why::OtherBytes { .. }));
}

#[test]
fn files_whose_manifest_lacks_or_is_not_the_indexs_are_refused_naming_it() {
    let (case, [one, two], _) = Case::moved();
    let mut proof = case.proof(&two);
    let manifest = proof.manifests.remove(&two.artifact).unwrap();
    assert!(said(case.checks(&proof)).contains(two.artifact.as_str()));

    proof.manifests.insert(two.artifact.clone(), manifest);
    let more = Bytes(one.manifest.clone());
    proof.manifests.insert(one.artifact.clone(), more);
    assert!(said(case.checks(&proof)).contains(one.artifact.as_str()));
}

// The claims.

#[test]
fn claims_of_a_stranger_are_refused_and_the_move_counts() {
    let (mut case, [_, two], _) = Case::moved();
    case.tested(&two, "stranger");
    let checked = case.checked(&two).unwrap();
    let test = of_kind(&checked, ClaimKind::Test);
    assert!(refusal(test[0]).contains("stranger"));
    assert!(checked.holds, "nothing asks for the test");
}

#[test]
fn claims_with_an_altered_payload_are_refused_and_so_is_the_move() {
    let (case, [_, two], _) = Case::moved();
    let mut proof = case.proof(&two);
    let payload = String::from_utf8(proof.claims[0].payload.clone()).unwrap();
    let altered = payload.replacen("1.1.0", "1.1.1", 1);
    assert_ne!(payload, altered);
    proof.claims[0] = proof.claims[0].changed(|held| held.payload = altered.into_bytes());
    let checked = case.checks(&proof).unwrap();
    refusal(of_kind(&checked, ClaimKind::Provenance)[0]);
    refusal(&checked.last.answer);
}

#[test]
fn claims_for_another_project_are_refused_naming_both_addresses() {
    let (mut case, one) = Case::bare();
    case.world.signer.at(Address::parse(SITE));
    case.built(&one);
    let checked = case.checked(&one).unwrap();
    let why = refusal(of_kind(&checked, ClaimKind::Provenance)[0]);
    assert!(why.contains(SITE) && why.contains(SHOP), "{why}");
    refusal(&checked.last.answer);
}

#[test]
fn claims_tell_each_result_that_a_build_record_carries() {
    let (case, [_, two], _) = Case::moved();
    let checked = case.checked(&two).unwrap();
    let verdicts: Vec<_> = checked
        .claims
        .iter()
        .filter(|told| told.kind == ClaimKind::Verdict)
        .collect();
    assert_eq!(verdicts.len(), 1);
    assert_eq!(verdicts[0].answer, Answer::Counts);
    assert_eq!(verdicts[0].signer, Some(SignerId::new("forge")));
    assert_eq!(verdicts[0].check, Some(Check::new("cli:test")));
    assert_eq!(verdicts[0].about, "shop");
}

/// Whoever signed it, a result of another repository, one that says it has
/// none and one that names none each count for nothing, and so the move.
#[test]
fn claims_carrying_a_result_that_is_not_of_the_repository_are_refused() {
    let site = serde_json::json!(SITE);
    for (ran_for, says) in [
        (Some(site), SITE),
        (Some(serde_json::Value::Null), "no address"),
        (None, "names no repository"),
    ] {
        let mut case = Case::new();
        case.world.ran_for = ran_for;
        let one = case.world.accepted("1.0.0", 1);
        case.world.moved("beta", &one, None);
        let checked = case.checked(&one).unwrap();
        let [verdict] = of_kind(&checked, ClaimKind::Verdict)[..] else {
            panic!("one result is carried");
        };
        let why = refusal(verdict);
        assert!(why.contains(says) && why.contains(SHOP), "{why}");
        let why = refusal(&checked.last.answer);
        assert!(why.contains(says) && why.contains(SHOP), "{why}");
        assert!(!checked.holds);
    }
    let mut case = Case::new();
    case.world.ran_for = Some(serde_json::json!("https://github.com/Acme/Shop"));
    let one = case.world.accepted("1.0.0", 1);
    case.world.moved("beta", &one, None);
    assert!(case.checked(&one).unwrap().holds, "compared without case");
}

#[test]
fn claims_of_an_unknown_kind_are_told_by_their_type_and_decide_nothing() {
    let (case, [_, two], _) = Case::moved();
    let mut proof = case.proof(&two);
    let statement = serde_json::json!({
        "_type": "https://in-toto.io/Statement/v1",
        "subject": [{ "digest": { "sha256": two.artifact.hex() } }],
        "predicateType": "https://example.com/a-kind/v1",
        "predicate": {},
    });
    let payload = serde_json::to_vec(&statement).unwrap();
    let record = timber_fakes::form::signed_by("main", payload);
    let other = record.changed(|held| {
        held.payload = b"no statement".to_vec();
        held.payload_type = "text/plain".into();
    });
    proof.claims.extend([record.clone(), record.clone(), other]);
    let checked = case.checks(&proof).unwrap();
    assert!(checked.holds);
    let told = serde_json::json!(checked.unknown);
    assert_eq!(told[0]["type"], "https://example.com/a-kind/v1");
    assert_eq!(told[0]["claim"], record.digest().as_str());
    assert_eq!(told[0]["answer"], "not_checked");
    assert_eq!(told[1]["type"], "text/plain");
    assert_eq!(checked.unknown.len(), 2, "each once");
}

#[test]
fn claims_about_another_file_are_refused() {
    let (case, [one, two], _) = Case::moved();
    let mut proof = case.proof(&two);
    proof.claims.extend(case.proof(&one).claims);
    let checked = case.checks(&proof).unwrap();
    let stray = checked.claims.last().unwrap();
    assert_eq!(stray.on, one.artifact);
    refusal(&stray.answer);
    assert!(checked.holds);
}

// What no file can show.

#[test]
fn unshown_soak_check_and_bound_channel_are_each_named_and_the_move_does_not_count() {
    let mut case = Case::new();
    case.policy = format!(
        r#"{POLICY}
[installations.shop.staging]
channel = "beta"

[signers.box]
workflow = "https://github.com/acme/shop/.github/workflows/apply.yml@refs/heads/main"
kinds = ["report"]

[channels.shop.stable]
policy = "auto"
promotes_from = "beta"
require = [
  {{ kind = "report", installation = "staging", soak_time = "1h", signers = ["box"] }},
  {{ kind = "check", check = "cli:slow", signers = ["forge"] }},
]
"#
    )
    .replace(
        "checks = [\"cli:test\"]",
        "checks = [\"cli:test\", \"cli:slow\"]",
    );
    case.channel = "stable";
    let one = case.world.accepted("1.0.0", 1);
    let mut promotion = case.world.promotion("stable", &one, None);
    promotion.cause = Some(Cause::Requirements(vec![]));
    case.world.moves(&promotion, &one.revision, "main");
    let checked = case.checked(&one).unwrap();
    let why = unchecked(&checked.last.answer);
    let each = [UnshownKind::Soak, UnshownKind::Check, UnshownKind::Bound];
    assert_eq!(kinds(&checked), each);
    for named in ["soak of staging", "check cli:slow", "beta"] {
        assert!(why.contains(named), "{named}: {why}");
    }
    assert!(!checked.holds);

    // A refusal beside them is still said.
    let mut proof = case.proof(&one);
    proof.claims.clear();
    let checked = case.checks(&proof).unwrap();
    refusal(&checked.last.answer);
    assert_eq!(checked.not_checked.len(), 3);
}

/// `case`, whose publisher signs by a key.
fn by_a_key(case: &Case) {
    case.world.signer.by_key(&SignerId::new("main"));
}

#[test]
fn unshown_landing_of_a_keys_record_is_named_and_the_move_does_not_count() {
    let mut case = Case::new();
    by_a_key(&case);
    let one = case.world.accepted("1.0.0", 1);
    case.world.moved("beta", &one, None);
    let checked = case.checked(&one).unwrap();
    assert!(unchecked(&checked.last.answer).contains("main signs by a key"));
    assert_eq!(kinds(&checked), [UnshownKind::Landing]);
    assert_eq!(checked.last.signer, Some(SignerId::new("main")));
    assert_eq!(checked.not_checked.len(), 1, "{:?}", checked.not_checked);
    // The record itself is signed by a listed key.
    assert_eq!(*of_kind(&checked, ClaimKind::Provenance)[0], Answer::Counts);
}

#[test]
fn unshown_landing_hides_no_refusal_for_a_claim_that_lacks() {
    let mut case = Case::new();
    by_a_key(&case);
    case.policy = format!("{POLICY}{REVIEW}");
    let one = case.world.accepted("1.0.0", 1);
    case.world.moved("beta", &one, None);
    let checked = case.checked(&one).unwrap();
    assert!(refusal(&checked.last.answer).contains("review"));
    assert_eq!(checked.not_checked.len(), 1);
}

#[test]
fn unshown_key_of_a_key_service_is_named_and_the_move_does_not_count() {
    let mut case = Case::new();
    case.then = Some(|| Box::new(Kms));
    case.policy = POLICY.replace(
        "[signers.forge]",
        "[signers.cloud]\nkms = \"arn:aws:kms:us-west-2:111122223333:key/\
         1234abcd-12ab-34cd-56ef-1234567890ab\"\nkinds = [\"promotion\"]\n\n[signers.forge]",
    );
    let one = case.world.accepted("1.0.0", 1);
    let promotion = case.world.promotion("beta", &one, None);
    let origin = Origin {
        address: Address::parse(case.repository),
        branch: None,
    };
    let claim = promotion.claim(one.revision.clone()).naming(&origin, None);
    let payload = claim.payload();
    let key = p256::ecdsa::SigningKey::from_slice(&[7; 32]).unwrap();
    let sig: p256::ecdsa::Signature = key.sign(&payload);
    case.world.records.moves.push(Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer: SignerId::new("cloud"),
            keyid: String::new(),
            sig: sig.to_der().as_bytes().to_vec(),
            material: None,
        },
    ));
    let checked = case.checked(&one).unwrap();
    assert!(unchecked(&checked.last.answer).contains("arn:aws:kms"));
    assert!(kinds(&checked).contains(&UnshownKind::KeyService));
    assert!(!checked.holds);
}

/// [`POLICY`] with chuck, listed by a principal's id, who may test and move.
fn with_a_person() -> String {
    format!(
        r#"{POLICY}
[roots.people]
domain = "sha256:4c1f0b7d6c5a4938271605f4e3d2c1b0a99887766554433221100ffee9be0c1a"

[signers.chuck]
key = "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f@people"
kinds = ["test", "promotion"]
"#
    )
}

/// Nobody told a signature of a last move that only names a person whom the
/// policy lists: neither where the signature is none, nor where a key that
/// nobody lists made it.
#[test]
fn unshown_signer_of_a_move_in_a_persons_name_is_a_claim() {
    let mut case = Case::new();
    case.then = Some(|| Box::new(Persons));
    case.policy = with_a_person();
    case.world.signer.stray(&SignerId::new("chuck"));
    let one = case.world.accepted("1.0.0", 1);
    let mut promotion = case.world.promotion("beta", &one, None);
    (promotion.asker, promotion.cause) = (Asker::Person, None);
    case.world.moves(&promotion, &one.revision, "chuck");
    let by_a_stray = case.proof(&one);
    let mut by_nobody = by_a_stray.clone();
    by_nobody.moves[0] = by_nobody.moves[0].changed(|held| {
        held.signatures[0].sig = b"no signature".to_vec();
        held.signatures[0].material = None;
    });
    for proof in [by_a_stray, by_nobody] {
        let checked = case.checks(&proof).unwrap();
        assert!(unchecked(&checked.last.answer).contains("chuck"));
        assert_eq!(kinds(&checked), [UnshownKind::Claim]);
        assert_eq!(checked.last.signer, None);
        assert_eq!(checked.last.person, None, "nothing shows that chuck signed");
        assert!(!checked.holds);
    }
}

/// [`with_a_person`], where `beta` asks for `claims` too.
fn asks(claims: &str) -> String {
    let policy = with_a_person();
    format!("{policy}\n[channels.shop.beta]\npolicy = \"auto\"\nrequire = [{claims}]\n")
}

#[test]
fn unshown_test_of_a_person_that_the_policy_asks_for_refuses_no_move() {
    let (mut case, [_, two], _) = Case::moved();
    case.then = Some(|| Box::new(Persons));
    case.world.signer.stray(&SignerId::new("chuck"));
    let by_chuck = r#"{ kind = "test", signers = ["chuck"] }"#;
    case.policy = asks(by_chuck);
    case.tested(&two, "chuck");
    let checked = case.checked(&two).unwrap();
    unchecked(of_kind(&checked, ClaimKind::Test)[0]);
    assert!(unchecked(&checked.last.answer).contains("test"));
    assert_eq!(kinds(&checked), [UnshownKind::Claim]);
    assert!(!checked.holds);

    // It hides no refusal for another claim that lacks.
    let policy = asks(&format!(
        "{by_chuck}, {{ kind = \"review\", signers = [\"ada\"] }}"
    ));
    let (ada, _) = REVIEW.split_once("[channels").unwrap();
    case.policy = format!("{policy}{ada}");
    let checked = case.checked(&two).unwrap();
    assert!(refusal(&checked.last.answer).contains("review"));
    assert_eq!(kinds(&checked), [UnshownKind::Claim]);
}

/// A claim that nothing asks for says at its own place that it is not checked,
/// and the last move is answered as it is without it.
#[test]
fn unshown_test_of_a_person_that_nothing_asks_for_changes_nothing() {
    let (mut case, [_, two], _) = Case::moved();
    case.then = Some(|| Box::new(Persons));
    case.world.signer.stray(&SignerId::new("chuck"));
    case.policy = with_a_person();
    case.tested(&two, "chuck");
    let checked = case.checked(&two).unwrap();
    unchecked(of_kind(&checked, ClaimKind::Test)[0]);
    assert_eq!(checked.last.answer, Answer::Counts);
    assert_eq!(kinds(&checked), []);
    assert!(checked.holds);

    // A test is asked for, and by another signer than chuck.
    let (ada, _) = REVIEW.split_once("[channels").unwrap();
    let ada = ada.replace("review\"]", "test\"]");
    let by_ada = asks(r#"{ kind = "test", signers = ["ada"] }"#);
    case.policy = format!("{by_ada}{ada}");
    let checked = case.checked(&two).unwrap();
    assert!(refusal(&checked.last.answer).contains("test"));
    assert_eq!(kinds(&checked), []);
}

/// A record that names a key of a key service, first or last, takes nothing
/// from a claim that counts: a test, and a build record with the pass that it
/// carries.
#[test]
fn unshown_key_of_a_key_service_beside_a_claim_that_counts_changes_nothing() {
    let (mut case, [_, two], _) = Case::moved();
    case.then = Some(|| Box::new(Kms));
    let arn = "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";
    case.policy = format!(
        r#"{}
[signers.cloud]
kms = "{arn}"
kinds = ["test", "provenance"]

[signers.tester]
workflow = "https://github.com/acme/shop/.github/workflows/test.yml@refs/heads/main"
kinds = ["test"]

[channels.shop.beta]
policy = "auto"
require = [{{ kind = "test", signers = ["cloud", "tester"] }}]
"#,
        POLICY.replace("signers = [\"main\"]", "signers = [\"cloud\", \"main\"]")
    );
    case.tested(&two, "tester");
    let proof = case.proof(&two);
    assert!(case.checks(&proof).unwrap().holds);
    let key = p256::ecdsa::SigningKey::from_slice(&[7; 32]).unwrap();
    let sig: p256::ecdsa::Signature = key.sign(b"another text");
    for record in &proof.claims {
        for at in [0, proof.claims.len()] {
            let named = record.changed(|held| {
                held.signatures = vec![Signature {
                    signer: SignerId::new("cloud"),
                    keyid: arn.into(),
                    sig: sig.to_der().as_bytes().to_vec(),
                    material: None,
                }];
            });
            let mut beside = proof.clone();
            beside.claims.insert(at, named);
            let checked = case.checks(&beside).unwrap();
            assert!(checked.holds, "{checked:?}");
            assert_eq!(kinds(&checked), []);
            let told = checked.claims.iter().map(|told| &told.answer);
            let untold = told.filter(|answer| matches!(answer, Answer::NotChecked { .. }));
            assert!(untold.count() > 0);
        }
    }
}

/// A build record about two files counts for the one that the version has.
#[test]
fn claims_of_two_subjects_count_for_the_one_that_is_asked_about() {
    let (case, [_, two], _) = Case::moved();
    let mut proof = case.proof(&two);
    let made = proof.claims[0].sole().unwrap().clone();
    let mut statement: serde_json::Value =
        serde_json::from_slice(&proof.claims[0].payload).unwrap();
    let other = Digest::of(b"a file of another version");
    let subjects = statement["subject"].as_array_mut().unwrap();
    subjects.insert(
        0,
        serde_json::json!({ "digest": { "sha256": other.hex() } }),
    );
    let both = timber_fakes::form::signed_by(
        made.signer.as_str(),
        serde_json::to_vec(&statement).unwrap(),
    );
    proof.claims[0] = both.changed(|held| held.signatures[0].material = made.material);
    let checked = case.checks(&proof).unwrap();
    assert!(checked.holds, "{checked:?}");
    assert!(checked.claims.iter().all(|told| told.on == two.artifact));
}

// What the answer says beside them.

#[test]
fn told_earlier_moves_have_their_signer_or_none_and_no_part_in_the_answer() {
    let mut case = Case::new();
    let one = case.world.publishes("1.0.0", 1);
    let promotion = case.world.promotion("beta", &one, None);
    let first = case.world.moves(&promotion, &one.revision, "left");
    let two = case.world.accepted("1.1.0", 2);
    let second = case.world.moved("beta", &two, Some((&first, &one)));
    let three = case.world.accepted("1.2.0", 3);
    case.world.moved("beta", &three, Some((&second, &two)));
    let checked = case.checked(&three).unwrap();
    let signers: Vec<_> = checked.earlier.iter().map(|told| &told.signer).collect();
    assert_eq!(signers, [&None, &Some(SignerId::new("main"))]);
    assert!(checked.holds);
}

#[test]
fn told_as_of_the_time_that_the_last_move_names() {
    let (case, [_, two], _) = Case::moved();
    let checked = case.checked(&two).unwrap();
    assert_eq!(checked.as_of, "2023-11-14T22:13:20Z");
    assert_eq!(checked.last.signer, Some(SignerId::new("main")));
    assert_eq!(checked.last.person, None);
}

/// A key that the policy lists signed a person's move: the answer names its
/// signer, and says that nothing shows the key to be a person's.
#[test]
fn told_person_whose_key_the_policy_lists_is_named() {
    let mut case = Case::new();
    case.policy = format!(
        "{POLICY}\n[signers.ada]\nssh = \"ssh-ed25519 \
         AAAAC3NzaC1lZDI1NTE5AAAAIO1JKMYo0cLG6ukDOJBZlWEpWSc6XGP5NjbBRhSshzfR\"\n\
         kinds = [\"promotion\"]\n"
    );
    case.world.signer.by_key(&SignerId::new("ada"));
    let one = case.world.accepted("1.0.0", 1);
    let mut promotion = case.world.promotion("beta", &one, None);
    (promotion.asker, promotion.cause) = (Asker::Person, None);
    case.world.moves(&promotion, &one.revision, "ada");
    let checked = case.checked(&one).unwrap();
    assert_eq!(checked.last.person, Some(SignerId::new("ada")));
    assert!(unchecked(&checked.last.answer).contains("ada"));
    assert_eq!(kinds(&checked), [UnshownKind::Person]);

    // Of a channel that is bound to another, both.
    case.policy += "\n[channels.shop.stable]\npolicy = \"auto\"\npromotes_from = \"beta\"\n";
    case.channel = "stable";
    let mut promotion = case.world.promotion("stable", &one, None);
    (promotion.asker, promotion.cause) = (Asker::Person, None);
    case.world.records.moves.clear();
    case.world.moves(&promotion, &one.revision, "ada");
    let checked = case.checked(&one).unwrap();
    unchecked(&checked.last.answer);
    assert_eq!(kinds(&checked), [UnshownKind::Bound, UnshownKind::Person]);
    let json = serde_json::to_value(&checked).unwrap();
    let told = json["not_checked"].as_array().unwrap();
    let kinds: Vec<_> = told.iter().map(|what| &what["kind"]).collect();
    assert_eq!(kinds, ["bound", "person"]);
    assert!(told[1]["why"].as_str().unwrap().contains("the key of ada"));
}

/// A person takes the channel back with a security key of theirs, whom the
/// reader's policy doesn't list, and the next publish moves it on: the last
/// move alone is judged, so the version reaches a reader whose last one was
/// before the way back, or was the way back.
#[test]
fn told_publish_after_a_persons_way_back_counts() {
    use timber_fakes::{SoftKey, SoftType};

    for made in [SoftType::EcdsaSk, SoftType::Ed25519Sk, SoftType::Plain] {
        let (mut case, [one, two], [_, second]) = Case::moved();
        case.then = Some(|| Box::new(HostKey::at(NOW)));
        let mut back = case.world.promotion("beta", &one, Some((&second, &two)));
        (back.asker, back.cause) = (Asker::Person, None);
        case.world.moves(&back, &one.revision, "ada");
        let unsigned = case.world.records.moves.pop().unwrap();
        let sig = SoftKey::new(made, 3).sign(NAMESPACE, &pae(IN_TOTO, &unsigned.payload));
        let signed = unsigned.changed(|held| {
            held.signatures[0].sig = sig.unwrap().into_bytes();
            held.signatures[0].material = None;
        });
        let went_back = signed.digest();
        case.world.records.moves.push(signed);
        let three = case.world.accepted("1.2.0", 3);
        case.world.moved("beta", &three, Some((&went_back, &one)));
        for from in [second, went_back] {
            case.from = Some(case.remembered(&from));
            let checked = case.checked(&three).unwrap();
            assert!(checked.holds, "{checked:?}");
            assert_eq!(kinds(&checked), []);
            assert_eq!(checked.earlier[2].signer, None);
        }
    }
}

#[test]
fn told_as_three_values_of_answer() {
    let (mut case, one) = Case::bare();
    case.built(&one);
    case.tested(&one, "stranger");
    case.then = Some(|| Box::new(Persons));
    case.policy = with_a_person();
    case.world.signer.stray(&SignerId::new("chuck"));
    case.tested(&one, "chuck");
    let checked = case.checked(&one).unwrap();
    let json = serde_json::to_value(&checked).unwrap();
    let answers: BTreeSet<&str> = json["claims"]
        .as_array()
        .unwrap()
        .iter()
        .map(|told| {
            let answer = told["answer"].as_str().unwrap();
            assert_eq!(answer == "counts", told["why"].is_null());
            answer
        })
        .collect();
    assert_eq!(
        answers,
        BTreeSet::from(["counts", "refused", "not_checked"])
    );
    assert_eq!(json["last"]["answer"], "counts");
    assert_eq!(json["holds"], true);
    assert_eq!(json["not_checked"], serde_json::json!([]));
}

// A key's word for the merge.

/// The policy where main's records are signed with the P-256 key of the
/// file `main.pem`, `more` lines beside it.
fn by_a_file(more: &str) -> String {
    POLICY.replacen(
        "workflow = \"https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main\"",
        &format!("public_key = \"main.pem\"\n{more}"),
        1,
    )
}

const VOUCHES: &str = "vouches_for_landing = true";

fn p256(seed: u8) -> p256::ecdsa::SigningKey {
    p256::ecdsa::SigningKey::from_slice(&[seed; 32]).unwrap()
}

/// The public half of the key of `seed`, as the file beside a policy.
fn pem(seed: u8) -> Vec<u8> {
    use p256::pkcs8::EncodePublicKey as _;

    let key = *p256(seed).verifying_key();
    let pem = key.to_public_key_pem(Default::default());
    pem.unwrap().into_bytes()
}

/// `envelope` signed with the key of `seed` in place of its own signature.
fn with_p256(envelope: &Envelope, seed: u8) -> Envelope {
    let signed = pae(IN_TOTO, &envelope.payload);
    let sig: p256::ecdsa::Signature = p256(seed).sign(&signed);
    envelope.changed(|held| {
        held.signatures[0].sig = sig.to_der().as_bytes().to_vec();
        held.signatures[0].material = None;
    })
}

/// `beta` moved to 1.0.0 with every claim, its build record and its move
/// signed with the key of `seed`, and read by `policy`, which lists key 7.
fn vouched(policy: String, seed: u8) -> (Case, Published) {
    let mut case = Case::new();
    case.beside.insert("main.pem".into(), pem(7));
    case.policy = policy;
    case.then = Some(|| Box::new(PublicKey { at: NOW }));
    let one = case.world.accepted("1.0.0", 1);
    case.world.moved("beta", &one, None);
    let records = &mut case.world.records;
    records.claims[0] = with_p256(&records.claims[0], seed);
    records.moves[0] = with_p256(&records.moves[0], seed);
    (case, one)
}

#[test]
fn landed_by_the_word_of_a_key_that_the_reader_takes() {
    let (case, one) = vouched(by_a_file(VOUCHES), 7);
    let checked = case.checked(&one).unwrap();
    assert!(checked.holds, "{checked:?}");
    assert_eq!(checked.last.landing, Some(LandingBy::Key));
    assert_eq!(checked.last.vouched_by, [SignerId::new("main")]);
    assert_eq!(checked.disabled_not_asked, [SignerId::new("main")]);
    let json = serde_json::json!(checked);
    assert_eq!(json["last"]["landing"], "key");
}

#[test]
fn landed_by_a_run_where_the_certificates_name_the_branch() {
    let (case, [_, two], _) = Case::moved();
    let checked = case.checked(&two).unwrap();
    assert_eq!(checked.last.landing, Some(LandingBy::Run));
    assert!(checked.last.vouched_by.is_empty() && checked.disabled_not_asked.is_empty());
}

#[test]
fn landed_is_not_checked_where_the_reader_takes_no_word() {
    for more in ["", "vouches_for_landing = false"] {
        let (case, one) = vouched(by_a_file(more), 7);
        let checked = case.checked(&one).unwrap();
        assert!(unchecked(&checked.last.answer).contains("main signs by a key"));
        assert_eq!(checked.last.landing, None);
    }
}

#[test]
fn landed_by_no_word_of_another_key() {
    let (case, one) = vouched(by_a_file(VOUCHES), 8);
    let checked = case.checked(&one).unwrap();
    refusal(&checked.last.answer);
    refusal(of_kind(&checked, ClaimKind::Provenance)[0]);
}

/// The word is for the merge alone: a check that failed, or a claim that the
/// policy asks for and that lacks, refuses the move as ever.
#[test]
fn landed_by_a_word_hides_no_refusal() {
    let (mut case, one) = vouched(format!("{}{REVIEW}", by_a_file(VOUCHES)), 7);
    assert!(refusal(&case.checked(&one).unwrap().last.answer).contains("review"));
    case.policy = by_a_file(VOUCHES).replace("\"cli:test\"", "\"cli:lint\"");
    assert!(refusal(&case.checked(&one).unwrap().last.answer).contains("cli:lint"));
}

/// An end is a time, from which the key signs no move and its word is none.
#[test]
fn landed_by_the_word_of_a_key_until_it_ends() {
    let (case, one) = vouched(by_a_file(&format!("{VOUCHES}\nends = \"20270301Z\"")), 7);
    assert!(case.checked(&one).unwrap().holds);
    let (case, one) = vouched(by_a_file(&format!("{VOUCHES}\nends = \"20261201Z\"")), 7);
    let checked = case.checked(&one).unwrap();
    assert!(refusal(&checked.last.answer).contains("[signers.main] has ended"));
    refusal(of_kind(&checked, ClaimKind::Provenance)[0]);
}

/// The release machine got a new key, which moves the channel back to a version
/// that the old one built: the old key's word stands where the last move names
/// its build record, and nowhere else.
#[test]
fn landed_by_the_word_of_a_key_that_ended_where_the_move_counted_its_record() {
    let new =
        format!("[signers.new]\npublic_key = \"new.pem\"\nkinds = [\"promotion\"]\n{VOUCHES}\n");
    let ends = format!("{VOUCHES}\nends = \"20261201Z\"");
    let policy = format!("{}\n{new}", by_a_file(&ends));
    let policy = policy.replace("signers = [\"main\"]", "signers = [\"main\", \"new\"]");
    let (mut case, one) = vouched(policy, 7);
    case.beside.insert("new.pem".into(), pem(8));
    let record = case.world.records.claims[0].digest();
    let mut moved = |claims: Vec<Digest>| {
        let mut promotion = case.world.promotion("beta", &one, None);
        promotion.policy.claims = claims;
        case.world.records.moves.clear();
        case.world.moves(&promotion, &one.revision, "main");
        let by_new = with_p256(&case.world.records.moves[0], 8);
        case.world.records.moves[0] = by_new;
        case.checked(&one).unwrap()
    };
    let checked = moved(vec![record]);
    assert!(checked.holds, "{checked:?}");
    assert_eq!(checked.last.landing, Some(LandingBy::Key));
    assert_eq!(checked.last.vouched_by, ["main", "new"].map(SignerId::new));

    let checked = moved(Vec::new());
    refusal(&checked.last.answer);
    assert!(refusal(of_kind(&checked, ClaimKind::Provenance)[0]).contains("has ended"));
}

/// What counted at the last move is what it names by a signer whose listing had
/// not ended by then: from the end's own second on, the key's record counts for
/// nothing and its word is none, though the move names the record.
#[test]
fn landed_by_no_word_of_a_key_that_had_ended_before_the_move() {
    // The end is 2026-12-22T00:00:00Z.
    const END: u64 = 1_797_897_600;
    let new =
        format!("[signers.new]\npublic_key = \"new.pem\"\nkinds = [\"promotion\"]\n{VOUCHES}\n");
    let ends = format!("{VOUCHES}\nends = \"20261222Z\"");
    let policy = format!("{}\n{new}", by_a_file(&ends));
    let policy = policy.replace("signers = [\"main\"]", "signers = [\"main\", \"new\"]");
    let (mut case, one) = vouched(policy, 7);
    case.beside.insert("new.pem".into(), pem(8));
    for (at, counts) in [(END - 1, true), (END, false), (END + 1, false)] {
        let mut promotion = case.world.promotion("beta", &one, None);
        promotion.policy.claims = vec![case.world.records.claims[0].digest()];
        promotion.at = at;
        case.world.records.moves.clear();
        case.world.moves(&promotion, &one.revision, "main");
        let by_new = with_p256(&case.world.records.moves[0], 8);
        case.world.records.moves[0] = by_new;
        let checked = case.checked(&one).unwrap();
        assert_eq!(checked.holds, counts, "{at}: {checked:?}");
        if !counts {
            refusal(&checked.last.answer);
            let why = refusal(of_kind(&checked, ClaimKind::Provenance)[0]);
            assert!(why.contains("before that move"), "{why}");
        }
    }
}

/// The word is told where it carried this landing, though a run signed a
/// record of the same bytes too, at another commit; and where a run's record
/// is of this landing, no build key's word is.
#[test]
fn landed_by_the_record_of_this_landing_and_no_other() {
    let old = "[signers.ci]\nworkflow = \
               \"https://github.com/acme/shop/.github/workflows/old.yml@refs/heads/main\"\n\
               kinds = [\"provenance\", \"promotion\"]\n";
    let policy = format!("{}\n{old}", by_a_file(VOUCHES));
    for (revision, landing, by) in [
        (
            crate::followed::world::revision(9),
            LandingBy::Key,
            vec!["main"],
        ),
        (crate::followed::world::revision(1), LandingBy::Run, vec![]),
    ] {
        let (mut case, one) = vouched(policy.clone(), 7);
        let ci = SignerId::new("ci");
        case.world.signer.in_run(&ci, Some(&Branch::new("main")));
        let of_the_same_bytes = Published {
            revision,
            ..one.clone()
        };
        let record = case
            .world
            .provenance(&of_the_same_bytes, "ci", Some("forge"));
        case.world.records.claims.insert(0, record);
        // A run signed the move, so that only the build's word is told.
        case.world.records.moves.clear();
        let promotion = case.world.promotion("beta", &one, None);
        case.world.moves(&promotion, &one.revision, "ci");
        let checked = case.checked(&one).unwrap();
        assert!(checked.holds, "{checked:?}");
        let records = of_kind(&checked, ClaimKind::Provenance);
        assert_eq!(records, [&Answer::Counts, &Answer::Counts]);
        assert_eq!(checked.last.landing, Some(landing));
        let by: Vec<SignerId> = by.into_iter().map(SignerId::new).collect();
        assert_eq!(checked.last.vouched_by, by);
    }
}

/// One key under two names is one key for a version and for its checks, in a
/// file, as SSH writes it, and in one of each.
#[test]
fn landed_by_a_key_that_another_signer_lists_is_unreadable_naming_both() {
    let host = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl";
    let point = p256::ecdsa::VerifyingKey::from(&p256(7)).to_encoded_point(false);
    let point = ssh_key::public::EcdsaPublicKey::from_sec1_bytes(point.as_bytes()).unwrap();
    let as_ssh = ssh_key::PublicKey::from(ssh_key::public::KeyData::Ecdsa(point));
    let as_ssh = format!("ssh = \"{}\"", as_ssh.to_openssh().unwrap());
    let in_a_file = "public_key = \"main.pem\"".to_string();
    let host = format!("ssh = \"{host}\"");
    let host_that_ends = host.replace("= \"", "= 'valid-before=\"20270301Z\" ") + "'";
    let host_that_ends = host_that_ends.replace("\"'", "'");
    let lists = |one: &str, other: &str| {
        let policy = format!(
            "{POLICY}\n[signers.versions]\n{one}\nkinds = [\"provenance\"]\n{VOUCHES}\n\
             [signers.checks]\n{other}\nkinds = [\"verdict\"]\nchecks = [\"cli:test\"]\n"
        );
        let (mut case, one) = vouched(policy, 7);
        case.beside.insert("other.pem".into(), pem(8));
        case.checked(&one)
    };
    for (one, other) in [
        (&in_a_file, &in_a_file),
        (&in_a_file, &as_ssh),
        (&host, &host),
        (&host, &host_that_ends),
    ] {
        let not = lists(one, other).unwrap_err();
        assert!(matches!(not, SeamError::Unreadable(_)), "{not:?}");
        let words = not.to_string();
        for part in ["[signers.versions]", "[signers.checks] lists the same key"] {
            assert!(words.contains(part), "{words}");
        }
    }
    lists(&in_a_file, "public_key = \"other.pem\"").unwrap();
    lists(&in_a_file, &host).unwrap();
}

/// Each way in which the reader's file can't be read, by its words.
#[test]
fn landed_by_a_word_that_the_policy_cannot_give_is_unreadable() {
    let ssh = "ssh = \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl\"";
    let workflow =
        "workflow = \"https://github.com/acme/shop/.github/workflows/v.yml@refs/heads/main\"";
    let made = "kinds = [\"provenance\"]";
    let file = "public_key = \"main.pem\"";
    for (table, says) in [
        (format!("{workflow}\n{made}\n{VOUCHES}"), "names its branch"),
        (
            format!("{file}\nkinds = [\"provenance\", \"verdict\"]\n{VOUCHES}"),
            "alone",
        ),
        (
            format!("{file}\n{made}\nvouches_for_landing = \"yes\""),
            "no true or false",
        ),
        (
            format!("{ssh}\n{made}\nends = \"20270301Z\""),
            "valid-before",
        ),
        (format!("{file}\n{made}\nends = \"soon\""), "public_key"),
        (format!("public_key = \"none.pem\"\n{made}"), "none.pem"),
        (format!("public_key = \"../main.pem\"\n{made}"), "no path"),
        (
            format!("public_key = \"words.pem\"\n{made}"),
            "no P-256 public key",
        ),
        // One tool would take the first of two keys, and another the last.
        (
            format!("public_key = \"two.pem\"\n{made}"),
            "no P-256 public key",
        ),
    ] {
        let (mut case, one) = vouched(format!("{POLICY}\n[signers.more]\n{table}\n"), 7);
        case.beside.insert("words.pem".into(), b"words".to_vec());
        case.beside
            .insert("two.pem".into(), [pem(7), pem(8)].concat());
        let not = case.checked(&one).unwrap_err();
        assert!(matches!(not, SeamError::Unreadable(_)), "{not:?}");
        let words = not.to_string();
        assert!(words.contains("[signers.more]"), "{words}");
        assert!(words.contains(says), "{table}: {words}");
    }
    // An SSH key's word is taken too.
    let table = format!("[signers.more]\n{ssh}\n{made}\n{VOUCHES}\n");
    let (case, one) = vouched(format!("{POLICY}\n{table}"), 7);
    case.checked(&one).unwrap();
}

/// A repository reads its landings from its own history.
#[test]
fn landed_by_a_word_is_refused_in_a_repositorys_own_policy() {
    let ssh = "ssh = \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl\"";
    let table = format!("[signers.more]\n{ssh}\nkinds = [\"provenance\"]\n");
    let read = |more: &str| {
        let text = format!("{POLICY}\n{table}{more}\n").into_bytes();
        let from = ReadFrom::Revision(Revision::new("4f2a9c1"));
        Parsed::new(from, Givens::shipped().unwrap(), Some(text), &|_| Ok(None))
    };
    read("").unwrap_or_else(|not| panic!("{not}"));
    let not = read(VOUCHES).err().unwrap().to_string();
    assert!(
        not.contains("[signers.more] names vouches_for_landing"),
        "{not}"
    );
    assert!(not.contains("from the repository's own history"), "{not}");
}

// Two readers read one proof alike.

#[test]
fn twice_given_members_refuse_the_proof_by_name() {
    let (case, [_, two], _) = Case::moved();
    let twice = |bytes: &[u8]| {
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        text.replacen('{', "{\"later\":1,\"later\":2,", 1)
            .into_bytes()
    };
    let mut claims = case.proof(&two);
    claims.claims[0] = claims.claims[0].changed(|held| held.payload = twice(&held.payload));
    let mut moves = case.proof(&two);
    moves.moves[0] = moves.moves[0].changed(|held| held.payload = twice(&held.payload));
    let mut indexes = case.proof(&two);
    let index = indexes.indexes.get_mut(&two.to.index).unwrap();
    index.0 = twice(&index.0);
    let mut manifests = case.proof(&two);
    let manifest = manifests.manifests.get_mut(&two.artifact).unwrap();
    manifest.0 = twice(&manifest.0);
    for proof in [claims, moves, indexes, manifests] {
        let said = said(case.checks(&proof));
        assert!(said.contains("it gives `later` twice"), "{said}");
    }
}

/// A number that one reader stops at and another passes over hides nothing
/// that is given twice after it.
#[test]
fn twice_given_members_beside_a_number_that_does_not_read_are_refused() {
    let (case, [_, two], _) = Case::moved();
    let mut proof = case.proof(&two);
    let index = proof.indexes.get_mut(&two.to.index).unwrap();
    let text = String::from_utf8(index.0.clone()).unwrap();
    let text = text.replacen('{', "{\"later\":1e999,\"schemaVersion\":2,", 1);
    index.0 = text.into_bytes();
    let said = said(case.checks(&proof));
    assert!(said.contains("in two ways"), "{said}");
}

/// An index with a number that has a point or an exponent, or with a member of
/// the name by which serde_json hands itself one, is read as any other, and so
/// is an envelope.
#[test]
fn numbers_of_any_form_in_what_nobody_knows_change_nothing() {
    let more = r#"{"later":[1.5,2e3,36893488147419103232],"$serde_json::private::Number":"none","#;
    let mut case = Case::new();
    let mut one = case.world.publishes("1.0.0", 1);
    let Bytes(index) = case.world.records.indexes.remove(&one.to.index).unwrap();
    let index = String::from_utf8(index).unwrap().replacen('{', more, 1);
    one.to.index = Digest::of(index.as_bytes());
    let held = Bytes(index.into_bytes());
    case.world
        .records
        .indexes
        .insert(one.to.index.clone(), held);
    case.built(&one);
    case.world.moved("beta", &one, None);
    for envelope in [
        &mut case.world.records.claims[0],
        &mut case.world.records.moves[0],
    ] {
        let written = String::from_utf8(envelope.written().to_vec()).unwrap();
        *envelope = Envelope::read(written.replacen('{', more, 1).as_bytes()).unwrap();
    }
    let proof = serde_json::to_vec(&case.proof(&one)).unwrap();
    let checked = case
        .checks(&serde_json::from_slice(&proof).unwrap())
        .unwrap();
    assert!(checked.holds, "{checked:?}");
}

// A record has one signature.

/// With a second signature a record counts for nothing, whichever stands
/// first: a move, a build record, and the result that one carries.
#[test]
fn signatures_two_on_one_envelope_count_for_nothing() {
    let two = |envelope: &Envelope| {
        envelope.changed(|held| held.signatures.push(held.signatures[0].clone()))
    };
    let mut case = Case::new();
    let one = case.world.accepted("1.0.0", 1);
    case.world.moved("beta", &one, None);
    let whole = case.proof(&one);
    let mut moved = whole.clone();
    moved.moves[0] = two(&moved.moves[0]);
    assert!(case.checks(&moved).is_err());

    let mut built = whole.clone();
    built.claims[0] = two(&built.claims[0]);
    let checked = case.checks(&built).unwrap();
    refusal(&checked.last.answer);
    assert_eq!(checked.unknown.len(), 1);

    let claim = Claim::from_envelope(&whole.claims[0]).unwrap();
    let mut record = Provenance::of(&claim).unwrap();
    record.carried[0].envelope = two(&record.carried[0].envelope);
    let claim = record.claim(claim.subject, claim.revision, claim.build.unwrap());
    let mut carried = whole;
    carried.claims[0] = case.world.signed(&claim, "main");
    let checked = case.checks(&carried).unwrap();
    refusal(&checked.last.answer);
    let why = refusal(of_kind(&checked, ClaimKind::Verdict)[0]);
    assert!(why.contains("2 signatures"), "{why}");
}

/// An envelope of another payload type is passed over and named among the
/// claims, whatever it holds, and refused among the moves.
#[test]
fn envelopes_of_another_payload_type_are_passed_over_among_the_claims_alone() {
    let (case, [_, two], _) = Case::moved();
    let of_text = |envelope: &Envelope, payload: &[u8]| {
        envelope.changed(|held| {
            held.payload_type = "text/plain".into();
            held.payload = payload.to_vec();
        })
    };
    let mut claims = case.proof(&two);
    for payload in [&b"a note"[..], br#"{"to":1,"to":2}"#] {
        claims.claims.push(of_text(&claims.claims[0], payload));
    }
    let checked = case.checks(&claims).unwrap();
    assert!(checked.holds);
    assert_eq!(checked.unknown.len(), 2);

    let mut moves = case.proof(&two);
    let payload = moves.moves[1].payload.clone();
    moves.moves[1] = of_text(&moves.moves[1], &payload);
    assert!(case.checks(&moves).is_err());
}

/// Whoever may move the channel may sign its build records too, whatever
/// kinds it lists, and a file needs one of such a signer's.
#[test]
fn builds_are_signed_by_who_may_move_the_channel() {
    let (mut case, [_, two], _) = Case::moved();
    let asked = "  { kind = \"provenance\", signers = [\"main\"] },\n";
    let kinds = "kinds = [\"provenance\", \"promotion\"]";
    assert!(POLICY.contains(asked) && POLICY.contains(kinds));
    case.policy = POLICY
        .replace(kinds, "kinds = [\"promotion\"]")
        .replace(asked, "");
    let checked = case.checked(&two).unwrap();
    assert_eq!(*of_kind(&checked, ClaimKind::Provenance)[0], Answer::Counts);
    assert!(checked.holds, "{checked:?}");

    // One who may sign builds alone.
    let (mut case, one) = Case::bare();
    case.policy = format!(
        "{}\n[signers.builder]\nworkflow = \
         \"https://github.com/acme/shop/.github/workflows/build.yml@refs/heads/main\"\n\
         kinds = [\"provenance\"]\n",
        POLICY.replace("signers = [\"main\"]", "signers = [\"builder\"]")
    );
    let record = case.world.provenance(&one, "builder", Some("forge"));
    case.world.records.claims.push(record);
    let checked = case.checked(&one).unwrap();
    assert_eq!(*of_kind(&checked, ClaimKind::Provenance)[0], Answer::Counts);
    refusal(&checked.last.answer);
}

/// Another tool's record, by who may move the channel, can be a file's only
/// one: it is held to the index's commit, and to no repository. It carries no
/// result of a check, so a reader who asks for one refuses.
#[test]
fn builds_of_another_tool_are_held_to_the_commit() {
    let theirs = |commit: &Revision, asks: bool| {
        let (mut case, one) = Case::bare();
        let check = "  { kind = \"verdict\", check = \"cli:test\", signers = [\"forge\"] },\n";
        assert!(POLICY.contains(check));
        if !asks {
            case.policy = POLICY.replace(check, "");
        }
        let claim = Claim {
            subject: one.artifact.clone(),
            kind: ClaimKind::Provenance,
            revision: commit.clone(),
            build: None,
            body: serde_json::json!({
                "buildDefinition": {
                    "buildType": "https://ci.example/build/v1",
                    "resolvedDependencies": [{
                        "name": "source",
                        "uri": format!("git+{SITE}@refs/heads/main"),
                        "digest": { "gitCommit": commit },
                    }],
                },
                "runDetails": { "builder": { "id": "https://ci.example/builder" } },
            }),
        };
        let signed = case.world.signed(&claim, "main");
        case.world.records.claims.push(signed);
        case.checked(&one).unwrap()
    };
    let [its, other] = [1, 9].map(crate::followed::world::revision);
    assert!(theirs(&its, false).holds);
    refusal(&theirs(&other, false).last.answer);
    refusal(&theirs(&its, true).last.answer);
}

/// Words beside a signed pass that say another thing leave it counting for
/// nothing, though they prove nothing themselves.
#[test]
fn claims_with_a_pass_under_words_of_a_failure_are_refused() {
    let mut case = Case::new();
    let one = case.world.accepted("1.0.0", 1);
    case.world.moved("beta", &one, None);
    let claim = Claim::from_envelope(&case.world.records.claims[0]).unwrap();
    let mut record = Provenance::of(&claim).unwrap();
    record.carried[0].outcome = Outcome::Fail;
    let claim = record.claim(claim.subject, claim.revision, claim.build.unwrap());
    case.world.records.claims[0] = case.world.signed(&claim, "main");
    let checked = case.checked(&one).unwrap();
    refusal(of_kind(&checked, ClaimKind::Verdict)[0]);
    refusal(&checked.last.answer);
}

// A test names its repository, or that it has none.

#[test]
fn claims_of_a_test_with_no_address_never_count() {
    let mut case = Case::new();
    case.policy = format!(
        "{POLICY}\n[signers.tester]\nworkflow = \
         \"https://github.com/acme/shop/.github/workflows/test.yml@refs/heads/main\"\n\
         kinds = [\"test\"]\n"
    );
    let one = case.world.accepted("1.0.0", 1);
    case.world.moved("beta", &one, None);
    case.tested(&one, "tester");
    let checked = case.checked(&one).unwrap();
    assert_eq!(*of_kind(&checked, ClaimKind::Test)[0], Answer::Counts);
    case.world.records.claims.pop();
    case.world.signer.at(None);
    case.tested(&one, "tester");
    let checked = case.checked(&one).unwrap();
    assert!(refusal(of_kind(&checked, ClaimKind::Test)[0]).contains(SHOP));
}

/// A result by a listing that has ended counts where the last move, by a key
/// that stands, names it among those that it counted, and nowhere else.
#[test]
fn claims_by_a_listing_that_has_ended_count_where_the_move_counted_them() {
    let mut case = Case::new();
    case.world.signer.expire(&SignerId::new("forge"));
    let one = case.world.accepted("1.0.0", 1);
    case.world.moved("beta", &one, None);
    let checked = case.checked(&one).unwrap();
    refusal(&checked.last.answer);
    assert!(refusal(of_kind(&checked, ClaimKind::Verdict)[0]).contains("has ended"));

    let record = Claim::from_envelope(&case.world.records.claims[0]).unwrap();
    let result = Provenance::of(&record).unwrap().carried[0]
        .envelope
        .digest();
    let mut promotion = case.world.promotion("beta", &one, None);
    promotion.policy.claims = vec![result];
    case.world.records.moves.clear();
    case.world.moves(&promotion, &one.revision, "main");
    assert!(case.checked(&one).unwrap().holds);
}

// Requirement: The reader's own files are held to the proof

/// A file of the reader's named `name`, whose bytes are `bytes`.
fn had(name: &str, bytes: &[u8]) -> Had {
    Had {
        name: name.into(),
        digest: Digest::of(bytes),
    }
}

/// A file of the version named `name`, whose bytes are `bytes`.
fn of_the_version(name: &str, bytes: &[u8]) -> File {
    File {
        name: EcosystemName::new(name),
        digest: Digest::of(bytes),
    }
}

/// Why `file` is refused.
fn unlike(file: &Compared) -> &str {
    match &file.answer {
        Match::Refused { why } => why,
        Match::Matches => panic!("{} matches", file.name),
    }
}

/// The version of `case` with the name of its one file.
fn one_file(case: &Case, version: &Published) -> File {
    let checked = case.checked(version).unwrap();
    let [file] = &checked.files[..] else {
        panic!("{:?}", checked.files)
    };
    file.clone()
}

#[test]
fn given_file_with_the_right_bytes_matches_and_the_move_counts() {
    let (mut case, [_, two], _) = Case::moved();
    let File { name, digest } = one_file(&case, &two);
    let name = name.to_string();
    case.had = vec![Had { name, digest }];
    let checked = case.checked(&two).unwrap();
    assert!(checked.holds, "{checked:?}");
    let json = serde_json::json!(checked);
    assert_eq!(json["given"][0]["answer"], "matches");
    assert_eq!(json["given"][0]["name"], case.had[0].name);
}

/// The bytes are the version's, and the version is one that nobody may take.
#[test]
fn given_file_matches_under_a_last_move_that_is_refused() {
    let (mut case, [_, two], _) = Case::moved();
    let File { name, digest } = one_file(&case, &two);
    let name = name.to_string();
    case.had = vec![Had { name, digest }];
    case.policy = format!("{POLICY}{REVIEW}");
    let checked = case.checked(&two).unwrap();
    assert_eq!(checked.given[0].answer, Match::Matches);
    refusal(&checked.last.answer);
    assert!(!checked.holds);
}

#[test]
fn given_file_with_other_bytes_is_refused_naming_both_digests_and_the_move_counts() {
    let (mut case, [_, two], _) = Case::moved();
    let file = one_file(&case, &two);
    case.had = vec![had(file.name.as_str(), b"changed bytes")];
    let checked = case.checked(&two).unwrap();
    let why = unlike(&checked.given[0]);
    assert!(why.contains(file.digest.hex()), "{why}");
    assert!(why.contains(Digest::of(b"changed bytes").hex()), "{why}");
    assert_eq!(checked.last.answer, Answer::Counts);
    assert!(!checked.holds);
}

#[test]
fn given_file_with_the_bytes_of_another_is_refused_naming_that_one() {
    let files = [
        of_the_version("shop-arm.tar.gz", b"arm"),
        of_the_version("shop-intel.tar.gz", b"intel"),
    ];
    for name in ["shop-intel.tar.gz", "shop.tar.gz"] {
        let told = Compared::with(&had(name, b"arm"), &files);
        let why = unlike(&told);
        let ends = "; its bytes are those of shop-arm.tar.gz";
        assert!(why.ends_with(ends), "{why}");
    }
}

#[test]
fn given_file_that_the_version_lacks_is_refused_naming_those_that_it_has() {
    let files = [of_the_version("a", b"a"), of_the_version("b", b"b")];
    let told = Compared::with(&had("extra", b"extra"), &files);
    assert_eq!(unlike(&told), "the version has no file extra; it has a, b");
    let told = Compared::with(&had("extra", b"extra"), &[]);
    assert_eq!(unlike(&told), "the version has no file");
}

#[test]
fn given_file_that_is_wrong_beside_a_right_one_refuses_the_whole() {
    let (mut case, [_, two], _) = Case::moved();
    let File { name, digest } = one_file(&case, &two);
    let name = name.to_string();
    case.had = vec![Had { name, digest }, had("extra", b"extra")];
    let checked = case.checked(&two).unwrap();
    assert_eq!(checked.given[0].answer, Match::Matches);
    unlike(&checked.given[1]);
    assert!(!checked.holds);
}

#[test]
fn given_file_is_named_nowhere_where_the_reader_gives_none() {
    let (case, [_, two], _) = Case::moved();
    let checked = case.checked(&two).unwrap();
    assert!(checked.holds && checked.given.is_empty());
    assert_eq!(serde_json::json!(checked).get("given"), None);
}

// Requirement: A reader can name one signer in place of a policy file

const MAIN: &str = "https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main";

/// `case`'s policy where the reader names `signer` alone.
fn trusting(case: &Case, signer: &OneSigner<'_>) -> SeamResult<Given> {
    let component = ComponentName::new(case.component);
    Given::of_one(signer, &component, &ChannelName::new(case.channel))
}

/// The policy lists the workflow for build records and moves alone, and asks
/// for a build record by it. `stable`, which timber gives every component bound
/// to `beta`, is bound to none here, since the reader named one channel.
#[test]
fn one_signer_is_a_workflow_by_its_identity_for_any_channel() {
    let mut case = Case::new();
    for channel in ["beta", "stable", "production"] {
        case.channel = channel;
        let given = trusting(&case, &OneSigner::Workflow(MAIN)).unwrap();
        let [listed] = &given.policy.signers()[..] else {
            panic!("{:?}", given.policy.signers())
        };
        assert_eq!(listed.id.as_str(), ONE_SIGNER);
        assert!(listed.verified_by.contains(MAIN), "{listed:?}");
        let kinds = [ClaimKind::Provenance, ClaimKind::Promotion];
        assert_eq!(listed.kinds, kinds);
        assert!(given.policy.word().vouching.is_empty());
        let branch = Branch::new("main");
        let landed = Landed::recorded(&branch, &given.named);
        let (name, component) = (ChannelName::new(channel), ComponentName::new("shop"));
        let listed = landed::listed(&given.policy, &landed, &name, &component).unwrap();
        assert_eq!(listed.promotes_from, None, "{channel}");
        let required = given.policy.policy_for(&Audience::Channel(listed.channel));
        let required = required.unwrap();
        let [mover] = required.promoted_by() else {
            panic!("{channel}: {:?}", required.promoted_by())
        };
        assert_eq!(mover.id.as_str(), ONE_SIGNER);
    }
}

/// The signature is good, and a key names no branch, so the landing is the one
/// thing not checked.
#[test]
fn one_signer_is_a_p256_key_in_a_file_whose_word_is_not_taken() {
    let (case, one) = vouched(by_a_file(VOUCHES), 7);
    let proof = case.proof(&one);
    let named = |seed: u8| {
        let bytes = pem(seed);
        let signer = OneSigner::Key {
            file: "keys/main.pem",
            bytes: &bytes,
        };
        let given = trusting(&case, &signer).unwrap();
        case.checks_by(&proof, &given).unwrap()
    };
    let checked = named(7);
    unchecked(&checked.last.answer);
    assert_eq!(kinds(&checked), [UnshownKind::Landing]);
    assert_eq!(checked.last.signer, Some(SignerId::new(ONE_SIGNER)));
    assert!(!checked.holds);
    refusal(&named(8).last.answer);
}

#[test]
fn one_signer_is_an_ssh_key_as_a_pub_file_has_it() {
    let line = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea \
                host@srv\n";
    let signer = OneSigner::Key {
        file: "host.pub",
        bytes: line.as_bytes(),
    };
    let given = trusting(&Case::new(), &signer).unwrap();
    let listed = given.policy.signers();
    assert_eq!(listed[0].verified_by, line.trim());
}

/// The words name the file and quote nothing of it.
#[test]
fn one_signer_in_a_file_that_holds_no_key_is_unreadable_naming_the_file() {
    for bytes in [
        &b"a private thing"[..],
        b"",
        b"\xff\xfe",
        b"ssh-ed25519 notakey",
    ] {
        let signer = OneSigner::Key {
            file: "keys/main.pem",
            bytes,
        };
        let not = trusting(&Case::new(), &signer).err().unwrap();
        assert!(matches!(not, SeamError::Unreadable(_)), "{not}");
        let not = not.to_string();
        assert!(not.contains("keys/main.pem"), "{not}");
        assert!(not.contains("it holds no public key"), "{not}");
        assert!(
            !not.contains("private thing") && !not.contains("notakey"),
            "{not}"
        );
    }
}

// Requirement: With nobody to trust nothing is checked

/// Each kind of record with the signer that it names, once, the moves last.
#[test]
fn one_signer_is_told_of_each_kind_of_record_where_nobody_was_named() {
    let (case, [_, two], _) = Case::moved();
    let told = named(&case.proof(&two));
    let [first, .., last] = &told[..] else {
        panic!("{told:?}")
    };
    assert_eq!((&*first.record, &*last.record), ("provenance", "move"));
    assert!(last.by.contains("main"), "{last:?}");
    let moves = told.iter().filter(|named| named.record == "move").count();
    assert_eq!(moves, 1, "{told:?}");
}

/// The channel that the reader named is one that each publish moves, so a move
/// made once another channel's version met its requirements is none of it.
#[test]
fn one_signer_takes_no_move_made_on_requirements() {
    let (mut case, one) = vouched(by_a_file(VOUCHES), 7);
    case.channel = "stable";
    let mut promotion = case.world.promotion("stable", &one, None);
    promotion.cause = Some(Cause::Requirements(vec![]));
    case.world.records.moves.clear();
    case.world.moves(&promotion, &one.revision, "main");
    let moves = &mut case.world.records.moves;
    moves[0] = with_p256(&moves[0], 7);
    let bytes = pem(7);
    let signer = OneSigner::Key {
        file: "main.pem",
        bytes: &bytes,
    };
    let given = trusting(&case, &signer).unwrap();
    let checked = case.checks_by(&case.proof(&one), &given).unwrap();
    refusal(&checked.last.answer);
}

/// What a reader who names the key of seed 7 alone is told, where that key
/// signed the build record and a person took `beta` back with the key of
/// `seed`.
fn taken_back_with(seed: u8) -> Checked {
    let (mut case, one) = vouched(by_a_file(VOUCHES), 7);
    let first = case.world.records.moves[0].digest();
    let two = case.world.accepted("1.1.0", 2);
    let second = case.world.moved("beta", &two, Some((&first, &one)));
    let mut back = case.world.promotion("beta", &one, Some((&second, &two)));
    (back.asker, back.cause) = (Asker::Person, None);
    case.world.moves(&back, &one.revision, "ada");
    let unsigned = case.world.records.moves.pop().unwrap();
    case.world.records.moves.push(with_p256(&unsigned, seed));
    let bytes = pem(7);
    let signer = OneSigner::Key {
        file: "main.pem",
        bytes: &bytes,
    };
    let given = trusting(&case, &signer).unwrap();
    case.checks_by(&case.proof(&one), &given).unwrap()
}

#[test]
fn one_signer_takes_no_persons_move_by_another_key() {
    let checked = taken_back_with(8);
    let why = refusal(&checked.last.answer);
    assert!(
        why.contains("no signer that the policy lists made it"),
        "{why}"
    );
    assert_eq!(checked.last.signer, None);
    assert!(!checked.holds);
}

/// The key is the one that the reader named, and no file shows it to be a
/// person's.
#[test]
fn one_signer_leaves_a_persons_move_of_its_own_unchecked() {
    let checked = taken_back_with(7);
    unchecked(&checked.last.answer);
    assert!(
        kinds(&checked).contains(&UnshownKind::Person),
        "{checked:?}"
    );
    assert_eq!(checked.last.person, Some(SignerId::new(ONE_SIGNER)));
    assert!(!checked.holds);
}

// Requirement: A proof says where the reader's policy withdraws the version

/// The reader's policy withdraws 1.1.0, and no file shows since when.
#[test]
fn unshown_is_whether_the_last_move_came_before_the_withdrawal() {
    let (mut case, [_, two], _) = Case::moved();
    let withdraws = |version: &str| {
        POLICY.replace(
            "prefix = \"v\"\n",
            &format!(
                "prefix = \"v\"\nwithdrawn = [{{ version = \"{version}\", reason = \"It lost what people typed.\" }}]\n"
            ),
        )
    };
    case.policy = withdraws("1.1.0");
    let checked = case.checked(&two).unwrap();
    assert_eq!(kinds(&checked), [UnshownKind::Withdrawn]);
    let why = unchecked(&checked.last.answer);
    assert!(why.contains("1.1.0") && why.contains("typed"), "{why}");
    assert!(!checked.holds);

    // An earlier version's withdrawal is nothing to the last move.
    case.policy = withdraws("1.0.0");
    assert!(case.checked(&two).unwrap().holds);
}
