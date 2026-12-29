//! The example of a version's proof, made anew with the same bytes each
//! time: `acme/shop` published `shop` 1.0.0 and then 1.1.0, each with two
//! files, and its channel `beta` moved to each. The proof is the one of
//! 1.1.0 for an installation that runs 1.0.0. Beside it are the cases, right
//! and wrong ([`cases`]), that a deploy tool in any language is tested by.
//!
//! Each record is in the form that stays: DSSE's own envelope, the public
//! catalogue's types, `https://timber.dev/claim/` for each kind of timber's
//! own, each time as text, and the store's names `dev.timber.`, which timber
//! reads and does not write yet.
//!
//! Its keys are made in memory of the bytes below, which anyone can read, so
//! they are no credential and nothing trusts them
//! (no-credential-in-the-repository), and an Ed25519 signature of one text is
//! always the same.

use std::collections::BTreeMap;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::{json, Value};
use ssh_key::private::Ed25519Keypair;
use ssh_key::{HashAlg, LineEnding, PrivateKey};
use timber_fakes::form::{payload, ran, Form};
use timber_seams::proof::Bytes;
use timber_seams::{
    canonical, catalogue, Asker, BuildId, Cause, ChannelName, Check, Claim, ClaimKind,
    ComponentName, Digest, Ecosystem, EcosystemName, Envelope, Executor, Link, Moved, Outcome,
    OutputName, Promotion, Proof, Revision, Satisfied, Seam, Signature, SignerId, Suite,
    TestOutcome, TestResult, Version, IN_TOTO, NOTES,
};
use timber_verify::index::{Descriptor, ImageIndex, Names, IMAGE_INDEX, REVISION, VERSION};
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE, RESULT_NAMESPACE};
use timber_verify::provenance::{Carried, Found, MadeBy, Provenance};

/// The folder that holds the example, in the site's public files, seen from
/// this crate's.
pub const KEPT: &str = "../../site/public/examples/version-proof";

/// Whose key signs a record, the name that its signature gives, and in which
/// SSH namespace.
struct Key {
    signer: &'static str,
    namespace: &'static str,
    seed: [u8; 32],
}

/// The host that publishes and moves the channel.
const HOST: Key = Key {
    signer: "host",
    namespace: NAMESPACE,
    seed: [1; 32],
};

/// The merge queue, which signs each check's result.
const QUEUE: Key = Key {
    signer: "queue",
    namespace: RESULT_NAMESPACE,
    seed: [2; 32],
};

/// A person, whose plain key records no touch.
const ADA: Key = Key {
    signer: "ada",
    namespace: NAMESPACE,
    seed: [3; 32],
};

/// A key that no reader trusts, under the name of one that they do.
const STRANGER: Key = Key {
    signer: "host",
    namespace: NAMESPACE,
    seed: [9; 32],
};

/// The repository that the records are of, and another whose records the
/// same host signs.
const SHOP: &str = "https://github.com/acme/shop";
const SITE: &str = "https://github.com/acme/site";

/// The files of a version of the example, and of each case.
const TWO: &[&str] = &["api.tar.gz", "web.tar.gz"];
const ONE: &[&str] = &["web.tar.gz"];

/// The commits of the versions, in their order.
const COMMITS: [&str; 3] = [
    "4f2a9c1d5e6b7a8f9012345678901234567890ab",
    "8d1e07b3c4f5a6978869504132b3c4d5e6f70819",
    "c3b2a190817263544536271809fae0d1c2b3a495",
];

/// The moment of the first move; each later one is two days after.
const FIRST: u64 = 1_797_897_600;
const TWO_DAYS: u64 = 172_800;

impl Key {
    /// The public half, as OpenSSH writes it.
    fn public(&self) -> String {
        self.private().public_key().to_openssh().unwrap()
    }

    fn private(&self) -> PrivateKey {
        PrivateKey::from(Ed25519Keypair::from_seed(&self.seed))
    }

    fn signs(&self, payload: Vec<u8>) -> Envelope {
        let key = self.private();
        let sig = key
            .sign(self.namespace, HashAlg::Sha512, &pae(IN_TOTO, &payload))
            .and_then(|sig| sig.to_pem(LineEnding::LF))
            .unwrap();
        Envelope::signed(
            IN_TOTO,
            payload,
            Signature {
                signer: SignerId::new(self.signer),
                keyid: key.fingerprint(HashAlg::Sha256).to_string(),
                sig: sig.into_bytes(),
                material: None,
            },
        )
    }

    /// The key as a line of OpenSSH's allowed signers.
    fn allowed(&self) -> String {
        let (signer, namespace) = (self.signer, self.namespace);
        format!("{signer} namespaces=\"{namespace}\" {}\n", self.public())
    }
}

/// `claim`'s statement in the form that stays, with the repository at
/// `address` and the component at their places for its kind
/// (each-claim-that-timber-signs-names-its-repository-and-its-component): a
/// build record's and a link's at the source it was made from, and a move's
/// repository in its body, under the second version of its type. A test has no
/// place for them.
fn named(address: &str, claim: &Claim) -> Vec<u8> {
    let mut statement: Value = serde_json::from_slice(&payload(claim, Form::Stays)).unwrap();
    let main = json!(format!("git+{address}@refs/heads/main"));
    let predicate = &mut statement["predicate"];
    match claim.kind {
        ClaimKind::Provenance => {
            let definition = &mut predicate["buildDefinition"];
            definition["externalParameters"]["component"] = json!("shop");
            definition["resolvedDependencies"][0]["uri"] = main;
        }
        ClaimKind::Link => {
            let source = &mut predicate["materials"][0];
            source["uri"] = main;
            source["annotations"] = json!({ "component": "shop" });
        }
        ClaimKind::Promotion => {
            predicate["body"]["repository"] = json!(address);
            statement["predicateType"] = json!(format!("{}promotion/v2", catalogue::OWN));
        }
        ClaimKind::Test => {}
        kind => unreachable!("the example holds no {kind:?}"),
    }
    canonical(&statement)
}

/// A version published: its repository's address, where a move to it goes,
/// its index's bytes, every claim beside the index and each of its artifacts,
/// and the digests of those that a policy counts.
struct Published {
    address: &'static str,
    to: Moved,
    revision: Revision,
    index: Vec<u8>,
    claims: Vec<Envelope>,
    counted: Vec<Digest>,
}

/// What a version of the repository at `address` holds: `files` alone, or, as
/// timber publishes one, their check's result in each build record, a test
/// of the last file, the version's notes and its link too.
struct Holds<'a> {
    address: &'static str,
    /// Who publishes it.
    by: By<'a>,
    files: &'static [&'static str],
    whole: bool,
}

/// The `nth` version of `shop`, 1.0.0 the first, published with what `holds`
/// says.
fn published(nth: usize, holds: &Holds<'_>) -> Published {
    let version = &format!("1.{nth}.0");
    let revision = Revision::new(COMMITS[nth]);
    let build = BuildId::new(Digest::of(format!("the inputs of {version}").as_bytes()).hex());
    let result = QUEUE.signs(ran(
        revision.as_str(),
        build.as_str(),
        &[("shop:test", Outcome::Pass)],
    ));
    let executor = Executor::open(&SignerId::new(holds.by.signer()));
    let sealed = |claim: Claim| {
        let statement = named(holds.address, &claim);
        holds.by.signs(&revision, statement)
    };

    let mut manifests = Vec::new();
    let mut records = Vec::new();
    for name in holds.files {
        let artifact = described(&mut manifests, "file", name, version);
        let carried = Carried {
            found: Found {
                seam: Seam::Landing,
                revision: revision.clone(),
                at: "the merge queue's records".into(),
            },
            check: Check::new("shop:test"),
            build: build.clone(),
            outcome: Outcome::Pass,
            signer: SignerId::new(QUEUE.signer),
            envelope: result.clone(),
        };
        let record = Provenance {
            output: OutputName::new(*name),
            ecosystem: Ecosystem::new("file"),
            name: EcosystemName::new(*name),
            version: Version::new(version),
            outcome: Outcome::Pass,
            made_by: Some(MadeBy {
                check: Check::new("shop:release"),
                from: None,
            }),
            executor: Some(executor.clone()),
            carried: holds.whole.then_some(carried).into_iter().collect(),
        };
        records.push(sealed(record.claim(
            artifact,
            revision.clone(),
            build.clone(),
        )));
    }
    let mut counted: Vec<Digest> = records.iter().map(Envelope::digest).collect();
    if holds.whole {
        counted.push(result.digest());
        let tested = TestResult {
            result: TestOutcome::Passed,
            suite: Some(Suite::new("smoke")),
            installation: None,
        };
        let last_file = manifests.last().unwrap().digest.clone();
        records.push(sealed(tested.claim(
            last_file,
            revision.clone(),
            Some(build.clone()),
        )));
        let last = nth.checked_sub(1).map(|before| format!("v1.{before}.0"));
        records.push(sealed(Claim {
            subject: described(&mut manifests, NOTES, "shop", version),
            kind: ClaimKind::Provenance,
            revision: revision.clone(),
            build: None,
            body: json!({
                "executor": executor,
                "notes": {
                    "component": "shop",
                    "version": version,
                    "last": last,
                    "commits": [revision],
                },
            }),
        }));
    }

    let repository = holds.address.trim_start_matches("https://github.com/");
    let index = canonical(&ImageIndex {
        schema_version: 2,
        media_type: IMAGE_INDEX.into(),
        artifact_type: Names::TIMBER.index.into(),
        manifests,
        annotations: annotated([
            (Names::TIMBER.component, "shop"),
            (VERSION, version),
            (REVISION, revision.as_str()),
            (Names::TIMBER.repository, repository),
        ]),
    });
    let digest = Digest::of(&index);
    let link = holds.whole.then(|| {
        let link = Link {
            index: digest.clone(),
            revision: revision.clone(),
            verdicts: vec![result.digest()],
        };
        sealed(link.claim())
    });
    Published {
        address: holds.address,
        to: Moved {
            version: Version::new(version),
            index: digest,
        },
        revision,
        index,
        claims: link.into_iter().chain(records).collect(),
        counted,
    }
}

fn annotated<const N: usize>(pairs: [(&str, &str); N]) -> BTreeMap<String, String> {
    let owned = pairs.map(|(key, value)| (key.to_string(), value.to_string()));
    BTreeMap::from(owned)
}

/// The artifact `name` of `ecosystem` at `version`, described at the end of
/// `manifests`. Answers its digest.
fn described(
    manifests: &mut Vec<Descriptor>,
    ecosystem: &str,
    name: &str,
    version: &str,
) -> Digest {
    let artifact = Digest::of(format!("{ecosystem} {name} {version}").as_bytes());
    manifests.push(Descriptor {
        media_type: "application/vnd.oci.image.manifest.v1+json".into(),
        digest: artifact.clone(),
        size: 702,
        artifact_type: Some(Names::TIMBER.artifact(ecosystem)),
        annotations: annotated([
            (Names::TIMBER.ecosystem, ecosystem),
            (Names::TIMBER.name, name),
            (VERSION, version),
        ]),
    });
    artifact
}

/// What signs a statement as a run of a workflow at a revision of main.
pub type Workflow<'a> = &'a dyn Fn(&Revision, Vec<u8>) -> Envelope;

/// Who publishes a version, or makes a move of `beta`.
#[derive(Clone, Copy)]
enum By<'a> {
    /// The version's publish, on the host that ran it.
    Publish,
    /// The version's publish, as signed by a stranger in the host's name.
    Stranger,
    /// A person.
    Ada,
    /// The version's publish, in a run of the workflow [`CI`].
    Workflow(Workflow<'a>),
}

/// The signer that the reader's policy lists by a workflow's identity.
pub const CI: &str = "ci";

impl By<'_> {
    /// The name that its signatures give.
    fn signer(&self) -> &'static str {
        match self {
            By::Publish | By::Stranger => HOST.signer,
            By::Ada => ADA.signer,
            By::Workflow(_) => CI,
        }
    }

    /// `statement` signed, at `revision` where a run signs it.
    fn signs(&self, revision: &Revision, statement: Vec<u8>) -> Envelope {
        match self {
            By::Publish => HOST.signs(statement),
            By::Stranger => STRANGER.signs(statement),
            By::Ada => ADA.signs(statement),
            By::Workflow(signs) => signs(revision, statement),
        }
    }
}

/// The chain of `beta` that moved to each of `moves` in turn.
fn chain(moves: &[(&Published, By<'_>)]) -> Vec<Envelope> {
    let mut chain: Vec<Envelope> = Vec::new();
    let mut from = None;
    let mut at = FIRST;
    for (to, by) in moves {
        let person = matches!(by, By::Ada);
        let promotion = Promotion {
            channel: ChannelName::new("beta"),
            component: ComponentName::new("shop"),
            to: to.to.clone(),
            from: from.replace(to.to.clone()),
            predecessor: chain.last().map(Envelope::digest),
            asked_by: None,
            asker: Some(if person { Asker::Person } else { Asker::Ci }),
            cause: (!person).then(|| Cause::Publish {
                revision: to.revision.clone(),
                index: to.to.index.clone(),
            }),
            executor: (!person).then(|| Executor::open(&SignerId::new(by.signer()))),
            policy: Satisfied {
                revision: to.revision.clone(),
                claims: to.counted.clone(),
            },
            at,
        };
        let statement = named(to.address, &promotion.claim(to.revision.clone()));
        chain.push(by.signs(&to.revision, statement));
        at += TWO_DAYS;
    }
    chain
}

/// The proof of `version` with `moves`.
fn proof(version: &Published, moves: Vec<Envelope>) -> Proof {
    let bytes = Bytes(version.index.clone());
    let indexes = BTreeMap::from([(version.to.index.clone(), bytes)]);
    Proof::new(indexes, version.claims.clone(), moves)
}

/// Each of `envelopes` opened, from the bytes that the proof holds.
fn entries(envelopes: &[Envelope]) -> Value {
    let entry = |envelope: &Envelope| -> Value {
        opened(serde_json::from_slice(envelope.written()).unwrap())
    };
    envelopes.iter().map(entry).collect()
}

/// `value` with each envelope in it opened: its payload the JSON that it
/// holds, and each signature the text that it is.
fn opened(value: Value) -> Value {
    let text = |bytes: &Value| {
        let bytes = STANDARD.decode(bytes.as_str().unwrap()).unwrap();
        String::from_utf8(bytes).unwrap()
    };
    match value {
        Value::Array(items) => items.into_iter().map(opened).collect(),
        Value::Object(mut members) => {
            if members.contains_key("payloadType") {
                let payload = serde_json::from_str(&text(&members["payload"])).unwrap();
                members["payload"] = payload;
                for signature in members["signatures"].as_array_mut().unwrap() {
                    signature["sig"] = json!(text(&signature["sig"]));
                }
            }
            // A result that a build record carries is a whole envelope.
            if members.get("mediaType") == Some(&json!(Names::TIMBER.envelope)) {
                let content = members["content"].as_str().unwrap();
                let envelope = STANDARD.decode(content).unwrap();
                members["content"] = serde_json::from_slice(&envelope).unwrap();
            }
            let members = members.into_iter().map(|(name, held)| (name, opened(held)));
            Value::Object(members.collect())
        }
        plain => plain,
    }
}

/// `proof` opened for a person to read, as indented JSON.
fn read(proof: &Proof) -> Vec<u8> {
    let indexes: BTreeMap<&str, Value> = proof
        .indexes
        .iter()
        .map(|(digest, bytes)| {
            let index = serde_json::from_slice(&bytes.0).unwrap();
            (digest.as_str(), index)
        })
        .collect();
    let mut read = serde_json::to_value(proof).unwrap();
    read["indexes"] = json!(indexes);
    read["claims"] = entries(&proof.claims);
    read["moves"] = entries(&proof.moves);
    pretty(&read)
}

fn pretty(value: &Value) -> Vec<u8> {
    (serde_json::to_string_pretty(value).unwrap() + "\n").into_bytes()
}

/// The policy of the cases' reader, which is theirs and no publisher's: the
/// keys that they trust, and what each may sign.
fn policy() -> String {
    format!(
        r#"# The policy of whoever reads the proofs of these cases. Each key is made for
# these files alone, and anyone can make its private half. The workflow `ci`
# signed under the root in sigstore.json, and under no public one.

[[component]]
name = "shop"
outputs = ["web.tar.gz"]
paths = ["**"]
prefix = "v"

[signers.host]
ssh = "{}"
kinds = ["provenance", "promotion"]

[signers.ci]
workflow = "https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[signers.ada]
ssh = "{}"
kinds = ["promotion"]

[acceptance]
require = [{{ kind = "provenance", signers = ["host", "ci"] }}]
"#,
        HOST.public(),
        ADA.public()
    )
}

/// The cases, each one proof of `shop` with one file and what its reader
/// gives beside it, right or wrong in one thing alone. Two cases can share a
/// file, since only its reader can tell an old one.
fn cases() -> Vec<(String, Vec<u8>)> {
    let of = |address| Holds {
        address,
        by: By::Publish,
        files: ONE,
        whole: false,
    };
    let [first, second, third] = [0, 1, 2].map(|nth| published(nth, &of(SHOP)));
    let theirs = published(0, &of(SITE));
    let publish = By::Publish;

    let one = proof(&first, chain(&[(&first, publish)]));
    let mut changed = one.clone();
    for bytes in changed.indexes.values_mut() {
        // The last digit of the file's digest, so the index names another.
        let held: ImageIndex = serde_json::from_slice(&bytes.0).unwrap();
        let hex = held.manifests[0].digest.hex().as_bytes();
        let at = bytes.0.windows(hex.len()).position(|held| held == hex);
        let digit = &mut bytes.0[at.unwrap() + hex.len() - 1];
        *digit = if *digit == b'0' { b'1' } else { b'0' };
    }
    let back = chain(&[(&first, publish), (&second, publish), (&first, By::Ada)]);
    let mut gap = chain(&[(&first, publish), (&second, publish), (&third, publish)]);
    gap.remove(1);

    let files = [
        ("one-file.json", one.clone()),
        ("going-back.json", proof(&first, back[1..].to_vec())),
        (
            "wrong-key.json",
            proof(&first, chain(&[(&first, By::Stranger)])),
        ),
        (
            "another-repository.json",
            proof(&theirs, chain(&[(&theirs, publish)])),
        ),
        ("a-gap-in-the-moves.json", proof(&third, gap)),
        ("a-changed-index.json", changed),
    ];
    // What is right is not checked by timber where a key signed it, since no
    // file shows that what a key signed landed on the governed branch.
    let case = |name: &str, file: &str, runs: Option<&Published>, wrong: Option<&str>| {
        json!({
            "case": name,
            "proof": file,
            "sigstore": null,
            "from": runs.map(|runs| &runs.to.index),
            "wrong": wrong,
            "timber": if wrong.is_some() { "refused" } else { "not_checked" },
        })
    };
    let [by_workflow, sigstore] = BY_WORKFLOW.map(|file| file.trim_start_matches("cases/"));
    let listed = json!({
        "reader": {
            "policy": "policy.toml",
            "repository": SHOP,
            "component": "shop",
            "channel": "beta",
        },
        "cases": [
            case("one-file", "one-file.json", None, None),
            case("going-back", "going-back.json", Some(&second), None),
            case(
                "wrong-key",
                "wrong-key.json",
                None,
                Some("the move names host as its signer, and another key signed it"),
            ),
            case(
                "another-repository",
                "another-repository.json",
                None,
                Some("host signed the build record and the move for https://github.com/acme/site"),
            ),
            case(
                "a-gap-in-the-moves",
                "a-gap-in-the-moves.json",
                Some(&first),
                Some("the move to 1.1.0 was taken out, and the move to 1.2.0 names it"),
            ),
            case(
                "a-changed-index",
                "a-changed-index.json",
                None,
                Some("one byte of the index was changed, so its digest is another"),
            ),
            case(
                "an-old-file-again",
                "one-file.json",
                Some(&second),
                Some("the proof of 1.0.0 is given again where 1.1.0 runs, and no move goes back"),
            ),
            {
                "case": "signed-by-a-workflow",
                "proof": by_workflow,
                "sigstore": sigstore,
                "from": null,
                "wrong": null,
                "timber": "counts",
            },
        ],
    });

    let mut kept = vec![
        ("cases/cases.json".to_string(), pretty(&listed)),
        ("cases/policy.toml".to_string(), policy().into_bytes()),
        ("one-file.opened.json".to_string(), read(&one)),
    ];
    kept.extend(files.map(|(file, proof)| (format!("cases/{file}"), canonical(&proof))));
    kept
}

/// The files of the case that a run of a workflow signed: its proof, and the
/// trusted root that it is told under. A certificate's key is made anew for
/// each signature, so these two are other bytes each time that they are made,
/// and `cargo run -p timber-command --example workflow_proof` writes them.
pub const BY_WORKFLOW: [&str; 2] = ["cases/signed-by-a-workflow.json", "cases/sigstore.json"];

/// The proof of the case that a run of a workflow signed, each record by
/// `signs`: 1.0.0 with one file, and the first move of `beta`.
#[allow(dead_code)]
pub fn by_workflow(signs: Workflow<'_>) -> Vec<u8> {
    let by = By::Workflow(signs);
    let version = published(
        0,
        &Holds {
            address: SHOP,
            by,
            files: ONE,
            whole: false,
        },
    );
    canonical(&proof(&version, chain(&[(&version, by)])))
}

/// Each kept file but those of [`BY_WORKFLOW`] by its path in [`KEPT`], with its bytes: the proof as a
/// deploy tool gets it, the same opened for a person to read, the public keys
/// that its signatures verify under, and the cases' files.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let whole = Holds {
        address: SHOP,
        by: By::Publish,
        files: TWO,
        whole: true,
    };
    let [first, second] = [0, 1].map(|nth| published(nth, &whole));
    let moves = chain(&[(&first, By::Publish), (&second, By::Publish)]);
    let proof = proof(&second, moves);
    let allowed = [HOST, QUEUE, ADA].map(|key| key.allowed()).concat();
    let mut files = vec![
        ("proof.json".to_string(), canonical(&proof)),
        ("opened.json".to_string(), read(&proof)),
        ("allowed_signers".to_string(), allowed.into_bytes()),
    ];
    files.extend(cases());
    files
}
