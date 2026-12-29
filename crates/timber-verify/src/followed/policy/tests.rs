//! The followed-moves requirements on the policy records, their chain and
//! the files they name. Each is asked with a move that would count, so a
//! fault of the records is shown to be the whole answer.

use timber_seams::{Branch, Ran, RootFile, SignerId};

use super::super::world::{absent, revision, why, World, POLICY};
use super::super::Bytes;
use super::*;

/// The path of the root `acme`'s file, and the policy that names it.
const ACME: &str = ".config/timber/roots/acme.json";

fn naming_acme() -> String {
    format!("{POLICY}\n[roots.acme]\ntrusted_root = \"{ACME}\"\n")
}

/// The policy [`POLICY`] with `n` in a comment, a file of its own bytes.
fn policy(n: u32) -> String {
    format!("# {n}\n{POLICY}")
}

/// A world with no policy record, and `beta` moved to 0.1.0.
fn moved() -> World {
    let mut world = World::empty();
    let published = world.accepted("0.1.0", 1);
    world.moved("beta", &published, None);
    world
}

fn timber_workflow() -> String {
    "https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main".into()
}

#[test]
fn a_policy_landed_after_the_move_judges_it() {
    let mut world = moved();
    let first = world.lands(POLICY, None);
    assert!(world.followed().unwrap().moves[0].answer.is_ok());

    let asking = POLICY
        .replace(
            "[acceptance]",
            "[signers.reviewer]\nssh = \"ssh-ed25519 AAAA\"\nkinds = [\"review\"]\n\n[acceptance]",
        )
        .replace(
            "require = [",
            "require = [\n  { kind = \"review\", signers = [\"reviewer\"] },",
        );
    let second = world.lands(&asking, Some(&first));
    let followed = world.followed().unwrap();
    assert_eq!(followed.record, second);
    assert_eq!(followed.policy, Digest::of(asking.as_bytes()));
    match why(followed.moves[0].answer.clone()) {
        Why::Wanting { kind, signers, .. } => {
            assert_eq!(kind, ClaimKind::Review);
            assert_eq!(signers, [SignerId::new("reviewer")]);
        }
        other => panic!("refused {other:?}"),
    }
}

#[test]
fn a_newer_record_withheld_leaves_the_newest_given_named() {
    let mut world = moved();
    let first = world.lands(&policy(1), None);
    let second = world.lands(&policy(2), Some(&first));
    world.lands(&policy(3), Some(&second));
    world.records.policies.pop();
    let followed = world.followed().unwrap();
    assert_eq!(followed.record, second);
    assert_eq!(followed.revision, revision(0xa));
}

#[test]
fn another_repositorys_workflow_is_refused_naming_the_workflow_that_may_sign() {
    let mut world = moved();
    let record = world.record(POLICY, vec![], None, "another repository's timber.yml");
    world.gives(POLICY.as_bytes());
    world.records.policies.push(record.clone());
    assert_eq!(
        why(world.followed()),
        Why::RecordSigner {
            record: record.digest(),
            workflow: timber_workflow(),
        }
    );
}

#[test]
fn a_record_signed_in_a_run_on_another_branch_is_refused_naming_the_run() {
    let mut world = moved();
    let dev = Branch::new("dev");
    world.signer.in_run(&SignerId::new(WORKFLOW), Some(&dev));
    let record = world.lands(POLICY, None);
    assert_eq!(
        why(world.followed()),
        Why::RecordRun {
            record,
            branch: Branch::new("main"),
            ran: Some(Ran {
                branch: Some(dev),
                revision: revision(0xa),
            }),
        }
    );
}

#[test]
fn a_record_signed_in_no_run_is_refused() {
    let mut world = moved();
    world.signer.in_no_run(&SignerId::new(WORKFLOW));
    let record = world.lands(POLICY, None);
    assert_eq!(
        why(world.followed()),
        Why::RecordRun {
            record,
            branch: Branch::new("main"),
            ran: None,
        }
    );
}

#[test]
fn a_record_changed_after_it_was_signed_is_refused_naming_its_digest_as_given() {
    let mut world = moved();
    world.lands(POLICY, None);
    let record = &mut world.records.policies[0];
    *record = record.changed(|held| *held.payload.last_mut().unwrap() ^= 1);
    let given = record.digest();
    assert_eq!(
        why(world.followed()),
        Why::RecordSigner {
            record: given,
            workflow: timber_workflow(),
        }
    );
}

/// The timber workflow's signature over another claim makes it no policy
/// record.
#[test]
fn another_claim_of_the_workflows_is_no_policy_record() {
    let mut world = moved();
    let published = world.accepted("0.2.0", 2);
    let provenance = world.provenance(&published, WORKFLOW, None);
    world.records.policies.push(provenance);
    assert_eq!(why(world.followed()), Why::Said);
}

#[test]
fn a_record_left_out_of_the_middle_is_refused_naming_it_and_the_one_after() {
    let mut world = moved();
    let first = world.lands(&policy(1), None);
    let second = world.lands(&policy(2), Some(&first));
    let third = world.lands(&policy(3), Some(&second));
    world.records.policies.remove(1);
    assert_eq!(
        why(world.followed()),
        Why::NoPredecessor {
            of: third,
            missing: second,
        }
    );
}

/// The records after a missing one are refused, though they form one
/// chain among themselves.
#[test]
fn the_first_record_left_out_is_refused() {
    let mut world = moved();
    let first = world.lands(&policy(1), None);
    let second = world.lands(&policy(2), Some(&first));
    world.lands(&policy(3), Some(&second));
    world.records.policies.remove(0);
    assert_eq!(
        why(world.followed()),
        Why::NoPredecessor {
            of: second,
            missing: first,
        }
    );
}

#[test]
fn two_records_after_one_are_refused_naming_both() {
    let mut world = moved();
    let first = world.lands(&policy(1), None);
    let mut two = [
        world.lands(&policy(2), Some(&first)),
        world.lands(&policy(3), Some(&first)),
    ];
    two.sort();
    assert_eq!(
        why(world.followed()),
        Why::Fork {
            predecessor: Some(first),
            claims: two.to_vec(),
        }
    );
}

#[test]
fn two_first_records_are_refused_naming_both() {
    let mut world = moved();
    let mut two = [world.lands(&policy(1), None), world.lands(&policy(2), None)];
    two.sort();
    assert_eq!(
        why(world.followed()),
        Why::Fork {
            predecessor: None,
            claims: two.to_vec(),
        }
    );
}

#[test]
fn no_policy_record_is_absent_naming_the_repository() {
    assert_eq!(
        absent(moved().followed()),
        "the policy records of acme/shop on main"
    );
}

#[test]
fn a_policy_file_not_given_is_absent_naming_its_path_and_digest() {
    let mut world = moved();
    world.lands(POLICY, None);
    let digest = Digest::of(POLICY.as_bytes());
    world.records.files.remove(&digest);
    let what = absent(world.followed());
    assert!(what.contains(".config/timber.toml"), "{what}");
    assert!(what.contains(digest.as_str()), "{what}");
}

#[test]
fn a_policy_file_of_other_bytes_is_refused_naming_both_digests() {
    let mut world = moved();
    world.lands(POLICY, None);
    let digest = Digest::of(POLICY.as_bytes());
    let other = policy(9).into_bytes();
    let answered = Digest::of(&other);
    world.records.files.insert(digest.clone(), Bytes(other));
    assert_eq!(
        why(world.followed()),
        Why::OtherBytes {
            expected: digest,
            answered,
        }
    );
}

/// A world whose one policy record names the policy that names `acme`,
/// and `roots`.
fn recording(roots: Vec<RootFile>) -> (World, Digest) {
    let mut world = moved();
    let policy = naming_acme();
    let record = world.record(&policy, roots, None, WORKFLOW);
    world.gives(policy.as_bytes());
    let digest = record.digest();
    world.records.policies.push(record);
    (world, digest)
}

fn acme(digest: Digest) -> RootFile {
    RootFile {
        name: "acme".into(),
        path: ACME.into(),
        digest,
    }
}

#[test]
fn a_root_file_is_read_by_the_digest_its_record_names() {
    let trusted = sigstore_trust_root::SIGSTORE_PRODUCTION_TRUSTED_ROOT.as_bytes();
    let digest = Digest::of(trusted);
    let (mut world, _) = recording(vec![acme(digest.clone())]);
    let what = absent(world.followed());
    assert!(what.contains(ACME), "{what}");
    assert!(what.contains(digest.as_str()), "{what}");

    world.gives(trusted);
    assert!(world.followed().unwrap().moves[0].answer.is_ok());
}

#[test]
fn a_root_the_record_does_not_name_is_refused_naming_both() {
    let (world, record) = recording(vec![]);
    assert_eq!(
        why(world.followed()),
        Why::RecordRoots {
            record,
            root: "acme".into(),
        }
    );
}

/// A record's root that the policy file does not name is no root of the
/// policy.
#[test]
fn a_root_the_policy_file_does_not_name_is_refused_naming_both() {
    let mut world = moved();
    let record = world.record(POLICY, vec![acme(Digest::of(b"a root"))], None, WORKFLOW);
    world.gives(POLICY.as_bytes());
    let digest = record.digest();
    world.records.policies.push(record);
    assert_eq!(
        why(world.followed()),
        Why::RecordRoots {
            record: digest,
            root: "acme".into(),
        }
    );
}

/// A record of a revision with no policy file names the digest of no
/// bytes, and asks no file: the given channels stand there alone, so a
/// move of a component that no file declares is none of theirs.
#[test]
fn a_record_of_no_policy_file_asks_no_file() {
    let mut world = moved();
    let record = world.record("", vec![], None, WORKFLOW);
    world.records.policies.push(record);
    let followed = world.followed().unwrap();
    assert_eq!(followed.policy, Digest::of(b""));
    assert!(matches!(
        why(followed.moves[0].answer.clone()),
        Why::OtherChannel { .. }
    ));
}

#[test]
fn a_repository_that_is_no_owner_and_name_is_unreadable() {
    let mut world = moved();
    world.lands(POLICY, None);
    world.records.repository = "acme".into();
    match world.followed() {
        Err(SeamError::Unreadable(unreadable)) => {
            assert!(unreadable.what.contains("acme"), "{unreadable:?}");
        }
        other => panic!("answered {other:?}"),
    }
}

/// The records' JSON reads back as written, each envelope its canonical
/// JSON in base64, so a digest held outside is the envelope's own.
#[test]
fn the_records_read_back_from_their_json() {
    let mut world = moved();
    world.lands(POLICY, None);
    let written = serde_json::to_string(&world.records).unwrap();
    let back: Records = serde_json::from_str(&written).unwrap();
    assert_eq!(back, world.records);
    let refused =
        serde_json::from_str::<Records>(&written.replace("\"moves\":[\"", "\"moves\":[\"!"));
    assert!(refused.unwrap_err().to_string().contains("base64"));
}
