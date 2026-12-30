//! What the tests of a followed channel publish and are given: a
//! publisher's records, signed by the fake signers, and the reader's
//! anchors.

use std::collections::BTreeMap;

use timber_fakes::form::{ran, signed_by};
use timber_fakes::FakeSigner;
use timber_seams::{
    Address, Asker, Branch, BuildId, Cause, ChannelName, Check, Claim, ComponentName, Digest,
    Ecosystem, EcosystemName, Envelope, Moved, Outcome, OutputName, PolicyLanding, Promotion,
    Revision, RootFile, Satisfied, Seam, SeamError, SeamResult, Signer, SignerId, Version, Why,
};

use super::policy::WORKFLOW;
use super::{moves_told_by, Bytes, Followed, Records};
use crate::index::{
    names, Descriptor, ImageIndex, ImageManifest, IMAGE_INDEX, IMAGE_MANIFEST, REVISION, VERSION,
};
use crate::provenance::{Carried, Found, Provenance};

/// The publisher's policy: main's workflow promotes `beta` and records
/// each build, and each version asks the forge's verdict of `cli:test`.
pub const POLICY: &str = r#"
[[component]]
name = "shop"
outputs = ["shop"]
paths = ["**"]
prefix = "v"

[signers.main]
workflow = "https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[signers.forge]
workflow = "https://github.com/acme/shop/.github/workflows/sluice.yml@refs/heads/main"
kinds = ["verdict"]
checks = ["cli:test"]

[acceptance]
require = [
  { kind = "provenance", signers = ["main"] },
  { kind = "verdict", check = "cli:test", signers = ["forge"] },
]
"#;

/// The address of the repository followed, `acme/shop`.
pub const SHOP: &str = "https://github.com/acme/shop";

/// The revision named `n`.
pub fn revision(n: u32) -> Revision {
    Revision::new(format!("{n:040x}"))
}

/// A version published: where it moved to, its artifact with the manifest
/// that it is the digest of, the SHA-256 of its file, and its revision.
#[derive(Clone)]
pub struct Published {
    pub to: Moved,
    pub artifact: Digest,
    pub manifest: Vec<u8>,
    pub file: Digest,
    pub revision: Revision,
}

/// The publisher, and the records its reader is given.
pub struct World {
    pub signer: FakeSigner,
    /// The repository that each run of the merge queue names, null for one
    /// with none, and left out where this is none.
    pub ran_for: Option<serde_json::Value>,
    /// What each run's signed statement says of its check, whatever the
    /// record that carries it says beside it.
    pub came_to: Outcome,
    pub records: Records,
}

impl World {
    /// `beta` of `acme/shop` followed on `main`, whose workflow and forge
    /// sign in runs on it, with no record given.
    pub fn empty() -> World {
        let signer = FakeSigner::new();
        for id in [WORKFLOW, "main", "forge"] {
            signer.in_run(&SignerId::new(id), Some(&Branch::new("main")));
        }
        signer.at(Address::parse(SHOP));
        signer.component("shop");
        World {
            signer,
            ran_for: Some(serde_json::json!(SHOP)),
            came_to: Outcome::Pass,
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

    /// The world whose first policy record names `policy`.
    pub fn under(policy: &str) -> World {
        let mut world = World::empty();
        world.lands(policy, None);
        world
    }

    /// `claim` signed as `signer`.
    pub fn signed(&self, claim: &Claim, signer: &str) -> Envelope {
        let id = SignerId::new(signer);
        self.signer.hold(&id);
        self.signer.sign(claim, &id).unwrap()
    }

    /// The record of `policy`'s landing after `predecessor`, naming
    /// `roots`, signed as `signer`.
    pub fn record(
        &self,
        policy: &str,
        roots: Vec<RootFile>,
        predecessor: Option<Digest>,
        signer: &str,
    ) -> Envelope {
        let landing = PolicyLanding { roots, predecessor };
        self.signed(
            &landing.claim(Digest::of(policy.as_bytes()), revision(0xa)),
            signer,
        )
    }

    /// `policy` landed after `predecessor`: its record and its file given.
    /// Answers the record's digest.
    pub fn lands(&mut self, policy: &str, predecessor: Option<&Digest>) -> Digest {
        let record = self.record(policy, vec![], predecessor.cloned(), WORKFLOW);
        self.gives(policy.as_bytes());
        let digest = record.digest();
        self.records.policies.push(record);
        digest
    }

    /// `bytes` given by their own digest, as a file.
    pub fn gives(&mut self, bytes: &[u8]) -> Digest {
        let digest = Digest::of(bytes);
        self.records
            .files
            .insert(digest.clone(), Bytes(bytes.to_vec()));
        digest
    }

    /// `version` published at the revision `n`, its index given and
    /// none of its claims.
    pub fn publishes(&mut self, version: &str, n: u32) -> Published {
        let file = Digest::of(format!("shop {version}").as_bytes());
        let described = |media_type: &str, digest: &Digest| Descriptor {
            media_type: media_type.into(),
            digest: digest.clone(),
            size: 7,
            artifact_type: None,
            annotations: BTreeMap::new(),
        };
        let manifest = serde_json::to_vec(&ImageManifest {
            schema_version: 2,
            media_type: IMAGE_MANIFEST.into(),
            artifact_type: names::artifact("file"),
            config: described(names::META, &Digest::of(b"meta")),
            layers: vec![described("application/octet-stream", &file)],
            annotations: BTreeMap::new(),
        })
        .unwrap();
        let artifact = Digest::of(&manifest);
        let named = |key: &str, value: &str| (key.to_string(), value.to_string());
        let index = serde_json::to_vec(&ImageIndex {
            schema_version: 2,
            media_type: IMAGE_INDEX.into(),
            artifact_type: names::INDEX.into(),
            manifests: vec![Descriptor {
                media_type: IMAGE_MANIFEST.into(),
                digest: artifact.clone(),
                size: 7,
                artifact_type: None,
                annotations: BTreeMap::from([
                    named(names::ECOSYSTEM, "file"),
                    named(names::NAME, "shop"),
                    named(VERSION, version),
                ]),
            }],
            annotations: BTreeMap::from([
                named(names::COMPONENT, "shop"),
                named(VERSION, version),
                named(REVISION, revision(n).as_str()),
            ]),
        })
        .unwrap();
        let digest = Digest::of(&index);
        self.records.indexes.insert(digest.clone(), Bytes(index));
        Published {
            to: Moved {
                version: Version::new(version),
                index: digest,
            },
            artifact,
            manifest,
            file,
            revision: revision(n),
        }
    }

    /// The merge queue's statement of what `cli:test` came to on `build`
    /// at `of`'s revision, signed as `by`.
    fn run(&self, of: &Published, build: &BuildId, by: &str) -> Envelope {
        self.signer.hold(&SignerId::new(by));
        let passed = [("cli:test", self.came_to)];
        let run = ran(of.revision.as_str(), build.as_str(), &passed);
        let mut run: serde_json::Value = serde_json::from_slice(&run).unwrap();
        let executor = &mut run["predicate"]["configuration"][1]["annotations"];
        match &self.ran_for {
            Some(repository) => executor["repository"] = repository.clone(),
            None => drop(executor.as_object_mut().unwrap().remove("repository")),
        }
        signed_by(by, serde_json::to_vec(&run).unwrap())
    }

    /// The provenance of `of` by `signer`, carrying the verdict of
    /// `cli:test` that `verdict_by` signed, none where none.
    pub fn provenance(&self, of: &Published, signer: &str, verdict_by: Option<&str>) -> Envelope {
        let build = BuildId::new(format!("build of {}", of.to.version));
        let carried = verdict_by
            .map(|by| Carried {
                found: Found {
                    seam: Seam::Landing,
                    revision: of.revision.clone(),
                    at: "the forge's record".into(),
                },
                check: Check::new("cli:test"),
                build: build.clone(),
                outcome: Outcome::Pass,
                signer: SignerId::new(by),
                envelope: self.run(of, &build, by),
            })
            .into_iter()
            .collect();
        let provenance = Provenance {
            output: OutputName::new("shop"),
            ecosystem: Ecosystem::new("file"),
            name: EcosystemName::new("shop"),
            version: of.to.version.clone(),
            outcome: Outcome::Pass,
            made_by: None,
            executor: None,
            carried,
        };
        self.signed(
            &provenance.claim(of.artifact.clone(), of.revision.clone(), build),
            signer,
        )
    }

    /// `version` published at the revision `n` with every claim that
    /// [`POLICY`] asks of it.
    pub fn accepted(&mut self, version: &str, n: u32) -> Published {
        let published = self.publishes(version, n);
        let provenance = self.provenance(&published, "main", Some("forge"));
        self.records.claims.push(provenance);
        published
    }

    /// The policy's move of `channel` to `to` on its publish, after the
    /// move `before`, by its digest and where it moved to.
    pub fn promotion(
        &self,
        channel: &str,
        to: &Published,
        before: Option<(&Digest, &Published)>,
    ) -> Promotion {
        Promotion {
            channel: ChannelName::new(channel),
            component: ComponentName::new("shop"),
            to: to.to.clone(),
            from: before.map(|(_, from)| from.to.clone()),
            predecessor: before.map(|(digest, _)| digest.clone()),
            asker: Asker::Ci,
            cause: Some(Cause::Publish {
                revision: to.revision.clone(),
                index: to.to.index.clone(),
            }),
            executor: None,
            policy: Satisfied {
                revision: to.revision.clone(),
                claims: vec![],
            },
            at: 1_700_000_000,
        }
    }

    /// `promotion`, of the version at `revision`, signed as `signer` and
    /// given. Answers its digest.
    pub fn moves(&mut self, promotion: &Promotion, revision: &Revision, signer: &str) -> Digest {
        let envelope = self.signed(&promotion.claim(revision.clone()), signer);
        let digest = envelope.digest();
        self.records.moves.push(envelope);
        digest
    }

    /// The policy's move of `channel` to `to`, by main's workflow, given.
    pub fn moved(
        &mut self,
        channel: &str,
        to: &Published,
        before: Option<(&Digest, &Published)>,
    ) -> Digest {
        let promotion = self.promotion(channel, to, before);
        self.moves(&promotion, &to.revision, "main")
    }

    /// What the check answers for the records given.
    pub fn followed(&self) -> SeamResult<Followed> {
        moves_told_by(&self.records, &[Box::new(self.signer.clone())])
    }

    /// The one answer to the move `claim`.
    pub fn answer(&self, claim: &Digest) -> SeamResult<Vec<Digest>> {
        let followed = self.followed().expect("the policy records count");
        let told: Vec<_> = followed
            .moves
            .into_iter()
            .filter(|told| told.claim == *claim)
            .collect();
        assert_eq!(told.len(), 1, "{claim} is answered once");
        told.into_iter()
            .next()
            .unwrap()
            .answer
            .map(|met| met.claims)
    }
}

/// Why `answer` is refused.
pub fn why<T: std::fmt::Debug>(answer: SeamResult<T>) -> Why {
    match answer {
        Err(SeamError::Refused(refused)) => refused.why,
        other => panic!("answered {other:?}, not refused"),
    }
}

/// What `answer` says is absent.
pub fn absent<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
    match answer {
        Err(SeamError::Absent(absent)) => absent.what,
        other => panic!("answered {other:?}, not absent"),
    }
}
