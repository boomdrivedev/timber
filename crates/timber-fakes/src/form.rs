//! Statements that a test writes out: a claim sealed with no key, and
//! sluice's of a run.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use timber_seams::{
    catalogue, Claim, Digest, Envelope, Outcome, Revision, Signature, SignerId, TestOutcome,
    TestResult, IN_TOTO, STATEMENT,
};

/// `claim`, a provenance, naming the policy of `digest`, as SLSA writes a
/// digest, in place of the one that it names.
pub fn judged_by(mut claim: Claim, digest: &Value) -> Claim {
    let entries = &mut claim.body["buildDefinition"]["resolvedDependencies"];
    if !entries.is_array() {
        *entries = json!([]);
    }
    let entries = entries.as_array_mut().expect("entries");
    entries.retain(|entry| entry["name"] != "policy");
    entries.push(json!({ "name": "policy", "digest": digest }));
    claim
}

/// `claim`, a provenance, made for `revision` in place of its
/// own.
pub fn at_revision(mut claim: Claim, revision: Revision) -> Claim {
    let entries = claim.body["buildDefinition"]["resolvedDependencies"].as_array_mut();
    for entry in entries.into_iter().flatten() {
        if entry["name"] == catalogue::SOURCE {
            entry["digest"] = json!({ "gitCommit": revision });
        }
    }
    claim.revision = revision;
    claim
}

/// `claim` in an envelope that names `signer`, whose signature is of no key
/// and is verified by nothing.
pub fn sealed(claim: &Claim, signer: &str) -> Envelope {
    Envelope::signed(
        IN_TOTO,
        claim.payload(),
        Signature {
            signer: SignerId::new(signer),
            keyid: String::new(),
            sig: vec![1, 2, 3],
            material: None,
        },
    )
}

/// `payload`, an in-toto statement written out by a test, in an envelope
/// that the fake signer verifies as signed by `signer`.
pub fn signed_by(signer: &str, payload: Vec<u8>) -> Envelope {
    let signer = SignerId::new(signer);
    let sig = crate::signer::signature(&signer, IN_TOTO, &payload);
    Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer,
            keyid: String::new(),
            sig,
            material: None,
        },
    )
}

/// sluice's statement of a run of `results` on `system` for `commit`, an
/// in-toto Test Result: the subject of each result's check, then one for each
/// file that it names, in the byte order of their names. A result is
/// `{check, key, outcome}`, with `replayed` and `files` where it has them.
pub fn run(commit: &str, system: &str, results: &[Value]) -> Value {
    let mut subject = Vec::new();
    let (mut passed, mut failed) = (Vec::new(), Vec::new());
    for result in results {
        let check = result["check"].as_str().expect("a result's check");
        let name = format!("{check}@{system}");
        let mut checked = json!({ "name": name, "digest": { "sha256": result["key"] } });
        if result["replayed"] == true {
            checked["annotations"] = json!({ "replayed": true });
        } else if result["outcome"] == json!(Outcome::Pass) {
            passed.push(name);
        } else {
            failed.push(name);
        }
        subject.push(checked);
        let files: BTreeMap<&String, &Value> =
            result["files"].as_object().into_iter().flatten().collect();
        for (file, digest) in files {
            subject.push(json!({ "name": file, "digest": { "sha256": digest } }));
        }
    }
    json!({
        "_type": STATEMENT,
        "subject": subject,
        "predicateType": catalogue::TEST_RESULT,
        "predicate": {
            "result": if failed.is_empty() { "PASSED" } else { "FAILED" },
            "configuration": [
                {
                    "name": "combination",
                    "digest": { "gitCommit": commit },
                    "annotations": { "branch": "main" },
                },
                {
                    "name": "executor",
                    "content": "cHJvY2Vzcw==",
                    "annotations": {
                        "system": system,
                        "confined": false,
                        "at": "2026-10-19T12:00:00Z",
                    },
                },
            ],
            "passedTests": passed,
            "warnedTests": [],
            "failedTests": failed,
        },
    })
}

/// `run`, a statement that [`run`] made, saying whether it pushed its files.
pub fn says_pushed(run: &mut Value, pushed: bool) {
    run["predicate"]["configuration"][1]["annotations"]["pushed"] = json!(pushed);
}

/// A test of `subject`, made for `revision`, that passed: a claim that any
/// signer may make, for a check that asks only who made one.
pub fn tested(subject: Digest, revision: Revision) -> Claim {
    let passed = TestResult {
        result: TestOutcome::Passed,
        suite: None,
        installation: None,
    };
    passed.claim(subject, revision, None)
}

/// The bytes that a signer signs for a run at `commit` whose checks each
/// ran on the key `build` and came to an outcome.
pub fn ran(commit: &str, build: &str, checks: &[(&str, Outcome)]) -> Vec<u8> {
    let results: Vec<Value> = checks
        .iter()
        .map(|(check, outcome)| json!({ "check": check, "key": build, "outcome": outcome }))
        .collect();
    serde_json::to_vec(&run(commit, "x86_64-linux", &results)).expect("a statement is plain data")
}

/// The bytes that a signer signs for a run at `commit` whose `check` passed
/// on the key `build` and made one file, of the digest `file`, which the run
/// pushed. The key is one that sluice names a file by: letters, digits, `.`,
/// `_` and `-`.
pub fn made_file(commit: &str, build: &str, check: &str, file: &Digest) -> Vec<u8> {
    let result = json!({
        "check": check,
        "key": build,
        "outcome": Outcome::Pass,
        "files": { build: file.hex() },
    });
    let mut run = run(commit, "x86_64-linux", &[result]);
    says_pushed(&mut run, true);
    serde_json::to_vec(&run).expect("a statement is plain data")
}
