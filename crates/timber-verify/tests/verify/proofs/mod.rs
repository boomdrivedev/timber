//! The example of a version's proof that the site's guide to targets shows,
//! which whoever builds a deploy tool reads a proof by, and the cases that
//! they test their tool by: each kept file is the one that [`made`] makes,
//! byte for byte, and what the guide says of it holds. `cargo run -p timber-verify --example version_proof` writes the
//! files again.

use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::{json, Value};
use sigstore_types::DsseEnvelope;
use ssh_key::{HashAlg, PublicKey, SshSig};
use timber_seams::proof::Bytes;
use timber_seams::{
    Audience, ChannelId, ChannelName, Claim, ComponentName, Digest, Envelope, Proof, Revision,
    IN_TOTO,
};
use timber_verify::index;
use timber_verify::policy::{Givens, Parsed, ReadFrom};
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE, RESULT_NAMESPACE};
use timber_verify::provenance::Provenance;

mod made;

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(made::KEPT)
}

fn kept(file: &str) -> Vec<u8> {
    let path = folder().join(file);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn proof_example_is_the_one_made_here() {
    let files = made::files();
    for (file, bytes) in &files {
        // No message with the bytes, which would fill the test's output.
        assert!(kept(file) == *bytes, "{file} is not as it is made");
    }
    // No kept file outlives the one that was made.
    let in_folder = |folder: PathBuf| std::fs::read_dir(folder).unwrap().count();
    let held = in_folder(folder()) - 1 + in_folder(folder().join("cases"));
    assert_eq!(held, files.len() + made::BY_WORKFLOW.len());
}

/// One record of each kind and one error, each kept as it is made here. A
/// public library opens each record from its file's bytes as they are, and
/// gives the payload that the file beside it shows opened. Each record is of a
/// type of its own, but a run of checks and a test, which are of one.
#[test]
fn forms_are_the_ones_made_here() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(made::FORMS);
    let files = made::forms();
    let mut types = std::collections::BTreeSet::new();
    for (file, bytes) in &files {
        let held = std::fs::read(folder.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        assert!(held == *bytes, "{file} is not as it is made");
        let Some(kind) = file.strip_suffix(".opened.json") else {
            continue;
        };
        let shown: Value = serde_json::from_slice(bytes).unwrap();
        let signed = std::fs::read(folder.join(format!("{kind}.json"))).unwrap();
        let signed: DsseEnvelope = serde_json::from_slice(&signed).unwrap();
        assert_eq!(signed.payload_type, IN_TOTO, "{kind}");
        let payload: Value = serde_json::from_slice(signed.payload.as_bytes()).unwrap();
        // A build record's result, an envelope too, is shown opened within it.
        let within = made::opened(payload.clone());
        assert_eq!(shown["payload"], within, "{kind}");
        types.insert(payload["predicateType"].as_str().unwrap().to_string());
        // sluice names a check by its key, the hex digits of a SHA-256.
        if kind == "run" {
            for check in payload["subject"].as_array().unwrap() {
                let key = check["digest"]["sha256"].as_str().unwrap();
                assert!(Digest::parse(&format!("sha256:{key}")).is_ok(), "{key}");
            }
        }
    }
    assert_eq!(std::fs::read_dir(folder).unwrap().count(), files.len());
    assert_eq!(types.len(), 10, "{types:?}");
}

/// The public key that `allowed_signers` gives `signer` in `namespace`.
fn allowed(signer: &str, namespace: &str) -> PublicKey {
    let lines = String::from_utf8(kept("allowed_signers")).unwrap();
    let begins = format!("{signer} namespaces=\"{namespace}\" ");
    let key = lines.lines().find_map(|line| line.strip_prefix(&begins));
    PublicKey::from_openssh(key.unwrap()).unwrap()
}

fn verifies(envelope: &Envelope, key: &PublicKey, namespace: &str) -> bool {
    let sig = SshSig::from_pem(&envelope.sole().unwrap().sig).unwrap();
    let signed = pae(IN_TOTO, &envelope.payload);
    key.verify(namespace, &signed, &sig).is_ok()
}

/// The proof reads in this timber, its index names two files beside the
/// notes, and each signature verifies under the key that is kept beside it:
/// the publisher's records and moves, and the result that each file's build
/// record carries.
#[test]
fn proof_example_verifies_under_the_keys_beside_it() {
    let proof: Proof = serde_json::from_slice(&kept("proof.json")).unwrap();
    let [(digest, bytes)] = &proof.indexes.iter().collect::<Vec<_>>()[..] else {
        panic!("one index");
    };
    assert_eq!(Digest::of(&bytes.0), **digest);
    let named = index::read(&bytes.0).unwrap();
    assert_eq!(proof.manifests.len(), named.artifacts().len());
    let files = named.artifacts().iter();
    for artifact in files.clone() {
        let Bytes(manifest) = &proof.manifests[&artifact.digest];
        assert_eq!(Digest::of(manifest), artifact.digest);
        let meta = &artifact.meta;
        let file = format!("{} {} {}", meta.ecosystem(), meta.name(), meta.version());
        assert_eq!(index::file_of(manifest), Ok(Digest::of(file.as_bytes())));
    }
    let files = files.filter(|a| a.meta.ecosystem().as_str() == "file");
    assert_eq!(files.count(), 2);

    // The link, each file's record, a test and the notes' record.
    assert_eq!((proof.claims.len(), proof.moves.len()), (5, 2));
    let host = allowed("host", NAMESPACE);
    let queue = allowed("queue", RESULT_NAMESPACE);
    let mut results = 0;
    for envelope in proof.claims.iter().chain(&proof.moves) {
        assert!(verifies(envelope, &host, NAMESPACE));
        let record = Claim::from_envelope(envelope).and_then(|claim| Provenance::of(&claim));
        for carried in record.into_iter().flat_map(|record| record.carried) {
            assert!(verifies(&carried.envelope, &queue, RESULT_NAMESPACE));
            results += 1;
        }
    }
    assert_eq!(results, 2);
}

/// The bytes of each entry of `member` in `proof`, read as a tool in any
/// language reads them.
fn entries(proof: &Value, member: &str) -> Vec<Vec<u8>> {
    let entries = proof[member].as_array().unwrap().iter();
    entries
        .map(|entry| STANDARD.decode(entry.as_str().unwrap()).unwrap())
        .collect()
}

/// sigstore-types, the public library of Sigstore's own types, opens each
/// entry from its bytes as it is, and passes over the members that it does
/// not know: it gives the payload that timber reads, the key's fingerprint,
/// and the encoding that the key signed.
#[test]
fn proof_example_opens_in_a_public_library() {
    let written: Value = serde_json::from_slice(&kept("proof.json")).unwrap();
    let proof: Proof = serde_json::from_value(written.clone()).unwrap();
    let host = allowed("host", NAMESPACE);
    for (member, held) in [("claims", &proof.claims), ("moves", &proof.moves)] {
        let entries = entries(&written, member);
        assert_eq!(entries.len(), held.len());
        for (bytes, envelope) in entries.iter().zip(held) {
            let opened: DsseEnvelope = serde_json::from_slice(bytes).unwrap();
            assert_eq!(opened.payload_type, IN_TOTO);
            assert_eq!(opened.payload.as_bytes(), envelope.payload);
            let keyid = host.fingerprint(HashAlg::Sha256).to_string();
            assert_eq!(opened.signature.keyid.as_str(), keyid);
            let sig = SshSig::from_pem(opened.signature.sig.as_bytes()).unwrap();
            host.verify(NAMESPACE, &opened.pae(), &sig).unwrap();
            assert_eq!(envelope.digest(), Digest::of(bytes));
        }
    }
}

/// An entry that is no DSSE envelope leaves the proof unread, saying what the
/// entry lacks.
#[test]
fn proof_with_an_entry_that_is_no_dsse_envelope_does_not_read() {
    let mut written: Value = serde_json::from_slice(&kept("proof.json")).unwrap();
    let other = br#"{"payload_type":"application/vnd.in-toto+json","payload":[],"signatures":[]}"#;
    written["claims"][0] = json!(STANDARD.encode(other));
    let not = serde_json::from_value::<Proof>(written).unwrap_err();
    let words = not.to_string();
    assert!(words.contains("an envelope that does not read"), "{words}");
}

/// A key of the reader's list, and what it may sign now.
struct Listed {
    key: PublicKey,
    builds: bool,
    moves: bool,
    ended: bool,
}

/// What of `case` does not hold, read as the guide's rules tell a reader in
/// any language, with nothing of timber's own check.
fn faults(proof: &Proof, keys: &[Listed], reader: &Value, case: &Value) -> Vec<String> {
    let from = case["from"].as_str();
    let mut faults = Vec::new();
    let mut fault = |holds: bool, what: &str| {
        if !holds && !faults.iter().any(|named| named == what) {
            faults.push(what.to_string());
        }
    };
    let repository = reader["repository"].as_str().unwrap();
    let statement =
        |envelope: &Envelope| -> Value { serde_json::from_slice(&envelope.payload).unwrap() };

    // Each entry's signature.
    let made_by = |envelope: &Envelope| {
        let mut keys = keys.iter();
        keys.find(|listed| verifies(envelope, &listed.key, NAMESPACE))
    };
    for envelope in &proof.claims {
        let key = made_by(envelope);
        fault(key.is_some(), "key");
        fault(key.is_none_or(|key| key.builds), "what a key may sign");
    }
    for envelope in &proof.moves {
        let key = made_by(envelope);
        fault(key.is_some(), "key");
        fault(key.is_none_or(|key| key.moves), "what a key may sign");
    }
    let key = made_by(proof.moves.last().unwrap());
    fault(key.is_none_or(|key| !key.ended), "a key's time");

    // The index, and the manifests that it names.
    let (held, bytes) = proof.indexes.first_key_value().unwrap();
    let whole = Digest::of(&bytes.0) == *held;
    fault(whole, "index");
    let mut subjects: Vec<String> = Vec::new();
    if whole {
        let index: Value = serde_json::from_slice(&bytes.0).unwrap();
        for named in index["manifests"].as_array().unwrap() {
            let digest = named["digest"].as_str().unwrap();
            let mut manifests = proof.manifests.iter();
            let manifest = manifests.find(|(held, _)| held.as_str() == digest);
            fault(
                manifest.is_some_and(|(held, bytes)| Digest::of(&bytes.0) == *held),
                "manifest",
            );
            let ecosystem = &named["annotations"]["dev.timber.ecosystem"];
            fault(ecosystem == "file" || ecosystem == "notes", "file");
            subjects.push(digest.trim_start_matches("sha256:").to_string());
        }
        fault(subjects.len() == proof.manifests.len(), "manifest");
    }

    // The moves: the last one's names, and the chain.
    let moves: Vec<Value> = proof.moves.iter().map(statement).collect();
    let last = moves.last().unwrap();
    let is_move = last["predicateType"] == "https://timber.dev/claim/promotion/v1";
    fault(is_move, "type");
    let last = &last["predicate"];
    fault(last["repository"] == repository, "repository");
    fault(last["component"] == reader["component"], "component");
    fault(last["channel"] == reader["channel"], "channel");
    fault(last["to"]["index"] == held.as_str(), "last");
    for (before, after) in proof.moves.iter().zip(&moves[1..]) {
        let predecessor = &after["predicate"]["predecessor"];
        fault(*predecessor == before.digest().as_str(), "moves");
    }
    let earlier = case["earlier"].as_array().unwrap();
    let mut renamed = false;
    for before in &moves[..moves.len() - 1] {
        let named = &before["predicate"]["repository"];
        renamed |= named == repository;
        fault(
            named == repository || (!renamed && earlier.contains(named)),
            "an earlier move's repository",
        );
    }
    // By the signed payload, never by the bytes around it.
    let mut taken = proof
        .moves
        .iter()
        .map(|envelope| Digest::of(&envelope.payload));
    let holds = |from: &str| taken.any(|digest| digest.as_str() == from);
    fault(from.is_none_or(holds), "the move last taken");

    // Each file's build record, and the result that it carries.
    for subject in subjects {
        let mut records = proof.claims.iter().map(statement);
        let record = records.find(|record| {
            let mut about = record["subject"].as_array().unwrap().iter();
            about.any(|about| about["digest"]["sha256"] == subject.as_str())
        });
        let Some(record) = record else {
            fault(false, "build record");
            continue;
        };
        let definition = &record["predicate"]["buildDefinition"];
        let of = &definition["externalParameters"]["component"];
        fault(*of == reader["component"], "component");
        let source = definition["resolvedDependencies"][0]["uri"]
            .as_str()
            .unwrap();
        let named = source.strip_prefix("git+").unwrap().split_once('@');
        fault(named.unwrap().0 == repository, "repository");
        let queue = allowed("queue", RESULT_NAMESPACE);
        let build = &record["predicate"]["runDetails"]["metadata"]["invocationId"];
        let carried = &record["predicate"]["runDetails"]["byproducts"];
        for result in carried.as_array().unwrap() {
            let result = STANDARD.decode(result["content"].as_str().unwrap());
            let result = Envelope::read(&result.unwrap()).unwrap();
            fault(verifies(&result, &queue, RESULT_NAMESPACE), "key");
            let result = statement(&result);
            let mut ran = result["subject"].as_array().unwrap().iter();
            let ran = ran.find(|check| check["name"] == "shop:test@x86_64-linux");
            fault(
                ran.unwrap()["digest"]["sha256"] == *build,
                "a result's build",
            );
            let run = &result["predicate"];
            let entries = run["configuration"].as_array().unwrap();
            let executor = entries.iter().find(|entry| entry["name"] == "executor");
            let named = &executor.unwrap()["annotations"]["repository"];
            fault(*named == repository, "a result's repository");
            let passed = run["passedTests"].as_array().unwrap();
            let passed = passed.iter().any(|check| check == "shop:test@x86_64-linux");
            fault(run["result"] == "PASSED" && passed, "test");
        }
    }
    faults
}

/// Each case that keys signed is right, or wrong in the one thing that
/// `cases.json` says. A version of another repository carries that one's
/// result too.
#[test]
fn proof_cases_are_wrong_in_one_thing_each() {
    let cases: Value = serde_json::from_slice(&kept("cases/cases.json")).unwrap();
    let ended = format!("{NAMESPACE}\",valid-before=\"20261201Z");
    let keys = [
        ("host", NAMESPACE, true, true),
        ("ada", NAMESPACE, false, true),
        ("builder", NAMESPACE, true, false),
        ("former", &ended, false, true),
    ]
    .map(|(signer, namespace, builds, moves)| Listed {
        key: allowed(signer, namespace),
        builds,
        moves,
        ended: signer == "former",
    });
    let reader = &cases["reader"];
    let told: Vec<(&str, Vec<String>)> = cases["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["sigstore"].is_null())
        .map(|case| {
            let file = format!("cases/{}", case["proof"].as_str().unwrap());
            let proof: Proof = serde_json::from_slice(&kept(&file)).unwrap();
            let faults = faults(&proof, &keys, reader, case);
            assert_eq!(faults.is_empty(), case["wrong"].is_null(), "{case}");
            let last = Digest::of(&proof.moves.last().unwrap().payload);
            let remembers = faults.is_empty().then_some(last);
            assert_eq!(case["move"], json!(remembers), "{case}");
            (case["case"].as_str().unwrap(), faults)
        })
        .collect();
    let expected = [
        ("one-file", vec![]),
        ("going-back", vec![]),
        ("wrong-key", vec!["key".to_string()]),
        (
            "another-repository",
            vec![
                "repository".to_string(),
                "a result's repository".to_string(),
            ],
        ),
        (
            "another-repositorys-result",
            vec!["a result's repository".to_string()],
        ),
        ("a-failed-test", vec!["test".to_string()]),
        ("a-move-of-another-channel", vec!["channel".to_string()]),
        ("a-last-move-to-another-index", vec!["last".to_string()]),
        ("a-gap-in-the-moves", vec!["moves".to_string()]),
        ("a-changed-index", vec!["index".to_string()]),
        ("a-changed-manifest", vec!["manifest".to_string()]),
        ("a-missing-manifest", vec!["manifest".to_string()]),
        ("an-old-file-again", vec!["the move last taken".to_string()]),
        (
            "an-old-file-after-going-back",
            vec!["the move last taken".to_string()],
        ),
        ("an-ended-key", vec!["a key's time".to_string()]),
        (
            "a-build-key-that-moves",
            vec!["what a key may sign".to_string()],
        ),
        (
            "a-result-of-another-build",
            vec!["a result's build".to_string()],
        ),
        ("a-new-address", vec![]),
        (
            "a-new-address-not-given",
            vec!["an earlier move's repository".to_string()],
        ),
        ("an-altered-last-envelope", vec![]),
    ];
    assert_eq!(told, expected);
    // The next proof holds the move of the altered envelope as it was signed.
    let named = |name: &str| {
        let mut cases = cases["cases"].as_array().unwrap().iter();
        cases.find(|case| case["case"] == name).unwrap()
    };
    let altered = named("an-altered-last-envelope");
    assert_eq!(altered["move"], named("going-back")["from"]);
}

/// The policy of the cases' reader is one that this timber reads, and `beta`
/// is moved by the three keys and the workflow that it lists for it.
#[test]
fn proof_cases_policy_reads() {
    let revision = Revision::new("4f2a9c1d5e6b7a8f9012345678901234567890ab");
    let policy = Parsed::new(
        ReadFrom::Revision(revision),
        Givens::shipped().unwrap(),
        Some(kept("cases/policy.toml")),
        &|_| Ok(None),
    )
    .unwrap();
    let beta = ChannelId::new(Some(ComponentName::new("shop")), ChannelName::new("beta"));
    let required = policy.policy_for(&Audience::Channel(beta)).unwrap();
    let mut movers: Vec<&str> = required
        .promoted_by()
        .iter()
        .map(|signer| signer.id.as_str())
        .collect();
    movers.sort_unstable();
    assert_eq!(movers, ["ada", "ci", "former", "host"]);
}

/// The type of each statement of the example, which a reader tells the records
/// by.
#[test]
fn proof_example_names_the_type_of_each_record() {
    let proof: Proof = serde_json::from_slice(&kept("proof.json")).unwrap();
    let types: Vec<String> = proof
        .claims
        .iter()
        .chain(&proof.moves)
        .map(|envelope| {
            let statement: Value = serde_json::from_slice(&envelope.payload).unwrap();
            statement["predicateType"].as_str().unwrap().to_string()
        })
        .collect();
    let record = "https://slsa.dev/provenance/v1";
    let moved = "https://timber.dev/claim/promotion/v1";
    let expected = [
        "https://in-toto.io/attestation/link/v0.3",
        record,
        record,
        "https://in-toto.io/attestation/test-result/v0.1",
        record,
        moved,
        moved,
    ];
    assert_eq!(types, expected);
}
