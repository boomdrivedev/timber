//! The example channels under `crates/timber-verify/tests/channels/<case>/`:
//! each the records of one followed channel, `records.json`, the Sigstore
//! trusted root `sigstore.json`, the moment `at` and the answer
//! `answer.json`, the text that `module::moves` gives for the three. The
//! crate's native tests and bun's test of the module replay each.
//!
//! With `TIMBER_VERIFY_CHANNELS=write` this program writes every case
//! again: the stand-in instance signs each record as the workflow file and
//! the branch that a job of `acme/shop` would run on, a member's device
//! signs a person's move and a review, and every key is made in memory and
//! none is kept (no-credential-in-the-repository). Without it, each case
//! that the folder holds is one written here or the one [`KEPT`], and each
//! is there, so no example outlives its case.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::json;
use timber_command::profiles::signer::workflow::Workflow;
use timber_seams::{
    Asker, Branch, BuildId, Cause, ChannelName, Check, Claim, ClaimKind, ComponentName, Digest,
    Ecosystem, EcosystemName, Envelope, Moved, Outcome, OutputName, PolicyLanding, Promotion,
    Revision, RootFile, Satisfied, Seam, Signer, SignerId, Version,
};
use timber_verify::followed::{Bytes, Records};
use timber_verify::index::{Descriptor, ImageIndex, Names, IMAGE_INDEX, REVISION, VERSION};
use timber_verify::provenance::{Carried, Found, Provenance};

use crate::keyless::member::{envelope, Device};
use crate::keyless::StandIn;

/// The publisher's policy: main's timber workflow records each build and
/// moves `beta`, and `stable` moves by itself to what `beta` held. Each
/// version asks main's provenance and a verdict of `cli:test`, by the key
/// of a key service or by the workflow of the merge queue.
const POLICY: &str = r#"[[component]]
name = "shop"
outputs = ["shop"]
paths = ["**"]
prefix = "v"

[roots.acme]
trusted_root = ".config/timber/roots/acme.json"

[signers.main]
workflow = "https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[signers.forge]
workflow = "https://github.com/acme/shop/.github/workflows/sluice.yml@refs/heads/main"
kinds = ["verdict"]
checks = ["cli:test"]

[signers.gate]
kms = "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab"
kinds = ["verdict"]
checks = ["cli:test"]

[signers.chuck]
passkey = "mbr_7Q2@acme"
kinds = ["review", "promotion"]

[channels.shop.stable]
policy = "auto"
promotes_from = "beta"

[acceptance]
require = [
  { kind = "provenance", signers = ["main"] },
  { kind = "verdict", check = "cli:test", signers = ["gate", "forge"] },
]
"#;

/// The path of the root `acme`'s file in the publisher's repository.
const ACME: &str = ".config/timber/roots/acme.json";

/// The branch that the publisher's governed runs are on.
const MAIN: &str = "refs/heads/main";

/// The workflow files of `acme/shop`: timber's and the merge queue's.
const TIMBER: &str = "timber.yml";
const SLUICE: &str = "sluice.yml";

/// A case: its folder, what makes its records, and what it answers: the
/// one answer of the check, or each move's, oldest first, a refusal by its
/// reason's name.
type Case = (&'static str, fn() -> Shop, &'static [&'static str]);

/// The case that is not written here: `a-bound-channels-move` as an
/// earlier timber wrote it, byte for byte, whose policy names `bound_to`.
/// What a publisher signed stays as it was, so nothing here writes it again
/// (timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it).
const KEPT: (&str, &[&str]) = ("a-channel-bound-by-the-old-name", &["ok"]);

/// The cases that are written here, in the order of their folders' names.
const CASES: [Case; 10] = [
    ("a-bound-channels-move", a_bound_channels_move, &["ok"]),
    ("a-claim-missing", a_claim_missing, &["ok", "wanting"]),
    ("a-members-review", a_members_review, &["ok"]),
    ("a-persons-move", a_persons_move, &["no_signed_head", "ok"]),
    ("a-policy-file-missing", a_policy_file_missing, &["absent"]),
    (
        "a-policy-file-of-other-bytes",
        a_policy_file_of_other_bytes,
        &["other_bytes"],
    ),
    (
        "a-policy-record-missing",
        a_policy_record_missing,
        &["no_predecessor"],
    ),
    (
        "a-policy-record-of-another-branch",
        a_policy_record_of_another_branch,
        &["record_run"],
    ),
    ("an-index-missing", an_index_missing, &["ok", "absent"]),
    ("moves-that-count", Shop::counts, &["ok", "ok"]),
];

fn channels() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../timber-verify/tests/channels")
}

#[test]
fn each_example_channel_is_one_written_here() {
    if std::env::var("TIMBER_VERIFY_CHANNELS").as_deref() == Ok("write") {
        for (case, made, _) in CASES {
            write(case, &made());
        }
    }
    let mut held: Vec<String> = std::fs::read_dir(channels())
        .expect("the example channels are there")
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    held.sort();
    let expected: BTreeMap<_, _> = CASES
        .map(|(case, _, expected)| (case, expected))
        .into_iter()
        .chain([KEPT])
        .collect();
    assert_eq!(held, expected.keys().copied().collect::<Vec<_>>());
    for (case, expected) in expected {
        for file in ["records.json", "sigstore.json", "at", "answer.json"] {
            let path = channels().join(case).join(file);
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(!text.is_empty(), "{} is not there", path.display());
            assert!(!text.contains("PRIVATE KEY"), "{}", path.display());
        }
        assert_eq!(answered(case), expected, "{case}");
    }
}

/// The policy that the kept case's one record names is by the old name, and
/// each policy written here by the new one.
#[test]
fn renamed_key_is_in_the_policy_of_the_kept_case_alone() {
    for case in CASES.map(|(case, ..)| case).into_iter().chain([KEPT.0]) {
        let text = std::fs::read_to_string(channels().join(case).join("records.json")).unwrap();
        let records: Records = serde_json::from_str(&text).unwrap();
        let named = |key: &str| {
            let mut files = records.files.values();
            files.any(|file| String::from_utf8_lossy(&file.0).contains(key))
        };
        let kept = case == KEPT.0;
        assert_eq!(named("bound_to = "), kept, "{case}");
        // The case with no policy file holds neither name.
        if case != "a-policy-file-missing" {
            assert_eq!(named("promotes_from = "), !kept, "{case}");
        }
    }
}

/// What `answer.json` of `case` answers, as [`CASES`] says it.
fn answered(case: &str) -> Vec<String> {
    let text = std::fs::read(channels().join(case).join("answer.json")).unwrap();
    let answer: serde_json::Value = serde_json::from_slice(&text).unwrap();
    let named = |answer: &serde_json::Value| match answer["error"]["why"].as_object() {
        Some(why) => why.keys().next().unwrap().clone(),
        None => answer["error"]["kind"]
            .as_str()
            .or(answer["answer"].as_str())
            .unwrap()
            .to_string(),
    };
    match answer["value"]["moves"].as_array() {
        Some(moves) => moves.iter().map(named).collect(),
        None => vec![named(&answer)],
    }
}

/// `shop`'s records, its instance's root, the moment now and the answer,
/// written as the case `case`.
fn write(case: &str, shop: &Shop) {
    let folder = channels().join(case);
    std::fs::create_dir_all(&folder).unwrap();
    let pretty = |value: &serde_json::Value| serde_json::to_string_pretty(value).unwrap() + "\n";
    let records = pretty(&serde_json::to_value(&shop.records).unwrap());
    let root: serde_json::Value = serde_json::from_slice(&shop.root).unwrap();
    let sigstore = pretty(&root);
    let at = "2026-12-22T00:00:00Z";
    let answer = timber_verify::module::moves(&records, &sigstore, at);
    for (file, text) in [
        ("records.json", records.as_str()),
        ("sigstore.json", &sigstore),
        ("at", &format!("{at}\n")),
        ("answer.json", &answer),
    ] {
        std::fs::write(folder.join(file), text).unwrap();
    }
}

/// A version published: where a move to it goes, its artifact and its
/// revision.
#[derive(Clone)]
struct Published {
    to: Moved,
    artifact: Digest,
    revision: Revision,
}

/// The publisher of `shop` and the records given of it.
struct Shop {
    stand_in: StandIn,
    chuck: Device,
    /// The root's bytes, which the policy's `acme` names too.
    root: Vec<u8>,
    records: Records,
}

fn revision(n: u32) -> Revision {
    Revision::new(format!("{n:040x}"))
}

impl Shop {
    /// A publisher that has landed no policy and published nothing.
    fn new() -> Shop {
        let stand_in = StandIn::start();
        Shop {
            chuck: stand_in.device("mbr_7Q2"),
            root: stand_in.root_bytes(),
            stand_in,
            records: Records {
                repository: "acme/shop".into(),
                branch: Branch::new("main"),
                component: None,
                channel: ChannelName::new("beta"),
                moves: vec![],
                policies: vec![],
                files: BTreeMap::new(),
                indexes: BTreeMap::new(),
                claims: vec![],
            },
        }
    }

    /// `claim` signed as `signer` by a job of the workflow file `file` on
    /// `reference`, at the claim's revision.
    fn signed(&self, claim: &Claim, signer: &str, file: &str, reference: &str) -> Envelope {
        self.stand_in.runs(file);
        self.stand_in.run_on(reference, claim.revision.as_str());
        let signer = SignerId::new(signer);
        Workflow::new(signer.clone(), self.stand_in.instance())
            .asking(self.stand_in.job())
            .sign(claim, &signer)
            .unwrap()
    }

    /// `claim` signed on chuck's device.
    fn yes(&mut self, claim: &Claim) -> Envelope {
        let bundle = self.stand_in.yes(&mut self.chuck, &claim.payload());
        envelope(&bundle, "chuck")
    }

    /// `policy` landed at the revision `n` after `predecessor`, recorded
    /// by a run on `reference`, its files given. Answers its record's
    /// digest.
    fn lands(
        &mut self,
        policy: &str,
        n: u32,
        predecessor: Option<&Digest>,
        reference: &str,
    ) -> Digest {
        let root = Digest::of(&self.root);
        let landing = PolicyLanding {
            roots: vec![RootFile {
                name: "acme".into(),
                path: ACME.into(),
                digest: root.clone(),
            }],
            predecessor: predecessor.cloned(),
        };
        let file = Digest::of(policy.as_bytes());
        let record = self.signed(
            &landing.claim(file.clone(), revision(n)),
            "timber.yml",
            TIMBER,
            reference,
        );
        self.records
            .files
            .insert(file, Bytes(policy.as_bytes().to_vec()));
        self.records.files.insert(root, Bytes(self.root.clone()));
        let digest = record.digest();
        self.records.policies.push(record);
        digest
    }

    /// `version` published by main's run at the revision `n`, with its
    /// index and its provenance, which carries the merge queue's verdict
    /// of `cli:test` where `judged`.
    fn publishes(&mut self, version: &str, n: u32, judged: bool) -> Published {
        let artifact = Digest::of(format!("shop {version}").as_bytes());
        let named = |key: &str, value: &str| (key.to_string(), value.to_string());
        let index = serde_json::to_vec(&ImageIndex {
            schema_version: 2,
            media_type: IMAGE_INDEX.into(),
            artifact_type: Names::BEFORE.index.into(),
            manifests: vec![Descriptor {
                media_type: "application/vnd.oci.image.manifest.v1+json".into(),
                digest: artifact.clone(),
                size: 7,
                artifact_type: None,
                annotations: BTreeMap::from([
                    named(Names::BEFORE.ecosystem, "file"),
                    named(Names::BEFORE.name, "shop"),
                    named(VERSION, version),
                ]),
            }],
            annotations: BTreeMap::from([
                named(Names::BEFORE.component, "shop"),
                named(VERSION, version),
                named(REVISION, revision(n).as_str()),
            ]),
        })
        .unwrap();
        let digest = Digest::of(&index);
        self.records.indexes.insert(digest.clone(), Bytes(index));
        let build = BuildId::new(format!("shop-{version}"));
        let verdict = judged.then(|| {
            let claim = Claim {
                subject: Digest::of(build.as_str().as_bytes()),
                kind: ClaimKind::Verdict,
                revision: revision(n),
                build: Some(build.clone()),
                body: json!({ "check": "cli:test", "outcome": "pass" }),
            };
            Carried {
                found: Found {
                    seam: Seam::Landing,
                    revision: revision(n),
                    at: "the merge queue's record".into(),
                },
                check: Check::new("cli:test"),
                build: build.clone(),
                outcome: Outcome::Pass,
                signer: SignerId::new("forge"),
                envelope: self.signed(&claim, "forge", SLUICE, MAIN),
            }
        });
        let provenance = Provenance {
            output: OutputName::new("shop"),
            ecosystem: Ecosystem::new("file"),
            name: EcosystemName::new("shop"),
            version: Version::new(version),
            outcome: Outcome::Pass,
            carried: verdict.into_iter().collect(),
        };
        let provenance = provenance.claim(artifact.clone(), revision(n), build);
        let provenance = self.signed(&provenance, "main", TIMBER, MAIN);
        self.records.claims.push(provenance);
        Published {
            to: Moved {
                version: Version::new(version),
                index: digest,
            },
            artifact,
            revision: revision(n),
        }
    }

    /// The claim that moves `channel` to `to` after `before`, by `asker`
    /// for `cause`.
    fn move_to(
        channel: &str,
        to: &Published,
        before: Option<(&Digest, &Published)>,
        asker: Asker,
        cause: Option<Cause>,
    ) -> Claim {
        Promotion {
            channel: ChannelName::new(channel),
            component: ComponentName::new("shop"),
            to: to.to.clone(),
            from: before.map(|(_, from)| from.to.clone()),
            predecessor: before.map(|(digest, _)| digest.clone()),
            asked_by: None,
            asker: Some(asker),
            cause,
            policy: Satisfied {
                revision: to.revision.clone(),
                claims: vec![],
            },
            at: 1_797_897_600,
        }
        .claim(to.revision.clone())
    }

    /// `envelope`, a move, given. Answers its digest.
    fn moved(&mut self, envelope: Envelope) -> Digest {
        let digest = envelope.digest();
        self.records.moves.push(envelope);
        digest
    }

    /// `beta` moved to `to` by its publish, after `before`.
    fn beta(&mut self, to: &Published, before: Option<(&Digest, &Published)>) -> Digest {
        let cause = Cause::Publish {
            revision: to.revision.clone(),
            index: to.to.index.clone(),
        };
        let claim = Shop::move_to("beta", to, before, Asker::Ci, Some(cause));
        let signed = self.signed(&claim, "main", TIMBER, MAIN);
        self.moved(signed)
    }

    /// `beta` moved twice, each version accepted, with no policy recorded.
    fn unrecorded() -> Shop {
        let mut shop = Shop::new();
        let one = shop.publishes("0.1.0", 1, true);
        let two = shop.publishes("0.2.0", 2, true);
        let first = shop.beta(&one, None);
        shop.beta(&two, Some((&first, &one)));
        shop
    }

    /// `beta` moved twice under one policy record, and each move counts.
    fn counts() -> Shop {
        let mut shop = Shop::unrecorded();
        shop.lands(POLICY, 1, None, MAIN);
        shop
    }
}

fn a_bound_channels_move() -> Shop {
    let mut shop = Shop::new();
    shop.lands(POLICY, 1, None, MAIN);
    let one = shop.publishes("0.1.0", 1, true);
    shop.beta(&one, None);
    let claim = Shop::move_to(
        "stable",
        &one,
        None,
        Asker::Ci,
        Some(Cause::Requirements(vec![])),
    );
    let signed = shop.signed(&claim, "main", TIMBER, MAIN);
    shop.moved(signed);
    shop.records.channel = ChannelName::new("stable");
    shop
}

/// A person's move, refused for want of a signed head, and the policy's
/// after it, which counts.
fn a_persons_move() -> Shop {
    let mut shop = Shop::new();
    shop.lands(POLICY, 1, None, MAIN);
    let one = shop.publishes("0.1.0", 1, true);
    let two = shop.publishes("0.2.0", 2, true);
    let claim = Shop::move_to("beta", &one, None, Asker::Person, None);
    let yes = shop.yes(&claim);
    let first = shop.moved(yes);
    shop.beta(&two, Some((&first, &one)));
    shop
}

fn a_members_review() -> Shop {
    let mut shop = Shop::new();
    let asking = POLICY.replace(
        "require = [",
        "require = [\n  { kind = \"review\", signers = [\"chuck\"] },",
    );
    shop.lands(&asking, 1, None, MAIN);
    let one = shop.publishes("0.1.0", 1, true);
    let review = shop.yes(&Claim {
        subject: one.artifact.clone(),
        kind: ClaimKind::Review,
        revision: one.revision.clone(),
        build: None,
        body: json!({}),
    });
    shop.records.claims.push(review);
    shop.beta(&one, None);
    shop
}

fn a_policy_record_missing() -> Shop {
    let mut shop = Shop::unrecorded();
    let first = shop.lands(POLICY, 1, None, MAIN);
    let second = shop.lands(&format!("# the second\n{POLICY}"), 2, Some(&first), MAIN);
    shop.lands(&format!("# the third\n{POLICY}"), 3, Some(&second), MAIN);
    shop.records.policies.remove(1);
    shop
}

fn a_policy_record_of_another_branch() -> Shop {
    let mut shop = Shop::unrecorded();
    shop.lands(POLICY, 1, None, "refs/heads/dev");
    shop
}

fn a_policy_file_missing() -> Shop {
    let mut shop = Shop::counts();
    shop.records.files.remove(&Digest::of(POLICY.as_bytes()));
    shop
}

fn a_policy_file_of_other_bytes() -> Shop {
    let mut shop = Shop::counts();
    let other = POLICY.replace("\"gate\", \"forge\"", "\"forge\"");
    shop.records
        .files
        .insert(Digest::of(POLICY.as_bytes()), Bytes(other.into_bytes()));
    shop
}

/// The second version carries no verdict of `cli:test`.
fn a_claim_missing() -> Shop {
    let mut shop = Shop::new();
    shop.lands(POLICY, 1, None, MAIN);
    let one = shop.publishes("0.1.0", 1, true);
    let two = shop.publishes("0.2.0", 2, false);
    let first = shop.beta(&one, None);
    shop.beta(&two, Some((&first, &one)));
    shop
}

fn an_index_missing() -> Shop {
    let mut shop = Shop::counts();
    let last = shop.records.moves.last().and_then(Claim::from_envelope);
    shop.records.indexes.remove(&last.unwrap().subject);
    shop
}
