//! The example of a version's proof, made anew with the same bytes each
//! time: `acme/shop` published `shop` 1.0.0 and then 1.1.0, each with two
//! files, and its channel `beta` moved to each. The proof is the one of
//! 1.1.0 for an installation that runs 1.0.0.
//!
//! Its keys are made in memory of the bytes below, which anyone can read, so
//! they are no credential and nothing trusts them
//! (no-credential-in-the-repository), and an Ed25519 signature of one text is
//! always the same.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use ssh_key::private::Ed25519Keypair;
use ssh_key::{HashAlg, LineEnding, PrivateKey};
use timber_fakes::form::ran;
use timber_seams::proof::Bytes;
use timber_seams::{
    canonical, catalogue, Asker, BuildId, Cause, ChannelName, Check, Claim, ClaimKind,
    ComponentName, Digest, Ecosystem, EcosystemName, Envelope, Executor, Link, Moved, Outcome,
    OutputName, Promotion, Proof, Revision, Satisfied, Seam, Signature, SignerId, Version, IN_TOTO,
    NOTES, PREDICATES,
};
use timber_verify::index::{Descriptor, ImageIndex, Names, IMAGE_INDEX, REVISION, VERSION};
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE, RESULT_NAMESPACE};
use timber_verify::provenance::{Carried, Found, MadeBy, Provenance};

/// The folder that holds the example, in the site's public files, seen from
/// this crate's.
pub const KEPT: &str = "../../site/public/examples/version-proof";

/// Whose key signs a record, and in which SSH namespace.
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

/// The repository's address, and its main branch as a build record's source.
const ADDRESS: &str = "https://github.com/acme/shop";
const SOURCE: &str = "git+https://github.com/acme/shop@refs/heads/main";

impl Key {
    fn private(&self) -> PrivateKey {
        PrivateKey::from(Ed25519Keypair::from_seed(&self.seed))
    }

    fn signs(&self, payload: Vec<u8>) -> Envelope {
        let sig = self
            .private()
            .sign(self.namespace, HashAlg::Sha512, &pae(IN_TOTO, &payload))
            .and_then(|sig| sig.to_pem(LineEnding::LF))
            .unwrap();
        Envelope::signed(
            IN_TOTO,
            payload,
            Signature {
                signer: SignerId::new(self.signer),
                keyid: String::new(),
                sig: sig.into_bytes(),
                material: None,
            },
        )
    }

    /// The key as a line of OpenSSH's allowed signers.
    fn allowed(&self) -> String {
        let public = self.private().public_key().to_openssh().unwrap();
        format!(
            "{} namespaces=\"{}\" {public}\n",
            self.signer, self.namespace
        )
    }
}

/// `claim`'s statement with the repository and the component at their places
/// for its kind
/// (each-claim-that-timber-signs-names-its-repository-and-its-component): a
/// build record's and a link's at the source it was made from, and a move's
/// repository in its body, under the second version of its type.
fn named(mut claim: Claim) -> Vec<u8> {
    match claim.kind {
        ClaimKind::Provenance => {
            claim.body["buildDefinition"] = json!({
                "externalParameters": { "component": "shop" },
                "resolvedDependencies": [{
                    "name": catalogue::SOURCE,
                    "digest": { "gitCommit": claim.revision },
                    "uri": SOURCE,
                }],
            });
            claim.payload()
        }
        ClaimKind::Link => {
            let whole = catalogue::link(&Link::of(&claim).unwrap());
            claim.body["name"] = whole["name"].clone();
            claim.body["materials"] = whole["materials"].clone();
            let source = &mut claim.body["materials"][0];
            source["uri"] = json!(SOURCE);
            source["annotations"] = json!({ "component": "shop" });
            claim.payload()
        }
        ClaimKind::Promotion => {
            claim.body["repository"] = json!(ADDRESS);
            let before = format!("{PREDICATES}promotion/v1");
            let named = format!("{}promotion/v2", catalogue::OWN);
            let payload = String::from_utf8(claim.payload()).unwrap();
            payload.replacen(&before, &named, 1).into_bytes()
        }
        kind => unreachable!("the example holds no {kind:?}"),
    }
}

/// A version published: where a move to it goes, its index's bytes, every
/// claim beside the index and each of its artifacts, and the digests of those
/// that a policy counts.
struct Published {
    to: Moved,
    revision: Revision,
    index: Vec<u8>,
    claims: Vec<Envelope>,
    counted: Vec<Digest>,
}

/// `version` of `shop` published from the commit `revision`, after `last`.
fn published(version: &str, revision: &str, last: Option<&str>) -> Published {
    let revision = Revision::new(revision);
    let build = BuildId::new(Digest::of(format!("the inputs of {version}").as_bytes()).hex());
    let result = QUEUE.signs(ran(
        revision.as_str(),
        build.as_str(),
        &[("shop:test", Outcome::Pass)],
    ));
    let named_in = |key: &str, value: &str| (key.to_string(), value.to_string());

    let mut manifests = Vec::new();
    let mut records = Vec::new();
    for (ecosystem, name) in [
        ("file", "api.tar.gz"),
        ("file", "web.tar.gz"),
        (NOTES, "shop"),
    ] {
        let artifact = Digest::of(format!("{ecosystem} {name} {version}").as_bytes());
        manifests.push(Descriptor {
            media_type: "application/vnd.oci.image.manifest.v1+json".into(),
            digest: artifact.clone(),
            size: 702,
            artifact_type: Some(Names::BEFORE.artifact(ecosystem)),
            annotations: BTreeMap::from([
                named_in(Names::BEFORE.ecosystem, ecosystem),
                named_in(Names::BEFORE.name, name),
                named_in(VERSION, version),
            ]),
        });
        let executor = Executor::open(&SignerId::new(HOST.signer));
        let record = if ecosystem == NOTES {
            Claim {
                subject: artifact,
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
            }
        } else {
            Provenance {
                output: OutputName::new(name),
                ecosystem: Ecosystem::new(ecosystem),
                name: EcosystemName::new(name),
                version: Version::new(version),
                outcome: Outcome::Pass,
                made_by: Some(MadeBy {
                    check: Check::new("shop:release"),
                    from: None,
                }),
                executor: Some(executor),
                carried: vec![Carried {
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
                }],
            }
            .claim(artifact, revision.clone(), build.clone())
        };
        records.push(HOST.signs(named(record)));
    }

    let index = canonical(&ImageIndex {
        schema_version: 2,
        media_type: IMAGE_INDEX.into(),
        artifact_type: Names::BEFORE.index.into(),
        manifests,
        annotations: BTreeMap::from([
            named_in(Names::BEFORE.component, "shop"),
            named_in(VERSION, version),
            named_in(REVISION, revision.as_str()),
            named_in(Names::BEFORE.repository, "acme/shop"),
        ]),
    });
    let digest = Digest::of(&index);
    let link = Link {
        index: digest.clone(),
        revision: revision.clone(),
        verdicts: vec![result.digest()],
    };
    let counted = records[..2]
        .iter()
        .chain([&result])
        .map(Envelope::digest)
        .collect();
    let mut claims = vec![HOST.signs(named(link.claim()))];
    claims.extend(records);
    Published {
        to: Moved {
            version: Version::new(version),
            index: digest,
        },
        revision,
        index,
        claims,
        counted,
    }
}

/// The move of `beta` to `to` by its publish, at the moment `at`, after
/// `before`.
fn moved(to: &Published, before: Option<(&Envelope, &Published)>, at: u64) -> Envelope {
    let promotion = Promotion {
        channel: ChannelName::new("beta"),
        component: ComponentName::new("shop"),
        to: to.to.clone(),
        from: before.map(|(_, from)| from.to.clone()),
        predecessor: before.map(|(envelope, _)| envelope.digest()),
        asked_by: None,
        asker: Some(Asker::Ci),
        cause: Some(Cause::Publish {
            revision: to.revision.clone(),
            index: to.to.index.clone(),
        }),
        executor: Some(Executor::open(&SignerId::new(HOST.signer))),
        policy: Satisfied {
            revision: to.revision.clone(),
            claims: to.counted.clone(),
        },
        at,
    };
    HOST.signs(named(promotion.claim(to.revision.clone())))
}

/// `value` with each envelope in it opened: its payload the JSON that it
/// holds, and each signature the text that it is.
fn opened(value: Value) -> Value {
    let text = |bytes: &Value| {
        let bytes: Vec<u8> = serde_json::from_value(bytes.clone()).unwrap();
        String::from_utf8(bytes).unwrap()
    };
    match value {
        Value::Array(items) => items.into_iter().map(opened).collect(),
        Value::Object(mut members) => {
            if members.contains_key("payload_type") {
                let payload = serde_json::from_str(&text(&members["payload"])).unwrap();
                members["payload"] = payload;
                for signature in members["signatures"].as_array_mut().unwrap() {
                    signature["sig"] = json!(text(&signature["sig"]));
                }
            }
            let members = members.into_iter().map(|(name, held)| (name, opened(held)));
            Value::Object(members.collect())
        }
        plain => plain,
    }
}

/// The files of the example, each by its name and with its bytes: the proof
/// as a deploy tool gets it, the same opened for a person to read, and the
/// public keys that its signatures verify under.
pub fn files() -> [(&'static str, Vec<u8>); 3] {
    let first = published("1.0.0", "4f2a9c1d5e6b7a8f9012345678901234567890ab", None);
    let second = published(
        "1.1.0",
        "8d1e07b3c4f5a6978869504132b3c4d5e6f70819",
        Some("v1.0.0"),
    );
    let start = moved(&first, None, 1_797_897_600);
    let next = moved(&second, Some((&start, &first)), 1_798_070_400);
    let proof = Proof::new(
        BTreeMap::from([(second.to.index.clone(), Bytes(second.index.clone()))]),
        second.claims,
        vec![start, next],
    );

    let index: Value = serde_json::from_slice(&second.index).unwrap();
    let mut read = serde_json::to_value(&proof).unwrap();
    read["indexes"] = json!({ second.to.index.as_str(): index });
    read["claims"] = opened(json!(proof.claims));
    read["moves"] = opened(json!(proof.moves));
    let read = serde_json::to_string_pretty(&read).unwrap() + "\n";
    [
        ("proof.json", canonical(&proof)),
        ("opened.json", read.into_bytes()),
        (
            "allowed_signers",
            (HOST.allowed() + &QUEUE.allowed()).into_bytes(),
        ),
    ]
}
