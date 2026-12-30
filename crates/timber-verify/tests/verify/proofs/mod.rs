//! The example of a version's proof that the site's guide to targets shows,
//! which whoever builds a deploy tool reads a proof by, and the cases that
//! they test their tool by: each kept file is the one that [`made`] makes,
//! byte for byte, and what the guide says of it holds. `cargo run -p timber-verify --example version_proof` writes the
//! files again.

use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use p256::ecdsa::signature::Verifier as _;
use p256::ecdsa::{Signature, VerifyingKey};
use p256::pkcs8::DecodePublicKey as _;
use serde_json::{json, Value};
use sigstore_types::DsseEnvelope;
use ssh_key::{HashAlg, PublicKey, SshSig};
use timber_seams::once::two_ways;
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

/// A public key of the reader's own, by which algorithm it signs.
enum Public {
    Ssh(PublicKey, &'static str),
    P256(VerifyingKey),
}

/// A key of the reader's list, and what it may sign now.
struct Listed {
    key: Public,
    builds: bool,
    moves: bool,
    /// The checks whose results it may sign, and whether it may sign a test.
    checks: &'static [&'static str],
    tests: bool,
    /// When its time was over, in the form of a move's `at`; none where it
    /// is not over yet.
    ended: Option<&'static str>,
}

const BEFORE_THE_MOVE: &str = "2026-12-01T00:00:00Z";
const AFTER_THE_MOVE: &str = "2026-12-25T00:00:00Z";

impl Listed {
    /// Whether its key signed `envelope`, which has that one signature alone.
    fn made(&self, envelope: &Envelope) -> bool {
        let Some(signature) = envelope.sole() else {
            return false;
        };
        match &self.key {
            Public::Ssh(key, namespace) => {
                let sig = SshSig::from_pem(&signature.sig);
                let signed = pae(&envelope.payload_type, &envelope.payload);
                sig.is_ok_and(|sig| key.verify(namespace, &signed, &sig).is_ok())
            }
            Public::P256(key) => {
                let sig = Signature::from_der(&signature.sig);
                let signed = pae(&envelope.payload_type, &envelope.payload);
                sig.is_ok_and(|sig| key.verify(&signed, &sig).is_ok())
            }
        }
    }
}

/// The keys that the policy `file` of the cases lists, each with what it may
/// sign.
fn listed(file: &str) -> Vec<Listed> {
    const TEST: &[&str] = &["shop:test"];
    let ssh = |signer: &str, namespace: &'static str, ended: Option<&'static str>| {
        let line = match ended {
            Some(ended) => {
                let day = ended.replace('-', "").replace("T00:00:00", "");
                format!("{namespace}\",valid-before=\"{day}")
            }
            None => namespace.to_string(),
        };
        Listed {
            key: Public::Ssh(allowed(signer, &line), namespace),
            builds: false,
            moves: false,
            checks: &[],
            tests: false,
            ended,
        }
    };
    let queue = Listed {
        checks: TEST,
        ..ssh("queue", RESULT_NAMESPACE, None)
    };
    // A person whom the ledger tells has no key in the reader's file.
    if [
        "computer.toml",
        "a-person.toml",
        "asks-for-a-persons-test.toml",
    ]
    .contains(&file)
    {
        let host = Listed {
            builds: true,
            moves: true,
            ..ssh("host", NAMESPACE, None)
        };
        return vec![host, queue];
    }
    let service = |name: &str| {
        let pem = String::from_utf8(kept(&format!("cases/{name}.pem"))).unwrap();
        Listed {
            key: Public::P256(VerifyingKey::from_public_key_pem(&pem).unwrap()),
            ..ssh("host", NAMESPACE, None)
        }
    };
    if file.starts_with("key-service") {
        let versions = Listed {
            builds: true,
            moves: true,
            ..service("acme-versions")
        };
        let versions_before = Listed {
            builds: true,
            moves: true,
            ended: Some(AFTER_THE_MOVE),
            ..service("acme-versions-before")
        };
        let checks = Listed {
            checks: TEST,
            ..service("acme-checks")
        };
        let ada = Listed {
            moves: true,
            ..ssh("ada", NAMESPACE, None)
        };
        return vec![versions, versions_before, checks, queue, ada];
    }
    let host = Listed {
        builds: true,
        moves: true,
        tests: file == "asks-for-a-test.toml",
        ..ssh("host", NAMESPACE, None)
    };
    let mover = |signer, ended| Listed {
        moves: true,
        ..ssh(signer, NAMESPACE, ended)
    };
    let builder = Listed {
        builds: true,
        ..ssh("builder", NAMESPACE, None)
    };
    let former_queue = |signer, ended| Listed {
        checks: TEST,
        ..ssh(signer, RESULT_NAMESPACE, Some(ended))
    };
    let linter = Listed {
        checks: &["shop:lint"],
        ..ssh("linter", RESULT_NAMESPACE, None)
    };
    let former = mover("former", Some(BEFORE_THE_MOVE));
    let others = [mover("ada", None), former, builder];
    let old_queue = former_queue("old-queue", AFTER_THE_MOVE);
    let older_queue = former_queue("older-queue", BEFORE_THE_MOVE);
    let results = [queue, old_queue, older_queue, linter];
    [host].into_iter().chain(others).chain(results).collect()
}

/// The one key of the public file `file`, which its reader takes for builds and
/// moves and no result of a check.
fn one_signer(file: &str) -> Vec<Listed> {
    let text = String::from_utf8(kept(&format!("cases/{file}"))).unwrap();
    let key = match file.ends_with(".pub") {
        true => Public::Ssh(PublicKey::from_openssh(text.trim()).unwrap(), NAMESPACE),
        false => Public::P256(VerifyingKey::from_public_key_pem(&text).unwrap()),
    };
    vec![Listed {
        key,
        builds: true,
        moves: true,
        checks: &[],
        tests: false,
        ended: None,
    }]
}

/// The faults of a proof, each once.
#[derive(Default)]
struct Faults(Vec<String>);

impl Faults {
    fn unless(&mut self, holds: bool, what: &str) {
        if !holds && !self.0.iter().any(|named| named == what) {
            self.0.push(what.to_string());
        }
    }
}

/// What of the proof `written` does not hold for `case`, read as the guide's
/// rules tell a reader in any language, with nothing of timber's own check.
fn faults(written: &[u8], keys: &[Listed], reader: &Value, case: &Value) -> Vec<String> {
    let mut faults = Faults::default();
    // The form: no member stands twice, in the file, in an envelope or in what
    // one signed.
    let file: Value = serde_json::from_slice(written).unwrap();
    let mut texts = vec![written.to_vec()];
    texts.extend(["claims", "moves"].iter().flat_map(|of| entries(&file, of)));
    if texts.iter().any(|text| two_ways(text).is_some()) {
        return vec!["a member that stands twice".into()];
    }
    let proof: Proof = serde_json::from_slice(written).unwrap();
    // An entry of another payload type is passed over.
    let is_statement = |envelope: &&Envelope| envelope.payload_type == IN_TOTO;
    let claims: Vec<&Envelope> = proof.claims.iter().filter(is_statement).collect();
    for envelope in claims.iter().copied().chain(&proof.moves) {
        let once = two_ways(&envelope.payload).is_none();
        faults.unless(once, "a member that stands twice");
    }

    let repository = &reader["repository"];
    let statement =
        |envelope: &Envelope| -> Value { serde_json::from_slice(&envelope.payload).unwrap() };
    let made_by = |envelope: &Envelope| keys.iter().find(|listed| listed.made(envelope));

    // The last move's signature. The chain holds those before it.
    let key = made_by(proof.moves.last().unwrap());
    faults.unless(key.is_some(), "key");
    faults.unless(key.is_none_or(|key| key.moves), "what a key may sign");
    faults.unless(key.is_none_or(|key| key.ended.is_none()), "a key's time");

    // The index, and the manifests that it names.
    let (held, bytes) = proof.indexes.first_key_value().unwrap();
    let whole = Digest::of(&bytes.0) == *held;
    faults.unless(whole, "index");
    let index: Value = serde_json::from_slice(&bytes.0).unwrap();
    let commit = &index["annotations"]["org.opencontainers.image.revision"];
    let mut subjects: Vec<String> = Vec::new();
    let mut files = std::collections::BTreeSet::new();
    if whole {
        for named in index["manifests"].as_array().unwrap() {
            let digest = named["digest"].as_str().unwrap();
            let mut manifests = proof.manifests.iter();
            let manifest = manifests.find(|(held, _)| held.as_str() == digest);
            faults.unless(
                manifest.is_some_and(|(held, bytes)| Digest::of(&bytes.0) == *held),
                "manifest",
            );
            let ecosystem = &named["annotations"]["dev.timber.ecosystem"];
            faults.unless(ecosystem == "file" || ecosystem == "notes", "file");
            let name = &named["annotations"]["dev.timber.name"];
            let once = files.insert((ecosystem.to_string(), name.to_string()));
            faults.unless(once, "two files of one name");
            // What the reader was given under that name has the bytes that the
            // manifest names.
            if let (Some(given), Some((_, bytes))) = (case["files"].as_object(), manifest) {
                let manifest: Value = serde_json::from_slice(&bytes.0).unwrap();
                let sha = manifest["layers"][0]["digest"].as_str().unwrap();
                let held = given.get(name.as_str().unwrap());
                let is_it =
                    held.is_none_or(|held| format!("sha256:{}", held.as_str().unwrap()) == sha);
                faults.unless(is_it, "a file's name");
            }
            subjects.push(digest.trim_start_matches("sha256:").to_string());
        }
        faults.unless(subjects.len() == proof.manifests.len(), "manifest");
        for given in case["files"].as_object().into_iter().flat_map(|f| f.keys()) {
            let named = files
                .iter()
                .any(|(_, name)| serde_json::from_str::<String>(name).unwrap() == *given);
            faults.unless(named, "a file that the version lacks");
        }
    }

    // The moves: the last one's names, and the chain.
    let moves: Vec<Value> = proof.moves.iter().map(statement).collect();
    let last = moves.last().unwrap();
    let is_move = last["predicateType"] == "https://timber.dev/claim/promotion/v1";
    faults.unless(is_move, "type");
    let last = &last["predicate"];
    faults.unless(last["repository"] == *repository, "repository");
    faults.unless(last["component"] == reader["component"], "component");
    faults.unless(last["channel"] == reader["channel"], "channel");
    faults.unless(last["to"]["index"] == held.as_str(), "last");
    let its_commit = last["revision"] == *commit || last["to"]["index"] != held.as_str();
    faults.unless(its_commit, "the move's commit");
    for (before, after) in proof.moves.iter().zip(&moves[1..]) {
        let predecessor = &after["predicate"]["predecessor"];
        faults.unless(*predecessor == before.digest().as_str(), "moves");
    }
    if let ([.., before, _], [.., envelope, _]) = (&moves[..], &proof.moves[..]) {
        let follows = last["predecessor"] == envelope.digest().as_str();
        let went_from = last["from"] == before["predicate"]["to"];
        faults.unless(went_from || !follows, "the version before");
    }
    for before in &moves[..moves.len() - 1] {
        let of_the_reader = before["predicate"]["repository"] == *repository;
        faults.unless(of_the_reader, "an earlier move's repository");
    }
    // By the signed payload, never by the bytes around it.
    let mut taken = proof
        .moves
        .iter()
        .map(|envelope| Digest::of(&envelope.payload));
    let holds = |from: &str| taken.any(|digest| digest.as_str() == from);
    let from = case["from"].as_str();
    faults.unless(from.is_none_or(holds), "the move last taken");

    // A move that a key which stands signed says what counted then: what it
    // names, by a key whose time was not over by the time of that move.
    let stands = |key: &Listed, record: &Envelope| {
        let mut claims = last["policy"]["claims"].as_array().unwrap().iter();
        let counted = claims.any(|claim| claim == record.digest().as_str());
        let at = last["at"].as_str().unwrap();
        key.ended.is_none_or(|ended| counted && ended > at)
    };

    // Each file's build record, and the result that it carries.
    for subject in subjects {
        let about_it = |record: &Value| {
            let mut about = record["subject"].as_array().unwrap().iter();
            about.any(|about| about["digest"]["sha256"] == subject.as_str())
        };
        let mut records = claims
            .iter()
            .map(|envelope| (*envelope, statement(envelope)));
        let record = records.find(|(_, record)| {
            let build = &record["predicate"]["buildDefinition"]["buildType"];
            about_it(record) && *build == "https://timber.dev/build/output/v1"
        });
        let Some((envelope, record)) = record else {
            faults.unless(false, "build record");
            continue;
        };
        let key = made_by(envelope);
        faults.unless(key.is_some(), "key");
        faults.unless(key.is_none_or(|key| key.builds), "what a key may sign");
        let stood = key.is_none_or(|key| stands(key, envelope));
        faults.unless(stood, "a build's key's time");
        let definition = &record["predicate"]["buildDefinition"];
        let of = &definition["externalParameters"]["component"];
        faults.unless(*of == reader["component"], "component");
        let source = &definition["resolvedDependencies"][0];
        let named = source["uri"].as_str().unwrap();
        let named = named.strip_prefix("git+").unwrap().split_once('@');
        faults.unless(named.unwrap().0 == *repository, "repository");
        let its_commit = source["digest"]["gitCommit"] == *commit;
        faults.unless(its_commit, "a build's commit");
        let build = &record["predicate"]["runDetails"]["metadata"]["invocationId"];
        // Who names one signer asks for no check's result.
        if case["policy"].is_null() {
            continue;
        }
        let carried = &record["predicate"]["runDetails"]["byproducts"];
        let carried = carried.as_array().map_or(&[][..], Vec::as_slice);
        faults.unless(!carried.is_empty(), "test");
        for beside in carried {
            let result = STANDARD.decode(beside["content"].as_str().unwrap());
            let result = Envelope::read(&result.unwrap()).unwrap();
            let mut of_results = keys.iter();
            let key = of_results.find(|key| key.checks.contains(&"shop:test") && key.made(&result));
            faults.unless(key.is_some(), "a result's key");
            let stood = key.is_none_or(|key| stands(key, &result));
            faults.unless(stood, "a result's key's time");
            let result = statement(&result);
            let mut ran = result["subject"].as_array().unwrap().iter();
            let ran = ran.find(|check| check["name"] == "shop:test@x86_64-linux");
            faults.unless(
                ran.unwrap()["digest"]["sha256"] == *build,
                "a result's build",
            );
            let run = &result["predicate"];
            let configuration = run["configuration"].as_array().unwrap();
            let executor = configuration
                .iter()
                .find(|entry| entry["name"] == "executor");
            let named = &executor.unwrap()["annotations"]["repository"];
            faults.unless(*named == *repository, "a result's repository");
            let passed = run["passedTests"].as_array().unwrap();
            let passed = passed.iter().any(|check| check == "shop:test@x86_64-linux");
            faults.unless(passed, "test");
            // The words beside a pass say the same as it does.
            let words = &beside["annotations"];
            let said = beside["name"] == "shop:test"
                && words["build"] == *build
                && words["result"] == "PASSED";
            faults.unless(said, "the words beside a result");
        }

        // The test of it, where the reader asks for one.
        let policy = case["policy"].as_str().unwrap();
        if policy.starts_with("asks-for-") {
            let tests = claims.iter().filter(|envelope| {
                let test = statement(envelope);
                let key = made_by(envelope);
                about_it(&test)
                    && test["predicateType"] == "https://in-toto.io/attestation/test-result/v0.1"
                    && test["predicate"]["result"] == "PASSED"
                    && key.is_some_and(|key| key.tests && stands(key, envelope))
            });
            let tests: Vec<Value> = tests.map(|envelope| statement(envelope)).collect();
            faults.unless(!tests.is_empty(), "a test's key");
            if tests.is_empty() {
                continue;
            }
            // Whether an entry of that name in one of them holds what is asked.
            let any = |name: &str, holds: &dyn Fn(&Value) -> bool| {
                tests.iter().any(|test| {
                    let configuration = test["predicate"]["configuration"].as_array();
                    let mut entries = configuration.unwrap().iter();
                    holds(entries.find(|entry| entry["name"] == name).unwrap())
                })
            };
            let its = |entry: &Value| entry["annotations"]["repository"] == *repository;
            faults.unless(any("executor", &its), "a test's repository");
            let its = |entry: &Value| entry["digest"]["gitCommit"] == *commit;
            faults.unless(any("source", &its), "a test's commit");
            let its = |entry: &Value| entry["annotations"]["component"] == reader["component"];
            faults.unless(any("source", &its), "a test's component");
        }
    }
    faults.0
}

/// Each case that keys signed is right, or wrong in the one thing that
/// `cases.json` says. A version of another repository carries that one's
/// result too.
#[test]
fn proof_cases_are_wrong_in_one_thing_each() {
    let cases: Value = serde_json::from_slice(&kept("cases/cases.json")).unwrap();
    let reader = &cases["reader"];
    let told: Vec<(&str, Vec<String>)> = cases["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["sigstore"].is_null())
        .map(|case| {
            let written = kept(&format!("cases/{}", case["proof"].as_str().unwrap()));
            let keys = match case["signer"].as_str() {
                Some(signer) => one_signer(signer),
                None => listed(case["policy"].as_str().unwrap()),
            };
            let faults = faults(&written, &keys, reader, case);
            assert_eq!(faults.is_empty(), case["wrong"].is_null(), "{case}");
            let remembers = faults.is_empty().then(|| {
                let proof: Proof = serde_json::from_slice(&written).unwrap();
                Digest::of(&proof.moves.last().unwrap().payload)
            });
            assert_eq!(case["move"], json!(remembers), "{case}");
            (case["case"].as_str().unwrap(), faults)
        })
        .collect();
    let expected: Vec<(&str, Vec<String>)> = [
        ("one-file", &[][..]),
        ("applied-again", &[]),
        ("a-deploy-that-failed-after-its-move-was-saved", &[]),
        ("going-back", &[]),
        ("a-release-after-going-back", &[]),
        ("wrong-key", &["key"]),
        (
            "another-repository",
            &["repository", "a result's repository"],
        ),
        ("another-repositorys-result", &["a result's repository"]),
        ("a-failed-test", &["test"]),
        ("a-pass-beside-another-checks-failure", &[]),
        ("a-move-of-another-channel", &["channel"]),
        ("a-last-move-to-another-index", &["last"]),
        ("a-gap-in-the-moves", &["moves"]),
        ("a-changed-index", &["index"]),
        ("two-files-with-their-names-swapped", &["index"]),
        ("two-files", &[]),
        ("files-under-each-others-names", &["a file's name"]),
        ("two-files-of-one-name", &["two files of one name"]),
        ("a-changed-manifest", &["manifest"]),
        ("a-missing-manifest", &["manifest"]),
        ("an-old-file-again", &["the move last taken"]),
        ("an-old-file-after-going-back", &["the move last taken"]),
        ("an-ended-key", &["a key's time"]),
        ("a-build-key-that-moves", &["what a key may sign"]),
        ("a-result-of-another-build", &["a result's build"]),
        ("an-old-pass-beside-a-new-build", &["test"]),
        ("a-result-by-the-builds-key", &["a result's key"]),
        ("a-result-by-another-checks-key", &["a result's key"]),
        ("a-result-by-an-ended-key", &["a result's key's time"]),
        ("a-result-that-counted-before-its-key-ended", &[]),
        (
            "a-result-whose-key-ended-before-the-move",
            &["a result's key's time"],
        ),
        ("a-build-of-another-commit", &["a build's commit"]),
        ("a-move-of-another-commit", &["the move's commit"]),
        ("another-tools-record", &[]),
        ("a-record-of-another-file", &["build record"]),
        ("an-entry-of-another-type", &[]),
        ("a-test", &[]),
        ("a-test-of-no-repository", &["a test's repository"]),
        ("a-test-of-another-commit", &["a test's commit"]),
        (
            "a-member-twice-in-the-file",
            &["a member that stands twice"],
        ),
        (
            "a-member-twice-in-an-envelope",
            &["a member that stands twice"],
        ),
        (
            "a-member-twice-in-a-payload",
            &["a member that stands twice"],
        ),
        ("a-new-address", &[]),
        (
            "a-move-of-the-earlier-address",
            &["an earlier move's repository"],
        ),
        ("an-altered-last-envelope", &[]),
        ("an-earlier-move-by-a-key-off-the-list", &[]),
        ("a-move-from-another-version", &["the version before"]),
        ("signed-by-a-key-service", &[]),
        ("a-key-whose-word-is-not-taken", &[]),
        ("signed-by-another-key-service", &["key"]),
        ("one-signer-by-a-key-in-pem", &[]),
        ("one-signer-by-an-ssh-key", &[]),
        ("one-signer-who-signed-nothing", &["key"]),
        ("a-download", &[]),
        ("a-changed-download", &["a file's name"]),
        (
            "a-download-that-the-version-lacks",
            &["a file that the version lacks"],
        ),
        ("a-key-service-and-a-computer", &[]),
        ("signed-by-a-computer", &[]),
        ("a-move-in-a-persons-name", &["key"]),
        ("a-move-by-a-key-that-nobody-lists", &["key"]),
        ("a-test-by-a-person", &[]),
        ("a-persons-test-that-the-reader-asks-for", &["a test's key"]),
        ("a-persons-way-back", &[]),
        ("a-publish-after-a-persons-way-back", &[]),
        ("a-build-by-an-ended-key", &["a build's key's time"]),
        ("a-build-that-counted-before-its-key-ended", &[]),
    ]
    .into_iter()
    .map(|(case, faults)| (case, faults.iter().map(|fault| fault.to_string()).collect()))
    .collect();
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
/// is moved by the three keys and the workflow that it lists for it. A
/// repository's own policy lists no key by a file.
#[test]
fn proof_cases_policy_reads() {
    let read = |from: ReadFrom, file: &str| {
        Parsed::new(
            from,
            Givens::shipped().unwrap(),
            Some(kept(&format!("cases/{file}"))),
            &|path| Ok(Some(kept(&format!("cases/{path}")))),
        )
    };
    let revision = Revision::new("4f2a9c1d5e6b7a8f9012345678901234567890ab");
    let in_a_repository = || ReadFrom::Revision(revision.clone());
    let policy = read(in_a_repository(), "policy.toml").unwrap();
    let beta = ChannelId::new(Some(ComponentName::new("shop")), ChannelName::new("beta"));
    let required = policy.policy_for(&Audience::Channel(beta)).unwrap();
    let mut movers: Vec<&str> = required
        .promoted_by()
        .iter()
        .map(|signer| signer.id.as_str())
        .collect();
    movers.sort_unstable();
    assert_eq!(movers, ["ada", "ci", "former", "host"]);

    for file in ["key-service.toml", "key-service-with-no-word.toml"] {
        let not = read(in_a_repository(), file).err().unwrap().to_string();
        assert!(
            not.contains("names public_key") && not.contains("by its ARN"),
            "{not}"
        );
        read(ReadFrom::Reader(file.into()), file).unwrap();
    }
    for file in [
        "computer.toml",
        "a-person.toml",
        "asks-for-a-persons-test.toml",
    ] {
        read(ReadFrom::Reader(file.into()), file).unwrap();
    }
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
