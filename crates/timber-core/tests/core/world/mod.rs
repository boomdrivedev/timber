//! A repository with a shared history, two components and the fakes
//! bound, for the tests of publish, status and verify.

#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::json;
use timber_core::{
    cache_name, promote, publish, record_signed, Ask, Asked, History, PromoteAsk, Promoted,
    Publish, Published, RecordAsk, NOTES,
};
use timber_fakes::form::{self, ran_for, run, signed_by};
use timber_fakes::{FakeLanding, FakeProjection, FakeSigner, FakeStore, Fakes};
use timber_seams::{
    result_name, Artifact, AskedOf, Branch, BuildId, BuildTask, Check, Claim, ClaimKind, Component,
    ComponentName, Contents, Declarations, Digest, Ecosystem, Envelope, Fetched, Held, IndexMeta,
    LandedResult, LandedResults, Layout, Manifest, Miss, Name, NamedSigner, Outcome, Output,
    OutputName, PackAt, Packed, Pin, Pinned, Projection, Put, RanCheck, Range, Rendered, Report,
    Request, RequiredClaim, Requirement, Response, Revision, Root, Seam, SeamResult, Seams,
    Signature, SignedAs, SignedResult, Signer, SignerId, Source, Store, Upstream, Verdict, Version,
};

use crate::common::{Fixture, Repo, CLIFF_TOML, POLICY_FILE};

/// Two components: `lib`, two outputs packed in two ecosystems, and
/// `web`, one; each output made by the task `<output>:make`.
pub const POLICY: &str = r#"
[[component]]
name = "lib"
outputs = ["lib-pack", "lib-docs"]
paths = ["crates/lib/**"]
prefix = "lib-v"
projections = { lib-pack = "eco-a", lib-docs = "eco-b" }

[[component]]
name = "web"
outputs = ["site"]
paths = ["site/**"]
prefix = "web-v"
projections = { site = "eco-a" }

[build.outputs.lib-pack]
task = "lib-pack:make"

[build.outputs.lib-docs]
task = "lib-docs:make"

[build.outputs.site]
task = "site:make"
"#;

/// A policy declaring no component: the one component's `site`, packed
/// in `eco-a` and made by `site:make`, versioned under the rule's prefix
/// `v` (a-version-belongs-to-a-declared-component).
pub const UNDECLARED: &str = "outputs = [\"site\"]\n[projections]\nsite = \"eco-a\"\n\n[build.outputs.site]\ntask = \"site:make\"\n";

/// What [`POLICY`] declares, as the policy seam answers it: `lib` and
/// `web`, under the given rule, each output made by `<output>:make`.
pub fn two_components() -> Declarations {
    let (lib, web) = (ComponentName::new("lib"), ComponentName::new("web"));
    Declarations {
        components: vec![
            Component {
                name: lib.clone(),
                outputs: vec![output("lib-pack"), output("lib-docs")],
                paths: vec!["crates/lib/**".into()],
                prefix: "lib-v".into(),
            },
            Component {
                name: web.clone(),
                outputs: vec![output("site")],
                paths: vec!["site/**".into()],
                prefix: "web-v".into(),
            },
        ],
        projections: BTreeMap::from([
            (
                lib,
                BTreeMap::from([
                    (output("lib-pack"), eco("eco-a")),
                    (output("lib-docs"), eco("eco-b")),
                ]),
            ),
            (web, BTreeMap::from([(output("site"), eco("eco-a"))])),
        ]),
        tasks: made_by(&["lib-pack", "lib-docs", "site"]),
        ..Declarations::one_component()
    }
}

/// Each of `outputs` made by the task `<output>:make`, the check a
/// landing's verdict of it is of.
pub fn made_by(outputs: &[&str]) -> BTreeMap<OutputName, BuildTask> {
    outputs
        .iter()
        .map(|o| (output(o), BuildTask::new(format!("{o}:make"))))
        .collect()
}

/// What [`UNDECLARED`] declares, as the policy seam answers it: the one
/// component `repository` over every path, its output `site` packed in
/// `eco-a` and made by `site:make`.
pub fn undeclared() -> Declarations {
    let mut one = Declarations::one_component();
    one.components[0].outputs = vec![output("site")];
    one.tasks = made_by(&["site"]);
    one.projections.insert(
        ComponentName::new("repository"),
        BTreeMap::from([(output("site"), eco("eco-a"))]),
    );
    one
}

/// What the world's committed `policy` declares, as the fake policy
/// answers it: [`POLICY`]'s or [`UNDECLARED`]'s.
pub fn declarations_of(policy: &str) -> Declarations {
    if policy == POLICY {
        two_components()
    } else if policy == UNDECLARED {
        undeclared()
    } else {
        panic!("the world knows no declarations of the policy {policy}")
    }
}

/// The repository that the fakes are bound for, whose store holds no other
/// address of it: what a check reads each claim for where a test asks it
/// by itself.
pub fn at_home() -> impl timber_core::names::Repository {
    timber_verify::names::Own::of((
        || Ok(Some(timber_fakes::address())),
        || Ok(timber_seams::Taken::default()),
    ))
}

/// A claim read for `repository` alone, whatever its component.
pub fn read_for(
    repository: &dyn timber_core::names::Repository,
) -> timber_core::names::ReadFor<'_> {
    timber_core::names::ReadFor {
        repository,
        component: None,
    }
}

pub const HOST: &str = "host";
pub const LANDING: &str = "landing";

/// The signer of the results of the tasks that make outputs, whom each
/// policy that lists a signer of a result lists too.
pub const MAKER: &str = "maker";

/// [`MAKER`]'s entry, for a verdict of each task that `declared` names.
fn maker(declared: &Declarations) -> NamedSigner {
    let tasks = declared.tasks.values();
    NamedSigner {
        id: SignerId::new(MAKER),
        verified_by: format!("{MAKER}'s key"),
        kinds: vec![ClaimKind::Verdict],
        checks: tasks.map(|task| Check::new(task.as_str())).collect(),
        root: None,
        installations: None,
        machines: None,
    }
}

/// The store as the host's bindings name it, which the record keeps of
/// each version (the-host-binds-its-seams-in-one-file).
pub fn store() -> Source {
    Source::new(Seam::Store, "layout /srv/timber/layout")
}

pub struct World {
    pub fixture: Fixture,
    pub shared: Repo,
    pub repo: Repo,
    pub fakes: Fakes,
    pub main: Branch,
    /// The revision both components were first tagged at.
    pub start: Revision,
    /// The revision a publish is asked of: one commit after `start`,
    /// touching `lib` alone.
    pub head: Revision,
    /// What the fake policy answers the repository declares, at every
    /// revision.
    pub declared: Declarations,
}

pub fn eco(name: &str) -> Ecosystem {
    Ecosystem::new(name)
}

pub fn output(name: &str) -> OutputName {
    OutputName::new(name)
}

/// The build identity the fake build reports `output` at `revision`
/// from.
pub fn build_of(output: &str, revision: &Revision) -> BuildId {
    BuildId::new(format!("{output}@{}", &revision.as_str()[..7]))
}

/// The person every world's person's moves are signed by: a member under
/// `acme`, whom the fake signer tells as [`MEMBER`].
pub const CHUCK: &str = "chuck";

/// The id of `chuck`'s principal.
pub const MEMBER: &str = "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f";

/// The root `acme`, as a policy over the fakes holds it.
pub fn acme() -> Root {
    Root {
        name: "acme".into(),
        domain: Digest::of(b"acme's first entry"),
    }
}

/// `chuck`, listed as [`MEMBER`] under `acme`, who may claim a promotion.
pub fn chuck() -> NamedSigner {
    NamedSigner {
        id: SignerId::new(CHUCK),
        verified_by: format!("{MEMBER}@acme"),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: Some(acme()),
        installations: None,
        machines: None,
    }
}

/// The person a change of the approvers adds: a member under `acme`,
/// whom the fake signer tells as `sha256:a11c…` once a test makes her one.
pub const ALICE: &str = "alice";

/// `alice`, listed as `sha256:a11c…` under `acme`, who may claim a promotion.
pub fn alice() -> NamedSigner {
    NamedSigner {
        id: SignerId::new(ALICE),
        verified_by: "sha256:a11c06c97f0e00af1a1fc3328fa763a9269723c8db8fac4f93af71db186d6e90@acme"
            .into(),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: Some(acme()),
        installations: None,
        machines: None,
    }
}

/// `required` with its approvers named as `approvers`.
pub fn naming(
    required: &timber_seams::Required,
    approvers: Vec<NamedSigner>,
) -> timber_seams::Required {
    match required {
        timber_seams::Required::Channel {
            claims,
            promotes_from,
            promoted_by,
            ..
        } => timber_seams::Required::Channel {
            claims: claims.clone(),
            promotes_from: promotes_from.clone(),
            promoted_by: promoted_by.clone(),
            approvers: timber_seams::Approvers::NoneNamed(approvers),
        },
        other => other.clone(),
    }
}

/// The statement of the move `asked` answered, signed by `signer` as the
/// fake signer signs on the member's own device; a panic where the ask
/// answered no move.
pub fn signed_move(asked: &Asked, signer: &str) -> Envelope {
    let device = FakeSigner::new();
    device.hold(&SignerId::new(signer));
    signed_on(asked, &device, signer)
}

/// The statement of the move `asked` answered, signed by `signer` on
/// `device`, which holds it and signs as its test scripts.
pub fn signed_on(asked: &Asked, device: &FakeSigner, signer: &str) -> Envelope {
    let Asked::Move { statement, .. } = asked else {
        panic!("the ask answered no move to sign: {asked:?}")
    };
    let unsigned = Envelope::signed(
        &statement.payload_type,
        statement.payload.as_bytes().to_vec(),
        Signature {
            signer: SignerId::new(signer),
            keyid: String::new(),
            sig: vec![],
            material: None,
        },
    );
    let claim = Claim::from_envelope(&unsigned).expect("the statement holds a claim");
    assert_eq!(
        claim.payload(),
        statement.payload.as_bytes(),
        "the statement signed is not the one asked"
    );
    device.sign(&claim, &SignerId::new(signer)).unwrap()
}

/// A person's move `ask` asks over `seams`, signed by `signer` and
/// recorded on `history`'s branch at the ask's moment; the ask's refusal
/// where it refused, and a panic where it answered no move.
pub fn person_moves(
    seams: &Seams,
    history: &History,
    ask: &PromoteAsk,
    signer: &str,
) -> SeamResult<Promoted> {
    let asked = promote(seams, history, ask)?;
    record_signed(
        seams,
        history,
        &RecordAsk {
            branch: ask.branch.clone(),
            envelope: signed_move(&asked, signer),
            at: ask.at,
        },
    )
}

/// The fake signer, each of whose signatures verifies through a listing of
/// its signer under one key alone, as a real one's does: the key each
/// envelope of `under` was signed by, whatever comment follows it. An envelope it does not name verifies
/// through any listing of its signer, as the fake's own does.
pub struct Keyed {
    pub inner: FakeSigner,
    pub under: BTreeMap<Digest, String>,
}

impl Signer for Keyed {
    fn sign(&self, claim: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        self.inner.sign(claim, identity)
    }

    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        signed_as: SignedAs,
    ) -> SeamResult<timber_seams::Made> {
        let key = self.under.get(&attestation.digest());
        let under: Vec<NamedSigner> = signers
            .iter()
            .filter(|listing| {
                key.is_none_or(|key| {
                    let comment = listing.verified_by.strip_prefix(key.as_str());
                    comment.is_some_and(|c| c.is_empty() || c.starts_with(' '))
                }) || attestation.sole().is_none_or(|s| s.signer != listing.id)
            })
            .cloned()
            .collect();
        self.inner.verify(attestation, &under, signed_as)
    }

    fn reads(&self, listing: &NamedSigner) -> bool {
        self.inner.reads(listing)
    }

    fn lists_a_key(&self, listing: &NamedSigner) -> bool {
        self.inner.lists_a_key(listing)
    }

    fn public_half(
        &self,
        listing: &NamedSigner,
    ) -> SeamResult<Option<timber_seams::domain::KeyLine>> {
        self.inner.public_half(listing)
    }

    /// The key that `under` gives the envelope, for a result alone.
    fn listing_of(&self, attestation: &Envelope, signed_as: SignedAs) -> Option<String> {
        let key = self.under.get(&attestation.digest()).cloned();
        key.filter(|_| signed_as == SignedAs::Result)
    }
}

/// `world`'s seams, its signer's signature of each envelope of `under`
/// verifying under the key beside it alone ([`Keyed`]).
pub fn seams_keyed(world: &World, under: &[(Digest, &str)]) -> Seams {
    Seams {
        signers: vec![Box::new(Keyed {
            inner: world.fakes.signer.clone(),
            under: under
                .iter()
                .map(|(envelope, key)| (envelope.clone(), key.to_string()))
                .collect(),
        })],
        ..world.fakes.seams()
    }
}

/// The policy at `revision` holds `aprovers` where `approvers` belongs, a
/// key that timber does not know: the key as an answer names it.
pub fn misspelled(
    policy: &timber_fakes::FakePolicy,
    revision: &Revision,
) -> Vec<timber_seams::UnknownKey> {
    let (table, key, instead) = ("[channels.stable]", "aprovers", "approvers");
    policy.unknown_at(revision, &[(Some(table), key, Some(instead))]);
    vec![timber_seams::UnknownKey {
        revision: revision.clone(),
        table: Some(table.into()),
        key: key.into(),
        instead: Some(instead.into()),
    }]
}

/// The system that every signed run of a test ran on.
pub const SYSTEM: &str = "x86_64-linux";

/// A pass of `check` at `build` that made `files`.
pub fn passed(check: &str, build: &BuildId, files: &[Digest]) -> RanCheck {
    RanCheck {
        check: Check::new(check),
        build: build.clone(),
        outcome: Outcome::Pass,
        files: files.to_vec(),
    }
}

/// The bytes of a run of `checks` on [`SYSTEM`], signed by `signer`, as the
/// fake landing reads them.
pub fn signed_run(checks: &[RanCheck], signer: &str) -> Vec<u8> {
    let results: Vec<_> = checks
        .iter()
        .map(|ran| json!({ "check": ran.check, "key": ran.build, "outcome": ran.outcome }))
        .collect();
    let statement = serde_json::to_vec(&run("a combination", SYSTEM, &results)).unwrap();
    FakeLanding::written(&SignedResult {
        envelope: signed_by(signer, statement),
        system: SYSTEM.into(),
        checks: checks.to_vec(),
    })
}

/// `bytes` held in `store` as a signed result, and their digest.
pub fn result_in(store: &FakeStore, bytes: &[u8]) -> Digest {
    let digest = store.put_bytes(bytes).unwrap().digest;
    store.name(&result_name(&digest), &digest, None).unwrap();
    digest
}

/// `bytes` held in `store` as a file that `build` made, under the name of
/// both, and their digest.
pub fn file_in(store: &FakeStore, build: &BuildId, bytes: &str) -> Digest {
    let digest = store.put_bytes(bytes.as_bytes()).unwrap().digest;
    let name = timber_core::cache_name_at(build, &digest);
    store.name(&name, &digest, None).unwrap();
    digest
}

/// The line of a landing commit that names the result at `digest` for
/// `check`.
pub fn line(check: &str, digest: &Digest) -> LandedResult {
    LandedResult {
        check: Check::new(check),
        system: SYSTEM.into(),
        digest: digest.clone(),
    }
}

/// `signer`, listed for the verdicts of `checks`.
pub fn verdicts_by(signer: &str, checks: Vec<Check>) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(signer),
        verified_by: format!("{signer}'s key"),
        kinds: vec![ClaimKind::Verdict],
        checks,
        root: None,
        machines: None,
        installations: None,
    }
}

impl World {
    /// `channel`'s approvers changed by the head and no signature over it
    /// held: the first policy at `start`, landed, whose policy for the
    /// channel is the one every revision answers, and at the head
    /// `required` naming `chuck` and `alice`, a member the fake signer
    /// tells; a signature over the head is about the digest that a version
    /// published at it names
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    pub fn approvers_change(
        &self,
        channel: &timber_seams::ChannelId,
        required: &timber_seams::Required,
    ) {
        self.fakes.landing.land(&self.main, &self.start);
        self.fakes.landing.land(&self.main, &self.head);
        self.fakes.member(
            &SignerId::new(ALICE),
            &timber_fakes::person(
                "sha256:a11c06c97f0e00af1a1fc3328fa763a9269723c8db8fac4f93af71db186d6e90",
            ),
            &acme(),
        );
        self.fakes.policy.first_policy(&self.start);
        self.fakes.policy.require_at(
            &self.head,
            timber_seams::Audience::Channel(channel.clone()),
            naming(required, vec![chuck(), alice()]),
        );
        self.fakes.policy.signs_over(
            &self.head,
            timber_seams::SignedOver {
                policy: timber_seams::SignedOver::nothing().policy,
                roots: vec![],
                members: vec![chuck(), alice()],
            },
        );
    }

    /// `signer`'s signed policy over the policy at `at`, signed on a
    /// device of their own.
    pub fn policy_signed(&self, at: &Revision, signer: &str) -> timber_seams::SignedPolicy {
        let over = timber_seams::Policy::signed_over(&self.fakes.policy, at).unwrap();
        let claim = timber_seams::PolicyChange {
            roots: over.roots.clone(),
        }
        .claim(over.policy.clone(), at.clone());
        let device = FakeSigner::new();
        device.hold(&SignerId::new(signer));
        timber_seams::SignedPolicy {
            branch: self.main.clone(),
            revision: at.clone(),
            policy: over.policy,
            envelope: device.sign(&claim, &SignerId::new(signer)).unwrap(),
            channels: vec![],
            installations: vec![],
        }
    }

    /// A person's move `ask` asks over the world's fakes, signed by
    /// `chuck` and recorded ([`person_moves`]).
    pub fn chuck_moves(&self, ask: &PromoteAsk) -> SeamResult<Promoted> {
        person_moves(&self.fakes.seams(), &self.history(), ask, CHUCK)
    }

    /// The repository, its shared history and the fakes: the policy and
    /// the notes' template, `lib` and `web` tagged at `start`, one feature on `lib` since, landed on `main`,
    /// every output built and passing, the host's identity at hand, and
    /// both ecosystems bound.
    pub fn new() -> World {
        World::with_policy(POLICY)
    }

    pub fn with_policy(policy: &str) -> World {
        World::with_head(policy, "feat: lib grows")
    }

    /// The world under `policy` whose head is one commit on `lib` with
    /// the message `subject`: a feature makes `lib` a release, and a chore
    /// a prerelease
    /// (the-version-is-derived-from-history-after-the-landing).
    pub fn with_head(policy: &str, subject: &str) -> World {
        World::founded(policy, declarations_of(policy), subject)
    }

    /// The world whose history commits the policy file `file` and whose
    /// fake policy answers `declared`, at every revision.
    pub fn with_declared(file: &str, declared: Declarations) -> World {
        World::founded(file, declared, "feat: lib grows")
    }

    fn founded(policy: &str, declared: Declarations, subject: &str) -> World {
        let fixture = Fixture::new();
        let shared = fixture.bare("shared.git");
        let repo = fixture.clone_of(&shared, "repo");
        repo.commit(
            "chore: policy",
            &[(POLICY_FILE, policy), ("cliff.toml", CLIFF_TOML)],
        );
        let start = repo.touch("feat: start", &["crates/lib", "site"]);
        repo.tag("lib-v0.1.0", &start);
        repo.tag("web-v0.1.0", &start);
        let head = repo.touch(subject, &["crates/lib"]);
        repo.push(&[
            "refs/heads/main",
            "refs/tags/lib-v0.1.0",
            "refs/tags/web-v0.1.0",
        ]);

        let main = Branch::new("main");
        let mut world = World {
            fixture,
            shared,
            repo,
            fakes: Fakes::new(),
            main,
            start,
            head,
            declared,
        };
        world.fakes = world.fakes_alike();
        world
    }

    /// Fakes as the world first bound them: the head landed on `main`,
    /// every output built and passing, the host's identity at hand,
    /// signing as main's CI job does in a run on `main`, both ecosystems
    /// bound, the world's declarations the policy's, and the bound store
    /// opened for a record naming [`store`], the store the world's publishes
    /// record; nothing asked of them yet.
    pub fn fakes_alike(&self) -> Fakes {
        let mut fakes = Fakes::new();
        fakes.stores.bind(&store().profile, fakes.store.clone());
        fakes.policy.declares(self.declared.clone());
        fakes.policy.makers(&[maker(&self.declared)]);
        fakes.landing.land(&self.main, &self.head);
        fakes.signer.hold(&SignerId::new(HOST));
        fakes.signer.in_run(&SignerId::new(HOST), Some(&self.main));
        fakes.member(
            &SignerId::new(CHUCK),
            &timber_fakes::person(MEMBER),
            &acme(),
        );
        fakes.projection(&eco("eco-a"));
        fakes.projection(&eco("eco-b"));
        for o in ["lib-pack", "lib-docs", "site"] {
            fakes.build.made(
                &self.head,
                &OutputName::new(o),
                Report {
                    build: build_of(o, &self.head),
                    outcome: Outcome::Pass,
                    files: vec![format!("dist/{o}.tar")],
                },
            );
        }
        fakes
    }

    /// `output` built at the head from its own build identity, ending in
    /// `outcome`.
    pub fn made(&self, output: &str, outcome: Outcome) {
        self.fakes.build.made(
            &self.head,
            &OutputName::new(output),
            Report {
                build: build_of(output, &self.head),
                outcome,
                files: vec![format!("dist/{output}.tar")],
            },
        );
    }

    /// One commit more on `lib` with the message `subject`, landed on
    /// `main`, every output built and passing there: a revision a later
    /// version is published from.
    pub fn next(&self, subject: &str) -> Revision {
        self.next_touching(subject, &["crates/lib"])
    }

    /// One commit more with the message `subject` changing one file under
    /// each of `paths`, landed on `main`, every output built and passing
    /// there.
    pub fn next_touching(&self, subject: &str, paths: &[&str]) -> Revision {
        let revision = self.repo.touch(subject, paths);
        self.landed(&revision);
        revision
    }

    /// `revision` landed on `main`, every output built and passing there.
    pub fn landed(&self, revision: &Revision) {
        self.fakes.landing.land(&self.main, revision);
        for o in ["lib-pack", "lib-docs", "site"] {
            self.fakes.build.made(
                revision,
                &OutputName::new(o),
                Report {
                    build: build_of(o, revision),
                    outcome: Outcome::Pass,
                    files: vec![format!("dist/{o}.tar")],
                },
            );
        }
    }

    pub fn ask(&self) -> Ask {
        Ask {
            branch: self.main.clone(),
            revision: self.head.clone(),
            component: None,
            signer: SignerId::new(HOST),
            store: store(),
            tree: self.repo.path.display().to_string(),
            at: timber_fakes::NOW,
            drive: None,
            fresh_mark: timber_seams::Mark::of([7; 16]),
            visibility: Ok(timber_core::Visibility::Public),
        }
    }

    pub fn ask_for(&self, component: &str) -> Ask {
        Ask {
            component: Some(ComponentName::new(component)),
            ..self.ask()
        }
    }

    pub fn history(&self) -> History {
        self.repo.history()
    }

    pub fn publish(&self, ask: &Ask) -> SeamResult<Publish> {
        let history = self.history();
        publish(&self.fakes.seams(), &history, ask)
    }

    /// The one component's answer of a publish that answered.
    pub fn publish_one(&self, ask: &Ask) -> SeamResult<Published> {
        let publish = self.publish(ask).expect("the publish answered");
        assert_eq!(publish.components.len(), 1, "{publish:?}");
        publish.components.into_iter().next().unwrap().1
    }

    /// A verdict the landing recorded for the head, of `check` on `build`,
    /// signed by `signer` as the fake signer signs.
    pub fn verdict(&self, check: &str, build: &BuildId, outcome: Outcome, signer: &str) -> Verdict {
        let verdict = self.verdict_of(&self.head, (check, outcome), build, signer);
        self.fakes.landing.verdict(&self.head, verdict.clone());
        verdict
    }

    /// [`verdict_at`] of one check, for the repository at the address that it
    /// has now.
    fn verdict_of(
        &self,
        revision: &Revision,
        check: (&str, Outcome),
        build: &BuildId,
        signer: &str,
    ) -> Verdict {
        let address = self.fakes.roots.address_now();
        verdicts_for(address.as_ref(), revision, &[check], build, signer).remove(0)
    }

    /// The result of `check` at `revision` itself, recorded there by
    /// `signer` before or after a publish; answers its envelope's digest.
    pub fn checked(
        &self,
        revision: &Revision,
        check: &str,
        outcome: Outcome,
        signer: &str,
    ) -> Digest {
        let system = BuildId::new(format!("{check} on x86_64-linux"));
        let result = self.verdict_of(revision, (check, outcome), &system, signer);
        self.fakes.landing.check(revision, result.clone());
        result.envelope.digest()
    }

    /// A passing verdict the landing recorded for the head of each of
    /// `outputs`' tasks, `<output>:make`, on its build identity, as the
    /// landing's checks that made them record it
    /// (a-publish-with-verdicts-asks-the-build-seam-for-nothing), signed by
    /// one whom the policy lists.
    pub fn tasks_passed(&self, outputs: &[&str]) -> Vec<Verdict> {
        self.fakes.policy.lists_makers();
        outputs
            .iter()
            .map(|o| {
                let task = format!("{o}:make");
                self.verdict(&task, &build_of(o, &self.head), Outcome::Pass, MAKER)
            })
            .collect()
    }

    /// The landing of the head names `lines` as its signed results, whose
    /// signer the policy lists as [`LANDING`] for each check they name.
    pub fn names(&self, lines: &[LandedResult]) {
        let named = LandedResults::Named(lines.to_vec());
        self.fakes.landing.results(&self.head, named);
        let checks = lines.iter().map(|line| line.check.clone()).collect();
        self.fakes.policy.signers(&[verdicts_by(LANDING, checks)]);
    }

    /// A signed run of each of `outputs`' tasks held in `store` with the
    /// file that each made, and the line that names it for each, in order.
    pub fn results_in(&self, store: &FakeStore, outputs: &[&str]) -> Vec<LandedResult> {
        outputs
            .iter()
            .map(|o| {
                let build = build_of(o, &self.head);
                let file = file_in(store, &build, &format!("the archive of {build}"));
                let task = format!("{o}:make");
                let bytes = signed_run(&[passed(&task, &build, &[file])], LANDING);
                line(&task, &result_in(store, &bytes))
            })
            .collect()
    }

    /// Each of `outputs`' tasks passed at `revision` as
    /// [`tasks_passed`](World::tasks_passed) has it, and the store holds its
    /// cache entry, so a publish there takes each under a policy that lists a
    /// signer of results.
    pub fn made_at(&self, revision: &Revision, outputs: &[&str]) {
        for o in outputs {
            let build = build_of(o, revision);
            let task = format!("{o}:make");
            let verdict = self.verdict_of(revision, (&task, Outcome::Pass), &build, MAKER);
            self.fakes.landing.verdict(revision, verdict);
            let bytes = format!("the archive of {build}");
            let digest = self.fakes.store.put_bytes(bytes.as_bytes()).unwrap().digest;
            let name = cache_name(&build);
            self.fakes.store.name(&name, &digest, None).unwrap();
            self.fakes.landing.pushed(&build, &digest);
        }
        self.fakes.policy.lists_makers();
    }

    /// The cache entry of each of `outputs`' build identities at the head
    /// held in the store under `cache/<build identity>`, as a check job's
    /// push before the landing leaves it, and named by each pass of the build
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks,
    /// a-pass-names-the-digest-of-each-file-its-check-made).
    pub fn pushed(&self, outputs: &[&str]) {
        for o in outputs {
            let build = build_of(o, &self.head);
            let bytes = format!("the archive of {build}");
            let digest = self.fakes.store.put_bytes(bytes.as_bytes()).unwrap().digest;
            self.fakes
                .store
                .name(&cache_name(&build), &digest, None)
                .unwrap();
            self.fakes.landing.pushed(&build, &digest);
        }
    }
}

/// The result of each of `checks` on `build`, a system's run of them at
/// `revision`, all held in one envelope that `signer` signed as the fake
/// signer signs, as the landing answers them.
pub fn verdict_at(
    revision: &Revision,
    checks: &[(&str, Outcome)],
    build: &BuildId,
    signer: &str,
) -> Vec<Verdict> {
    let address = timber_fakes::address();
    verdicts_for(Some(&address), revision, checks, build, signer)
}

/// [`verdict_at`], for the repository at `address`, or for one with none.
fn verdicts_for(
    address: Option<&timber_seams::Address>,
    revision: &Revision,
    checks: &[(&str, Outcome)],
    build: &BuildId,
    signer: &str,
) -> Vec<Verdict> {
    let id = SignerId::new(signer);
    let run = ran_for(address, revision.as_str(), build.as_str(), checks);
    let envelope = signed_by(signer, run);
    checks
        .iter()
        .map(|(check, outcome)| Verdict {
            check: Check::new(*check),
            build: build.clone(),
            outcome: *outcome,
            signer: id.clone(),
            envelope: envelope.clone(),
            found: format!("the fake landing's record of {check} on {build}"),
            files: Vec::new(),
            replays: Vec::new(),
        })
        .collect()
}

/// A pass of `check` on `build` at `revision` that `signer` signed for the
/// repository at `address`.
pub fn passed_at(
    address: &str,
    revision: &Revision,
    (check, build): (&str, &BuildId),
    signer: &str,
) -> Verdict {
    let address = timber_seams::Address::parse(address);
    let passed = [(check, Outcome::Pass)];
    verdicts_for(address.as_ref(), revision, &passed, build, signer).remove(0)
}

/// That `signer` answered `check` on `build` at `revision` from an earlier
/// pass, for the repository at `address`.
pub fn replayed_at(
    address: &str,
    revision: &Revision,
    (check, build): (&str, &BuildId),
    signer: &str,
) -> timber_seams::Replay {
    let replayed = json!({
        "check": check, "key": build, "outcome": Outcome::Pass, "replayed": true,
    });
    let run = run(revision.as_str(), "x86_64-linux", &[replayed]);
    let run = form::run_for(timber_seams::Address::parse(address).as_ref(), run);
    timber_seams::Replay {
        signer: SignerId::new(signer),
        envelope: signed_by(signer, serde_json::to_vec(&run).unwrap()),
        found: format!("the fake landing's record of {check} on {build}"),
    }
}

/// The version a published answer names, and its index.
pub fn version_of(published: &Published) -> (&Version, &Digest) {
    match published {
        Published::Version { version, index, .. } => (version, index),
        Published::Unchanged { .. } | Published::Waiting { .. } => {
            panic!("no version: {published:?}")
        }
    }
}

/// What a projection was asked to pack, and what `watch` saw then.
pub type Seen<T> = Rc<RefCell<Vec<T>>>;

/// A projection that delegates to a fake and, at each pack, records what
/// `watch` sees, so a test reads what held when packing began.
pub struct Watched<T, F: Fn() -> T> {
    pub inner: FakeProjection,
    pub watch: F,
    pub seen: Seen<T>,
}

impl<T, F: Fn() -> T> Projection for Watched<T, F> {
    fn pack(
        &self,
        output: &Output,
        at: &BuildId,
        version: Option<&PackAt<'_>>,
    ) -> SeamResult<Packed> {
        self.seen.borrow_mut().push((self.watch)());
        self.inner.pack(output, at, version)
    }

    fn render(&self, contents: Contents<'_>, at: &str) -> SeamResult<Rendered> {
        self.inner.render(contents, at)
    }

    fn serve(&self, layout: &Layout, request: &Request, miss: Miss<'_>) -> SeamResult<Response> {
        self.inner.serve(layout, request, miss)
    }

    fn pinned(&self, checkout: &str) -> SeamResult<Vec<Pin>> {
        self.inner.pinned(checkout)
    }

    fn requires(&self, held: &Artifact) -> SeamResult<Vec<Requirement>> {
        self.inner.requires(held)
    }

    fn satisfying(&self, range: &Range, versions: &[Version]) -> SeamResult<Vec<Version>> {
        self.inner.satisfying(range, versions)
    }

    fn fetch(&self, upstream: &Upstream, pin: &Pinned) -> SeamResult<Fetched> {
        self.inner.fetch(upstream, pin)
    }
}

/// Every name `store` was asked to resolve since its call `since`, in
/// the order asked.
pub fn resolved_since(store: &FakeStore, since: usize) -> Vec<String> {
    store.calls()[since..]
        .iter()
        .filter(|c| c.op == timber_fakes::StoreOp::Resolve)
        .map(|c| c.given["name"].as_str().unwrap().to_string())
        .collect()
}

/// A store that puts as its fake does, but an index with no artifact of
/// the notes' ecosystem, as a publisher that names none put it.
pub struct BeforeNotes(pub FakeStore);

impl Store for BeforeNotes {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.0.put_bytes(bytes)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        let Manifest::Index(meta) = manifest else {
            return self.0.put_artifact(manifest);
        };
        let outputs = meta
            .artifacts()
            .iter()
            .filter(|a| a.meta.ecosystem().as_str() != NOTES)
            .cloned()
            .collect();
        let index = IndexMeta::new(meta.component().clone(), meta.version().clone(), outputs);
        self.0.put_artifact(&Manifest::Index(index.unwrap()))
    }
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        self.0.put_copy(manifest, digest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.0.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.0.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.0.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.0.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.0.read(digest)
    }
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        self.0.bytes_of(digest)
    }
    fn versions(
        &self,
        ecosystem: &timber_seams::Ecosystem,
        name: &timber_seams::EcosystemName,
    ) -> SeamResult<Vec<timber_seams::Version>> {
        self.0.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.0.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        listed: &timber_seams::Pushed,
    ) -> SeamResult<()> {
        self.0.remove_cache_entry(build, listed)
    }
}

/// A store that holds as its fake does but drops each link attached to
/// it, as a store that a publish with no link left.
pub struct BeforeLinks(pub FakeStore);

impl Store for BeforeLinks {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.0.put_bytes(bytes)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.0.put_artifact(manifest)
    }
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        self.0.put_copy(manifest, digest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        let link = Claim::from_envelope(attestation).is_some_and(|c| c.kind == ClaimKind::Link);
        if link {
            return Ok(Put {
                digest: attestation.digest(),
                held_already: false,
            });
        }
        self.0.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.0.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.0.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.0.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        self.0.read(digest)
    }
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        self.0.bytes_of(digest)
    }
    fn versions(
        &self,
        ecosystem: &timber_seams::Ecosystem,
        name: &timber_seams::EcosystemName,
    ) -> SeamResult<Vec<timber_seams::Version>> {
        self.0.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.0.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        listed: &timber_seams::Pushed,
    ) -> SeamResult<()> {
        self.0.remove_cache_entry(build, listed)
    }
}

/// `world`'s `lib` published by a publisher that signs no link: its index
/// carries no link, whatever its publish recorded.
pub fn published_before_links(world: &World) -> Published {
    let history = world.history();
    let mut seams = world.fakes.seams();
    seams.store = Box::new(BeforeLinks(world.fakes.store.clone()));
    let publish = publish(&seams, &history, &world.ask_for("lib")).unwrap();
    publish.components.into_iter().next().unwrap().1.unwrap()
}

/// `world`'s `lib` published by a publisher that makes no notes: its index names
/// the two outputs' artifacts and no notes, and its publish recorded
/// through the drive store names no notes' commits, as that publisher recorded
/// it.
pub fn published_before_notes(world: &World) -> Published {
    let history = world.history();
    let mut seams = world.fakes.seams();
    seams.store = Box::new(BeforeNotes(world.fakes.store.clone()));
    seams.drive_store = Box::new(NoNotes(world.fakes.drive_store.clone()));
    let publish = publish(&seams, &history, &world.ask_for("lib")).unwrap();
    publish.components.into_iter().next().unwrap().1.unwrap()
}

/// The drive store of a publisher that makes no notes: each publish recorded naming
/// no notes' commits.
struct NoNotes(timber_fakes::FakeDriveStore);

impl timber_seams::DriveStore for NoNotes {
    fn append(
        &self,
        c: &timber_seams::ChannelId,
        p: &timber_seams::Envelope,
        d: Option<&Digest>,
    ) -> SeamResult<Digest> {
        self.0.append(c, p, d)
    }
    fn chain(&self, c: &timber_seams::ChannelId) -> SeamResult<timber_seams::Chain> {
        self.0.chain(c)
    }
    fn record(&self, r: &timber_seams::Record) -> SeamResult<()> {
        match r {
            timber_seams::Record::Publish(p) => {
                self.0
                    .record(&timber_seams::Record::Publish(timber_seams::Publish {
                        notes: None,
                        ..p.clone()
                    }))
            }
            other => self.0.record(other),
        }
    }
    fn published(
        &self,
        c: Option<&timber_seams::ComponentName>,
    ) -> SeamResult<Vec<timber_seams::Publish>> {
        self.0.published(c)
    }
    fn reports(
        &self,
        e: &timber_seams::InstallationName,
        c: &timber_seams::ComponentName,
    ) -> SeamResult<timber_seams::HeldReports> {
        self.0.reports(e, c)
    }
    fn refusals(&self) -> SeamResult<Vec<timber_seams::ActRefused>> {
        self.0.refusals()
    }
    fn policies(&self) -> SeamResult<Vec<timber_seams::DeclaredPolicy>> {
        self.0.policies()
    }
    fn signed_policies(&self) -> SeamResult<timber_seams::HeldSignedPolicies> {
        self.0.signed_policies()
    }
    fn sync(&self) -> SeamResult<timber_seams::StoreSync> {
        self.0.sync()
    }
    fn tree(&self) -> SeamResult<timber_seams::domain::Tree> {
        self.0.tree()
    }

    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<timber_seams::domain::Root>>> {
        self.0.roots(sizes)
    }

    fn place(&self, envelope: &Digest) -> SeamResult<timber_seams::Placed> {
        self.0.place(envelope)
    }
    fn read(&self) -> SeamResult<timber_seams::Read> {
        self.0.read()
    }
}

/// Two checks a channel requires of a version, and the build pool whose
/// signed results count for them.
pub const TOOLS: &str = "cli:test-tools";
pub const E2E: &str = "cli:test-e2e";
pub const FORGE: &str = "forge";

/// `check` required of the version itself, from [`FORGE`], which may claim
/// a verdict of it.
pub fn required_check(check: &str) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Check,
        check: Some(Check::new(check)),
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![NamedSigner {
            id: SignerId::new(FORGE),
            verified_by: format!("{FORGE}'s key"),
            kinds: vec![ClaimKind::Verdict],
            checks: vec![Check::new(check)],
            root: None,
            installations: None,
            machines: None,
        }],
        asked_of: AskedOf::Version,
    }
}

/// The address of the repository that the fakes are bound for.
pub const APP: &str = "https://github.com/acme/app";

/// The address of another repository, whose policy lists the same signers.
pub const SITE: &str = "https://github.com/acme/site";

/// The listing of the key that this computer's own merge queue signs by.
pub const OWN_KEY: &str = "ssh-ed25519 own";

impl World {
    /// The checkout's repository is at `address` from now, none for one with
    /// no address, and so is that of each claim that a test leaves unnamed. The
    /// results of one with none are by this computer's own key.
    pub fn is_at(&self, address: Option<&str>) {
        if address.is_none() {
            for signer in [LANDING, MAKER] {
                self.fakes.signer.lists(&SignerId::new(signer), OWN_KEY);
            }
            self.fakes.roots.signs_results_by(Some(OWN_KEY));
        }
        let address = address.map(|at| timber_seams::Address::parse(at).unwrap());
        self.fakes.roots.set_address(address.clone());
        self.fakes.signer.at(address);
    }

    /// How often the drive store was asked for the addresses that it holds.
    pub fn takens_asked(&self) -> usize {
        let calls = self.fakes.drive_store.calls();
        let taken = |c: &&timber_fakes::Call<timber_fakes::DriveStoreOp>| {
            c.op == timber_fakes::DriveStoreOp::Taken
        };
        calls.iter().filter(taken).count()
    }
}

/// `claim` with the repository that the fakes are bound for, as every claim
/// that timber signs names one.
pub fn at_app(claim: Claim) -> Claim {
    let origin = timber_seams::Origin {
        address: Some(timber_fakes::address()),
        branch: None,
    };
    claim.naming(&origin, None)
}

/// timber's build record of `artifact`, an output made at `revision` from
/// the build `b7e1`, which names no check that made it and carries nothing.
pub fn build_record(artifact: &Digest, revision: &Revision) -> Claim {
    let provenance = timber_core::provenance::Provenance {
        output: OutputName::new("site"),
        ecosystem: Ecosystem::new("file"),
        name: timber_seams::EcosystemName::new("site"),
        version: Version::new("0.2.0"),
        outcome: Outcome::Pass,
        made_by: None,
        executor: None,
        carried: vec![],
    };
    provenance.claim(artifact.clone(), revision.clone(), BuildId::new("b7e1"))
}

/// The revision that the index `subject` names, the world's head for an
/// artifact.
fn made_at(world: &World, subject: &Digest) -> Revision {
    match world.fakes.store.read(subject) {
        Ok(Held::Manifest(Manifest::Index(meta))) => meta.revision().cloned(),
        _ => None,
    }
    .unwrap_or_else(|| world.head.clone())
}

/// `claim` signed by `signer` on a device of its own and attached to what it
/// is about.
pub fn attached(world: &World, signer: &str, claim: &Claim) {
    let (device, id) = (FakeSigner::new(), SignerId::new(signer));
    device.hold(&id);
    let envelope = device.sign(claim, &id).unwrap();
    world.fakes.store.attach(&claim.subject, &envelope).unwrap();
}

/// A test of `subject` that passed, attached as `signer` signs it.
pub fn tested_by(world: &World, subject: &Digest, signer: &str) {
    let claim = form::tested(subject.clone(), made_at(world, subject));
    attached(world, signer, &claim);
}

/// A rebuild of `subject`, whose digest came out the same where `matched`,
/// attached as `signer` signs it.
pub fn rebuilt_by(world: &World, subject: &Digest, signer: &str, matched: bool) {
    let revision = made_at(world, subject);
    let body = timber_seams::catalogue::rebuild(&timber_seams::catalogue::Rebuild {
        revision: revision.clone(),
        build: None,
        matched,
        at: timber_fakes::NOW,
        artifact: "pkg:generic/lib@0.2.0".into(),
        provenances: vec![],
    });
    let claim = Claim {
        subject: subject.clone(),
        kind: ClaimKind::Rebuild,
        revision,
        build: None,
        body,
    };
    attached(world, signer, &claim);
}

/// The claim over whose names `answer` is a refusal.
pub fn misnamed<T: std::fmt::Debug>(answer: SeamResult<T>) -> timber_seams::MisnamedClaim {
    use timber_seams::{SeamError, Unbuilt, Why};
    let refused = match answer {
        Err(SeamError::Refused(refused)) => refused,
        other => panic!("answered {other:?}, not a refusal"),
    };
    match refused.why {
        Why::Misnamed(claim)
        | Why::BuildRecord {
            why: Unbuilt::Misnamed(claim),
            ..
        } => claim,
        other => panic!("refused over no names: {other:?}"),
    }
}

/// That a claim names [`SITE`] and is read for [`APP`].
pub fn of_site() -> timber_seams::Misnamed {
    timber_seams::Misnamed::Repository {
        named: timber_seams::Address::parse(SITE).unwrap(),
        read_for: APP.into(),
    }
}
