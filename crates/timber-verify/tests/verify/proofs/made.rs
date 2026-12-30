//! The example of a version's proof, made anew with the same bytes each
//! time: `acme/shop` published `shop` 1.0.0 and then 1.1.0, each with two
//! files, and its channel `beta` moved to each. The proof is the one of
//! 1.1.0 for an installation that runs 1.0.0. Beside it are the cases, right
//! and wrong ([`cases`]), that a deploy tool in any language is tested by.
//!
//! Its keys are made in memory of the bytes below, which anyone can read, so
//! they are no credential and nothing trusts them
//! (no-credential-in-the-repository), and a signature of one text, by Ed25519
//! or by ECDSA with the nonce of RFC 6979, is always the same.

use std::collections::BTreeMap;
use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use p256::ecdsa::signature::Signer as _;
use p256::pkcs8::EncodePublicKey as _;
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
pub struct Key {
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

/// A key that no reader lists, under the name of a person whom one lists by the
/// ledger's id of them.
const GRACE: Key = Key {
    signer: "grace",
    namespace: NAMESPACE,
    seed: [15; 32],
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
/// Before the first move, and after it.
const ENDS: &str = "20261201Z";
const ENDS_AFTER: &str = "20261225Z";

/// A key that the reader trusts for builds alone.
const BUILDER: Key = Key {
    signer: "builder",
    namespace: NAMESPACE,
    seed: [5; 32],
};

/// The host's own key as it would sign a check's result, which the reader
/// trusts it for none of.
const HOST_OF_RESULTS: Key = Key {
    signer: "host",
    namespace: RESULT_NAMESPACE,
    seed: [1; 32],
};

/// A key that the reader trusts for the results of another check.
const LINTER: Key = Key {
    signer: "linter",
    namespace: RESULT_NAMESPACE,
    seed: [6; 32],
};

/// The merge queue's key before this one, whose time was over after the first
/// move, and the one before that, whose time was over before it.
const OLD_QUEUE: Key = Key {
    signer: "old-queue",
    namespace: RESULT_NAMESPACE,
    seed: [7; 32],
};
const OLDER_QUEUE: Key = Key {
    signer: "older-queue",
    namespace: RESULT_NAMESPACE,
    seed: [8; 32],
};

/// A key that moved the channel once and that the reader has taken off their
/// list since.
const LEFT: Key = Key {
    signer: "left",
    namespace: NAMESPACE,
    seed: [10; 32],
};

/// A P-256 key as AWS KMS holds one: its ARN, which its signatures name, and
/// the bytes that this one is made of.
pub struct Service {
    arn: &'static str,
    seed: [u8; 32],
}

/// The release machine's, for each version and move, and the check machine's,
/// for each check's result. The third is the first one's in name alone, and the
/// last is the release machine's key before this one, whose time is over.
const VERSIONS: Service = Service {
    arn: "arn:aws:kms:us-east-1:111122223333:key/1b1b1b1b-0000-4000-8000-000000000001",
    seed: [11; 32],
};
const CHECKS: Service = Service {
    arn: "arn:aws:kms:us-east-1:111122223333:key/2c2c2c2c-0000-4000-8000-000000000002",
    seed: [12; 32],
};
const OTHER_VERSIONS: Service = Service {
    arn: VERSIONS.arn,
    seed: [13; 32],
};
const VERSIONS_BEFORE: Service = Service {
    arn: "arn:aws:kms:us-east-1:111122223333:key/3d3d3d3d-0000-4000-8000-000000000003",
    seed: [14; 32],
};

impl Service {
    fn private(&self) -> p256::ecdsa::SigningKey {
        p256::ecdsa::SigningKey::from_slice(&self.seed).unwrap()
    }

    /// The public half in PEM, as `aws kms get-public-key` gives it once it is
    /// written as one.
    fn pem(&self) -> Vec<u8> {
        let key = *self.private().verifying_key();
        key.to_public_key_pem(Default::default())
            .unwrap()
            .into_bytes()
    }

    fn signs(&self, payload: Vec<u8>) -> Envelope {
        let sig: p256::ecdsa::Signature = self.private().sign(&pae(IN_TOTO, &payload));
        Envelope::signed(
            IN_TOTO,
            payload,
            Signature {
                signer: SignerId::new(self.arn),
                keyid: self.arn.into(),
                sig: sig.to_der().as_bytes().to_vec(),
                material: None,
            },
        )
    }
}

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
        self.signs_as(IN_TOTO, payload)
    }

    fn signs_as(&self, payload_type: &str, payload: Vec<u8>) -> Envelope {
        let key = self.private();
        let sig = key
            .sign(
                self.namespace,
                HashAlg::Sha512,
                &pae(payload_type, &payload),
            )
            .and_then(|sig| sig.to_pem(LineEnding::LF))
            .unwrap();
        Envelope::signed(
            payload_type,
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
#[derive(Clone)]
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
    /// What the result says of each check of the run. The words that a build
    /// record puts beside it say that `shop:test` passed, whatever it says
    /// itself.
    came_to: &'static [(&'static str, Outcome)],
    /// The version whose build the result is of, whatever the words beside it
    /// say; its own where none.
    ran_on: Option<&'static str>,
    /// Who signed the result.
    result_by: By<'a>,
    /// Whether each build record carries it.
    carries: bool,
    /// The commit that each build record names; the version's where none.
    built_at: Option<&'static str>,
    /// Who publishes it.
    by: By<'a>,
    files: &'static [&'static str],
    /// The name that the index gives each file; its own where none.
    named: Option<&'static str>,
    whole: bool,
}

const PASSED: &[(&str, Outcome)] = &[("shop:test", Outcome::Pass)];

impl<'a> Holds<'a> {
    /// `files` of the repository at `address`, whose check passed on their own
    /// build, published by `by`.
    fn right(address: &'static str, by: By<'a>, files: &'static [&'static str]) -> Holds<'a> {
        Holds {
            address,
            ran_for: address,
            came_to: PASSED,
            ran_on: None,
            result_by: By::Key(&QUEUE),
            carries: true,
            built_at: None,
            by,
            files,
            named: None,
            whole: false,
        }
    }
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
    let ran = ran_for(
        Address::parse(holds.ran_for).as_ref(),
        revision.as_str(),
        &key_of(holds.ran_on.unwrap_or(version)),
        holds.came_to,
    );
    let result = holds.result_by.signs(&revision, ran);
    let built_at = Revision::new(holds.built_at.unwrap_or(COMMITS[nth]));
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
                revision: built_at.clone(),
                at: "the merge queue's records".into(),
            },
            check: Check::new("shop:test"),
            build: build.clone(),
            outcome: Outcome::Pass,
            signer: SignerId::new(holds.result_by.signer()),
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
            carried: Vec::from_iter(holds.carries.then_some(carried)),
        };
        records.push(sealed(record.claim(
            artifact,
            built_at.clone(),
            build.clone(),
        )));
    }
    if let Some(named) = holds.named {
        for file in &mut manifests.named {
            file.annotations.insert(names::NAME.into(), named.into());
        }
    }
    let mut counted: Vec<Digest> = records.iter().map(Envelope::digest).collect();
    counted.extend(holds.carries.then(|| result.digest()));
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

/// Who signs a record.
#[derive(Clone, Copy)]
pub enum By<'a> {
    /// An SSH key of a computer or of a person.
    Key(&'static Key),
    /// A key of a key service.
    Service(&'static Service),
    /// A run of the workflow [`CI`].
    Workflow(Workflow<'a>),
}

/// The version's publish, on the host that ran it.
const PUBLISH: By<'static> = By::Key(&HOST);

/// The signer that the reader's policy lists by a workflow's identity.
pub const CI: &str = "ci";

impl By<'_> {
    /// The name that its signatures give.
    fn signer(&self) -> &'static str {
        match self {
            By::Key(key) => key.signer,
            By::Service(service) => service.arn,
            By::Workflow(_) => CI,
        }
    }

    /// `statement` signed, at `revision` where a run signs it.
    fn signs(&self, revision: &Revision, statement: Vec<u8>) -> Envelope {
        match self {
            By::Key(key) => key.signs(statement),
            By::Service(service) => service.signs(statement),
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
        let person = [ADA.signer, GRACE.signer].contains(&by.signer());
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
/// keys that they trust, and what each may sign. Where they `ask_for_a_test`,
/// the host may sign one too, and each file has to have it.
fn policy(ask_for_a_test: bool) -> String {
    let (kind, wanted) = match ask_for_a_test {
        true => (
            ", \"test\"",
            "\n  { kind = \"test\", signers = [\"host\"] },",
        ),
        false => ("", ""),
    };
    format!(
        r#"# The policy of whoever reads the proofs of these cases. Each key is made for
# these files alone, and anyone can make its private half. The workflow `ci`
# signed under the root in sigstore.json, and under no public one.

{COMPONENT}
[signers.host]
ssh = "{}"
kinds = ["provenance", "promotion"{kind}]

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

[signers.old-queue]
ssh = 'valid-before="{ENDS_AFTER}" {}'
kinds = ["verdict"]
checks = ["shop:test"]

[signers.older-queue]
ssh = 'valid-before="{ENDS}" {}'
kinds = ["verdict"]
checks = ["shop:test"]

[signers.linter]
ssh = "{}"
kinds = ["verdict"]
checks = ["shop:lint"]

[acceptance]
require = [
  {{ kind = "provenance", signers = ["host", "ci"] }},
  {{ kind = "verdict", check = "shop:test", signers = ["queue", "old-queue", "older-queue"] }},{wanted}
]
"#,
        HOST.public(),
        ADA.public(),
        FORMER.public(),
        BUILDER.public(),
        QUEUE.public(),
        OLD_QUEUE.public(),
        OLDER_QUEUE.public(),
        LINTER.public(),
    )
}

const COMPONENT: &str = r#"[[component]]
name = "shop"
outputs = ["web.tar.gz"]
paths = ["**"]
prefix = "v"
"#;

/// The policy of a reader who trusts one key of a key service for each version
/// and move, and another key for each check. `word` is the line by which they
/// take the first one's word for the merge.
fn of_a_key_service(word: &str) -> String {
    format!(
        r#"# The policy of a reader of a version that keys of AWS KMS signed. Each .pem
# file beside it holds a public key, made for these files alone, and anyone can
# make its private half.

{COMPONENT}
[signers.acme-versions]
public_key = "acme-versions.pem"
kinds = ["provenance", "promotion"]
{word}
# A person, who may move the channel.
[signers.ada]
ssh = "{}"
kinds = ["promotion"]

# The release machine's key before this one.
[signers.acme-versions-before]
public_key = "acme-versions-before.pem"
ends = "{ENDS_AFTER}"
kinds = ["provenance", "promotion"]
{word}
[signers.acme-checks]
public_key = "acme-checks.pem"
kinds = ["verdict"]
checks = ["shop:test"]

# The merge queue on a computer, which signs the checks with an SSH key.
[signers.queue]
ssh = "{}"
kinds = ["verdict"]
checks = ["shop:test"]

[acceptance]
require = [
  {{ kind = "provenance", signers = ["acme-versions", "acme-versions-before"] }},
  {{ kind = "verdict", check = "shop:test", signers = ["acme-checks", "queue"] }},
]
"#,
        ADA.public(),
        QUEUE.public(),
    )
}

/// The policy of a reader of a version that a computer signed with its SSH key,
/// whose word for the merge they take.
fn of_a_computer() -> String {
    format!(
        r#"# The policy of a reader of a version that a computer signed. Each key is made
# for these files alone, and anyone can make its private half.

{COMPONENT}
[signers.host]
ssh = "{}"
kinds = ["provenance", "promotion"]
vouches_for_landing = true

[signers.queue]
ssh = "{}"
kinds = ["verdict"]
checks = ["shop:test"]

[acceptance]
require = [
  {{ kind = "provenance", signers = ["host"] }},
  {{ kind = "verdict", check = "shop:test", signers = ["queue"] }},
]
"#,
        HOST.public(),
        QUEUE.public(),
    )
}

/// The policy of [`of_a_computer`], whose reader lists a person too, by the id
/// that the ledger has of them, and asks for a test by that person where it
/// `asks`.
fn of_a_person(asks: bool) -> String {
    let test = "  { kind = \"test\", signers = [\"grace\"] },\n";
    let policy = of_a_computer().replace(
        "[acceptance]\n",
        r#"# A person, by the id that the ledger of their trust domain has of them. The
# ledger says which keys are theirs, and no file here holds it.
[signers.grace]
key = "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f@people"
kinds = ["test", "promotion"]

[roots.people]
domain = "sha256:4c1f0b7d6c5a4938271605f4e3d2c1b0a99887766554433221100ffee9be0c1a"

[acceptance]
"#,
    );
    match (asks, policy.strip_suffix("]\n")) {
        (true, Some(before)) => format!("{before}{test}]\n"),
        _ => policy,
    }
}

/// `record` with the member `name` given twice, first as `other`.
fn twice(record: &str, name: &str, other: &str) -> String {
    let member = format!("\"{name}\":");
    assert!(record.contains(&member), "{name}");
    record.replacen(&member, &format!("{member}{other},{member}"), 1)
}

/// The cases, each one proof of `shop` and what its reader gives beside it,
/// right or wrong in one thing alone. Two cases can share a file, since only
/// its reader can tell an old one.
fn cases() -> Vec<(String, Vec<u8>)> {
    let right = || Holds::right(SHOP, PUBLISH, ONE);
    let [first, second, third] = [0, 1, 2].map(|nth| published(nth, &right()));
    // The first version published as `holds` says, and the move to it.
    let one_of = |holds: Holds<'_>, by: By<'_>| {
        let version = published(0, &holds);
        proof(&version, chain(&[(&version, by)]))
    };
    let one_moved = |by: By<'_>| proof(&first, chain(&[(&first, by)]));
    let before = published(0, &Holds::right(STORE, PUBLISH, ONE));

    let one = one_moved(PUBLISH);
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
    let mut swapped = one_of(Holds::right(SHOP, PUBLISH, TWO), PUBLISH);
    for bytes in swapped.indexes.values_mut() {
        let mut held: ImageIndex = serde_json::from_slice(&bytes.0).unwrap();
        let [api, web] = &mut held.manifests[..] else {
            panic!("two files");
        };
        std::mem::swap(&mut api.annotations, &mut web.annotations);
        bytes.0 = canonical(&held);
    }
    let back = chain(&[
        (&first, PUBLISH),
        (&second, PUBLISH),
        (&first, By::Key(&ADA)),
    ]);
    let [to_first, to_second, went_back] = [0, 1, 2].map(|nth| back[nth].payload_digest());
    // A way back in the name of grace, by a key that nobody lists, and the same
    // with no signature that reads.
    let mut in_a_persons_name = chain(&[
        (&first, PUBLISH),
        (&second, PUBLISH),
        (&first, By::Key(&GRACE)),
    ]);
    in_a_persons_name.remove(0);
    let mut unsigned_in_a_persons_name = in_a_persons_name.clone();
    unsigned_in_a_persons_name[1] = in_a_persons_name[1].changed(|held| {
        held.signatures[0].sig = b"no signature".to_vec();
    });
    let mut gap = chain(&[(&first, PUBLISH), (&second, PUBLISH), (&third, PUBLISH)]);
    gap.remove(1);
    // The last envelope with one space more, which nobody signed.
    let mut altered = back[..2].to_vec();
    let mut written = altered[1].written().to_vec();
    written.insert(1, b' ');
    altered[1] = Envelope::read(&written).unwrap();
    let renamed = chain(&[(&before, PUBLISH), (&second, PUBLISH)]);

    // A pass of the build before, beside a build whose record carries none.
    let mut beside = one_of(
        Holds {
            carries: false,
            ..right()
        },
        PUBLISH,
    );
    beside.claims.push(QUEUE.signs(ran_for(
        Address::parse(SHOP).as_ref(),
        COMMITS[0],
        &key_of("1.0.0 before"),
        PASSED,
    )));
    // The last move names a claim that counted, and never the old key's result.
    let mut by_an_old_queue = published(
        0,
        &Holds {
            result_by: By::Key(&OLD_QUEUE),
            ..right()
        },
    );
    let counted_by_an_old_queue = by_an_old_queue.clone();
    by_an_old_queue.counted.pop();
    // One that the last move names, by a key whose time was over by then.
    let by_an_older_queue = published(
        0,
        &Holds {
            result_by: By::Key(&OLDER_QUEUE),
            ..right()
        },
    );
    // The same of a build record by the release machine's key before this one,
    // where the new one moves the channel back to its version.
    let built_before = published(
        0,
        &Holds {
            result_by: By::Service(&CHECKS),
            ..Holds::right(SHOP, By::Service(&VERSIONS_BEFORE), ONE)
        },
    );
    let mut built_by_an_old_key = built_before.clone();
    built_by_an_old_key.counted.remove(0);
    let moved_by_the_new_key =
        |version: &Published| proof(version, chain(&[(version, By::Service(&VERSIONS))]));
    let moved_elsewhere = Published {
        revision: Revision::new(COMMITS[1]),
        ..first.clone()
    };
    // A build record as another builder writes one: of no repository.
    let by_another_tool = |by: &Key, of: &Published| {
        let (manifest, _) = of.manifests.first_key_value().unwrap();
        let claim = Claim {
            subject: manifest.clone(),
            kind: ClaimKind::Provenance,
            revision: first.revision.clone(),
            build: None,
            body: json!({
                "buildDefinition": {
                    "buildType": "https://ci.example/build/v1",
                    "externalParameters": {},
                    "resolvedDependencies": [],
                },
                "runDetails": { "builder": { "id": "https://ci.example/builder" } },
            }),
        };
        by.signs(claim.payload())
    };
    let mut another_tools = one.clone();
    another_tools.claims.push(by_another_tool(&BUILDER, &first));
    let mut of_another_file = one.clone();
    of_another_file.claims = vec![by_another_tool(&HOST, &second)];
    let mut another_type = one.clone();
    another_type
        .claims
        .push(HOST.signs_as("text/plain", b"a note of a later form".to_vec()));
    // A test of the file, of the repository at `address` or of one with none.
    let tested = |by: &Key, address: Option<Address>, commit: &Revision| {
        let passed = TestResult {
            result: TestOutcome::Passed,
            suite: Some(Suite::new("smoke")),
            installation: None,
        };
        let (manifest, _) = first.manifests.first_key_value().unwrap();
        let origin = Origin {
            address,
            branch: Some(Branch::new("main")),
        };
        let claim = passed.claim(manifest.clone(), commit.clone(), None);
        let claim = claim.naming(&origin, Some(&ComponentName::new("shop")));
        let mut with = one.clone();
        with.claims.push(by.signs(claim.payload()));
        with
    };

    // The move to 1.1.0 says that it went from 1.2.0, and the one before it
    // went to 1.0.0.
    let mut from_another = back[..2].to_vec();
    let goes = |to: &Moved| format!("\"from\":{}", String::from_utf8(canonical(to)).unwrap());
    let statement = String::from_utf8(from_another[1].payload.clone()).unwrap();
    assert!(statement.contains(&goes(&first.to)));
    let statement = statement.replace(&goes(&first.to), &goes(&third.to));
    from_another[1] = HOST.signs(statement.into_bytes());

    // The release machine publishes, a person takes the channel back, and it
    // publishes again.
    let versions = By::Service(&VERSIONS);
    let [v0, v1, v2] = [0, 1, 2].map(|nth| {
        let holds = Holds {
            result_by: By::Service(&CHECKS),
            ..Holds::right(SHOP, versions, ONE)
        };
        published(nth, &holds)
    });
    let after = chain(&[
        (&v0, versions),
        (&v1, versions),
        (&v0, By::Key(&ADA)),
        (&v2, versions),
    ]);
    let before_the_way_back = after[1].payload_digest();
    let left_the_list = chain(&[(&first, By::Key(&LEFT)), (&second, PUBLISH)]);
    // What a deploy tool is given beside the proof of two files: each file's
    // SHA-256 by its name.
    let given = |api: &str, web: &str| {
        let sha = |name: &str| Digest::of(format!("file {name} 1.0.0").as_bytes());
        json!({ "api.tar.gz": sha(api).hex(), "web.tar.gz": sha(web).hex() })
    };
    // One download, by the name that it was saved under.
    let download = |name: &str, bytes: &[u8]| json!({ name: Digest::of(bytes).hex() });

    // One text that two readers read as two, since a member stands in it twice.
    let as_text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
    let file = as_text(&canonical(&one));
    let in_the_file = twice(&file, "moves", "[]");
    let last = as_text(one.moves[0].written());
    let other = STANDARD.encode(&back[1].payload);
    let in_an_envelope = twice(&last, "payload", &format!("\"{other}\""));
    let in_an_envelope = file.replace(&STANDARD.encode(&last), &STANDARD.encode(in_an_envelope));
    assert_ne!(in_an_envelope, file);
    let to_another = as_text(&canonical(&second.to));
    let in_a_payload = twice(&as_text(&one.moves[0].payload), "to", &to_another);
    let mut in_a_payload_of = one.clone();
    in_a_payload_of.moves = vec![HOST.signs(in_a_payload.into_bytes())];

    let of_a_service = |versions: &'static Service, result_by: By<'static>| {
        let by = By::Service(versions);
        let holds = Holds {
            result_by,
            ..Holds::right(SHOP, by, ONE)
        };
        one_of(holds, by)
    };
    let checks = By::Service(&CHECKS);

    let files = [
        ("one-file", one.clone()),
        ("applied-again", proof(&second, back[1..2].to_vec())),
        ("going-back", proof(&first, back[1..].to_vec())),
        ("a-release-after-going-back", proof(&first, back.clone())),
        (
            "an-old-file-after-going-back",
            proof(&second, back[..2].to_vec()),
        ),
        ("wrong-key", one_moved(By::Key(&STRANGER))),
        (
            "another-repository",
            one_of(Holds::right(SITE, PUBLISH, ONE), PUBLISH),
        ),
        (
            "another-repositorys-result",
            one_of(
                Holds {
                    ran_for: SITE,
                    ..right()
                },
                PUBLISH,
            ),
        ),
        (
            "a-failed-test",
            one_of(
                Holds {
                    came_to: &[("shop:test", Outcome::Fail)],
                    ..right()
                },
                PUBLISH,
            ),
        ),
        (
            "a-pass-beside-another-checks-failure",
            one_of(
                Holds {
                    came_to: &[("shop:lint", Outcome::Fail), ("shop:test", Outcome::Pass)],
                    ..right()
                },
                PUBLISH,
            ),
        ),
        (
            "a-move-of-another-channel",
            proof(&first, chain_of("stable", &[(&first, PUBLISH)])),
        ),
        (
            "a-last-move-to-another-index",
            proof(&first, back[..2].to_vec()),
        ),
        ("a-gap-in-the-moves", proof(&third, gap)),
        ("a-changed-index", changed),
        ("two-files-with-their-names-swapped", swapped),
        (
            "two-files",
            one_of(Holds::right(SHOP, PUBLISH, TWO), PUBLISH),
        ),
        (
            "two-files-of-one-name",
            one_of(
                Holds {
                    named: Some("web.tar.gz"),
                    ..Holds::right(SHOP, PUBLISH, TWO)
                },
                PUBLISH,
            ),
        ),
        ("a-changed-manifest", other_file),
        ("a-missing-manifest", no_manifest),
        ("an-ended-key", one_moved(By::Key(&FORMER))),
        ("a-build-key-that-moves", one_moved(By::Key(&BUILDER))),
        (
            "a-result-of-another-build",
            one_of(
                Holds {
                    ran_on: Some("1.1.0"),
                    ..right()
                },
                PUBLISH,
            ),
        ),
        ("an-old-pass-beside-a-new-build", beside),
        (
            "a-result-by-the-builds-key",
            one_of(
                Holds {
                    result_by: By::Key(&HOST_OF_RESULTS),
                    ..right()
                },
                PUBLISH,
            ),
        ),
        (
            "a-result-by-another-checks-key",
            one_of(
                Holds {
                    result_by: By::Key(&LINTER),
                    ..right()
                },
                PUBLISH,
            ),
        ),
        (
            "a-result-by-an-ended-key",
            proof(&by_an_old_queue, chain(&[(&by_an_old_queue, PUBLISH)])),
        ),
        (
            "a-result-that-counted-before-its-key-ended",
            proof(
                &counted_by_an_old_queue,
                chain(&[(&counted_by_an_old_queue, PUBLISH)]),
            ),
        ),
        (
            "a-result-whose-key-ended-before-the-move",
            proof(&by_an_older_queue, chain(&[(&by_an_older_queue, PUBLISH)])),
        ),
        (
            "a-build-of-another-commit",
            one_of(
                Holds {
                    built_at: Some(COMMITS[1]),
                    ..right()
                },
                PUBLISH,
            ),
        ),
        (
            "a-move-of-another-commit",
            proof(&first, chain(&[(&moved_elsewhere, PUBLISH)])),
        ),
        ("another-tools-record", another_tools),
        ("a-record-of-another-file", of_another_file),
        ("an-entry-of-another-type", another_type),
        (
            "a-test",
            tested(&HOST, Address::parse(SHOP), &first.revision),
        ),
        (
            "a-test-of-no-repository",
            tested(&HOST, None, &first.revision),
        ),
        (
            "a-test-of-another-commit",
            tested(&HOST, Address::parse(SHOP), &second.revision),
        ),
        (
            "a-test-by-a-person",
            tested(&GRACE, Address::parse(SHOP), &first.revision),
        ),
        ("a-member-twice-in-a-payload", in_a_payload_of),
        ("a-new-address", proof(&second, renamed[1..].to_vec())),
        ("a-move-of-the-earlier-address", proof(&second, renamed)),
        ("an-altered-last-envelope", proof(&second, altered)),
        (
            "an-earlier-move-by-a-key-off-the-list",
            proof(&second, left_the_list),
        ),
        ("a-move-from-another-version", proof(&second, from_another)),
        (
            "a-move-in-a-persons-name",
            proof(&first, unsigned_in_a_persons_name),
        ),
        (
            "a-move-by-a-key-that-nobody-lists",
            proof(&first, in_a_persons_name),
        ),
        ("a-persons-way-back", proof(&v0, after[1..3].to_vec())),
        (
            "a-publish-after-a-persons-way-back",
            proof(&v2, after[1..].to_vec()),
        ),
        ("signed-by-a-key-service", of_a_service(&VERSIONS, checks)),
        (
            "signed-by-another-key-service",
            of_a_service(&OTHER_VERSIONS, checks),
        ),
        (
            "a-key-service-and-a-computer",
            of_a_service(&VERSIONS, By::Key(&QUEUE)),
        ),
        (
            "a-build-by-an-ended-key",
            moved_by_the_new_key(&built_by_an_old_key),
        ),
        (
            "a-build-that-counted-before-its-key-ended",
            moved_by_the_new_key(&built_before),
        ),
    ];
    let last_of = |file: &str| match files.iter().find(|(named, _)| *named == file) {
        Some((_, proof)) => proof.moves.last().unwrap().payload_digest(),
        None => kept_move(),
    };
    // The case `name`, whose file is `file`, and `wrong` in the one thing said.
    let of_file = |name: &str, file: &str, from: Option<&Digest>, wrong: Option<&str>| {
        // What is right is not checked by timber where a key signed it, since
        // no file shows that what a key signed landed on the governed branch.
        let timber = match wrong {
            Some(_) => "refused",
            None => "not_checked",
        };
        json!({
            "case": name,
            "proof": format!("{file}.json"),
            "policy": "policy.toml",
            "signer": null,
            "branch": "main",
            "sigstore": null,
            "from": from,
            "files": null,
            "move": wrong.is_none().then(|| last_of(file)),
            "wrong": wrong,
            "timber": timber,
            "not_checked": if wrong.is_none() { json!(["landing"]) } else { json!(null) },
        })
    };
    let right = |name: &str| of_file(name, name, None, None);
    let wrong = |name: &str, why: &str| of_file(name, name, None, Some(why));
    let but = |mut case: Value, members: &[(&str, &str)]| {
        for (member, value) in members {
            case[*member] = json!(value);
        }
        if case["timber"] == "counts" {
            case["not_checked"] = json!([]);
        }
        case
    };
    let told = |mut case: Value, member: &str, value: Value| {
        case[member] = value;
        case
    };
    // The reader gives one signer and no policy file.
    let by_one = |case: Value, signer: &str| {
        told(told(case, "policy", Value::Null), "signer", json!(signer))
    };
    let service = ("policy", "key-service.toml");
    let person = ("policy", "a-person.toml");
    let counts = ("timber", "counts");
    let not_checked = ("timber", "not_checked");
    let unreadable = ("timber", "unreadable");
    let sigstore = ("sigstore", "sigstore.json");
    let listed = json!({
        "reader": {
            "repository": SHOP,
            "component": "shop",
            "channel": "beta",
        },
        "cases": [
            right("one-file"),
            of_file("applied-again", "applied-again", Some(&to_second), None),
            of_file(
                "a-deploy-that-failed-after-its-move-was-saved",
                "an-old-file-after-going-back",
                Some(&to_second),
                None,
            ),
            told(
                of_file("going-back", "going-back", Some(&to_second), None),
                "not_checked",
                json!(["person", "landing"]),
            ),
            told(
                of_file(
                    "a-release-after-going-back",
                    "a-release-after-going-back",
                    Some(&to_second),
                    None,
                ),
                "not_checked",
                json!(["person", "landing"]),
            ),
            wrong(
                "wrong-key",
                "the move names host as its signer, and another key signed it",
            ),
            wrong(
                "another-repository",
                "host signed the build record and the move for https://github.com/acme/site",
            ),
            wrong(
                "another-repositorys-result",
                "queue signed the check's result for https://github.com/acme/site",
            ),
            wrong(
                "a-failed-test",
                "queue signed that the check failed, and the words beside it say that it passed",
            ),
            right("a-pass-beside-another-checks-failure"),
            wrong(
                "a-move-of-another-channel",
                "host signed the move, and it moves stable",
            ),
            wrong(
                "a-last-move-to-another-index",
                "the last move is to 1.1.0, and the index and its files are of 1.0.0",
            ),
            of_file(
                "a-gap-in-the-moves",
                "a-gap-in-the-moves",
                Some(&to_first),
                Some("the move to 1.1.0 was taken out, and the move to 1.2.0 names it"),
            ),
            wrong(
                "a-changed-index",
                "one byte of the index was changed, so its digest is another",
            ),
            wrong(
                "two-files-with-their-names-swapped",
                "the names of the index's two files were swapped, so its digest is another",
            ),
            told(
                right("two-files"),
                "files",
                given("api.tar.gz", "web.tar.gz"),
            ),
            told(
            told(
                but(
                    of_file(
                        "files-under-each-others-names",
                        "two-files",
                        None,
                        Some("nothing is wrong in the proof, and the tool is given each file under the other's name"),
                    ),
                    &[("timber", "not_checked")],
                ),
                "files",
                given("web.tar.gz", "api.tar.gz"),
            ),
                "not_checked",
                json!(["landing"]),
            ),
            wrong(
                "two-files-of-one-name",
                "the index names two files web.tar.gz, each with other bytes",
            ),
            wrong(
                "a-changed-manifest",
                "the file's manifest names other bytes, so its digest is another",
            ),
            wrong(
                "a-missing-manifest",
                "the index names the file's manifest, and the proof does not hold it",
            ),
            of_file(
                "an-old-file-again",
                "one-file",
                Some(&to_second),
                Some("the proof of 1.0.0 is given again after the move to 1.1.0, which it lacks"),
            ),
            of_file(
                "an-old-file-after-going-back",
                "an-old-file-after-going-back",
                Some(&went_back),
                Some("the proof of 1.1.0 is given again after the move back to 1.0.0, which it lacks"),
            ),
            wrong(
                "an-ended-key",
                "former signed the move, and its time in the reader's policy is over",
            ),
            wrong(
                "a-build-key-that-moves",
                "builder signed the move, and the reader trusts it for builds alone",
            ),
            wrong(
                "a-result-of-another-build",
                "queue signed a pass of another build, and the words beside it name this one",
            ),
            wrong(
                "an-old-pass-beside-a-new-build",
                "the build record carries no result, and a pass of an earlier build stands among the claims",
            ),
            wrong(
                "a-result-by-the-builds-key",
                "host signed the check's result, and the reader trusts it for none",
            ),
            wrong(
                "a-result-by-another-checks-key",
                "linter signed the result of shop:test, and the reader trusts it for shop:lint alone",
            ),
            wrong(
                "a-result-by-an-ended-key",
                "old-queue signed the check's result, and its time in the reader's policy is over",
            ),
            right("a-result-that-counted-before-its-key-ended"),
            wrong(
                "a-result-whose-key-ended-before-the-move",
                "older-queue signed the check's result, and its time was over before the move that names it",
            ),
            wrong(
                "a-build-of-another-commit",
                "the build record names another commit than the index",
            ),
            wrong(
                "a-move-of-another-commit",
                "the move names another commit than the index",
            ),
            right("another-tools-record"),
            wrong(
                "a-record-of-another-file",
                "the one build record is of another file than the index's",
            ),
            right("an-entry-of-another-type"),
            but(right("a-test"), &[("policy", "asks-for-a-test.toml")]),
            but(
                wrong(
                    "a-test-of-no-repository",
                    "the reader asks for a test, and the one here says that its repository has no address",
                ),
                &[("policy", "asks-for-a-test.toml")],
            ),
            but(
                wrong(
                    "a-test-of-another-commit",
                    "the reader asks for a test, and the one here names another commit than the index",
                ),
                &[("policy", "asks-for-a-test.toml")],
            ),
            but(
                wrong(
                    "a-member-twice-in-the-file",
                    "moves stands twice in the file, and the first one is empty",
                ),
                &[unreadable],
            ),
            but(
                wrong(
                    "a-member-twice-in-an-envelope",
                    "payload stands twice in the move's envelope, and the first one is of 1.1.0",
                ),
                &[unreadable],
            ),
            wrong(
                "a-member-twice-in-a-payload",
                "host signed a move whose payload gives to twice, the first one 1.1.0",
            ),
            right("a-new-address"),
            wrong(
                "a-move-of-the-earlier-address",
                "the first move names https://github.com/acme/store, the address before the present one",
            ),
            of_file(
                "an-altered-last-envelope",
                "an-altered-last-envelope",
                Some(&to_first),
                None,
            ),
            right("an-earlier-move-by-a-key-off-the-list"),
            wrong(
                "a-move-from-another-version",
                "the move to 1.1.0 names 1.2.0 as the version before it, and the move before it went to 1.0.0",
            ),
            but(right("signed-by-a-key-service"), &[service, counts]),
            but(
                of_file("a-key-whose-word-is-not-taken", "signed-by-a-key-service", None, None),
                &[("policy", "key-service-with-no-word.toml")],
            ),
            but(
                wrong(
                    "signed-by-another-key-service",
                    "another key signed the build record and the move under the name of the reader's key",
                ),
                &[service],
            ),
            by_one(
                of_file("one-signer-by-a-key-in-pem", "signed-by-a-key-service", None, None),
                "acme-versions.pem",
            ),
            by_one(
                of_file("one-signer-by-an-ssh-key", "one-file", None, None),
                "host.pub",
            ),
            by_one(
                of_file(
                    "one-signer-who-signed-nothing",
                    "one-file",
                    None,
                    Some("host signed the build record and the move, and the reader names another key"),
                ),
                "acme-versions.pem",
            ),
            told(
                but(
                    of_file("a-download", "signed-by-a-key-service", None, None),
                    &[service, counts],
                ),
                "files",
                download("web.tar.gz", b"file web.tar.gz 1.0.0"),
            ),
            told(
                but(
                    of_file(
                        "a-changed-download",
                        "signed-by-a-key-service",
                        None,
                        Some("nothing is wrong in the proof, and the file web.tar.gz has other bytes"),
                    ),
                    &[service, counts],
                ),
                "files",
                download("web.tar.gz", b"changed bytes"),
            ),
            told(
                but(
                    of_file(
                        "a-download-that-the-version-lacks",
                        "signed-by-a-key-service",
                        None,
                        Some("nothing is wrong in the proof, and the version has no file extra.tar.gz"),
                    ),
                    &[service, counts],
                ),
                "files",
                download("extra.tar.gz", b"changed bytes"),
            ),
            but(right("a-key-service-and-a-computer"), &[service, counts]),
            but(
                of_file("signed-by-a-computer", "one-file", None, None),
                &[("policy", "computer.toml"), counts],
            ),
            told(
                but(
                    of_file(
                        "a-move-in-a-persons-name",
                        "a-move-in-a-persons-name",
                        Some(&to_second),
                        Some("the last move names grace, a person whom the reader lists, and has no signature that reads"),
                    ),
                    &[person, not_checked],
                ),
                "not_checked",
                json!(["claim"]),
            ),
            told(
                but(
                    of_file(
                        "a-move-by-a-key-that-nobody-lists",
                        "a-move-by-a-key-that-nobody-lists",
                        Some(&to_second),
                        Some("the last move names grace, a person whom the reader lists, and a key that the reader lists nowhere signed it"),
                    ),
                    &[person, not_checked],
                ),
                "not_checked",
                json!(["claim"]),
            ),
            but(right("a-test-by-a-person"), &[person, counts]),
            told(
                but(
                    of_file(
                        "a-persons-test-that-the-reader-asks-for",
                        "a-test-by-a-person",
                        None,
                        Some("the reader asks for a test by grace, and the one here names grace and is by a key that the reader lists nowhere"),
                    ),
                    &[("policy", "asks-for-a-persons-test.toml"), not_checked],
                ),
                "not_checked",
                json!(["claim"]),
            ),
            told(
                but(
                    of_file(
                        "a-persons-way-back",
                        "a-persons-way-back",
                        Some(&before_the_way_back),
                        None,
                    ),
                    &[service],
                ),
                "not_checked",
                json!(["person"]),
            ),
            but(
                of_file(
                    "a-publish-after-a-persons-way-back",
                    "a-publish-after-a-persons-way-back",
                    Some(&before_the_way_back),
                    None,
                ),
                &[service, counts],
            ),
            but(
                wrong(
                    "a-build-by-an-ended-key",
                    "acme-versions-before signed the build record, and its time in the reader's policy is over",
                ),
                &[service],
            ),
            but(
                right("a-build-that-counted-before-its-key-ended"),
                &[service, counts],
            ),
            but(right("signed-by-a-workflow"), &[sigstore, counts]),
            by_one(
                but(
                    of_file("one-signer-by-a-workflow", "signed-by-a-workflow", None, None),
                    &[sigstore, counts],
                ),
                "https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main",
            ),
            but(
                of_file(
                    "a-run-on-another-branch",
                    "signed-by-a-workflow",
                    None,
                    Some("the certificates name main, and the reader governs release"),
                ),
                &[sigstore, ("branch", "release")],
            ),
            but(
                wrong(
                    "a-run-at-another-commit",
                    "the certificates name another commit than the index",
                ),
                &[sigstore],
            ),
            but(
                wrong(
                    "a-move-by-a-run-on-another-branch",
                    "a run on main signed the build record, and one on topic the move",
                ),
                &[sigstore],
            ),
            but(
                wrong(
                    "a-run-of-another-issuer",
                    "another issuer than GitHub's says whose run signed",
                ),
                &[sigstore],
            ),
        ],
    });

    let word = "vouches_for_landing = true\n";
    let mut kept: Vec<(String, Vec<u8>)> = [
        ("cases/cases.json", pretty(&listed)),
        ("cases/policy.toml", policy(false).into_bytes()),
        ("cases/asks-for-a-test.toml", policy(true).into_bytes()),
        (
            "cases/key-service.toml",
            of_a_key_service(word).into_bytes(),
        ),
        (
            "cases/key-service-with-no-word.toml",
            of_a_key_service("").into_bytes(),
        ),
        ("cases/computer.toml", of_a_computer().into_bytes()),
        ("cases/a-person.toml", of_a_person(false).into_bytes()),
        (
            "cases/asks-for-a-persons-test.toml",
            of_a_person(true).into_bytes(),
        ),
        ("cases/acme-versions.pem", VERSIONS.pem()),
        ("cases/acme-versions-before.pem", VERSIONS_BEFORE.pem()),
        ("cases/acme-checks.pem", CHECKS.pem()),
        (
            "cases/host.pub",
            format!("{}\n", HOST.public()).into_bytes(),
        ),
        (
            "cases/a-member-twice-in-the-file.json",
            in_the_file.into_bytes(),
        ),
        (
            "cases/a-member-twice-in-an-envelope.json",
            in_an_envelope.into_bytes(),
        ),
        ("one-file.opened.json", read(&one)),
    ]
    .map(|(file, bytes)| (file.to_string(), bytes))
    .into();
    kept.extend(files.map(|(file, proof)| (format!("cases/{file}.json"), canonical(&proof))));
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

/// The files of the cases that a run of a workflow signed: their proofs, and
/// the trusted root that they are told under. A certificate's key is made anew for
/// each signature, so these are other bytes each time that they are made,
/// and `cargo run -p timber-command --example workflow_proof` writes them.
/// `cases.json` names the move of the first, so it is written after them.
pub const BY_WORKFLOW: [&str; 5] = [
    "cases/signed-by-a-workflow.json",
    "cases/a-run-at-another-commit.json",
    "cases/a-run-of-another-issuer.json",
    "cases/a-move-by-a-run-on-another-branch.json",
    "cases/sigstore.json",
];

/// The commit that the run of `a-run-at-another-commit` was at.
#[allow(dead_code)]
pub const ANOTHER_COMMIT: &str = COMMITS[1];

/// The proof of the case that a run of a workflow signed, its build record by
/// `builds` and its move by `moves`: 1.0.0 with one file, and the first move of
/// `beta`.
#[allow(dead_code)]
pub fn by_workflow(builds: Workflow<'_>, moves: Workflow<'_>) -> Vec<u8> {
    let version = published(0, &Holds::right(SHOP, By::Workflow(builds), ONE));
    canonical(&proof(&version, chain(&[(&version, By::Workflow(moves))])))
}

/// Each kept file but those of [`BY_WORKFLOW`] by its path in [`KEPT`], with its bytes: the proof as a
/// deploy tool gets it, the same opened for a person to read, the public keys
/// that its signatures verify under, and the cases' files.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let whole = Holds {
        whole: true,
        ..Holds::right(SHOP, PUBLISH, TWO)
    };
    let [first, second] = [0, 1].map(|nth| published(nth, &whole));
    let moves = chain(&[(&first, PUBLISH), (&second, PUBLISH)]);
    let proof = proof(&second, moves);
    let mut allowed = [HOST, QUEUE, ADA, BUILDER, LINTER]
        .map(|key| key.allowed())
        .concat();
    for (former, ends) in [(FORMER, ENDS), (OLD_QUEUE, ENDS_AFTER), (OLDER_QUEUE, ENDS)] {
        let namespaces = format!("namespaces=\"{}\"", former.namespace);
        let ends = format!("{namespaces},valid-before=\"{ends}\"");
        allowed += &former.allowed().replace(&namespaces, &ends);
    }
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
        whole: true,
        ..Holds::right(SHOP, PUBLISH, ONE)
    };
    let [first, second] = [0, 1].map(|nth| published(nth, &whole));
    let moves = chain(&[(&first, PUBLISH), (&second, PUBLISH)]);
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
