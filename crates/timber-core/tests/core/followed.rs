//! One move, two gatherings: the head of `beta`'s chain checked by an
//! apply in the publishing repository, from its history, its drive store
//! and its store, and by the follower's check from its signed records
//! alone. Both read the one policy file through `Parsed`, and both
//! count the move or refuse it for the same reason, with every claim there
//! and with each check failing in turn
//! (a-follower-counts-a-followed-move-only-where-the-publishers-check-would).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::json;
use timber_core::{apply, publish, ApplyAsk};
use timber_fakes::{FakeStore, OneStore, TargetOp};
use timber_seams::{
    Asker, Branch, BuildId, Cause, ChannelId, ChannelName, Claim, ClaimKind, ComponentName, Digest,
    DriveStore, Ecosystem, EcosystemName, Envelope, Held, IndexMeta, InstallationName, Manifest,
    Moved, Name, Outcome, PolicyLanding, Promotion, Pushed, Put, Revision, Satisfied, SeamResult,
    Seams, Signer, SignerId, Store, TargetProfile, Version, Why,
};
use timber_verify::followed::{moves_told_by, Bytes, Records};
use timber_verify::index::{Descriptor, ImageIndex, Names, IMAGE_INDEX, REVISION, VERSION};
use timber_verify::policy::{Givens, Parsed, ReadFrom};

use crate::world::{self, build_of, version_of, World, HOST, MAKER};

/// The world's policy with the signers of its claims, what each version
/// carries, and `edge`, which follows `beta`.
fn policy() -> String {
    format!(
        r#"{}
[signers.{HOST}]
workflow = "https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[signers.{MAKER}]
workflow = "https://github.com/acme/shop/.github/workflows/sluice.yml@refs/heads/main"
kinds = ["verdict"]
checks = ["lib-pack:make", "lib-docs:make"]

[signers.other]
workflow = "https://github.com/acme/shop/.github/workflows/other.yml@refs/heads/main"
kinds = ["verdict"]
checks = ["lib-docs:make"]

[signers.reviewer]
ssh = "ssh-ed25519 AAAA"
kinds = ["review"]

[acceptance]
require = [
  {{ kind = "provenance", signers = ["{HOST}"] }},
  {{ kind = "verdict", check = "lib-pack:make", signers = ["{MAKER}"] }},
  {{ kind = "verdict", check = "lib-docs:make", signers = ["{MAKER}"] }},
  {{ kind = "review", signers = ["reviewer"] }},
]

[installations.lib.edge]
channel = "beta"
target.fake = {{}}
"#,
        world::POLICY
    )
}

/// A store that holds as its fake does, but each index as the bytes a
/// registry holds, an OCI image index under its own SHA-256, which is what
/// a follower is given and holds a move to; it answers the index read from
/// them.
#[derive(Clone)]
struct AsARegistry {
    held: FakeStore,
    indexes: Rc<RefCell<BTreeMap<Digest, IndexMeta>>>,
}

/// `meta` as the bytes a registry holds.
fn index_bytes(meta: &IndexMeta) -> Vec<u8> {
    let named = |key: &str, value: &str| (key.to_string(), value.to_string());
    let mut annotations = BTreeMap::from([
        named(Names::BEFORE.component, meta.component().as_str()),
        named(VERSION, meta.version().as_str()),
    ]);
    annotations.extend(meta.revision().map(|r| named(REVISION, r.as_str())));
    serde_json::to_vec(&ImageIndex {
        schema_version: 2,
        media_type: IMAGE_INDEX.into(),
        artifact_type: Names::BEFORE.index.into(),
        manifests: meta
            .artifacts()
            .iter()
            .map(|artifact| Descriptor {
                media_type: "application/vnd.oci.image.manifest.v1+json".into(),
                digest: artifact.digest.clone(),
                size: 7,
                artifact_type: None,
                annotations: BTreeMap::from([
                    named(Names::BEFORE.ecosystem, artifact.meta.ecosystem().as_str()),
                    named(Names::BEFORE.name, artifact.meta.name().as_str()),
                    named(VERSION, artifact.meta.version().as_str()),
                ]),
            })
            .collect(),
        annotations,
    })
    .unwrap()
}

impl Store for AsARegistry {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.held.put_bytes(bytes)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        let Manifest::Index(meta) = manifest else {
            return self.held.put_artifact(manifest);
        };
        let put = self.held.put_bytes(&index_bytes(meta))?;
        self.indexes
            .borrow_mut()
            .insert(put.digest.clone(), meta.clone());
        Ok(put)
    }
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        match manifest {
            Manifest::Index(meta) if Digest::of(&index_bytes(meta)) == *digest => {
                self.put_artifact(manifest)
            }
            _ => self.held.put_copy(manifest, digest),
        }
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.held.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.held.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.held.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.held.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        let held = self.held.read(digest)?;
        Ok(match self.indexes.borrow().get(digest) {
            Some(meta) => Held::Manifest(Manifest::Index(meta.clone())),
            None => held,
        })
    }
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        self.held.bytes_of(digest)
    }
    fn versions(&self, ecosystem: &Ecosystem, name: &EcosystemName) -> SeamResult<Vec<Version>> {
        self.held.versions(ecosystem, name)
    }
    fn cache_entries(&self) -> SeamResult<Vec<(BuildId, SeamResult<Pushed>)>> {
        self.held.cache_entries()
    }
    fn remove_cache_entry(&self, build: &BuildId, at: &Digest) -> SeamResult<()> {
        self.held.remove_cache_entry(build, at)
    }
}

/// What fails of the move, one thing at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fails {
    Nothing,
    /// The move is signed by a signer that the policy does not name.
    Signer,
    /// The move names requirements as the cause of a move on a publish.
    Cause,
    /// The move is signed in a run on `dev`.
    Run,
    /// The move names another index than the one its predecessor moved to.
    PredecessorsIndex,
    /// The move's claim names another revision than its version's.
    Revision,
    /// The version was published in a run on `dev`.
    BuildRecord,
    /// The verdict of an output's task is by no signer that the
    /// requirement names, so the version lacks the one it asks.
    Verdict,
    /// The review is missing.
    Review,
}

/// `lib`'s publisher, `beta` moved there twice, the last to 0.2.0.
struct Publisher {
    world: World,
    store: AsARegistry,
    policy: String,
    /// Whether the host is a computer that the policy lists by its key, in
    /// place of a workflow.
    by_key: bool,
}

fn beta() -> ChannelId {
    ChannelId::new(Some(ComponentName::new("lib")), ChannelName::new("beta"))
}

impl Publisher {
    /// The binding: the world's fakes, the store as a registry holds, and
    /// the policy read from its file.
    fn seams(&self) -> Seams {
        Seams {
            store: Box::new(self.store.clone()),
            stores: Box::new(OneStore(self.store.clone())),
            policy: Box::new(
                Parsed::new(
                    ReadFrom::Revision(self.world.head.clone()),
                    Givens::shipped().unwrap(),
                    Some(self.policy.clone().into_bytes()),
                    &|_| Ok(None),
                )
                .unwrap(),
            ),
            ..self.world.fakes.seams()
        }
    }

    fn signed(&self, claim: &Claim, signer: &str) -> Envelope {
        let id = SignerId::new(signer);
        self.world.fakes.signer.hold(&id);
        self.world.fakes.signer.sign(claim, &id).unwrap()
    }

    /// The host signs in a run on `branch`, or by its key where the policy
    /// lists it by one.
    fn host_runs_on(&self, branch: &str) {
        if self.by_key {
            self.world.fakes.signer.by_key(&SignerId::new(HOST));
            return;
        }
        let (host, branch) = (SignerId::new(HOST), Branch::new(branch));
        self.world.fakes.signer.in_run(&host, Some(&branch));
    }

    /// `beta` moved as [`Fails`] says, by a workflow.
    fn moved(fails: Fails) -> Publisher {
        Publisher::moved_by(fails, false)
    }

    /// [`Publisher::moved`], built and moved by a computer that the policy
    /// lists by its key where `by_key`, and each signer that it does not
    /// name a key's too.
    fn moved_by(fails: Fails, by_key: bool) -> Publisher {
        let mut policy = policy();
        if by_key {
            let workflow =
                "workflow = \"https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main\"";
            assert_eq!(policy.matches(workflow).count(), 1, "{policy}");
            policy = policy.replace(workflow, "ssh = \"ssh-ed25519 BBBB\"");
        }
        let mut world = World::with_declared(&policy, world::declarations_of(world::POLICY));
        world.fakes.target(&TargetProfile::new("fake"));
        let publisher = Publisher {
            store: AsARegistry {
                held: world.fakes.store.clone(),
                indexes: Rc::default(),
            },
            world,
            policy,
            by_key,
        };
        if by_key {
            publisher.host_runs_on("main");
            let unnamed = SignerId::new("mallory");
            publisher.world.fakes.signer.by_key(&unnamed);
        }
        let world = &publisher.world;
        world.tasks_passed(&["lib-pack"]);
        match fails {
            Fails::Verdict => {
                let build = build_of("lib-docs", &world.head);
                world.verdict("lib-docs:make", &build, Outcome::Pass, "other");
            }
            _ => {
                world.tasks_passed(&["lib-docs"]);
            }
        }
        world.pushed(&["lib-pack", "lib-docs"]);
        if fails == Fails::BuildRecord {
            publisher.host_runs_on("dev");
        }
        let history = world.history();
        let published = publish(&publisher.seams(), &history, &world.ask_for("lib")).unwrap();
        let published = published.components.into_iter().next().unwrap().1.unwrap();
        let (version, index) = version_of(&published);
        if fails != Fails::Review {
            let review = Claim {
                subject: index.clone(),
                kind: ClaimKind::Review,
                revision: world.head.clone(),
                build: None,
                body: json!({}),
            };
            let review = publisher.signed(&review, "reviewer");
            publisher.store.attach(index, &review).unwrap();
        }

        publisher.host_runs_on("main");
        let before = Moved {
            version: Version::new("0.1.0"),
            index: Digest::of(b"0.1.0's index"),
        };
        let first = publisher.appends(&before, None, None, world.start.clone(), HOST, fails);
        let to = Moved {
            version: version.clone(),
            index: index.clone(),
        };
        let from = match fails {
            Fails::PredecessorsIndex => Moved {
                index: Digest::of(b"another index"),
                ..before
            },
            _ => before,
        };
        let revision = match fails {
            Fails::Revision => world.start.clone(),
            _ => world.head.clone(),
        };
        let signer = match fails {
            Fails::Signer => "mallory",
            _ => HOST,
        };
        if fails == Fails::Run {
            publisher.host_runs_on("dev");
        }
        publisher.appends(&to, Some(from), Some(first), revision, signer, fails);
        publisher.host_runs_on("main");
        world.fakes.signer.hold(&SignerId::new(HOST));
        publisher
    }

    /// The policy's move of `beta` from `from` to `to` after
    /// `predecessor`, appended to its chain. Answers its digest.
    fn appends(
        &self,
        to: &Moved,
        from: Option<Moved>,
        predecessor: Option<Digest>,
        revision: Revision,
        signer: &str,
        fails: Fails,
    ) -> Digest {
        let cause = match fails {
            Fails::Cause => Cause::Requirements(vec![]),
            _ => Cause::Publish {
                revision: self.world.head.clone(),
                index: to.index.clone(),
            },
        };
        let promotion = Promotion {
            channel: beta().name.clone(),
            component: beta().component_name(),
            to: to.clone(),
            from,
            predecessor: predecessor.clone(),
            asked_by: None,
            asker: Some(Asker::Ci),
            cause: Some(cause),
            executor: None,
            policy: Satisfied {
                revision: self.world.head.clone(),
                claims: vec![],
            },
            at: timber_fakes::NOW,
        };
        let envelope = self.signed(&promotion.claim(revision), signer);
        self.world
            .fakes
            .drive_store
            .append(&beta(), &envelope, predecessor.as_ref())
            .unwrap();
        envelope.digest()
    }

    /// The records a follower of `beta` is given: its moves, the policy's
    /// record and file, and every index and claim that the store holds.
    fn records(&self) -> Records {
        let file = self.policy.as_bytes();
        let timber = SignerId::new("timber.yml");
        self.world
            .fakes
            .signer
            .in_run(&timber, Some(&self.world.main));
        let landing = PolicyLanding {
            roots: vec![],
            predecessor: None,
        };
        let record = landing.claim(Digest::of(file), self.world.head.clone());
        let record = self.signed(&record, timber.as_str());
        let seams = self.seams();
        let held = self.store.held.contents();
        Records {
            repository: "acme/shop".into(),
            branch: self.world.main.clone(),
            component: Some(ComponentName::new("lib")),
            channel: beta().name,
            moves: seams.drive_store.chain(&beta()).unwrap().claims,
            policies: vec![record],
            files: BTreeMap::from([(Digest::of(file), Bytes(file.to_vec()))]),
            indexes: self
                .store
                .indexes
                .borrow()
                .iter()
                .map(|(digest, meta)| (digest.clone(), Bytes(index_bytes(meta))))
                .collect(),
            claims: held.attached.into_values().flatten().collect(),
        }
    }

    /// What the follower's check answers of the last move, from the
    /// records alone.
    fn followed(&self) -> SeamResult<()> {
        let signers: [Box<dyn Signer>; 1] = [Box::new(self.world.fakes.signer.clone())];
        let followed = moves_told_by(&self.records(), &signers).expect("the policy record counts");
        let last = followed.moves.into_iter().last().unwrap();
        last.answer.map(|_| ())
    }

    /// What an apply of `edge` answers, the last move its channel's head,
    /// and whether the target was asked anything but the settings it is
    /// to be handed and the credentials they name, by which the reading of
    /// the policy judges those settings.
    fn applied(&self) -> (SeamResult<()>, bool) {
        self.world.fakes.signer.hold(&SignerId::new(HOST));
        let applied = apply(
            &self.seams(),
            &self.world.history(),
            &ApplyAsk {
                branch: self.world.main.clone(),
                component: Some(ComponentName::new("lib")),
                installation: InstallationName::new("edge"),
                signer: SignerId::new(HOST),
                at: timber_fakes::NOW,
            },
        );
        let target = &self.world.fakes.targets[&TargetProfile::new("fake")];
        let asked = target.calls().iter().any(|c| {
            !matches!(
                c.op,
                TargetOp::SettingsHanded | TargetOp::Credentials | TargetOp::RunGivesCredentials
            )
        });
        (applied.map(|_| ()), asked)
    }
}

/// The move that fails as `fails`, refused by both gatherings, and the
/// reason they give ([`refused_by_both`]).
fn both_refuse(fails: Fails) -> Why {
    refused_by_both(&Publisher::moved(fails), fails)
}

/// The words that an apply alone adds where it refuses the policy's move for
/// who signed it: the command that moves the channel anew is one of the
/// publishing repository, which a follower does not hold
/// (installation-apply: The refusal of a policy's move names how the channel
/// is moved anew). None where another check fails.
fn moved_anew(fails: Fails) -> Option<String> {
    let command = match fails {
        Fails::Signer | Fails::Run => "timber follow 0.2.0 --component lib",
        Fails::Cause => "timber follow --component lib",
        _ => return None,
    };
    Some(format!(
        "`{command}`, run by another signer that the policy lists for promotions, moves beta to \
         0.2.0 anew"
    ))
}

/// `publisher`'s move, refused by both gatherings for the same reason and
/// with the same words, but those that [`moved_anew`] gives the apply; and
/// the reason.
fn refused_by_both(publisher: &Publisher, fails: Fails) -> Why {
    let followed = publisher.followed();
    let (applied, asked) = publisher.applied();
    assert!(!asked, "{fails:?}: the target was asked");
    let Err(timber_seams::SeamError::Refused(followed)) = followed else {
        panic!("{fails:?}: answered {followed:?}, not refused")
    };
    let mut expected = followed.clone();
    if let Some(anew) = moved_anew(fails) {
        assert_eq!(followed.said, None, "{fails:?}");
        expected.said = Some(anew);
    }
    let expected = Err(timber_seams::SeamError::Refused(expected));
    assert_eq!(applied, expected, "{fails:?}");
    followed.why
}

#[test]
fn a_move_with_every_claim_counts_by_both() {
    let publisher = Publisher::moved(Fails::Nothing);
    assert_eq!(publisher.followed(), Ok(()));
    let (applied, asked) = publisher.applied();
    assert_eq!(applied, Ok(()));
    assert!(asked, "the target was asked nothing");
}

/// A computer that the policy lists by its key builds the version and moves
/// `beta` to it: the publisher's own apply reads the landing and counts the
/// move, and a follower, which holds no history of the branch, refuses it, since
/// a key proves none.
#[test]
fn a_computers_move_is_refused_by_a_follower_that_reads_no_landing() {
    let publisher = Publisher::moved_by(Fails::Nothing, true);
    match publisher.followed() {
        Err(timber_seams::SeamError::Refused(refused)) => assert_eq!(
            refused.why,
            Why::LandingUnread {
                signer: SignerId::new(HOST),
                branch: Branch::new("main"),
            }
        ),
        other => panic!("the follower answered {other:?}"),
    }
    let (applied, asked) = publisher.applied();
    assert_eq!(applied, Ok(()));
    assert!(asked, "the target was asked nothing");
}

#[test]
fn a_computer_that_the_policy_record_does_not_name_is_refused() {
    let publisher = Publisher::moved_by(Fails::Signer, true);
    assert_eq!(
        refused_by_both(&publisher, Fails::Signer),
        Why::NotPromoter {
            channel: beta(),
            signer: SignerId::new("mallory"),
            promoters: vec![SignerId::new(HOST)],
        }
    );
}

#[test]
fn a_move_by_an_unnamed_signer_is_refused_alike() {
    let why = both_refuse(Fails::Signer);
    assert!(format!("{why:?}").contains(HOST), "{why:?}");
}

#[test]
fn a_move_of_an_unfit_cause_is_refused_alike() {
    assert!(matches!(both_refuse(Fails::Cause), Why::CauseUnfit { .. }));
}

#[test]
fn a_move_made_in_a_run_on_another_branch_is_refused_alike() {
    assert!(matches!(both_refuse(Fails::Run), Why::MoveRun { .. }));
}

#[test]
fn a_move_from_another_index_than_its_predecessors_is_refused_alike() {
    let why = both_refuse(Fails::PredecessorsIndex);
    let named = format!("{why:?}");
    let other = Digest::of(b"another index");
    assert!(named.contains(other.as_str()), "{named}");
}

#[test]
fn a_move_naming_another_revision_is_refused_alike() {
    assert!(matches!(
        both_refuse(Fails::Revision),
        Why::MoveRevision { .. }
    ));
}

#[test]
fn a_version_with_no_build_record_is_refused_alike() {
    assert!(matches!(
        both_refuse(Fails::BuildRecord),
        Why::BuildRecord { .. }
    ));
}

#[test]
fn a_version_lacking_a_verdict_is_refused_alike() {
    assert!(matches!(
        both_refuse(Fails::Verdict),
        Why::Wanting { kind: ClaimKind::Verdict, check: Some(check), .. }
            if check.as_str() == "lib-docs:make"
    ));
}

#[test]
fn a_version_lacking_a_review_is_refused_alike() {
    assert!(matches!(
        both_refuse(Fails::Review),
        Why::Wanting {
            kind: ClaimKind::Review,
            ..
        }
    ));
}
