//! The world the core's groups run over: every seam a fake, bound as one
//! binding, and a real git history in a temporary directory, the same on
//! every run. The core's groups take it as it is, not a rig, since many
//! of their scenarios script what no real profile can be told to do.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::SystemTime;

use serde_json::{json, Value};
use timber_core::{
    artifact_name, cache_name, publish, sync_checkout, verify, Ask, CheckoutAsk, CheckoutSynced,
    History, Layouts, Publish, RepositoryName, Verified, VerifyAsk,
};
use timber_fakes::{
    BuildOp, Call, FakeLedger, FakeProjection, FakeSharedHistory, FakeSigner, FakeStore, Fakes,
    LedgerOp, StoreOp, TargetOp,
};
use timber_seams::{
    Approvers, Artifact, ArtifactMeta, Audience, Branch, BuildId, ChannelId, ChannelName, Check,
    Claim, ClaimKind, Component, ComponentName, Contents, Declarations, Digest, Ecosystem,
    EcosystemName, Envelope, Environment, EnvironmentName, Held, IndexMeta, Layout, Manifest, Miss,
    Name, NamedSigner, Outcome, Output, OutputName, PackAt, Packed, Pin, Pinned, Projection, Range,
    Rendered, Report, Request, Requirement, Response, Revision, Seam, SeamResult, Seams, Signer,
    SignerId, Source, Store, TargetProfile, Verdict, Version,
};

use crate::fixture::{Fixture, Repo, Snapshot, MAIN};
use crate::Rig;

/// The identity of the party running timber, which signs
/// (timber-signs-only-what-its-own-party-observed).
pub const HOST: &str = "host";

/// The identity the landing signs its verdicts as.
pub const LANDING: &str = "landing";

/// The two ecosystems the world binds a projection for.
pub const FILE: &str = "file";
pub const IMAGE: &str = "image";

/// The one environment the world binds a target for, the profile of its
/// target, and the channel it follows.
pub const PRODUCTION: &str = "production";
pub const TARGET: &str = "fake";
pub const STABLE: &str = "stable";

/// One component, the repository, with two outputs: the site's files and
/// the server's image.
pub const POLICY: &str = r#"outputs = ["site", "server"]

[projections]
site = "file"
server = "image"
"#;

/// Two components, each with its own paths, tag prefix and one output.
pub const TWO_COMPONENTS: &str = r#"[[component]]
name = "lib"
outputs = ["library"]
paths = ["lib/**"]
prefix = "lib-v"
projections = { library = "file" }

[[component]]
name = "app"
outputs = ["server"]
paths = ["app/**"]
prefix = "app-v"
projections = { server = "image" }
"#;

/// What [`POLICY`] declares, as the policy seam answers it: the one
/// component, the repository, over every path, its outputs `site` packed
/// as `file` and `server` as `image`.
pub fn one_component_declared() -> Declarations {
    let mut one = Declarations::one_component();
    one.components[0].outputs = vec![OutputName::new("site"), OutputName::new("server")];
    one.projections.insert(
        ComponentName::new(timber_seams::REPOSITORY_COMPONENT),
        std::collections::BTreeMap::from([
            (OutputName::new("site"), Ecosystem::new(FILE)),
            (OutputName::new("server"), Ecosystem::new(IMAGE)),
        ]),
    );
    one
}

/// What [`TWO_COMPONENTS`] declares, as the policy seam answers it.
pub fn two_components_declared() -> Declarations {
    let component = |name: &str, output: &str, ecosystem: &str| {
        (
            Component {
                name: ComponentName::new(name),
                outputs: vec![OutputName::new(output)],
                paths: vec![format!("{name}/**")],
                prefix: format!("{name}-v"),
            },
            (
                ComponentName::new(name),
                std::collections::BTreeMap::from([(
                    OutputName::new(output),
                    Ecosystem::new(ecosystem),
                )]),
            ),
        )
    };
    let (lib, lib_packed) = component("lib", "library", FILE);
    let (app, app_packed) = component("app", "server", IMAGE);
    Declarations {
        components: vec![lib, app],
        projections: std::collections::BTreeMap::from([lib_packed, app_packed]),
        ..Declarations::one_component()
    }
}

/// A write the store was asked, in the order asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Write {
    /// put-bytes, by the digest of the bytes given.
    Bytes(Digest),
    /// put-artifact, an artifact's manifest or an index's.
    Manifest(Manifest),
    /// attach, of `envelope` beside `subject`.
    Attach { subject: Digest, envelope: Envelope },
    /// name, moving `name` to `to` from `expected`.
    Name {
        name: Name,
        to: Digest,
        expected: Option<Digest>,
    },
    /// remove-cache-entry, of the entry of `build` at `at`
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    RemoveCacheEntry { build: BuildId, at: Digest },
}

impl Write {
    /// Whether this is the put of an index.
    pub fn is_index(&self) -> bool {
        matches!(self, Write::Manifest(Manifest::Index(_)))
    }
}

/// A pack the core asked of a projection, and the tags the shared history
/// held when it was asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packing {
    pub ecosystem: Ecosystem,
    pub version: Version,
    pub shared_tags: Vec<String>,
}

/// Every seam a fake, a shared history and a clone of it, the clone's
/// record, and the revisions the world was made at.
pub struct FakeWorld {
    pub fixture: Fixture,
    pub fakes: Fakes,
    pub main: Branch,
    pub host: SignerId,
    pub environment: Environment,
    /// The revision every component was first released at, tagged.
    pub start: Revision,
    /// One commit after `start`, a feature, neither landed nor built.
    pub head: Revision,
    packs: Rc<RefCell<Vec<Packing>>>,
    /// The store's calls the world asked itself to hold what a check
    /// job pushed, by their place in its record.
    seeded: RefCell<Vec<usize>>,
    /// The store and ledger bound once the repository moved, in place of
    /// the fakes' own.
    moved: RefCell<Option<(FakeStore, FakeLedger)>>,
    /// Each signer a move was bound to sign with ahead of the host's, so
    /// [`FakeWorld::signs`] counts what each was asked.
    signing: RefCell<Vec<FakeSigner>>,
    /// The identities main's CI job signs as, each signing in a run on
    /// `main` in every signer the world binds.
    in_runs: RefCell<Vec<SignerId>>,
}

/// A move of the world's repository: the root it left, bound with the
/// store and ledger the world bound until then, and the root it moved
/// to, bound with a fresh store and a ledger holding the chains the
/// left one held, as the ledger's refs move with the repository. Each
/// handle sees every asking of what it is.
pub struct Move {
    pub from: RepositoryName,
    pub to: RepositoryName,
    pub left: FakeStore,
    pub left_ledger: FakeLedger,
    pub store: FakeStore,
    pub ledger: FakeLedger,
}

impl Rig for FakeWorld {
    fn profile(&self) -> String {
        timber_fakes::PROFILE.into()
    }
}

impl Default for FakeWorld {
    fn default() -> Self {
        Self::new()
    }
}

/// The history of [`FakeWorld::new`], made with git once per process
/// and copied for each world after.
fn one_component() -> (Fixture, Revision, Revision) {
    let fixture = Fixture::new();
    let repo = &fixture.repo;
    repo.policy_file(POLICY);
    let start = repo.commit(
        &[
            ("site/index.html", "<p>the first site</p>"),
            ("server/main.txt", "the first server"),
        ],
        "feat: the first site and server",
    );
    repo.tag("v0.1.0", &start);
    let head = repo.commit(
        &[("server/main.txt", "the server answers")],
        "feat: the server answers",
    );
    repo.push();
    (fixture, start, head)
}

/// The history of [`FakeWorld::two_components`], made with git once per
/// process and copied for each world after.
fn two_components() -> (Fixture, Revision, Revision) {
    let fixture = Fixture::new();
    let repo = &fixture.repo;
    repo.policy_file(TWO_COMPONENTS);
    let start = repo.commit(
        &[
            ("lib/lib.txt", "the first lib"),
            ("app/app.txt", "the first app"),
        ],
        "feat: the first lib and app",
    );
    repo.tag("lib-v0.1.0", &start);
    repo.tag("app-v0.1.0", &start);
    let head = repo.commit(&[("lib/lib.txt", "the lib grows")], "feat: the lib grows");
    repo.push();
    (fixture, start, head)
}

/// The build identity the world's build reports `output` at `revision`
/// from.
pub fn build_of(output: &str, revision: &Revision) -> BuildId {
    BuildId::new(format!("{output}@{}", &revision.as_str()[..12]))
}

fn changes<T>(calls: Vec<Call<T>>) -> Vec<T> {
    calls.into_iter().map(|c| c.op).collect()
}

/// The history of the repository at `path`, its shared history reached
/// in the test's own process by the fakes, so no group's scenario pushes
/// or lists with git.
pub fn history_at(path: &std::path::Path) -> SeamResult<History> {
    History::reaching(path, std::sync::Arc::new(FakeSharedHistory))
}

impl FakeWorld {
    /// The repository declaring no component, so one component, the
    /// repository, with outputs `site` and `server`: released as `v0.1.0`
    /// at `start`, one feature since at `head`.
    pub fn new() -> FakeWorld {
        static MADE: OnceLock<(Snapshot, Revision, Revision)> = OnceLock::new();
        let (snapshot, start, head) = MADE.get_or_init(|| {
            let (fixture, start, head) = one_component();
            (fixture.snapshot(), start, head)
        });
        FakeWorld::over(
            Fixture::from(snapshot),
            start.clone(),
            head.clone(),
            one_component_declared(),
        )
    }

    /// The repository declaring two components, `lib` over `lib/**` with
    /// prefix `lib-v` and `app` over `app/**` with prefix `app-v`, each
    /// with one output and its projection, released at `start`; `head`
    /// touches `lib` alone.
    pub fn two_components() -> FakeWorld {
        static MADE: OnceLock<(Snapshot, Revision, Revision)> = OnceLock::new();
        let (snapshot, start, head) = MADE.get_or_init(|| {
            let (fixture, start, head) = two_components();
            (fixture.snapshot(), start, head)
        });
        FakeWorld::over(
            Fixture::from(snapshot),
            start.clone(),
            head.clone(),
            two_components_declared(),
        )
    }

    /// The world over `fixture`, the fake policy answering `declared` at
    /// every revision, as the policy file the fixture commits declares.
    fn over(
        fixture: Fixture,
        start: Revision,
        head: Revision,
        declared: Declarations,
    ) -> FakeWorld {
        let mut fakes = Fakes::new();
        fakes.policy.declares(declared);
        let host = SignerId::new(HOST);
        fakes.signer.hold(&host);
        fakes.signer.in_run(&host, Some(&Branch::new(MAIN)));
        fakes.signer.member(
            &SignerId::new(CHUCK),
            &timber_seams::MemberId::new(MEMBER),
            &crate::fakes::root(ACME),
        );
        fakes.projection(&Ecosystem::new(FILE));
        fakes.projection(&Ecosystem::new(IMAGE));
        let environment = Environment {
            name: EnvironmentName::new(PRODUCTION),
            channel: ChannelId::new(None, ChannelName::new(STABLE)),
            waits: false,
            settings: json!({}),
        };
        fakes.target(&TargetProfile::new(TARGET));
        FakeWorld {
            fixture,
            fakes,
            main: Branch::new(MAIN),
            host,
            environment,
            start,
            head,
            packs: Rc::new(RefCell::new(Vec::new())),
            seeded: RefCell::new(Vec::new()),
            moved: RefCell::new(None),
            signing: RefCell::new(Vec::new()),
            in_runs: RefCell::new(vec![SignerId::new(HOST)]),
        }
    }

    /// `id` signs as main's CI job from now, in a run on `main`, in the
    /// host's signer and in every signer a move is bound to after; the
    /// host's identity is scripted so from the start
    /// (a-channel-move-is-signed-by-whoever-makes-it).
    pub fn in_run(&self, id: &str) {
        let id = SignerId::new(id);
        self.fakes.signer.in_run(&id, Some(&self.main));
        for signer in self.signing.borrow().iter() {
            signer.in_run(&id, Some(&self.main));
        }
        self.in_runs.borrow_mut().push(id);
    }

    /// A signer holding `id`, signing in a run on `main` where `id` is one
    /// main's CI job signs as ([`FakeWorld::in_run`]), and kept, so
    /// [`FakeWorld::signs`] counts what it is asked.
    fn signer_holding(&self, id: &str) -> FakeSigner {
        let signer = FakeSigner::new();
        signer.hold(&SignerId::new(id));
        for ci in self.in_runs.borrow().iter() {
            signer.in_run(ci, Some(&self.main));
        }
        self.signing.borrow_mut().push(signer.clone());
        signer
    }

    /// The world's store bound for `root`, as a registry's is for the
    /// repository its checkout is of, so a publish records the root.
    pub fn root_at(&self, root: &RepositoryName) {
        self.fakes.roots.bind(root);
    }

    /// The world's repository moved from `from` to `to`: `from` bound as
    /// a root left with the store and ledger bound until now, and `to`
    /// bound with a fresh store and a ledger holding the chains the left
    /// one held; handles to both.
    pub fn move_to(&self, from: &RepositoryName, to: &RepositoryName) -> Move {
        let (left, left_ledger) = self
            .moved
            .borrow()
            .clone()
            .unwrap_or_else(|| (self.fakes.store.clone(), self.fakes.ledger.clone()));
        self.fakes.roots.leave(from, &left, &left_ledger);
        self.fakes.roots.bind(to);
        let (store, ledger) = (FakeStore::new(), left_ledger.chains_copied());
        *self.moved.borrow_mut() = Some((store.clone(), ledger.clone()));
        Move {
            from: from.clone(),
            to: to.clone(),
            left,
            left_ledger,
            store,
            ledger,
        }
    }

    /// One feature more on the site, committed on the clone after `head`
    /// and pushed, neither landed nor built: a revision a later version
    /// is published from.
    pub fn grow(&self) -> Revision {
        let revision = self.repo().commit(
            &[("site/index.html", "<p>the site grows</p>")],
            "feat: the site grows",
        );
        self.repo().push();
        revision
    }

    /// The clone the host publishes from.
    pub fn repo(&self) -> &Repo {
        &self.fixture.repo
    }

    /// The history every publisher shares.
    pub fn shared(&self) -> &Repo {
        &self.fixture.shared
    }

    /// `revision` landed on `main`, the landing recording `verdicts` for
    /// it.
    pub fn land(&self, revision: &Revision, verdicts: &[Verdict]) {
        self.fakes.landing.land(&self.main, revision);
        for verdict in verdicts {
            self.fakes.landing.verdict(revision, verdict.clone());
        }
    }

    /// The cache entry of each build identity a verdict of `verdicts`
    /// passes on held in the store under `cache/<build identity>`, once
    /// each, as a check job's push before the landing leaves it
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks). The
    /// store's calls for it are the world's own, which
    /// [`FakeWorld::writes`] and [`FakeWorld::store_calls`] leave out.
    pub fn pushed(&self, verdicts: &[Verdict]) {
        let store = &self.fakes.store;
        let mut done: Vec<&BuildId> = Vec::new();
        for verdict in verdicts {
            if verdict.outcome != Outcome::Pass || done.contains(&&verdict.build) {
                continue;
            }
            done.push(&verdict.build);
            let from = store.calls().len();
            let bytes = format!("the archive of {}", verdict.build);
            let digest = store
                .put_bytes(bytes.as_bytes())
                .expect("the fake store holds bytes")
                .digest;
            store
                .name(&cache_name(&verdict.build), &digest, None)
                .expect("the entry's name is made from nothing");
            self.seeded.borrow_mut().extend(from..store.calls().len());
        }
    }

    /// How many of the store's calls the world asked itself to hold what
    /// a check job pushed, each of them a write.
    pub fn seeded(&self) -> usize {
        self.seeded.borrow().len()
    }

    /// The store's calls the core asked, in order, leaving out the
    /// world's own.
    fn core_store_calls(&self) -> Vec<Call<StoreOp>> {
        let seeded = self.seeded.borrow();
        self.fakes
            .store
            .calls()
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !seeded.contains(i))
            .map(|(_, call)| call)
            .collect()
    }

    /// Each of `outputs` left at `revision` by its own build, ending in
    /// its outcome.
    pub fn outputs(&self, revision: &Revision, outputs: &[(&str, Outcome)]) {
        for (output, outcome) in outputs {
            self.fakes.build.made(
                revision,
                &OutputName::new(*output),
                Report {
                    build: build_of(output, revision),
                    outcome: *outcome,
                    files: vec![format!("dist/{output}")],
                },
            );
        }
    }

    /// A verdict of `check` on `build` at `revision`, signed by `signer`
    /// as another party's signer signs it, not yet recorded.
    pub fn verdict(
        &self,
        revision: &Revision,
        check: &str,
        build: &BuildId,
        outcome: Outcome,
        signer: &str,
    ) -> Verdict {
        let id = SignerId::new(signer);
        let theirs = FakeSigner::new();
        theirs.hold(&id);
        let claim = Claim {
            subject: Digest::of(build.as_str().as_bytes()),
            kind: ClaimKind::Verdict,
            revision: revision.clone(),
            build: Some(build.clone()),
            body: json!({ "check": check, "outcome": outcome, "their own": [0, 255] }),
        };
        let envelope = theirs
            .sign(&claim, &id)
            .expect("their signer holds their identity");
        Verdict {
            check: Check::new(check),
            build: build.clone(),
            outcome,
            signer: id,
            envelope,
            found: format!("the fake landing's record of {check} on {build}"),
        }
    }

    /// What publish is asked for `revision` on `main`, every component the
    /// landing touched, signed as the host and offered to the world's
    /// store.
    pub fn ask(&self, revision: &Revision) -> Ask {
        Ask {
            branch: self.main.clone(),
            revision: revision.clone(),
            component: None,
            signer: self.host.clone(),
            store: self.store(),
            tree: self.repo().path.display().to_string(),
            at: timber_fakes::NOW,
        }
    }

    /// The store as a host's bindings would name it, which the record
    /// keeps of each version (the-host-binds-its-seams-in-one-file):
    /// the fake store, by its profile.
    pub fn store(&self) -> Source {
        Source::new(Seam::Store, self.profile())
    }

    /// What verify is asked of `version` on `main` under `audience`.
    pub fn verify_ask(&self, version: &str, audience: Audience) -> VerifyAsk {
        VerifyAsk {
            branch: self.main.clone(),
            component: None,
            version: Version::new(version),
            audience,
        }
    }

    /// The fakes as the one binding, each projection watched so the world
    /// sees what the shared history held at each pack; once the repository
    /// moved, the store and ledger of the root it moved to in place of the
    /// fakes' own.
    pub fn seams(&self) -> Seams {
        let mut seams = self.fakes.seams();
        if let Some((store, ledger)) = &*self.moved.borrow() {
            seams.store = Box::new(store.clone());
            seams.ledger = Box::new(ledger.clone());
        }
        for (ecosystem, projection) in &self.fakes.projections {
            seams.projections.insert(
                ecosystem.clone(),
                Box::new(Watched {
                    inner: projection.clone(),
                    shared: self.shared().clone(),
                    packs: self.packs.clone(),
                }),
            );
        }
        seams
    }

    /// The clone's history, its shared history reached in the test's own
    /// process.
    pub fn history(&self) -> History {
        history_at(&self.repo().path).expect("the clone is a repository")
    }

    pub fn publish(&self, ask: &Ask) -> SeamResult<Publish> {
        let history = self.history();
        publish(&self.seams(), &history, ask)
    }

    pub fn verify(&self, ask: &VerifyAsk) -> SeamResult<Verified> {
        verify(&self.seams(), &self.history(), ask)
    }

    /// Every write the core asked of the store, in order: puts, attaches
    /// and name moves.
    pub fn writes(&self) -> Vec<Write> {
        self.core_store_calls()
            .into_iter()
            .filter_map(|call| {
                let given = call.given;
                let read = |key: &str| given[key].clone();
                Some(match call.op {
                    StoreOp::PutBytes => {
                        let bytes: Vec<u8> = serde_json::from_value(read("bytes")).ok()?;
                        Write::Bytes(Digest::of(&bytes))
                    }
                    StoreOp::PutArtifact => {
                        Write::Manifest(serde_json::from_value(read("manifest")).ok()?)
                    }
                    StoreOp::Attach => Write::Attach {
                        subject: serde_json::from_value(read("subject")).ok()?,
                        envelope: serde_json::from_value(read("attestation")).ok()?,
                    },
                    StoreOp::Name => Write::Name {
                        name: serde_json::from_value(read("name")).ok()?,
                        to: serde_json::from_value(read("to")).ok()?,
                        expected: serde_json::from_value(read("expected")).ok()?,
                    },
                    StoreOp::RemoveCacheEntry => Write::RemoveCacheEntry {
                        build: serde_json::from_value(read("build")).ok()?,
                        at: serde_json::from_value(read("at")).ok()?,
                    },
                    StoreOp::ClaimsOf
                    | StoreOp::Resolve
                    | StoreOp::Read
                    | StoreOp::Versions
                    | StoreOp::CacheEntries => return None,
                })
            })
            .collect()
    }

    /// Every operation the core asked of the store, in order.
    pub fn store_calls(&self) -> Vec<StoreOp> {
        changes(self.core_store_calls())
    }

    pub fn ledger_calls(&self) -> Vec<LedgerOp> {
        changes(self.fakes.ledger.calls())
    }

    /// Every operation asked of the keeper's chains: each append and each
    /// read of a chain.
    pub fn chain_calls(&self) -> Vec<LedgerOp> {
        self.ledger_calls()
            .into_iter()
            .filter(|op| matches!(op, LedgerOp::Append | LedgerOp::Chain))
            .collect()
    }

    /// The kind of each record given to the keeper, in the order given:
    /// `publish`, `report` or `refusal`
    /// (timbers-records-are-events-of-its-store-for-each-drive).
    pub fn records_given(&self) -> Vec<String> {
        self.fakes
            .ledger
            .calls()
            .into_iter()
            .filter(|c| c.op == LedgerOp::Record)
            .map(|c| {
                c.given["record"]["record"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string()
            })
            .collect()
    }

    /// Whether every record given to the keeper is a publish or the
    /// policy a landing declares, and a publish was.
    pub fn only_publishes_and_policies_recorded(&self) -> bool {
        let given = self.records_given();
        given.iter().any(|kind| kind == "publish")
            && given
                .iter()
                .all(|kind| kind == "publish" || kind == "policy")
    }

    /// Every operation asked of every target bound.
    pub fn target_calls(&self) -> Vec<TargetOp> {
        self.fakes
            .targets
            .values()
            .flat_map(|t| changes(t.calls()))
            .collect()
    }

    pub fn build_calls(&self) -> Vec<Call<BuildOp>> {
        self.fakes.build.calls()
    }

    /// Every pack asked, in order, with what the shared history held then.
    pub fn packs(&self) -> Vec<Packing> {
        self.packs.borrow().clone()
    }

    /// Every file timber keeps beside the repository's git, under its
    /// common git directory's `timber/`: none, since the keeper holds
    /// every record and no copy is kept
    /// (timbers-records-are-events-of-its-store-for-each-drive).
    pub fn files_beside_git(&self) -> Vec<PathBuf> {
        let root = self.history().common_dir().join("timber");
        let mut found = Vec::new();
        let mut dirs = vec![root];
        while let Some(dir) = dirs.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs.push(path);
                } else {
                    found.push(path);
                }
            }
        }
        found.sort();
        found
    }

    /// The drive's store deleted, every record the keeper held gone, as a
    /// person who deletes what timber keeps does
    /// (every-record-is-readable-with-no-timber-process-running).
    pub fn delete_record(&self) {
        self.fakes.ledger.deleted();
    }

    /// Each publish the keeper holds, by its component and tag as a path,
    /// `<component>/<tag>.json`, with its JSON, in the order of those
    /// paths; none when the keeper holds none.
    pub fn record(&self) -> Vec<(PathBuf, Vec<u8>, SystemTime)> {
        let held = self.fakes.ledger.publishes_recorded();
        let mut found: Vec<(PathBuf, Vec<u8>, SystemTime)> = held
            .into_iter()
            .map(|publish| {
                let path =
                    PathBuf::from(publish.component.as_str()).join(format!("{}.json", publish.tag));
                let bytes = serde_json::to_vec(&publish).expect("a publish is plain data");
                (path, bytes, SystemTime::UNIX_EPOCH)
            })
            .collect();
        found.sort();
        found
    }

    /// How many operations every fake but the keeper has been asked, all
    /// told, leaving out the store's calls the world asked itself; the
    /// keeper's are read by [`FakeWorld::chain_calls`] and
    /// [`FakeWorld::records_given`].
    pub fn asked(&self) -> usize {
        let fakes = &self.fakes;
        self.core_store_calls().len()
            + fakes.build.calls().len()
            + fakes.landing.calls().len()
            + fakes.signer.calls().len()
            + fakes.policy.calls().len()
            + fakes
                .projections
                .values()
                .map(|p| p.calls().len())
                .sum::<usize>()
            + fakes
                .targets
                .values()
                .map(|t| t.calls().len())
                .sum::<usize>()
    }

    /// `pins`, names and versions, as what the clone's lockfile of
    /// `ecosystem` pins
    /// (the-core-closes-a-layout-through-the-projection-and-the-store):
    /// its fake projection answers them for the clone's working tree.
    pub fn lockfile(&self, ecosystem: &str, pins: &[(&str, &str)]) {
        let pins: Vec<Pinned> = pins
            .iter()
            .map(|(name, version)| Pinned {
                name: EcosystemName::new(*name),
                version: Version::new(*version),
            })
            .collect();
        self.fakes.projections[&Ecosystem::new(ecosystem)]
            .lockfile(&self.repo().path.display().to_string(), &pins);
    }

    /// `version` of `name` in `ecosystem` held as a version's index naming
    /// its one artifact, and `artifact/<ecosystem>/<name>@<version>` moved
    /// to the index, as a publish will name it
    /// (an-artifacts-name-points-at-its-versions-index); the index and the
    /// artifact.
    pub fn artifact(&self, ecosystem: &str, name: &str, version: &str) -> (Digest, Artifact) {
        let store = &self.fakes.store;
        let ecosystem = Ecosystem::new(ecosystem);
        let meta = ArtifactMeta::new(
            ecosystem.clone(),
            EcosystemName::new(name),
            Version::new(version),
        )
        .expect("the metadata names all three");
        let bytes = format!("{ecosystem} {name} {version}");
        let layer = store
            .put_bytes(bytes.as_bytes())
            .expect("the fake store holds bytes")
            .digest;
        let digest = store
            .put_artifact(&Manifest::Artifact {
                meta: meta.clone(),
                layers: vec![layer],
            })
            .expect("the fake store holds an artifact")
            .digest;
        let artifact = Artifact { digest, meta };
        let index = IndexMeta::new(
            ComponentName::new(name),
            Version::new(version),
            vec![artifact.clone()],
        )
        .expect("the index names its one artifact");
        let index = store
            .put_artifact(&Manifest::Index(index))
            .expect("the fake store holds an index")
            .digest;
        let named = artifact_name(
            &ecosystem,
            &EcosystemName::new(name),
            &Version::new(version),
        );
        store
            .name(&named, &index, None)
            .expect("the name is made from nothing");
        (index, artifact)
    }

    /// A claim of `kind` about `subject` with `body`, made at `start`,
    /// signed by `signer` as another party's signer signs it and attached
    /// beside its subject; the envelope.
    pub fn attach(&self, subject: &Digest, kind: ClaimKind, body: Value, signer: &str) -> Envelope {
        let envelope = self.theirs(subject, kind, body, signer);
        self.fakes
            .store
            .attach(subject, &envelope)
            .expect("the fake store holds the subject");
        envelope
    }

    /// A claim of `kind` about `subject` with `body`, made at `start`,
    /// signed by `signer` as another party's signer signs it, attached to
    /// nothing.
    fn theirs(&self, subject: &Digest, kind: ClaimKind, body: Value, signer: &str) -> Envelope {
        let id = SignerId::new(signer);
        let theirs = FakeSigner::new();
        theirs.hold(&id);
        let claim = Claim {
            subject: subject.clone(),
            kind,
            revision: self.start.clone(),
            build: None,
            body,
        };
        theirs
            .sign(&claim, &id)
            .expect("their signer holds their identity")
    }

    /// A promotion of `beta` to `version` at `index`, its body about the
    /// index naming `asker` as its asker's kind, none where it names none,
    /// signed by `signer` and attached to the index; the policy's move
    /// names the publish of the index at the world's start as its cause
    /// (a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
    /// A layout reads its index and its kind alone.
    pub fn attach_promotion(
        &self,
        index: &Digest,
        version: &str,
        asker: Option<timber_seams::Asker>,
        signer: &str,
    ) -> Envelope {
        let body = self.promotion_body(index, version, asker, signer);
        self.attach(index, ClaimKind::Promotion, body, signer)
    }

    /// A promotion of `beta` to `version` at `index` naming `ci`, by
    /// `signer`, as [`FakeWorld::attach_promotion`] makes it, made in a run
    /// of main's workflow on `main` at the world's start
    /// ([`FakeWorld::on_main`]); and `signer`'s provenance of that
    /// revision, made in the same run, attached to each artifact the index
    /// names, the version's build record: a move each apply counts, and so
    /// a layout (a-given-layout-admits-what-a-counted-move-reached). The
    /// promotion's envelope.
    pub fn attach_counted_promotion(
        &self,
        index: &Digest,
        version: &str,
        signer: &str,
    ) -> Envelope {
        let ran = self.on_main();
        let asker = Some(timber_seams::Asker::Ci);
        let moves = self.attach_promotion_made_in(index, version, asker, signer, Some(&ran));
        let Ok(Held::Manifest(Manifest::Index(meta))) = self.fakes.store.read(index) else {
            panic!("{index} holds no index the fake store reads");
        };
        for artifact in meta.artifacts() {
            self.attach_provenance_made_in(&artifact.digest, signer, Some(&ran));
        }
        moves
    }

    /// The run of main's workflow on `main` at the world's start, which a
    /// counted `ci` move and its version's build record are made in.
    pub fn on_main(&self) -> timber_seams::Ran {
        timber_seams::Ran {
            branch: Some(self.main.clone()),
            revision: self.start.clone(),
        }
    }

    /// A promotion as [`FakeWorld::attach_promotion`] makes it, its
    /// signature forged as made in `ran`, none for no run, and attached to
    /// the index; the envelope.
    pub fn attach_promotion_made_in(
        &self,
        index: &Digest,
        version: &str,
        asker: Option<timber_seams::Asker>,
        signer: &str,
        ran: Option<&timber_seams::Ran>,
    ) -> Envelope {
        let body = self.promotion_body(index, version, asker, signer);
        let moves =
            FakeSigner::forge_run(&self.theirs(index, ClaimKind::Promotion, body, signer), ran);
        self.fakes
            .store
            .attach(index, &moves)
            .expect("the fake store holds the index");
        moves
    }

    /// `signer`'s provenance of `artifact` at the world's start, its
    /// signature forged as made in `ran`, none for no run, and attached to
    /// it; the envelope.
    pub fn attach_provenance_made_in(
        &self,
        artifact: &Digest,
        signer: &str,
        ran: Option<&timber_seams::Ran>,
    ) -> Envelope {
        let built = FakeSigner::forge_run(
            &self.theirs(artifact, ClaimKind::Provenance, Value::Null, signer),
            ran,
        );
        self.fakes
            .store
            .attach(artifact, &built)
            .expect("the fake store holds the artifact");
        built
    }

    /// The body of a promotion of `beta` to `version` at `index`, naming
    /// `asker` as its asker's kind, none where it names none, asked by
    /// `signer`; the policy's move names the publish of the index at the
    /// world's start as its cause.
    fn promotion_body(
        &self,
        index: &Digest,
        version: &str,
        asker: Option<timber_seams::Asker>,
        signer: &str,
    ) -> Value {
        let promotion = timber_seams::Promotion {
            channel: ChannelName::new("beta"),
            component: ComponentName::new(timber_seams::REPOSITORY_COMPONENT),
            to: timber_seams::Moved {
                version: Version::new(version),
                index: index.clone(),
            },
            from: None,
            predecessor: None,
            asked_by: Some(SignerId::new(signer)),
            asker,
            cause: (asker == Some(timber_seams::Asker::Ci)).then(|| timber_seams::Cause::Publish {
                revision: self.start.clone(),
                index: index.clone(),
            }),
            policy: timber_seams::Satisfied {
                revision: self.start.clone(),
                claims: vec![],
            },
            at: PROMOTED,
        };
        serde_json::to_value(&promotion).expect("a promotion is plain data")
    }

    /// The repository the clone is of, as its landing's remote names
    /// it: `agentplot/consumer` (one-serving-process-answers-a-host).
    pub fn repository(&self) -> RepositoryName {
        RepositoryName {
            owner: "agentplot".into(),
            name: "consumer".into(),
        }
    }

    /// The host's record of the clone's layouts, under its own git
    /// directory
    /// (every-record-is-readable-with-no-timber-process-running).
    pub fn layouts(&self) -> Layouts {
        Layouts::at(&self.history())
    }

    /// The clone synced for `revision` on `main`, its cache and then its
    /// layouts, at `when` by the asker's clock, on a host trusting
    /// `trusted`.
    pub fn sync_checkout(
        &self,
        revision: &Revision,
        when: u64,
        trusted: &[NamedSigner],
    ) -> SeamResult<CheckoutSynced> {
        let ask = CheckoutAsk {
            branch: self.main.clone(),
            revision: revision.clone(),
            tree: self.repo().path.clone(),
            when,
            trusted: trusted.to_vec(),
            repository: Ok(self.repository()),
        };
        sync_checkout(&self.seams(), &self.layouts(), &ask)
    }
}

/// A projection that hands every operation to its fake and, at each
/// pack of an artifact, keeps the tags the shared history holds.
struct Watched {
    inner: FakeProjection,
    shared: Repo,
    packs: Rc<RefCell<Vec<Packing>>>,
}

impl Projection for Watched {
    fn pack(
        &self,
        output: &Output,
        at: &BuildId,
        version: Option<&PackAt<'_>>,
    ) -> SeamResult<Packed> {
        let packed = self.inner.pack(output, at, version);
        if let (
            Ok(Packed {
                meta: Some(meta), ..
            }),
            Some(version),
        ) = (&packed, version)
        {
            self.packs.borrow_mut().push(Packing {
                ecosystem: meta.ecosystem().clone(),
                version: version.version.clone(),
                shared_tags: self.shared.tags(),
            });
        }
        packed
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
}

/// The identity the gate signs as, held by a signer of its own beside
/// the host's.
pub const GATE: &str = "gate";

/// The person who signs each person's move of the world's channels on
/// their own device: a member under [`ACME`], whom the fake signer tells
/// as [`MEMBER`] (a-yes-that-moves-a-channel-is-the-members-signed-ask).
pub const CHUCK: &str = "chuck";

/// The member id the account certifies [`CHUCK`] as.
pub const MEMBER: &str = "mbr_7Q2";

/// The root every member of the world is certified under.
pub const ACME: &str = "acme";

/// [`CHUCK`] as a policy lists it: [`MEMBER`] under [`ACME`], who may
/// claim a promotion.
pub fn chuck() -> timber_seams::NamedSigner {
    crate::fakes::member(
        &SignerId::new(CHUCK),
        &timber_seams::MemberId::new(MEMBER),
        &crate::fakes::root(ACME),
    )
}

/// The host as a policy lists it, main's CI job, which builds each version
/// in a run on `main`: one of a channel's promoters, so a person's move of
/// a channel bound to no other finds the version's build record.
pub fn builder() -> timber_seams::NamedSigner {
    timber_seams::NamedSigner {
        id: SignerId::new(HOST),
        verified_by: format!("{HOST}'s key"),
        kinds: vec![ClaimKind::Provenance, ClaimKind::Promotion],
        checks: vec![],
        root: None,
    }
}

/// The moment the world's moves are made at, in seconds since the Unix
/// epoch.
pub const WHEN: u64 = 1_767_225_600;

impl FakeWorld {
    /// The policy file committed with `text` at the clone, pushed, and
    /// landed on `main` with no verdicts; its revision.
    pub fn land_policy(&self, text: &str) -> Revision {
        let revision = self.repo().policy_file(text);
        self.repo().push();
        self.land(&revision, &[]);
        revision
    }

    /// What the policy's move on a publish is asked of `version` of
    /// `component`, or of the one component, on `main`, signing as the
    /// host, whose key stands for main's CI job.
    pub fn follow_ask(&self, version: &str, component: Option<&str>) -> timber_core::FollowPublish {
        timber_core::FollowPublish {
            branch: self.main.clone(),
            component: component.map(ComponentName::new),
            version: Version::new(version),
            signer: self.host.clone(),
            at: WHEN,
        }
    }

    /// The policy's move on a publish `ask` names, over the world's seams.
    pub fn follow(
        &self,
        ask: &timber_core::FollowPublish,
    ) -> SeamResult<timber_core::PublishFollowed> {
        timber_core::follow_publish(&self.seams(), &self.history(), ask)
    }

    /// The fakes as the one binding, a signer of its own holding each of
    /// `holding` bound after the host's, each kept so
    /// [`FakeWorld::signs`] counts what it is asked.
    pub fn seams_holding(&self, holding: &[&str]) -> Seams {
        let mut seams = self.seams();
        for id in holding {
            seams.signers.push(Box::new(self.signer_holding(id)));
        }
        seams
    }
}

/// The second signer a channel's policy may require a rebuild by, beside
/// the gate.
pub const REBUILDER: &str = "rebuild";

impl FakeWorld {
    /// A claim of `kind` about `subject` for `revision`, its body `body`,
    /// signed as `signer` by a signer of its own and attached to the
    /// subject; its envelope's digest.
    pub fn attach_as(
        &self,
        signer: &str,
        subject: &Digest,
        kind: ClaimKind,
        revision: &Revision,
        body: serde_json::Value,
    ) -> Digest {
        let id = SignerId::new(signer);
        let theirs = FakeSigner::new();
        theirs.hold(&id);
        let claim = Claim {
            subject: subject.clone(),
            kind,
            revision: revision.clone(),
            build: None,
            body,
        };
        let envelope = theirs
            .sign(&claim, &id)
            .expect("their signer holds their identity");
        timber_seams::Store::attach(&self.fakes.store, subject, &envelope)
            .expect("the subject is held");
        envelope.digest()
    }

    /// The fake policy for `channel`, of the one component: where
    /// `rebuild`, a rebuild by [`REBUILDER`] required, the rebuild signer
    /// named for rebuilds; bound to `bound_to` where it names a channel;
    /// promoted by the signer [`GATE`] names and the host, main's CI job,
    /// which builds each version; and, naming no approvers, [`CHUCK`], the
    /// one member it lets claim a promotion, who may sign a person's move
    /// of it (a-channel-move-is-signed-by-whoever-makes-it,
    /// a-yes-that-moves-a-channel-is-the-members-signed-ask).
    pub fn channel_policy(&self, channel: &str, rebuild: bool, bound_to: Option<&str>) {
        let named = |id: &str, kinds: &[ClaimKind]| timber_seams::NamedSigner {
            id: SignerId::new(id),
            verified_by: format!("{id}'s key"),
            kinds: kinds.to_vec(),
            checks: vec![],
            root: None,
        };
        let gate = named(GATE, &[ClaimKind::Promotion]);
        let mut claims = Vec::new();
        if rebuild {
            claims.push(timber_seams::RequiredClaim {
                kind: ClaimKind::Rebuild,
                check: None,
                environment: None,
                signers: vec![named(REBUILDER, &[ClaimKind::Rebuild])],
                asked_of: timber_seams::AskedOf::Every,
            });
        }
        self.fakes.policy.require(
            Audience::Channel(ChannelId::new(None, ChannelName::new(channel))),
            timber_seams::Required::Channel {
                claims,
                bound_to: bound_to.map(ChannelName::new),
                promoted_by: vec![gate, builder()],
                approvers: Approvers::NoneNamed(vec![chuck()]),
            },
        );
    }

    /// What a person's move of `channel` to `to` on `main` is asked at
    /// [`WHEN`].
    pub fn promote_ask(&self, channel: &str, to: timber_core::To) -> timber_core::PromoteAsk {
        timber_core::PromoteAsk {
            branch: self.main.clone(),
            component: None,
            channel: ChannelName::new(channel),
            to,
            from: None,
            at: WHEN,
        }
    }

    /// The person's move `ask` names, asked over the world's seams: the
    /// move for a member to sign, nothing signed or appended.
    pub fn ask_move(&self, ask: &timber_core::PromoteAsk) -> SeamResult<timber_core::Asked> {
        timber_core::promote(&self.seams(), &self.history(), ask)
    }

    /// The statement of the move `asked` answered, signed as `signer` on a
    /// device of its own, as a member signs on theirs: no signer the world
    /// bound is asked to sign it. A panic where the ask answered no move.
    pub fn signed_as(&self, asked: &timber_core::Asked, signer: &str) -> timber_seams::Envelope {
        let timber_core::Asked::Move { statement, .. } = asked else {
            panic!("the ask answered no move to sign: {asked:?}")
        };
        let unsigned = timber_seams::Envelope::signed(
            &statement.payload_type,
            statement.payload.as_bytes().to_vec(),
            timber_seams::Signature {
                signer: SignerId::new(signer),
                keyid: String::new(),
                sig: vec![],
                material: None,
            },
        );
        let claim = Claim::from_envelope(&unsigned).expect("the statement holds a claim");
        let device = FakeSigner::new();
        device.hold(&SignerId::new(signer));
        device
            .sign(&claim, &SignerId::new(signer))
            .expect("the device holds its member")
    }

    /// The move `envelope`, a member's signed move, recorded on `main` over
    /// the world's seams at [`WHEN`].
    pub fn record_move(
        &self,
        envelope: &timber_seams::Envelope,
    ) -> SeamResult<timber_core::Promoted> {
        timber_core::record_signed(
            &self.seams(),
            &self.history(),
            &timber_core::RecordAsk {
                branch: self.main.clone(),
                envelope: envelope.clone(),
                at: WHEN,
            },
        )
    }

    /// The fakes as the one binding with a signer holding `id` bound
    /// first, so each move is signed as `id`, the host whose key it is;
    /// the signer kept, so [`FakeWorld::signs`] counts what it is asked.
    pub fn seams_signing_as(&self, id: &str) -> Seams {
        let mut seams = self.seams();
        seams.signers.insert(0, Box::new(self.signer_holding(id)));
        seams
    }

    /// The fakes as the one binding with a signer holding the gate's
    /// identity bound first ([`FakeWorld::seams_signing_as`]).
    pub fn seams_as_gate(&self) -> Seams {
        self.seams_signing_as(GATE)
    }

    /// How many claims every signer the world bound was asked to sign:
    /// the host's and each a move was bound to sign with
    /// ([`FakeWorld::seams_signing_as`]).
    pub fn signs(&self) -> usize {
        std::iter::once(&self.fakes.signer)
            .chain(self.signing.borrow().iter())
            .flat_map(|signer| signer.calls())
            .filter(|c| c.op == timber_fakes::SignerOp::Sign)
            .count()
    }

    /// The person's move `ask` names, asked, signed by `signer` on a device
    /// of its own and recorded; the ask's answer where it refused.
    pub fn moved_by(
        &self,
        ask: &timber_core::PromoteAsk,
        signer: &str,
    ) -> SeamResult<timber_core::Promoted> {
        let asked = self.ask_move(ask)?;
        self.record_move(&self.signed_as(&asked, signer))
    }

    /// The person's move `ask` names, asked, signed by [`CHUCK`] and
    /// recorded ([`FakeWorld::moved_by`]).
    pub fn promote(&self, ask: &timber_core::PromoteAsk) -> SeamResult<timber_core::Promoted> {
        self.moved_by(ask, CHUCK)
    }
}

/// The moment the status group's first promotion was made at, in
/// seconds since the Unix epoch; each after it a second later.
pub const PROMOTED: u64 = 1_767_312_000;

impl FakeWorld {
    /// Each of `channels` declared through the fake policy in the
    /// world's one component, which declares none
    /// (a-version-belongs-to-a-declared-component,
    /// a-channel-is-its-component-and-its-name), its policy requiring
    /// nothing and naming no promoter, bound to the channel beside it
    /// where one is named and moving by a promotion alone where none is.
    pub fn declare_channels(&self, channels: &[(&str, Option<&str>)]) {
        for (channel, bound_to) in channels {
            self.fakes.policy.require(
                Audience::Channel(ChannelId::new(None, ChannelName::new(*channel))),
                timber_seams::Required::Channel {
                    claims: vec![],
                    bound_to: bound_to.map(ChannelName::new),
                    promoted_by: vec![],
                    approvers: Approvers::NoneNamed(vec![]),
                },
            );
        }
    }

    /// A promotion of `channel` to `version`, a version the fake store
    /// names `v<version>`, appended to the fake ledger after the chain's
    /// head, from the version the head moved to, asked by the gate and
    /// sealed by a fake signer holding its identity, in no run; its
    /// claim's digest
    /// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
    /// a-promotion-is-appended-only-after-its-predecessor-is-the-head).
    /// Each is made a second after the one before. It names no asker's
    /// kind, as a move made before the kinds were named does: for a world
    /// that only reads the chain, which still reads, since a check of a
    /// move counts it for no move (offering-is-never-trusting).
    pub fn promote_fake(&self, channel: &str, version: &str) -> Digest {
        self.promote_fake_naming(channel, version, None)
    }

    /// What [`FakeWorld::promote_fake`] appends, naming a person's move
    /// [`CHUCK`] signed and no one who asked: for a world that applies or
    /// moves from the head, of a channel whose policy names chuck among who
    /// may sign a person's move, as [`FakeWorld::channel_policy`] does, and
    /// that no `after` makes (a-channel-move-is-signed-by-whoever-makes-it,
    /// a-yes-that-moves-a-channel-is-the-members-signed-ask).
    pub fn promote_fake_by_person(&self, channel: &str, version: &str) -> Digest {
        self.promote_fake_naming(channel, version, Some(timber_seams::Asker::Person))
    }

    /// What [`FakeWorld::promote_fake`] appends, naming `asker`'s kind,
    /// or none: a person's move chuck signs, and any other the gate.
    fn promote_fake_naming(
        &self,
        channel: &str,
        version: &str,
        asker: Option<timber_seams::Asker>,
    ) -> Digest {
        let person = asker == Some(timber_seams::Asker::Person);
        let signer = if person { CHUCK } else { GATE };
        let channel = ChannelId::new(None, ChannelName::new(channel));
        let index =
            timber_seams::Store::resolve(&self.fakes.store, &Name::new(format!("v{version}")))
                .expect("the version is named in the store");
        let read = timber_core::channel(&self.fakes.ledger, &channel).expect("the chain is read");
        let (from, predecessor, made) = match read {
            timber_core::Channel::Empty { .. } => (None, None, 0),
            timber_core::Channel::At { head, chain, .. } => (
                Some(head.to),
                chain.last().map(|(d, _)| d.clone()),
                chain.len() as u64,
            ),
        };
        let promotion = timber_seams::Promotion {
            channel: channel.name.clone(),
            component: channel.component_name(),
            to: timber_seams::Moved {
                version: Version::new(version),
                index,
            },
            from,
            predecessor: predecessor.clone(),
            asked_by: (!person).then(|| SignerId::new(GATE)),
            asker,
            cause: None,
            policy: timber_seams::Satisfied {
                revision: self.head.clone(),
                claims: vec![],
            },
            at: PROMOTED + made,
        };
        let theirs = FakeSigner::new();
        theirs.hold(&SignerId::new(signer));
        let envelope = theirs
            .sign(&promotion.claim(self.head.clone()), &SignerId::new(signer))
            .expect("their signer holds their identity");
        timber_seams::Ledger::append(
            &self.fakes.ledger,
            &channel,
            &envelope,
            predecessor.as_ref(),
        )
        .expect("the ledger holds the promotion")
    }
}

#[cfg(test)]
mod tests {
    use timber_core::Landed;
    use timber_seams::Store;

    use super::*;

    #[test]
    fn a_world_moved_binds_its_store_as_the_root_left_and_a_fresh_one_bound() {
        let world = FakeWorld::new();
        let (app, site) = (
            RepositoryName {
                owner: "acme".into(),
                name: "app".into(),
            },
            RepositoryName {
                owner: "acme".into(),
                name: "site".into(),
            },
        );
        world.root_at(&app);
        assert_eq!(world.seams().roots.bound(), Ok(Some(app.clone())));
        let index = world
            .fakes
            .store
            .put_bytes(b"v0.1.0's index")
            .unwrap()
            .digest;
        let moved = world.move_to(&app, &site);
        let seams = world.seams();
        assert_eq!(seams.roots.bound(), Ok(Some(site.clone())));
        assert!(
            seams.store.read(&index).is_err(),
            "the bound store is the one left"
        );
        let Ok(left) = seams.roots.left(&app) else {
            panic!("the root left is not bound")
        };
        assert!(left.store.read(&index).is_ok());
        assert_eq!(moved.left.calls().len(), world.fakes.store.calls().len());
        assert_eq!(moved.store.calls().len(), 1);
    }

    #[test]
    fn two_worlds_built_alike_have_equal_revisions() {
        let ((_a, a_start, a_head), (_b, b_start, b_head)) = (one_component(), one_component());
        assert_eq!((&a_start, &a_head), (&b_start, &b_head));
        assert_ne!(a_start, a_head);
        let ((_c, c_start, c_head), (_d, d_start, d_head)) = (two_components(), two_components());
        assert_eq!((&c_start, &c_head), (&d_start, &d_head));
    }

    #[test]
    fn a_world_copied_holds_the_history_it_was_copied_from() {
        let world = FakeWorld::new();
        let repo = world.repo();
        assert_eq!(repo.head(), world.head);
        assert_eq!(repo.tags(), ["v0.1.0"]);
        assert_eq!(world.shared().tag_at("v0.1.0"), Some(world.start.clone()));
        let remote = repo.origin();
        assert_eq!(
            std::path::Path::new(&remote).canonicalize().unwrap(),
            world.shared().path.canonicalize().unwrap()
        );
        let next = repo.commit(&[("site/index.html", "<p>again</p>")], "fix: again");
        repo.push();
        assert_eq!(world.shared().at(MAIN), Some(next));
        assert_ne!(
            FakeWorld::new().repo().path,
            repo.path,
            "two worlds share a directory"
        );
    }

    #[test]
    fn a_tag_made_in_one_clone_is_read_by_the_other_through_the_shared_history() {
        let world = FakeWorld::new();
        let second = world.fixture.clone_again();
        world.repo().tag("v9.0.0", &world.head);
        world.repo().push();
        assert_eq!(second.tag_at("v9.0.0"), None, "the second clone fetched it");

        world.land(&world.head, &[]);
        let landed = Landed::check(&world.fakes.landing, &world.main, &world.head).unwrap();
        let history = history_at(&second.path).unwrap();
        let tags = history.tags(&landed, "v").unwrap();
        let names: Vec<&str> = tags.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["v0.1.0", "v9.0.0"]);
        assert_eq!(tags[1].revision, world.head);
    }

    #[test]
    fn writes_are_listed_in_the_order_they_were_asked() {
        let world = FakeWorld::new();
        let store = &world.fakes.store;
        let digest = store.put_bytes(b"the bytes").unwrap().digest;
        let envelope = Envelope::signed(
            timber_seams::IN_TOTO,
            b"{}".to_vec(),
            timber_seams::Signature {
                signer: world.host.clone(),
                keyid: String::new(),
                sig: vec![1],
                material: None,
            },
        );
        store.attach(&digest, &envelope).unwrap();
        store.resolve(&Name::new("v1")).unwrap_err();
        store.name(&Name::new("v1"), &digest, None).unwrap();
        assert_eq!(
            world.writes(),
            [
                Write::Bytes(digest.clone()),
                Write::Attach {
                    subject: digest.clone(),
                    envelope,
                },
                Write::Name {
                    name: Name::new("v1"),
                    to: digest,
                    expected: None,
                },
            ]
        );
        assert_eq!(
            world.store_calls(),
            [
                StoreOp::PutBytes,
                StoreOp::Attach,
                StoreOp::Resolve,
                StoreOp::Name
            ]
        );
        assert_eq!(world.profile(), "fake");
        assert_eq!(
            Source::new(Seam::Store, world.profile()),
            Source::new(Seam::Store, timber_fakes::PROFILE)
        );
    }
}
