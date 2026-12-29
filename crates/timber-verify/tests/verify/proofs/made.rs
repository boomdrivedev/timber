//! The example of a version's proof, made anew with the same bytes each
//! time: `acme/shop` published `shop` 1.0.0 and then 1.1.0, each with two
//! files, and its channel `beta` moved to each. The proof is the one of
//! 1.1.0 for an installation that runs 1.0.0. Beside it are the cases, right
//! and wrong ([`cases`]), that a deploy tool in any language is tested by.
//!
//! Its keys are made in memory of the bytes below, which anyone can read, so
//! they are no credential and nothing trusts them
//! (no-credential-in-the-repository), and an Ed25519 signature of one text is
//! always the same.

use std::collections::BTreeMap;
use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::{json, Value};
use ssh_key::private::Ed25519Keypair;
use ssh_key::{HashAlg, LineEnding, PrivateKey};
use timber_fakes::form::{self, ran_for, run_for};
use timber_seams::catalogue::{self, Rebuild};
use timber_seams::proof::Bytes;
use timber_seams::{
    canonical, Address, ArtifactMeta, AskedOf, Asker, Branch, BuildId, Cause, ChannelId,
    ChannelName, Check, Checksum, Claim, ClaimKind, ComponentName, CredentialName, Digest,
    Ecosystem, EcosystemName, Envelope, Executor, FetchBody, Fingerprint, InstallationName, Link,
    Moved, NamedSigner, Origin, Outcome, OutputName, PolicyChange, PolicyLanding, Promotion, Proof,
    RequiredClaim, Revision, RootFile, Satisfied, Seam, SeamError, Signature, SignerId, Source,
    Suite, TestOutcome, TestResult, Upstream, Version, Why, IN_TOTO, NOTES,
};
use timber_verify::index::{
    names, Descriptor, ImageIndex, ImageManifest, IMAGE_INDEX, IMAGE_MANIFEST, REVISION, VERSION,
};
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE, RESULT_NAMESPACE};
use timber_verify::provenance::{Carried, Found, MadeBy, Notes, Provenance};
use timber_verify::reports::Reported;

/// The folder that holds the example, in the site's public files, seen from
/// this crate's.
pub const KEPT: &str = "../../site/public/examples/version-proof";

/// The folder of one record of each kind that timber reads, each as it is
/// signed and opened for a person to read, and of one error, seen from this
/// crate's.
#[allow(dead_code)]
pub const FORMS: &str = "../../site/public/examples/forms";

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

/// A key whose time in the reader's policy is over.
const FORMER: Key = Key {
    signer: "former",
    namespace: NAMESPACE,
    seed: [4; 32],
};
const ENDS: &str = "20261201Z";

/// A key that the reader trusts for builds alone.
const BUILDER: Key = Key {
    signer: "builder",
    namespace: NAMESPACE,
    seed: [5; 32],
};

/// The repository that the records are of, the address that it had before,
/// and another whose records the same host signs.
const SHOP: &str = "https://github.com/acme/shop";
const STORE: &str = "https://github.com/acme/store";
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

/// The repository at `address` on its branch `main`, as each record of it
/// names it.
fn of(address: &str) -> Origin {
    Origin {
        address: Address::parse(address),
        branch: Some(Branch::new("main")),
    }
}

/// A version published: its repository's address, where a move to it goes,
/// its index's bytes, the manifest of each of its artifacts, every claim beside
/// the index and each of its artifacts, and the digests of those that a policy
/// counts.
struct Published {
    address: &'static str,
    to: Moved,
    revision: Revision,
    index: Vec<u8>,
    manifests: BTreeMap<Digest, Bytes>,
    claims: Vec<Envelope>,
    counted: Vec<Digest>,
}

/// What a version of the repository at `address` holds: `files`, their check's
/// result in each build record, and, as timber publishes one, a test of the
/// last file, the version's notes and its link too.
struct Holds<'a> {
    address: &'static str,
    /// The repository that the result names.
    ran_for: &'static str,
    /// What the result says of the check. The words that a build record puts
    /// beside it say that it passed, whatever it says itself.
    came_to: Outcome,
    /// The version whose build the result is of, whatever the words beside it
    /// say; its own where none.
    ran_on: Option<&'static str>,
    /// Who publishes it.
    by: By<'a>,
    files: &'static [&'static str],
    whole: bool,
}

/// The key of a check whose inputs `named` tells apart, as sluice writes one:
/// the 64 hex digits of a SHA-256.
fn key_of(named: &str) -> String {
    Digest::of(format!("the inputs of {named}").as_bytes())
        .hex()
        .to_string()
}

/// The `nth` version of `shop`, 1.0.0 the first, published with what `holds`
/// says.
fn published(nth: usize, holds: &Holds<'_>) -> Published {
    let version = &format!("1.{nth}.0");
    let revision = Revision::new(COMMITS[nth]);
    let build = BuildId::new(key_of(version));
    let result = QUEUE.signs(ran_for(
        Address::parse(holds.ran_for).as_ref(),
        revision.as_str(),
        &key_of(holds.ran_on.unwrap_or(version)),
        &[("shop:test", holds.came_to)],
    ));
    let executor = Executor::open(&SignerId::new(holds.by.signer()));
    let sealed = |claim: Claim| {
        let named = claim.naming(&of(holds.address), Some(&ComponentName::new("shop")));
        holds.by.signs(&revision, named.payload())
    };

    let mut manifests = Manifests::default();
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
            carried: vec![carried],
        };
        records.push(sealed(record.claim(
            artifact,
            revision.clone(),
            build.clone(),
        )));
    }
    let mut counted: Vec<Digest> = records.iter().map(Envelope::digest).collect();
    counted.push(result.digest());
    if holds.whole {
        let tested = TestResult {
            result: TestOutcome::Passed,
            suite: Some(Suite::new("smoke")),
            installation: None,
        };
        let last_file = manifests.named.last().unwrap().digest.clone();
        records.push(sealed(tested.claim(
            last_file,
            revision.clone(),
            Some(build.clone()),
        )));
        let last = nth.checked_sub(1).map(|before| format!("v1.{before}.0"));
        let notes = Notes {
            component: ComponentName::new("shop"),
            version: Version::new(version),
            last,
            commits: vec![revision.clone()],
            executor: Some(executor),
        };
        let page = described(&mut manifests, NOTES, "shop", version);
        records.push(sealed(notes.claim(page, revision.clone())));
    }

    let repository = holds.address.trim_start_matches("https://github.com/");
    let index = canonical(&ImageIndex {
        schema_version: 2,
        media_type: IMAGE_INDEX.into(),
        artifact_type: names::INDEX.into(),
        manifests: manifests.named,
        annotations: annotated([
            (names::COMPONENT, "shop"),
            (VERSION, version),
            (REVISION, revision.as_str()),
            (names::REPOSITORY, repository),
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
        manifests: manifests.held,
        claims: link.into_iter().chain(records).collect(),
        counted,
    }
}

fn annotated<const N: usize>(pairs: [(&str, &str); N]) -> BTreeMap<String, String> {
    let owned = pairs.map(|(key, value)| (key.to_string(), value.to_string()));
    BTreeMap::from(owned)
}

/// The artifacts of a version: each one's descriptor in the order of the
/// index, and its manifest's bytes under its digest.
#[derive(Default)]
struct Manifests {
    named: Vec<Descriptor>,
    held: BTreeMap<Digest, Bytes>,
}

fn descriptor(media_type: &str, bytes: &[u8]) -> Descriptor {
    Descriptor {
        media_type: media_type.into(),
        digest: Digest::of(bytes),
        size: bytes.len() as u64,
        artifact_type: None,
        annotations: BTreeMap::new(),
    }
}

/// The artifact `name` of `ecosystem` at `version`, whose bytes are the text
/// of these three, described at the end of `manifests`. Answers its digest,
/// its manifest's.
fn described(manifests: &mut Manifests, ecosystem: &str, name: &str, version: &str) -> Digest {
    let (kind, named) = (Ecosystem::new(ecosystem), EcosystemName::new(name));
    let meta = ArtifactMeta::new(kind, named, Version::new(version)).unwrap();
    let file = format!("{ecosystem} {name} {version}");
    let manifest = canonical(&ImageManifest {
        schema_version: 2,
        media_type: IMAGE_MANIFEST.into(),
        artifact_type: names::artifact(ecosystem),
        config: descriptor(names::META, &canonical(&meta)),
        layers: vec![descriptor("application/octet-stream", file.as_bytes())],
        annotations: BTreeMap::new(),
    });
    let artifact = Descriptor {
        artifact_type: Some(names::artifact(ecosystem)),
        annotations: annotated([
            (names::ECOSYSTEM, ecosystem),
            (names::NAME, name),
            (VERSION, version),
        ]),
        ..descriptor(IMAGE_MANIFEST, &manifest)
    };
    let digest = artifact.digest.clone();
    manifests.named.push(artifact);
    manifests.held.insert(digest.clone(), Bytes(manifest));
    digest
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
    /// The version's publish, as signed by a key whose time is over.
    Former,
    /// The version's publish, as signed by a key for builds alone.
    Builder,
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
            By::Former => FORMER.signer,
            By::Builder => BUILDER.signer,
            By::Ada => ADA.signer,
            By::Workflow(_) => CI,
        }
    }

    /// `statement` signed, at `revision` where a run signs it.
    fn signs(&self, revision: &Revision, statement: Vec<u8>) -> Envelope {
        match self {
            By::Publish => HOST.signs(statement),
            By::Stranger => STRANGER.signs(statement),
            By::Former => FORMER.signs(statement),
            By::Builder => BUILDER.signs(statement),
            By::Ada => ADA.signs(statement),
            By::Workflow(signs) => signs(revision, statement),
        }
    }
}

/// The chain of `beta` that moved to each of `moves` in turn.
fn chain(moves: &[(&Published, By<'_>)]) -> Vec<Envelope> {
    chain_of("beta", moves)
}

/// The chain of `channel` that moved to each of `moves` in turn.
fn chain_of(channel: &str, moves: &[(&Published, By<'_>)]) -> Vec<Envelope> {
    let mut chain: Vec<Envelope> = Vec::new();
    let mut from = None;
    let mut at = FIRST;
    for (to, by) in moves {
        let person = matches!(by, By::Ada);
        let promotion = Promotion {
            channel: ChannelName::new(channel),
            component: ComponentName::new("shop"),
            to: to.to.clone(),
            from: from.replace(to.to.clone()),
            predecessor: chain.last().map(Envelope::digest),
            asker: if person { Asker::Person } else { Asker::Ci },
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
        let claim = promotion.claim(to.revision.clone());
        let statement = claim.naming(&of(to.address), None).payload();
        chain.push(by.signs(&to.revision, statement));
        at += TWO_DAYS;
    }
    chain
}

/// The proof of `version` with `moves`.
fn proof(version: &Published, moves: Vec<Envelope>) -> Proof {
    let bytes = Bytes(version.index.clone());
    let indexes = BTreeMap::from([(version.to.index.clone(), bytes)]);
    Proof::new(
        indexes,
        version.manifests.clone(),
        version.claims.clone(),
        moves,
    )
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
pub fn opened(value: Value) -> Value {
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
            if members.get("mediaType") == Some(&json!("application/vnd.dsse.envelope.v1+json")) {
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
    let held = |bytes: &BTreeMap<Digest, Bytes>| -> Value {
        let held = bytes.iter().map(|(digest, bytes)| {
            let manifest = serde_json::from_slice(&bytes.0).unwrap();
            (digest.to_string(), manifest)
        });
        Value::Object(held.collect())
    };
    let mut read = serde_json::to_value(proof).unwrap();
    read["indexes"] = held(&proof.indexes);
    read["manifests"] = held(&proof.manifests);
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

[signers.former]
ssh = 'valid-before="{ENDS}" {}'
kinds = ["promotion"]

[signers.builder]
ssh = "{}"
kinds = ["provenance"]

[signers.queue]
ssh = "{}"
kinds = ["verdict"]
checks = ["shop:test"]

[acceptance]
require = [
  {{ kind = "provenance", signers = ["host", "ci"] }},
  {{ kind = "verdict", check = "shop:test", signers = ["queue"] }},
]
"#,
        HOST.public(),
        ADA.public(),
        FORMER.public(),
        BUILDER.public(),
        QUEUE.public()
    )
}

/// The cases, each one proof of `shop` with one file and what its reader
/// gives beside it, right or wrong in one thing alone. Two cases can share a
/// file, since only its reader can tell an old one.
fn cases() -> Vec<(String, Vec<u8>)> {
    let of = |address| Holds {
        address,
        ran_for: address,
        came_to: Outcome::Pass,
        ran_on: None,
        by: By::Publish,
        files: ONE,
        whole: false,
    };
    let [first, second, third] = [0, 1, 2].map(|nth| published(nth, &of(SHOP)));
    let theirs = published(0, &of(SITE));
    let their_result = published(
        0,
        &Holds {
            ran_for: SITE,
            ..of(SHOP)
        },
    );
    let failed = published(
        0,
        &Holds {
            came_to: Outcome::Fail,
            ..of(SHOP)
        },
    );
    let of_another_build = published(
        0,
        &Holds {
            ran_on: Some("1.1.0"),
            ..of(SHOP)
        },
    );
    let before = published(0, &of(STORE));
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
    let mut other_file = one.clone();
    for bytes in other_file.manifests.values_mut() {
        // The digest of the file's own bytes, so the manifest names others.
        let named = Digest::of(b"file web.tar.gz 1.0.0");
        let other = Digest::of(b"changed bytes");
        let text = String::from_utf8(bytes.0.clone()).unwrap();
        assert!(text.contains(named.hex()));
        bytes.0 = text.replace(named.hex(), other.hex()).into_bytes();
    }
    let mut no_manifest = one.clone();
    no_manifest.manifests.clear();
    let back = chain(&[(&first, publish), (&second, publish), (&first, By::Ada)]);
    let [to_first, to_second, went_back] = [0, 1, 2].map(|nth| back[nth].payload_digest());
    let mut gap = chain(&[(&first, publish), (&second, publish), (&third, publish)]);
    gap.remove(1);
    // The last envelope with one space more, which nobody signed.
    let mut altered = back[..2].to_vec();
    let mut written = altered[1].written().to_vec();
    written.insert(1, b' ');
    altered[1] = Envelope::read(&written).unwrap();
    let renamed = chain(&[(&before, publish), (&second, publish)]);
    let to_before = renamed[0].payload_digest();

    let files = [
        ("one-file.json", one.clone()),
        ("going-back.json", proof(&first, back[1..].to_vec())),
        (
            "an-old-file-after-going-back.json",
            proof(&second, back[..2].to_vec()),
        ),
        (
            "wrong-key.json",
            proof(&first, chain(&[(&first, By::Stranger)])),
        ),
        (
            "another-repository.json",
            proof(&theirs, chain(&[(&theirs, publish)])),
        ),
        (
            "another-repositorys-result.json",
            proof(&their_result, chain(&[(&their_result, publish)])),
        ),
        (
            "a-failed-test.json",
            proof(&failed, chain(&[(&failed, publish)])),
        ),
        (
            "a-move-of-another-channel.json",
            proof(&first, chain_of("stable", &[(&first, publish)])),
        ),
        (
            "a-last-move-to-another-index.json",
            proof(&first, back[..2].to_vec()),
        ),
        ("a-gap-in-the-moves.json", proof(&third, gap)),
        ("a-changed-index.json", changed),
        ("a-changed-manifest.json", other_file),
        ("a-missing-manifest.json", no_manifest),
        (
            "an-ended-key.json",
            proof(&first, chain(&[(&first, By::Former)])),
        ),
        (
            "a-build-key-that-moves.json",
            proof(&first, chain(&[(&first, By::Builder)])),
        ),
        (
            "a-result-of-another-build.json",
            proof(&of_another_build, chain(&[(&of_another_build, publish)])),
        ),
        ("a-new-address.json", proof(&second, renamed)),
        ("an-altered-last-envelope.json", proof(&second, altered)),
    ];
    let last_of = |file: &str| {
        let (_, proof) = files.iter().find(|(named, _)| *named == file).unwrap();
        proof.moves.last().unwrap().payload_digest()
    };
    // What is right is not checked by timber where a key signed it, since no
    // file shows that what a key signed landed on the governed branch.
    let case = |name: &str, file: &str, from: Option<&Digest>, wrong: Option<&str>| {
        json!({
            "case": name,
            "proof": file,
            "sigstore": null,
            "earlier": [],
            "from": from,
            "move": wrong.is_none().then(|| last_of(file)),
            "wrong": wrong,
            "timber": if wrong.is_some() { "refused" } else { "not_checked" },
        })
    };
    let [by_workflow, sigstore] = BY_WORKFLOW.map(|file| file.trim_start_matches("cases/"));
    let mut new_address = case(
        "a-new-address",
        "a-new-address.json",
        Some(&to_before),
        None,
    );
    new_address["earlier"] = json!([STORE]);
    let listed = json!({
        "reader": {
            "policy": "policy.toml",
            "repository": SHOP,
            "component": "shop",
            "channel": "beta",
        },
        "cases": [
            case("one-file", "one-file.json", None, None),
            case("going-back", "going-back.json", Some(&to_second), None),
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
                "another-repositorys-result",
                "another-repositorys-result.json",
                None,
                Some("queue signed the check's result for https://github.com/acme/site"),
            ),
            case(
                "a-failed-test",
                "a-failed-test.json",
                None,
                Some("queue signed that the check failed, and the words beside it say that it passed"),
            ),
            case(
                "a-move-of-another-channel",
                "a-move-of-another-channel.json",
                None,
                Some("host signed the move, and it moves stable"),
            ),
            case(
                "a-last-move-to-another-index",
                "a-last-move-to-another-index.json",
                None,
                Some("the last move is to 1.1.0, and the index and its files are of 1.0.0"),
            ),
            case(
                "a-gap-in-the-moves",
                "a-gap-in-the-moves.json",
                Some(&to_first),
                Some("the move to 1.1.0 was taken out, and the move to 1.2.0 names it"),
            ),
            case(
                "a-changed-index",
                "a-changed-index.json",
                None,
                Some("one byte of the index was changed, so its digest is another"),
            ),
            case(
                "a-changed-manifest",
                "a-changed-manifest.json",
                None,
                Some("the file's manifest names other bytes, so its digest is another"),
            ),
            case(
                "a-missing-manifest",
                "a-missing-manifest.json",
                None,
                Some("the index names the file's manifest, and the proof does not hold it"),
            ),
            case(
                "an-old-file-again",
                "one-file.json",
                Some(&to_second),
                Some("the proof of 1.0.0 is given again after the move to 1.1.0, which it lacks"),
            ),
            case(
                "an-old-file-after-going-back",
                "an-old-file-after-going-back.json",
                Some(&went_back),
                Some("the proof of 1.1.0 is given again after the move back to 1.0.0, which it lacks"),
            ),
            case(
                "an-ended-key",
                "an-ended-key.json",
                None,
                Some("former signed the move, and its time in the reader's policy is over"),
            ),
            case(
                "a-build-key-that-moves",
                "a-build-key-that-moves.json",
                None,
                Some("builder signed the move, and the reader trusts it for builds alone"),
            ),
            case(
                "a-result-of-another-build",
                "a-result-of-another-build.json",
                None,
                Some("queue signed a pass of another build, and the words beside it name this one"),
            ),
            new_address,
            case(
                "a-new-address-not-given",
                "a-new-address.json",
                Some(&to_before),
                Some("the first move names https://github.com/acme/store, and the reader gives no earlier address"),
            ),
            case(
                "an-altered-last-envelope",
                "an-altered-last-envelope.json",
                Some(&to_first),
                None,
            ),
            {
                "case": "signed-by-a-workflow",
                "proof": by_workflow,
                "sigstore": sigstore,
                "earlier": [],
                "from": null,
                "move": kept_move(),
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

/// The last move of the kept case that a run of a workflow signed, by its
/// signed payload.
fn kept_move() -> Digest {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(KEPT)
        .join(BY_WORKFLOW[0]);
    let proof: Proof = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    proof.moves.last().unwrap().payload_digest()
}

/// The files of the case that a run of a workflow signed: its proof, and the
/// trusted root that it is told under. A certificate's key is made anew for
/// each signature, so these two are other bytes each time that they are made,
/// and `cargo run -p timber-command --example workflow_proof` writes them.
/// `cases.json` names the move of the kept one, so it is written after them.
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
            ran_for: SHOP,
            came_to: Outcome::Pass,
            ran_on: None,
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
        ran_for: SHOP,
        came_to: Outcome::Pass,
        ran_on: None,
        by: By::Publish,
        files: TWO,
        whole: true,
    };
    let [first, second] = [0, 1].map(|nth| published(nth, &whole));
    let moves = chain(&[(&first, By::Publish), (&second, By::Publish)]);
    let proof = proof(&second, moves);
    let mut allowed = [HOST, QUEUE, ADA, BUILDER]
        .map(|key| key.allowed())
        .concat();
    let namespaces = "namespaces=\"timber-claim\"";
    let ends = format!("{namespaces},valid-before=\"{ENDS}\"");
    allowed += &FORMER.allowed().replace(namespaces, &ends);
    let mut files = vec![
        ("proof.json".to_string(), canonical(&proof)),
        ("opened.json".to_string(), read(&proof)),
        ("allowed_signers".to_string(), allowed.into_bytes()),
    ];
    files.extend(cases());
    files
}

/// Each file of [`FORMS`] with its bytes: a record of each kind by the name of
/// its kind, `<kind>.json` its envelope's own bytes and `<kind>.opened.json`
/// the same opened for a person to read, and an error as every command
/// answers it. Each is of `acme/shop`, made by the code that timber
/// makes one with.
#[allow(dead_code)]
pub fn forms() -> Vec<(String, Vec<u8>)> {
    let whole = Holds {
        address: SHOP,
        ran_for: SHOP,
        came_to: Outcome::Pass,
        ran_on: None,
        by: By::Publish,
        files: ONE,
        whole: true,
    };
    let [first, second] = [0, 1].map(|nth| published(nth, &whole));
    let moves = chain(&[(&first, By::Publish), (&second, By::Publish)]);
    let revision = &second.revision;
    let shop = ComponentName::new("shop");
    let signed = |claim: Claim| HOST.signs(claim.naming(&of(SHOP), Some(&shop)).payload());
    // The claims beside an index: its link, its file's build record, the
    // test of that file, and the build record of its notes.
    let [link, provenance, test, _] = &second.claims[..] else {
        panic!("one file's version has four claims");
    };
    let file = Claim::from_envelope(provenance).unwrap().subject;

    let results = [
        ("shop:test", key_of("1.1.0"), Outcome::Pass),
        ("shop:lint", key_of("shop:lint at 1.1.0"), Outcome::Fail),
    ]
    .map(|(check, key, outcome)| json!({ "check": check, "key": key, "outcome": outcome }));
    let run = form::run(revision.as_str(), "x86_64-linux", &results);
    let run = run_for(Address::parse(SHOP).as_ref(), run);
    let run = QUEUE.signs(serde_json::to_vec(&run).unwrap());
    let rebuild = signed(Claim {
        subject: file,
        kind: ClaimKind::Rebuild,
        revision: revision.clone(),
        build: None,
        body: catalogue::rebuild(&Rebuild {
            revision: revision.clone(),
            build: None,
            matched: true,
            at: FIRST,
            artifact: "pkg:generic/web.tar.gz@1.1.0".into(),
            provenances: vec![provenance.digest()],
        }),
    });
    let report = Reported {
        installation: InstallationName::new("production"),
        component: shop.clone(),
        channel: ChannelName::new("beta"),
        version: second.to.version.clone(),
        index: second.to.index.clone(),
        runs: second.to.index.clone(),
        converged_at: timber_seams::utc(FIRST),
        at: FIRST,
        credentials: BTreeMap::from([(
            CredentialName::of("DEPLOY_TOKEN").unwrap(),
            Fingerprint::new("hmac-sha256:9d1a0a2585dc7406"),
        )]),
    };
    let file_of_policy = Digest::of(b"the policy file");
    let roots = vec![RootFile {
        name: "acme".into(),
        path: ".config/acme.json".into(),
        digest: Digest::of(b"the root file"),
    }];
    let change = PolicyChange {
        roots: roots.clone(),
    };
    let change = change.claim(file_of_policy.clone(), revision.clone());
    let landing = PolicyLanding {
        roots,
        predecessor: Some(Digest::of(b"the record before")),
    };
    let layout = Claim {
        subject: second.to.index.clone(),
        kind: ClaimKind::LayoutPolicy,
        revision: revision.clone(),
        build: None,
        body: json!({ "claims": [RequiredClaim {
            kind: ClaimKind::Provenance,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![NamedSigner {
                id: SignerId::new(HOST.signer),
                verified_by: HOST.public(),
                kinds: vec![ClaimKind::Provenance],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            }],
            asked_of: AskedOf::Every,
        }] }),
    };
    let fetch = FetchBody {
        ecosystem: Ecosystem::new("npm"),
        name: EcosystemName::new("left-pad"),
        version: Version::new("1.3.0"),
        upstream: Upstream::new("https://registry.npmjs.org"),
        address: "https://registry.npmjs.org/left-pad/-/left-pad-1.3.0.tgz".into(),
        checksum: Checksum::Sha512(Digest::of(b"left-pad").hex().repeat(2)),
        fetched_at: FIRST,
    };
    // A public package is of no repository of the reader's.
    let fetch = fetch.claim(Digest::of(b"left-pad 1.3.0"));
    let fetch = HOST.signs(fetch.naming(&Origin::NONE, None).payload());

    let refused = SeamError::refused(
        &Source::new(Seam::Policy, "file"),
        Why::NotApprover {
            channel: ChannelId::new(Some(shop.clone()), ChannelName::new("stable")),
            asker: SignerId::new("eve"),
            approvers: vec![SignerId::new(ADA.signer)],
            waits: None,
        },
        None,
    );
    let records = [
        ("provenance", provenance.clone()),
        ("rebuild", rebuild),
        ("test", test.clone()),
        ("run", run),
        ("link", link.clone()),
        ("promotion", moves[1].clone()),
        ("report", signed(report.claim(revision.clone()))),
        (
            "policy_change",
            ADA.signs(change.naming(&of(SHOP), None).payload()),
        ),
        (
            "policy_landing",
            signed(landing.claim(file_of_policy, revision.clone())),
        ),
        ("layout_policy", signed(layout)),
        ("fetch", fetch),
    ];
    let mut files: Vec<(String, Vec<u8>)> = records
        .iter()
        .flat_map(|(kind, envelope)| {
            let read = entries(std::slice::from_ref(envelope));
            [
                (format!("{kind}.json"), envelope.written().to_vec()),
                (format!("{kind}.opened.json"), pretty(&read[0])),
            ]
        })
        .collect();
    let error = timber_seams::error::answer_json::<()>(&Err(refused));
    files.push(("error.json".into(), pretty(&error)));
    files
}
