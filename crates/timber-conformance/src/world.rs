//! The world the core's groups run over: every seam a fake, bound as one
//! binding, and a real git history in a temporary directory, the same on
//! every run. The core's groups take it as it is, not a rig, since many
//! of their scenarios script what no real profile can be told to do.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::SystemTime;

use serde_json::{json, Value};
use timber_core::{
    artifact_name, cache_name, cache_name_at, publish, sync_checkout, verify, Ask, CheckoutAsk,
    CheckoutSynced, History, Layouts, Publish, RepositoryName, Verified, VerifyAsk,
};
use timber_fakes::form::{made_file, ran_for, run_for, signed_by, tested};
use timber_fakes::{
    BuildOp, Call, DriveStoreOp, FakeDriveStore, FakeProjection, FakeSharedHistory, FakeSigner,
    FakeStore, FakeTreeMerge, Fakes, StoreOp, TargetOp,
};
use timber_seams::catalogue::{self, Rebuild};
use timber_seams::{
    result_name, Approvers, Artifact, ArtifactMeta, Audience, Branch, BuildId, BuildTask,
    ChannelId, ChannelName, Check, Claim, ClaimKind, Component, ComponentName, Contents,
    Declarations, Digest, Ecosystem, EcosystemName, Envelope, Fetched, Held, IndexMeta,
    Installation, InstallationName, LandedResult, Layout, Manifest, Miss, Name, NamedSigner,
    Outcome, Output, OutputName, PackAt, Packed, Pin, Pinned, Projection, RanCheck, Range,
    Rendered, Report, Request, Requirement, Response, Revision, Seam, SeamResult, Seams,
    SignedResult, Signer, SignerId, Source, Store, TargetProfile, Upstream, Verdict, Version,
};

use crate::fixture::{Fixture, Repo, Snapshot, MAIN};
use crate::Rig;

/// The identity of the party running timber, which signs
/// (timber-signs-only-what-its-own-party-observed).
pub const HOST: &str = "host";

/// The identity the landing signs its verdicts as.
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

/// The two ecosystems the world binds a projection for.
pub const FILE: &str = "file";
pub const IMAGE: &str = "image";

/// The one installation the world binds a target for, the profile of its
/// target, and the channel it follows.
pub const PRODUCTION: &str = "production";
pub const TARGET: &str = "fake";
pub const STABLE: &str = "stable";

/// One component, the repository, with two outputs: the site's files and
/// the server's image, each made by the task `<output>:make`.
pub const POLICY: &str = r#"outputs = ["site", "server"]

[projections]
site = "file"
server = "image"

[build.outputs.site]
task = "site:make"

[build.outputs.server]
task = "server:make"
"#;

/// Two components, each with its own paths, tag prefix and one output,
/// made by the task `<output>:make`.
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

[build.outputs.library]
task = "library:make"

[build.outputs.server]
task = "server:make"
"#;

/// What [`POLICY`] declares, as the policy seam answers it: the one
/// component, the repository, over every path, its outputs `site` packed
/// as `file` and `server` as `image`, each made by `<output>:make`.
pub fn one_component_declared() -> Declarations {
    let mut one = Declarations::one_component();
    one.components[0].outputs = vec![OutputName::new("site"), OutputName::new("server")];
    one.tasks = made_by(&["site", "server"]);
    one.projections.insert(
        ComponentName::new(timber_seams::REPOSITORY_COMPONENT),
        std::collections::BTreeMap::from([
            (OutputName::new("site"), Ecosystem::new(FILE)),
            (OutputName::new("server"), Ecosystem::new(IMAGE)),
        ]),
    );
    one
}

/// Each of `outputs` made by the task `<output>:make`, the check a
/// landing's verdict of it is of.
pub fn made_by(outputs: &[&str]) -> std::collections::BTreeMap<OutputName, BuildTask> {
    outputs
        .iter()
        .map(|o| (OutputName::new(*o), BuildTask::new(format!("{o}:make"))))
        .collect()
}

/// What [`TWO_COMPONENTS`] declares, as the policy seam answers it, each
/// output made by `<output>:make`.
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
        tasks: made_by(&["library", "server"]),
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
    pub installation: Installation,
    /// The revision every component was first released at, tagged.
    pub start: Revision,
    /// One commit after `start`, a feature, neither landed nor built.
    pub head: Revision,
    packs: Rc<RefCell<Vec<Packing>>>,
    /// The store's calls the world asked itself to hold what a check
    /// job pushed, by their place in its record.
    seeded: RefCell<Vec<usize>>,
    /// The store and drive store bound once the repository moved, in place of
    /// the fakes' own.
    moved: RefCell<Option<(FakeStore, FakeDriveStore)>>,
    /// Each signer a move was bound to sign with ahead of the host's, so
    /// [`FakeWorld::signs`] counts what each was asked.
    signing: RefCell<Vec<FakeSigner>>,
    /// The identities main's CI job signs as, each signing in a run on
    /// `main` in every signer the world binds.
    in_runs: RefCell<Vec<SignerId>>,
    /// The identities that a policy lists by a key, as a computer's is,
    /// each so in every signer the world binds.
    by_keys: RefCell<Vec<SignerId>>,
}

/// A move of the world's repository: the root it left, bound with the
/// store and drive store the world bound until then, and the root it moved
/// to, bound with a fresh store and a drive store holding the chains the
/// left one held, as the chains move with the repository. Each
/// handle sees every asking of what it is.
pub struct Move {
    pub from: RepositoryName,
    pub to: RepositoryName,
    pub left: FakeStore,
    pub left_drive_store: FakeDriveStore,
    pub store: FakeStore,
    pub drive_store: FakeDriveStore,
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
/// and merges made in the test's own process by the fakes, so no group's
/// scenario pushes, lists or merges with git.
pub fn history_at(path: &std::path::Path) -> SeamResult<History> {
    History::reaching(
        path,
        std::sync::Arc::new(FakeSharedHistory),
        std::sync::Arc::new(FakeTreeMerge::default()),
    )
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
        fakes.policy.makers(&[maker(&declared)]);
        fakes.policy.declares(declared);
        let host = SignerId::new(HOST);
        fakes.signer.hold(&host);
        fakes.signer.in_run(&host, Some(&Branch::new(MAIN)));
        fakes.member(
            &SignerId::new(CASEY),
            &timber_fakes::person(MEMBER),
            &crate::fakes::root(ACME),
        );
        fakes.projection(&Ecosystem::new(FILE));
        fakes.projection(&Ecosystem::new(IMAGE));
        let installation = Installation {
            name: InstallationName::new(PRODUCTION),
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
            installation,
            start,
            head,
            packs: Rc::new(RefCell::new(Vec::new())),
            seeded: RefCell::new(Vec::new()),
            moved: RefCell::new(None),
            signing: RefCell::new(Vec::new()),
            in_runs: RefCell::new(vec![SignerId::new(HOST)]),
            by_keys: RefCell::new(Vec::new()),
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

    /// `id` is listed by a key from now, as a computer's is, and signs in no
    /// run, in the host's signer and in every signer a move is bound to
    /// after (a-channels-policy-says-which-executors-it-trusts).
    pub fn by_key(&self, id: &str) {
        let id = SignerId::new(id);
        self.fakes.signer.by_key(&id);
        for signer in self.signing.borrow().iter() {
            signer.by_key(&id);
        }
        self.by_keys.borrow_mut().push(id);
    }

    /// Whether `id` is listed by a key ([`FakeWorld::by_key`]).
    pub fn is_by_key(&self, id: &str) -> bool {
        self.by_keys.borrow().iter().any(|key| key.as_str() == id)
    }

    /// A signer holding `id`, signing in a run on `main` where `id` is one
    /// main's CI job signs as ([`FakeWorld::in_run`]) and by a key where it
    /// is one listed so ([`FakeWorld::by_key`]), and kept, so
    /// [`FakeWorld::signs`] counts what it is asked.
    fn signer_holding(&self, id: &str) -> FakeSigner {
        let signer = FakeSigner::new();
        signer.hold(&SignerId::new(id));
        for ci in self.in_runs.borrow().iter() {
            signer.in_run(ci, Some(&self.main));
        }
        for key in self.by_keys.borrow().iter() {
            signer.by_key(key);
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
    /// a root left with the store and drive store bound until now, and `to`
    /// bound with a fresh store and a drive store holding the chains the left
    /// one held; handles to both.
    pub fn move_to(&self, from: &RepositoryName, to: &RepositoryName) -> Move {
        let (left, left_drive_store) = self
            .moved
            .borrow()
            .clone()
            .unwrap_or_else(|| (self.fakes.store.clone(), self.fakes.drive_store.clone()));
        self.fakes.roots.leave(from, &left, &left_drive_store);
        self.fakes.roots.bind(to);
        let (store, drive_store) = (FakeStore::new(), left_drive_store.chains_copied());
        *self.moved.borrow_mut() = Some((store.clone(), drive_store.clone()));
        Move {
            from: from.clone(),
            to: to.clone(),
            left,
            left_drive_store,
            store,
            drive_store,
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
        self.pushed_into(&self.fakes.store, verdicts);
    }

    /// Each pass of `build` that names no file names `file`, which its run
    /// pushed, and the policy lists who signs those of the outputs' tasks
    /// (a-pass-names-the-digest-of-each-file-its-check-made).
    pub fn names_file(&self, build: &BuildId, file: &Digest) {
        self.fakes.landing.pushed(build, file);
        self.fakes.policy.lists_makers();
    }

    /// [`FakeWorld::pushed`] into `store`, a store of its own the world's
    /// opener holds by another name, as a check job's push to that store
    /// leaves each entry; the calls are the world's own only in its bound
    /// store.
    pub fn pushed_into(&self, store: &FakeStore, verdicts: &[Verdict]) {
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
            self.names_file(&verdict.build, &digest);
            if store.source() == self.fakes.store.source() {
                self.seeded.borrow_mut().extend(from..store.calls().len());
            }
        }
    }

    /// A pass of the task `check` on `build` at `revision` that names the one
    /// file its run pushed, signed by `signer` and recorded, with that file,
    /// of the bytes `file`, held in the store as the build's entry at its
    /// digest. The build is a key as sluice names a file by.
    pub fn made_file(
        &self,
        revision: &Revision,
        check: &str,
        build: &str,
        file: &str,
        signer: &str,
    ) -> Verdict {
        let store = &self.fakes.store;
        let from = store.calls().len();
        let digest = store
            .put_bytes(file.as_bytes())
            .expect("the fake store holds bytes")
            .digest;
        let build = BuildId::new(build);
        store
            .name(&cache_name_at(&build, &digest), &digest, None)
            .expect("the entry's name is made from nothing");
        self.seeded.borrow_mut().extend(from..store.calls().len());
        let run = made_file(revision.as_str(), build.as_str(), check, &digest);
        let run = serde_json::from_slice(&run).expect("a statement reads");
        let run = run_for(self.fakes.roots.address_now().as_ref(), run);
        let run = serde_json::to_vec(&run).expect("a statement is plain data");
        let verdict = Verdict {
            envelope: signed_by(signer, run),
            files: vec![digest],
            ..self.verdict(revision, check, &build, Outcome::Pass, signer)
        };
        self.fakes.landing.verdict(revision, verdict.clone());
        verdict
    }

    /// `revision`'s landing commit names the signed result that `verdict` was
    /// read from, for its check, and the store holds that result.
    pub fn names_result(&self, revision: &Revision, verdict: &Verdict) {
        let system = "x86_64-linux";
        let bytes = self.fakes.landing.signed(&SignedResult {
            envelope: verdict.envelope.clone(),
            system: system.into(),
            checks: vec![RanCheck {
                check: verdict.check.clone(),
                build: verdict.build.clone(),
                outcome: verdict.outcome,
                files: verdict.files.clone(),
            }],
        });
        let store = &self.fakes.store;
        let from = store.calls().len();
        let digest = store
            .put_bytes(&bytes)
            .expect("the fake store holds bytes")
            .digest;
        store
            .name(&result_name(&digest), &digest, None)
            .expect("the result's name is made from nothing");
        self.seeded.borrow_mut().extend(from..store.calls().len());
        let result = LandedResult {
            check: verdict.check.clone(),
            system: system.into(),
            digest,
        };
        self.fakes.landing.names_result(revision, result);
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
        let run = ran_for(
            self.fakes.roots.address_now().as_ref(),
            revision.as_str(),
            build.as_str(),
            &[(check, outcome)],
        );
        Verdict {
            check: Check::new(check),
            build: build.clone(),
            outcome,
            signer: SignerId::new(signer),
            envelope: signed_by(signer, run),
            found: format!("the fake landing's record of {check} on {build}"),
            files: Vec::new(),
            replays: Vec::new(),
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
            drive: None,
            fresh_mark: timber_seams::Mark::of([7; 16]),
            visibility: Ok(timber_core::Visibility::Public),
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
    /// moved, the store and drive store of the root it moved to in place of the
    /// fakes' own.
    pub fn seams(&self) -> Seams {
        let mut seams = self.fakes.seams();
        if let Some((store, drive_store)) = &*self.moved.borrow() {
            seams.store = Box::new(store.clone());
            seams.drive_store = Box::new(drive_store.clone());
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

    /// `ask` published into the store `name`, a store of its own the
    /// world's opener holds by that name, made now where it holds none:
    /// the publish's record names that store, and its bytes go there, as a
    /// publish bound to another registry leaves them
    /// (a-published-version-stays-where-it-was-published). The world's
    /// bound store is asked nothing.
    pub fn publish_into(&self, name: &str, ask: &Ask) -> SeamResult<Publish> {
        let mut seams = self.seams();
        seams.store = Box::new(self.fakes.stores.add(name));
        let ask = Ask {
            store: Source::new(Seam::Store, name),
            ..ask.clone()
        };
        publish(&seams, &self.history(), &ask)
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
                    StoreOp::PutArtifact | StoreOp::PutCopy => {
                        Write::Manifest(serde_json::from_value(read("manifest")).ok()?)
                    }
                    StoreOp::Attach => Write::Attach {
                        subject: serde_json::from_value(read("subject")).ok()?,
                        envelope: given["attestation"].as_str()?.parse().ok()?,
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
                    | StoreOp::BytesOf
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

    pub fn drive_store_calls(&self) -> Vec<DriveStoreOp> {
        changes(self.fakes.drive_store.calls())
    }

    /// Every operation asked of the drive store's chains: each append and each
    /// read of a chain.
    pub fn chain_calls(&self) -> Vec<DriveStoreOp> {
        self.drive_store_calls()
            .into_iter()
            .filter(|op| matches!(op, DriveStoreOp::Append | DriveStoreOp::Chain))
            .collect()
    }

    /// The kind of each record given to the drive store, in the order given:
    /// `publish`, `report` or `refusal`
    /// (timbers-records-are-events-of-its-store-for-each-drive).
    pub fn records_given(&self) -> Vec<String> {
        self.fakes
            .drive_store
            .calls()
            .into_iter()
            .filter(|c| c.op == DriveStoreOp::Record)
            .map(|c| {
                c.given["record"]["record"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string()
            })
            .collect()
    }

    /// Whether every record given to the drive store is a publish or the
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
    /// common git directory's `timber/`: none, since the drive store holds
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

    /// The drive's store deleted, every record the drive store held gone, as a
    /// person who deletes what timber keeps does
    /// (every-record-is-readable-with-no-timber-process-running).
    pub fn delete_record(&self) {
        self.fakes.drive_store.deleted();
    }

    /// Each publish the drive store holds, by its component and tag as a path,
    /// `<component>/<tag>.json`, with its JSON, in the order of those
    /// paths; none when the drive store holds none.
    pub fn record(&self) -> Vec<(PathBuf, Vec<u8>, SystemTime)> {
        let held = self.fakes.drive_store.publishes_recorded();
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

    /// How many operations every fake but the drive store has been asked, all
    /// told, leaving out the store's calls the world asked itself; the
    /// drive store's are read by [`FakeWorld::chain_calls`] and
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
    /// index naming `asker` as its asker's kind,
    /// signed by `signer` and attached to the index; the policy's move
    /// names the publish of the index at the world's start as its cause
    /// (a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
    /// A layout reads its index, its kind and its claim's revision alone.
    pub fn attach_promotion(
        &self,
        index: &Digest,
        version: &str,
        asker: timber_seams::Asker,
        signer: &str,
    ) -> Envelope {
        let body = self.promotion_body(index, version, asker);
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
        let asker = timber_seams::Asker::Ci;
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
        asker: timber_seams::Asker,
        signer: &str,
        ran: Option<&timber_seams::Ran>,
    ) -> Envelope {
        let body = self.promotion_body(index, version, asker);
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
            &self.theirs(artifact, ClaimKind::Provenance, self.built(), signer),
            ran,
        );
        self.fakes
            .store
            .attach(artifact, &built)
            .expect("the fake store holds the artifact");
        built
    }

    /// The predicate of a build record that names the world's start as the
    /// commit it was built from, and nothing else.
    pub fn built(&self) -> Value {
        let source = catalogue::source(&self.start);
        json!({ "buildDefinition": { "buildType": "https://example.com/build/v1", "resolvedDependencies": [source] } })
    }

    /// The body of a promotion of `beta` to `version` at `index`, naming
    /// `asker` as its asker's kind; the policy's move names the publish of the index at the
    /// world's start as its cause.
    fn promotion_body(&self, index: &Digest, version: &str, asker: timber_seams::Asker) -> Value {
        let promotion = timber_seams::Promotion {
            channel: ChannelName::new("beta"),
            component: self.component_of(index),
            to: timber_seams::Moved {
                version: Version::new(version),
                index: index.clone(),
            },
            from: None,
            predecessor: None,
            asker,
            cause: (asker == timber_seams::Asker::Ci).then(|| timber_seams::Cause::Publish {
                revision: self.start.clone(),
                index: index.clone(),
            }),
            executor: None,
            policy: timber_seams::Satisfied {
                revision: self.start.clone(),
                claims: vec![],
            },
            at: PROMOTED,
        };
        promotion.claim(self.start.clone()).body
    }

    /// The component that `index` is of, which a move to it names; that of a
    /// repository that declares none where the store holds no such index.
    fn component_of(&self, index: &Digest) -> ComponentName {
        match self.fakes.store.read(index) {
            Ok(timber_seams::Held::Manifest(Manifest::Index(meta))) => meta.component().clone(),
            _ => ComponentName::new(timber_seams::REPOSITORY_COMPONENT),
        }
    }

    /// The checkout's repository is at `address` from now, and so is what the
    /// host's signer names.
    pub fn is_at(&self, address: &timber_seams::Address) {
        self.fakes.roots.set_address(Some(address.clone()));
        self.fakes.signer.at(Some(address.clone()));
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
        self.sync_binding(revision, when, trusted, BTreeMap::new())
    }

    /// The clone synced as [`FakeWorld::sync_checkout`] syncs it, on a host
    /// binding `upstream` for `ecosystem`'s pull-through cache and signing
    /// a fetch as [`HOST`], the host's own signer
    /// (timber-reads-public-packages-through-a-pull-through-cache).
    pub fn sync_pulling(
        &self,
        revision: &Revision,
        when: u64,
        trusted: &[NamedSigner],
        ecosystem: &str,
        upstream: &Upstream,
    ) -> SeamResult<CheckoutSynced> {
        let upstreams = BTreeMap::from([(Ecosystem::new(ecosystem), upstream.clone())]);
        self.sync_binding(revision, when, trusted, upstreams)
    }

    /// The clone synced on a host binding `upstreams`, a fetch signed as
    /// [`HOST`] where it binds one.
    fn sync_binding(
        &self,
        revision: &Revision,
        when: u64,
        trusted: &[NamedSigner],
        upstreams: BTreeMap<Ecosystem, Upstream>,
    ) -> SeamResult<CheckoutSynced> {
        let ask = CheckoutAsk {
            branch: self.main.clone(),
            revision: revision.clone(),
            tree: self.repo().path.clone(),
            when,
            trusted: trusted.to_vec(),
            repository: Ok(self.repository()),
            fetcher: (!upstreams.is_empty()).then(|| SignerId::new(HOST)),
            upstreams,
        };
        sync_checkout(&self.seams(), &self.history(), &self.layouts(), &ask)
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

    fn fetch(&self, upstream: &Upstream, pin: &Pinned) -> SeamResult<Fetched> {
        self.inner.fetch(upstream, pin)
    }
}

/// The identity the gate signs as, held by a signer of its own beside
/// the host's.
pub const GATE: &str = "gate";

/// The person who signs each person's move of the world's channels on
/// their own device: a member under [`ACME`], whom the fake signer tells
/// as [`MEMBER`] (a-yes-that-moves-a-channel-is-the-members-signed-ask).
pub const CASEY: &str = "casey";

/// The id of [`CASEY`]'s principal.
pub const MEMBER: &str = "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f";

/// The root whose domain every member of the world is listed under.
pub const ACME: &str = "acme";

/// [`CASEY`] as a policy lists it: [`MEMBER`] under [`ACME`], who may
/// claim a promotion.
pub fn casey() -> timber_seams::NamedSigner {
    crate::fakes::member(
        &SignerId::new(CASEY),
        &timber_fakes::person(MEMBER),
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
        installations: None,
        machines: None,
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

/// The predicate of a rebuild of the site for `revision`, whose digest
/// `matched` or did not.
pub(crate) fn rebuilt(revision: &Revision, matched: bool) -> Value {
    catalogue::rebuild(&Rebuild {
        revision: revision.clone(),
        build: None,
        matched,
        at: WHEN,
        artifact: "pkg:generic/site".into(),
        provenances: vec![],
    })
}

impl FakeWorld {
    /// A claim of `kind` about `subject` for `revision`, its body `body`,
    /// signed as `signer` by a signer of its own and attached to the
    /// subject; its envelope's digest.
    fn attach_as(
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

    /// `signer`'s test of `subject` for `revision`, which passed, attached to
    /// it; its envelope's digest.
    pub fn attach_tested(&self, signer: &str, subject: &Digest, revision: &Revision) -> Digest {
        let test = tested(subject.clone(), revision.clone());
        self.attach_as(signer, subject, test.kind, revision, test.body)
    }

    /// `signer`'s rebuild of `subject` for `revision`, whose digest `matched`
    /// or did not, attached to it; its envelope's digest.
    pub fn attach_rebuild(
        &self,
        signer: &str,
        subject: &Digest,
        revision: &Revision,
        matched: bool,
    ) -> Digest {
        let body = rebuilt(revision, matched);
        self.attach_as(signer, subject, ClaimKind::Rebuild, revision, body)
    }

    /// The fake policy for `channel`, of the one component: where
    /// `rebuild`, a rebuild by [`REBUILDER`] required, the rebuild signer
    /// named for rebuilds; bound to `promotes_from` where it names a channel;
    /// promoted by the signer [`GATE`] names and the host, main's CI job,
    /// which builds each version; and, naming no approvers, [`CASEY`], the
    /// one member it lets claim a promotion, who may sign a person's move
    /// of it (a-channel-move-is-signed-by-whoever-makes-it,
    /// a-yes-that-moves-a-channel-is-the-members-signed-ask).
    pub fn channel_policy(&self, channel: &str, rebuild: bool, promotes_from: Option<&str>) {
        let named = |id: &str, kinds: &[ClaimKind]| timber_seams::NamedSigner {
            id: SignerId::new(id),
            verified_by: format!("{id}'s key"),
            kinds: kinds.to_vec(),
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        };
        let gate = named(GATE, &[ClaimKind::Promotion]);
        let mut claims = Vec::new();
        if rebuild {
            claims.push(timber_seams::RequiredClaim {
                kind: ClaimKind::Rebuild,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: vec![named(REBUILDER, &[ClaimKind::Rebuild])],
                asked_of: timber_seams::AskedOf::Every,
            });
        }
        self.fakes.policy.require(
            Audience::Channel(ChannelId::new(None, ChannelName::new(channel))),
            timber_seams::Required::Channel {
                claims,
                promotes_from: promotes_from.map(ChannelName::new),
                promoted_by: vec![gate, builder()],
                approvers: Approvers::NoneNamed(vec![casey()]),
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

    /// The person's move `ask` names, asked, signed by [`CASEY`] and
    /// recorded ([`FakeWorld::moved_by`]).
    pub fn promote(&self, ask: &timber_core::PromoteAsk) -> SeamResult<timber_core::Promoted> {
        self.moved_by(ask, CASEY)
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
        for (channel, promotes_from) in channels {
            self.fakes.policy.require(
                Audience::Channel(ChannelId::new(None, ChannelName::new(*channel))),
                timber_seams::Required::Channel {
                    claims: vec![],
                    promotes_from: promotes_from.map(ChannelName::new),
                    promoted_by: vec![],
                    approvers: Approvers::NoneNamed(vec![]),
                },
            );
        }
    }

    /// A promotion of `channel` to `version`, a version the fake store
    /// names `v<version>`, appended to the fake drive store after the chain's
    /// head, from the version the head moved to, asked by the gate and
    /// sealed by a fake signer holding its identity, in no run; its
    /// claim's digest
    /// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
    /// a-promotion-is-appended-only-after-its-predecessor-is-the-head).
    /// Each is made a second after the one before. It is a policy's move that
    /// names no cause: for a world that only reads the chain, since a check
    /// counts it for no move
    /// (a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).
    pub fn promote_fake(&self, channel: &str, version: &str) -> Digest {
        self.promote_fake_naming(channel, version, timber_seams::Asker::Ci)
    }

    /// What [`FakeWorld::promote_fake`] appends, naming a person's move
    /// [`CASEY`] signed and no one who asked: for a world that applies or
    /// moves from the head, of a channel whose policy names casey among who
    /// may sign a person's move, as [`FakeWorld::channel_policy`] does, and
    /// that no `after` makes (a-channel-move-is-signed-by-whoever-makes-it,
    /// a-yes-that-moves-a-channel-is-the-members-signed-ask).
    pub fn promote_fake_by_person(&self, channel: &str, version: &str) -> Digest {
        self.promote_fake_naming(channel, version, timber_seams::Asker::Person)
    }

    /// What [`FakeWorld::promote_fake`] appends, naming `asker`'s kind: a
    /// person's move casey signs, and any other the gate. Its
    /// claim and the policy that it was made by name the revision the version's index names, as each move's
    /// does, or the head for an index that names none
    /// (every-claim-names-its-revision-and-its-build).
    fn promote_fake_naming(
        &self,
        channel: &str,
        version: &str,
        asker: timber_seams::Asker,
    ) -> Digest {
        let person = asker == timber_seams::Asker::Person;
        let signer = if person { CASEY } else { GATE };
        let channel = ChannelId::new(None, ChannelName::new(channel));
        let index =
            timber_seams::Store::resolve(&self.fakes.store, &Name::new(format!("v{version}")))
                .expect("the version is named in the store");
        let revision = match timber_seams::Store::read(&self.fakes.store, &index) {
            Ok(Held::Manifest(Manifest::Index(meta))) => meta.revision().cloned(),
            other => panic!("{index} is no index: {other:?}"),
        }
        .unwrap_or_else(|| self.head.clone());
        let read =
            timber_core::channel(&self.fakes.drive_store, &channel).expect("the chain is read");
        let (from, predecessor, made) = match read {
            timber_core::Channel::Empty { .. } => (None, None, 0),
            timber_core::Channel::At { head, chain, .. } => (
                Some(head.promotion.to),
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
            asker,
            cause: None,
            executor: None,
            policy: timber_seams::Satisfied {
                revision: revision.clone(),
                claims: vec![],
            },
            at: PROMOTED + made,
        };
        let theirs = FakeSigner::new();
        theirs.hold(&SignerId::new(signer));
        let envelope = theirs
            .sign(&promotion.claim(revision), &SignerId::new(signer))
            .expect("their signer holds their identity");
        timber_seams::DriveStore::append(
            &self.fakes.drive_store,
            &channel,
            &envelope,
            predecessor.as_ref(),
        )
        .expect("the drive store holds the promotion")
    }
}

/// The person a change of a channel's approvers adds over the fakes: a
/// member under [`ACME`], whom the fake signer tells once
/// [`FakeWorld::approvers_change`] makes her one.
pub const ALICE: &str = "alice";

/// [`ALICE`] as a policy lists her: `sha256:a11c…` under [`ACME`], who may
/// claim a promotion.
pub fn alice() -> timber_seams::NamedSigner {
    crate::fakes::member(
        &SignerId::new(ALICE),
        &timber_fakes::person(
            "sha256:a11c06c97f0e00af1a1fc3328fa763a9269723c8db8fac4f93af71db186d6e90",
        ),
        &crate::fakes::root(ACME),
    )
}

impl FakeWorld {
    /// `channel`'s approvers changed by the head with no signed policy
    /// over it: the first policy `start`, whose policy for the channel is
    /// the one every revision answers, [`CASEY`] alone signing for a
    /// person; and at the head the same policy naming no approvers and
    /// letting [`CASEY`] and [`ALICE`], a member the fake signer tells,
    /// claim a promotion. A signature over the
    /// head is about the digest that a version published at it names
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    pub fn approvers_change(&self, channel: &str) {
        let channel = ChannelId::new(None, ChannelName::new(channel));
        let audience = Audience::Channel(channel);
        let first = timber_seams::Policy::policy_for(&self.fakes.policy, &self.start, &audience)
            .expect("the channel's policy is set");
        let timber_seams::Required::Channel {
            claims,
            promotes_from,
            promoted_by,
            ..
        } = first
        else {
            panic!("a channel's policy is a channel's")
        };
        self.fakes.member(
            &SignerId::new(ALICE),
            &timber_fakes::person(
                "sha256:a11c06c97f0e00af1a1fc3328fa763a9269723c8db8fac4f93af71db186d6e90",
            ),
            &crate::fakes::root(ACME),
        );
        self.fakes.policy.first_policy(&self.start);
        self.fakes.policy.require_at(
            &self.head,
            audience,
            timber_seams::Required::Channel {
                claims,
                promotes_from,
                promoted_by,
                approvers: Approvers::NoneNamed(vec![casey(), alice()]),
            },
        );
        self.fakes.policy.signs_over(
            &self.head,
            timber_seams::SignedOver {
                policy: timber_seams::SignedOver::nothing().policy,
                roots: vec![],
                members: vec![casey(), alice()],
            },
        );
    }

    /// `statement`, a statement timber answered for a member to sign,
    /// signed as `signer` on a device of its own.
    pub fn sign_statement(
        &self,
        statement: &timber_core::Statement,
        signer: &str,
    ) -> timber_seams::Envelope {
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

    /// `envelope` recorded as a signed policy on `main` over the world's
    /// seams at [`WHEN`].
    pub fn record_signed_policy(
        &self,
        envelope: &timber_seams::Envelope,
    ) -> SeamResult<timber_core::counted::PolicyHeld> {
        timber_core::counted::record(
            &self.seams(),
            &self.history(),
            &timber_core::counted::SignedPolicyAsk {
                branch: self.main.clone(),
                envelope: envelope.clone(),
                at: WHEN,
            },
        )
    }
}
