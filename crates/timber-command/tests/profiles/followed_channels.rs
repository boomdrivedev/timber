//! The example channels under `crates/timber-verify/tests/channels/<case>/`:
//! each the records of one followed channel, `records.json`, the Sigstore
//! trusted root `sigstore.json`, the moment `at` and the answer
//! `answer.json`, the text that `module::moves` gives for the three. The
//! crate's native tests and bun's test of the module replay each.
//!
//! With `TIMBER_VERIFY_CHANNELS=write` this program writes every case
//! again: the stand-in instance signs each record as the workflow file and
//! the branch that a job of `acme/shop` would run on, a plain SSH key made
//! in memory, whose signature marks no touch, signs a person's move and a
//! review, and no key is kept (no-credential-in-the-repository,
//! no-gate-task-signs-with-a-persons-key). Without it, each case
//! that the folder holds is one written here, and each one written here is
//! there, so no example outlives its case.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::json;
use timber_command::profiles::signer::workflow::Workflow;
use timber_fakes::form::ran;
use timber_seams::{
    Address, Asker, Branch, BuildId, Cause, ChannelName, Check, Claim, ClaimKind, ComponentName,
    Digest, Ecosystem, EcosystemName, Envelope, Moved, Origin, Outcome, OutputName, PolicyLanding,
    Promotion, Revision, RootFile, Satisfied, Seam, Signature, Signer, SignerId, Version, IN_TOTO,
};
use timber_verify::followed::{Bytes, Records};
use timber_verify::index::{Descriptor, ImageIndex, Names, IMAGE_INDEX, REVISION, VERSION};
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE};
use timber_verify::provenance::{Carried, Found, Provenance};
use weir_sign::soft::{Made, SoftKey};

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

[roots.people]
domain = "sha256:4c1f0b7d6c5a4938271605f4e3d2c1b0a99887766554433221100ffee9be0c1a"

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
key = "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f@people"
kinds = ["review", "promotion"]

[channels.shop.stable]
policy = "auto"
bound_to = "beta"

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

/// The cases, in the order of their folders' names.
const CASES: [Case; 12] = [
    ("a-bound-channels-move", a_bound_channels_move, &["ok"]),
    (
        "a-chain-that-gains-the-names",
        a_chain_that_gains_the_names,
        &["ok", "ok", "ok"],
    ),
    ("a-claim-missing", a_claim_missing, &["ok", "wanting"]),
    ("a-members-review", a_members_review, &["wanting"]),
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
    (
        "another-repositorys-move",
        another_repositorys_move,
        &["ok", "misnamed"],
    ),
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
    assert_eq!(held, CASES.map(|(case, ..)| case));
    for (case, _, expected) in CASES {
        for file in ["records.json", "sigstore.json", "at", "answer.json"] {
            let path = channels().join(case).join(file);
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(!text.is_empty(), "{} is not there", path.display());
            assert!(!text.contains("PRIVATE KEY"), "{}", path.display());
        }
        assert_eq!(answered(case), expected, "{case}");
    }
}

/// What `answer.json` of `case` answers, as [`CASES`] says it.
fn answered(case: &str) -> Vec<String> {
    let text = std::fs::read(channels().join(case).join("answer.json")).unwrap();
    let answer: serde_json::Value = serde_json::from_slice(&text).unwrap();
    let named = |answer: &serde_json::Value| match answer["refused"]["why"].as_object() {
        Some(why) => why.keys().next().unwrap().clone(),
        None => answer["answer"].as_str().unwrap().to_string(),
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
    /// The root's bytes, which the policy's `acme` names too.
    root: Vec<u8>,
    records: Records,
    /// The address that each claim names from here on, none for claims as a
    /// timber of before the names signed them.
    names: Option<&'static str>,
}

fn revision(n: u32) -> Revision {
    Revision::new(format!("{n:040x}"))
}

impl Shop {
    /// A publisher that has landed no policy and published nothing.
    fn new() -> Shop {
        let stand_in = StandIn::start();
        Shop {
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
            names: None,
        }
    }

    /// `claim` signed as `signer` by a job of the workflow file `file` on
    /// `reference`, at the claim's revision.
    fn signed(&self, claim: &Claim, signer: &str, file: &str, reference: &str) -> Envelope {
        let signer = SignerId::new(signer);
        let named = self.names.map(|address| {
            let origin = Origin {
                address: Address::parse(address),
                branch: Some(Branch::new("main")),
            };
            claim
                .clone()
                .naming(&origin, Some(&ComponentName::new("shop")))
        });
        self.job(&signer, file, (reference, &claim.revision))
            .sign(named.as_ref().unwrap_or(claim), &signer)
            .unwrap()
    }

    /// The merge queue's statement that `cli:test` passed on `build` at the
    /// revision `at`, signed as `forge` by its workflow on main.
    fn passed(&self, build: &BuildId, at: &Revision) -> Envelope {
        let forge = SignerId::new("forge");
        let run = ran(at.as_str(), build.as_str(), &[("cli:test", Outcome::Pass)]);
        self.job(&forge, SLUICE, (MAIN, at))
            .sign_statement(run, &forge)
            .unwrap()
    }

    /// The profile of a job of the workflow file `file`, on the reference and
    /// at the revision `at`, that signs as `signer`.
    fn job(&self, signer: &SignerId, file: &str, at: (&str, &Revision)) -> Workflow {
        self.stand_in.runs(file);
        self.stand_in.run_on(at.0, at.1.as_str());
        Workflow::new(signer.clone(), self.stand_in.instance()).asking(self.stand_in.job())
    }

    /// `claim` signed by chuck's plain SSH key, which marks no touch.
    fn yes(claim: &Claim) -> Envelope {
        let payload = claim.payload();
        let sig = SoftKey::new(Made::Plain, 7).sign(NAMESPACE, &pae(IN_TOTO, &payload));
        Envelope::signed(
            IN_TOTO,
            payload,
            Signature {
                signer: SignerId::new("chuck"),
                keyid: String::new(),
                sig: sig.into_bytes(),
                material: None,
            },
        )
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
        let build = BuildId::new(Digest::of(format!("shop-{version}").as_bytes()).hex());
        let verdict = judged.then(|| Carried {
            found: Found {
                seam: Seam::Landing,
                revision: revision(n),
                at: "the merge queue's record".into(),
            },
            check: Check::new("cli:test"),
            build: build.clone(),
            outcome: Outcome::Pass,
            signer: SignerId::new("forge"),
            envelope: self.passed(&build, &revision(n)),
        });
        let provenance = Provenance {
            output: OutputName::new("shop"),
            ecosystem: Ecosystem::new("file"),
            name: EcosystemName::new("shop"),
            version: Version::new(version),
            outcome: Outcome::Pass,
            made_by: None,
            executor: None,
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
            executor: None,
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

/// A policy record, a version and a move without the names; then a record, a
/// version and a move that name `acme/shop`, and a move that names it back to
/// the first version, whose claims name nothing. Each move counts.
fn a_chain_that_gains_the_names() -> Shop {
    let mut shop = Shop::new();
    let before = shop.lands(POLICY, 1, None, MAIN);
    let one = shop.publishes("0.1.0", 1, true);
    let first = shop.beta(&one, None);
    shop.names = Some("https://github.com/acme/shop");
    shop.lands(&format!("# the second\n{POLICY}"), 2, Some(&before), MAIN);
    let two = shop.publishes("0.2.0", 2, true);
    let second = shop.beta(&two, Some((&first, &one)));
    shop.beta(&one, Some((&second, &two)));
    shop
}

/// Two versions of `acme/shop`, the second's move signed by its own workflow
/// for `acme/site`.
fn another_repositorys_move() -> Shop {
    let mut shop = Shop::new();
    shop.names = Some("https://github.com/acme/shop");
    shop.lands(POLICY, 1, None, MAIN);
    let one = shop.publishes("0.1.0", 1, true);
    let two = shop.publishes("0.2.0", 2, true);
    let first = shop.beta(&one, None);
    shop.names = Some("https://github.com/acme/site");
    shop.beta(&two, Some((&first, &one)));
    shop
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
    let yes = Shop::yes(&claim);
    let first = shop.moved(yes);
    shop.beta(&two, Some((&first, &one)));
    shop
}

/// A person's review that the policy asks for: the records hold no ledger to
/// tell whose key signed it, so the move wants it.
fn a_members_review() -> Shop {
    let mut shop = Shop::new();
    let asking = POLICY.replace(
        "require = [",
        "require = [\n  { kind = \"review\", signers = [\"chuck\"] },",
    );
    shop.lands(&asking, 1, None, MAIN);
    let one = shop.publishes("0.1.0", 1, true);
    let review = Shop::yes(&Claim {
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
