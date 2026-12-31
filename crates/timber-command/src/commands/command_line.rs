//! Each command of the command line calls the one core and renders its
//! answer, asked through `run` in the test's own process over the fakes,
//! at the fixed moment [`MOMENT`], the repository and its shared history
//! made with libgit2 and the history's remotes reached through the fake;
//! the built binary's main paths are the end-to-end set's,
//! `tests/end_to_end/cli.rs`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::commands::MOMENT;
use crate::{run, Binding, Cli};
use clap::Parser;
use serde_json::{json, Value};
use tempfile::TempDir;
use timber_core::{
    answer_json, artifact_name, in_force, promote, publish, push, push_left, sync_checkout, write,
    Ask, CheckoutAsk, History, InForceAsk, Layouts, LeftAsk, PromoteAsk, PushAsk, Reported,
    RepositoryName, To,
};
use timber_fakes::form::{ran, signed_by};
use timber_fakes::{
    FakeSharedHistory, FakeTarget, Fakes, Fault, PolicyOp, StoreOp, TargetOp, Times,
};
use timber_seams::{
    AgentRules, AppliedBy, Approvers, Artifact, ArtifactMeta, AskedOf, Audience, Branch, BuildId,
    ChannelId, ChannelName, Check, Claim, ClaimKind, ComponentName, DeclaredChannel,
    DeclaredInstallation, Digest, DriveStore, Ecosystem, EcosystemName, Held, IndexMeta,
    InstallationName, Left, Manifest, NamedSigner, Outcome, Output, OutputName, Pinned, Promotion,
    PromotionPolicy, PushedRef, Report, Required, RequiredClaim, Revision, Seam, SetupName,
    SharedHistory, Signer, SignerId, Source, Store, TargetProfile, TargetTable, Verdict, Version,
};

/// The word that tells which of the four answers `json` is.
fn kind(json: &Value) -> &str {
    json.get("answer")
        .unwrap_or(&json["error"]["kind"])
        .as_str()
        .unwrap_or_else(|| panic!("no answer: {json}"))
}

/// The moment that `json`, text in UTC, holds, in seconds since the Unix
/// epoch.
fn moment(json: &Value) -> u64 {
    json.as_str()
        .and_then(timber_seams::utc_seconds)
        .unwrap_or_else(|| panic!("no time in UTC: {json}"))
}

/// The store as the host's bindings name it, which the record keeps.
fn store() -> Source {
    Source::new(Seam::Store, "layout /srv/timber/layout")
}

/// The one component of the repository, its one output packed in `eco`.
const POLICY: &str = "outputs = [\"site\"]\n\n[projections]\nsite = \"eco\"\n";

/// A repository on `main` whose shared history is a bare one beside it,
/// with the policy and one feature committed, and the fakes bound to
/// publish its head.
pub(super) struct Host {
    _root: TempDir,
    pub(super) repo: PathBuf,
    pub(super) head: Revision,
    pub(super) fakes: Fakes,
}

impl Host {
    pub(super) fn new() -> Host {
        let root = TempDir::new().unwrap();
        git2::Repository::init_opts(
            root.path().join("shared.git"),
            git2::RepositoryInitOptions::new()
                .bare(true)
                .initial_head("main"),
        )
        .unwrap();
        let repo = root.path().join("repo");
        // Made in the test's own process: a clone of the empty shared
        // history on `main`, with the policy and one feature committed by
        // the fixed author. git names no remote for `main`, as in a bare
        // clone: the landing's is the one that counts.
        let cloned = git2::build::RepoBuilder::new()
            .clone(root.path().join("shared.git").to_str().unwrap(), &repo)
            .unwrap();
        cloned.set_head("refs/heads/main").unwrap();
        fs::create_dir_all(repo.join(".config")).unwrap();
        fs::write(repo.join(".config/timber.toml"), POLICY).unwrap();
        fs::create_dir_all(repo.join("site")).unwrap();
        fs::write(repo.join("site/index.html"), "<p>hello</p>").unwrap();
        let mut index = cloned.index().unwrap();
        for file in [".config/timber.toml", "site/index.html"] {
            index.add_path(Path::new(file)).unwrap();
        }
        index.write().unwrap();
        let tree = cloned.find_tree(index.write_tree().unwrap()).unwrap();
        let made = cloned
            .commit(
                Some("HEAD"),
                &author(),
                &author(),
                "feat: the site\n",
                &tree,
                &[],
            )
            .unwrap();
        let head = Revision::new(made.to_string());
        let fakes = fakes_at(&head);
        Host {
            _root: root,
            repo,
            head,
            fakes,
        }
    }

    /// The fakes bound, and beside the fake signer the profile of a
    /// person's key over the fake keys, which reads what [`signed_file`]
    /// writes.
    fn binding(&self) -> Binding {
        let mut seams = self.fakes.seams();
        seams.signers.push(Box::new(
            crate::profiles::signer::person_key::PersonKey::new(Box::new(self.fakes.keys.clone())),
        ));
        Binding {
            state: None,
            drive: crate::profiles::drive_store::drive::open::local(),
            seams,
            store: store(),
            signer: Some(SignerId::new("host")),
            trust: Vec::new(),
            upstreams: Default::default(),
            landing_remote: Some("origin".into()),
            landing_profile: None,
            shared: std::sync::Arc::new(timber_fakes::FakeSharedHistory),
            merges: std::sync::Arc::new(timber_fakes::FakeTreeMerge::default()),
        }
    }

    /// `args` asked through `run` over the fakes, git's reads of the
    /// checkout for the host's binding answered in the process: the exit
    /// code and what it printed.
    pub(super) fn run(&self, args: &[&str]) -> (i32, String) {
        self.run_bound(self.binding(), args)
    }

    /// [`Host::run`] with `drive_store` bound in place of the fake, which is
    /// let go once the command ends.
    pub(super) fn run_recording_in(
        &self,
        drive_store: Box<dyn DriveStore>,
        args: &[&str],
    ) -> (i32, String) {
        let mut binding = self.binding();
        binding.seams.drive_store = drive_store;
        self.run_bound(binding, args)
    }

    /// git's own setting names `origin` as the remote of `main`, as a clone
    /// with a working tree has it.
    pub(super) fn follows_origin(&self) {
        let repo = git2::Repository::open(&self.repo).unwrap();
        let mut config = repo.config().unwrap();
        config.set_str("branch.main.remote", "origin").unwrap();
    }

    /// The checkout's `main` at its first commit, as a clone's is once
    /// another clone's merge landed.
    pub(super) fn falls_behind(&self) {
        let repo = git2::Repository::open(&self.repo).unwrap();
        let first = git2::Oid::from_str(self.head.as_str()).unwrap();
        repo.reference("refs/heads/main", first, true, "behind")
            .unwrap();
    }

    /// [`Host::run`] with a landing bound to no remote.
    pub(super) fn run_reading_no_remote(&self, args: &[&str]) -> (i32, String) {
        self.run_reading(None, args)
    }

    /// [`Host::run`] with a landing bound to `remote`.
    pub(super) fn run_reading(&self, remote: Option<&str>, args: &[&str]) -> (i32, String) {
        let mut binding = self.binding();
        binding.landing_remote = remote.map(Into::into);
        self.run_bound(binding, args)
    }

    /// `args` over `binding`, in the drive that they or their file of
    /// `--params` name; a file that can't be read stands in its place.
    fn run_bound(&self, mut binding: Binding, args: &[&str]) -> (i32, String) {
        use crate::profiles::drive_store::drive::open;
        let mut cli = Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
            .expect("the arguments parse");
        let _git = crate::profiles::landing::checkout::git();
        let binding = cli.take_params(&self.repo).map(|()| {
            binding.drive = open::drive(cli.command.drive(), None).expect("a drive's name");
            binding
        });
        let mut out = Vec::new();
        let code = run(&cli, &binding, &self.repo, &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    /// The repository's history, its remotes reached through the fake,
    /// as the binding reaches them.
    pub(super) fn history(&self) -> History {
        self.binding().history(&self.repo).unwrap()
    }

    /// The scratch directory the repository is in.
    pub(super) fn root(&self) -> PathBuf {
        self.repo.parent().unwrap().to_path_buf()
    }

    /// Every tracked file's change committed with `message` by the fixed
    /// author, in the test's own process; answers the commit.
    pub(super) fn commit_all(&self, message: &str) -> Revision {
        let repo = git2::Repository::open(&self.repo).unwrap();
        let mut index = repo.index().unwrap();
        index.update_all(["*"], None).unwrap();
        index.write().unwrap();
        let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
        let parent = repo.head().unwrap().peel_to_commit().unwrap();
        let message = git2::message_prettify(message, None).unwrap();
        let made = repo
            .commit(
                Some("HEAD"),
                &author(),
                &author(),
                &message,
                &tree,
                &[&parent],
            )
            .unwrap();
        Revision::new(made.to_string())
    }

    /// A lightweight tag `name` at `at`.
    fn tag(&self, name: &str, at: &Revision) {
        let repo = git2::Repository::open(&self.repo).unwrap();
        let target = repo
            .find_object(git2::Oid::from_str(at.as_str()).unwrap(), None)
            .unwrap();
        repo.tag_lightweight(name, &target, false).unwrap();
    }

    /// `main` pushed to the shared history, in the test's own process.
    fn push_main(&self) {
        let main = "refs/heads/main";
        let pushed = FakeSharedHistory.push(&self.repo, "origin", main, main, "main");
        assert_eq!(pushed, Ok(PushedRef::Held));
    }

    /// The day `at` was committed, in UTC, as a template's date filter
    /// prints its time.
    fn day(&self, at: &Revision) -> String {
        let repo = git2::Repository::open(&self.repo).unwrap();
        let commit = repo
            .find_commit(git2::Oid::from_str(at.as_str()).unwrap())
            .unwrap();
        let seconds = u64::try_from(commit.committer().when().seconds()).unwrap();
        timber_seams::utc(seconds)[..10].to_string()
    }
}

/// The fixed author, committing at the moment the commands ask.
fn author() -> git2::Signature<'static> {
    let at = git2::Time::new(i64::try_from(MOMENT).unwrap(), 0);
    git2::Signature::new("A. Uthor", "author@example.com", &at).unwrap()
}

/// The fakes bound to publish `head`: landed on `main`, its one output
/// built and passing, the host's identity at hand, and acceptance
/// requiring nothing.
pub(super) fn fakes_at(head: &Revision) -> Fakes {
    let mut fakes = Fakes::new();
    // The record keeps the store as the host's bindings name it, and a
    // reader opens that name as the bound store
    // (a-published-version-stays-where-it-was-published).
    fakes.stores.bind(&store().profile, fakes.store.clone());
    fakes.landing.land(&Branch::new("main"), head);
    fakes.signer.hold(&SignerId::new("host"));
    fakes.member(
        &SignerId::new(CHUCK),
        &timber_fakes::person(
            "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f",
        ),
        &acme(),
    );
    fakes.projection(&Ecosystem::new("eco"));
    fakes.build.made(
        head,
        &OutputName::new("site"),
        Report {
            build: timber_seams::BuildId::new("site-build"),
            outcome: timber_seams::Outcome::Pass,
            files: vec!["dist/site.tar".into()],
        },
    );
    fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance { claims: vec![] },
    );
    fakes.policy.declares(policy_declared());
    fakes
}

/// What [`POLICY`] declares, as the fake policy answers it: the one
/// component, its output `site` packed in `eco`.
fn policy_declared() -> timber_seams::Declarations {
    let mut one = timber_seams::Declarations::one_component();
    one.components[0].outputs = vec![OutputName::new("site")];
    one.projections.insert(
        timber_seams::ComponentName::new(timber_seams::REPOSITORY_COMPONENT),
        std::collections::BTreeMap::from([(OutputName::new("site"), Ecosystem::new("eco"))]),
    );
    one
}

// Requirement: Each command calls the one core and renders its answer

#[test]
fn publish_through_the_command_line_prints_the_cores_answer_value_for_value() {
    let host = Host::new();
    let (code, printed) = host.run(&["publish", "HEAD", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let mut printed: Value = serde_json::from_str(&printed).unwrap();
    assert!(
        printed["value"]["components"][0].get("gate").is_none(),
        "the publish names a gate: {printed}"
    );
    // The one thing beside the core's answer: the drive whose store the
    // publish recorded in.
    assert_eq!(kept_in(&mut printed), [Some(json!("local")), None]);

    let history = host.history();
    let core = publish(
        &host.fakes.seams(),
        &history,
        &Ask {
            branch: Branch::new("main"),
            revision: host.head.clone(),
            component: None,
            signer: SignerId::new("host"),
            store: store(),
            tree: history.workdir().unwrap().display().to_string(),
            at: crate::commands::now(),
            drive: None,
            fresh_mark: timber_seams::Mark::of([7; 16]),
            visibility: Ok(timber_core::Visibility::Private),
        },
    );
    assert_eq!(printed, answer_json(&core));
    assert_eq!(
        printed["value"]["components"][0]["value"]["version"],
        "0.1.0"
    );
}

// Requirement: A publish answers what a program reads

#[test]
fn publish_prints_the_notes_beneath_the_versions_line_and_names_them_in_its_json() {
    let host = Host::new();
    let (code, printed) = host.run(&["publish", "HEAD"]);
    assert_eq!(code, 0, "{printed}");
    let (code, json) = host.run(&["publish", "HEAD", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let notes = &json["value"]["components"][0]["value"]["notes"];
    let text = notes["text"].as_str().expect("the notes' text");
    // The repository keeps no template, so git-cliff's own default
    // renders them, dated the day of the tagged revision.
    let day = host.day(&host.head);
    assert_eq!(
        text,
        format!("## [0.1.0] - {day}\n\n### 🚀 Features\n\n- The site\n")
    );

    let Held::Bytes(bytes) = host
        .fakes
        .store
        .read(&Digest::parse(notes["bytes"].as_str().unwrap()).unwrap())
        .unwrap()
    else {
        panic!("no bytes under {}", notes["bytes"])
    };
    assert_eq!(bytes, text.as_bytes());
    let envelope = notes["claims"][0]["envelope"].as_str().unwrap();
    let digest = Digest::parse(notes["digest"].as_str().unwrap()).unwrap();
    let attached = host.fakes.store.claims_of(&digest).unwrap();
    assert_eq!(
        attached
            .iter()
            .map(|e| e.digest().as_str().to_string())
            .collect::<Vec<_>>(),
        [envelope]
    );

    let lines: Vec<&str> = printed.lines().collect();
    let version = lines
        .iter()
        .position(|l| l.starts_with("repository 0.1.0 (v0.1.0)"))
        .expect(&printed);
    let at = lines
        .iter()
        .position(|l| *l == format!("  notes {digest}"))
        .expect(&printed);
    assert!(version < at, "{printed}");
    assert_eq!(
        lines[at + 1],
        format!("    provenance by host, envelope {envelope}")
    );
    let shown: Vec<String> = text
        .lines()
        .map(|l| format!("    {l}").trim_end().to_string())
        .collect();
    let end = at + 2 + shown.len();
    assert_eq!(lines[at + 2..end], shown, "{printed}");
    assert!(
        printed.lines().all(|l| !l.starts_with("  gate")),
        "{printed}"
    );

    let artifact = &json["value"]["components"][0]["value"]["artifacts"][0];
    let store_name = artifact["store_name"].as_str().expect("the store name");
    assert_eq!(store_name, "artifact/eco/site@0.1.0");
    let line = format!(
        "  eco site {}, named {store_name}, from site by build site-build",
        artifact["digest"].as_str().unwrap()
    );
    assert!(lines.contains(&line.as_str()), "{printed}");
}

// Requirement: Publish fills the checkout it runs in

#[test]
fn publish_in_a_repository_with_no_working_tree_is_absent_naming_it_and_asks_the_store_nothing() {
    let host = Host::new();
    passed(&host, "site-build");
    host.push_main();
    let bare = host.root().join("shared.git");
    let cli = Cli::try_parse_from(["timber", "publish", "HEAD", "--json"]).unwrap();
    let mut out = Vec::new();
    let code = run(&cli, &Ok(host.binding()), &bare, &mut out);
    let printed: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(printed["error"]["kind"], "absent", "{printed}");
    let what = printed["error"]["what"].as_str().unwrap();
    assert!(what.starts_with("working tree at "), "{what}");
    assert!(what.contains("shared.git"), "{what}");
    assert_eq!(code, crate::render::ABSENT);
    assert_eq!(host.fakes.store.calls(), [], "the store was asked");
    assert_eq!(host.fakes.landing.calls(), [], "the core was asked");
}

// Requirement: Sync fills the checkout's cache from a landed revision

/// A passing verdict of `test` on `build` at the host's head, signed as
/// the landing signs, recorded.
fn passed(host: &Host, build: &str) {
    host.fakes
        .landing
        .verdict(&host.head, verdict(&host.head, build));
}

/// A passing verdict of `test` on `build` at `head`, signed as the
/// landing signs.
fn verdict(head: &Revision, build: &str) -> Verdict {
    let run = ran(head.as_str(), build, &[("test", Outcome::Pass)]);
    Verdict {
        check: Check::new("test"),
        build: BuildId::new(build),
        outcome: Outcome::Pass,
        signer: SignerId::new("landing"),
        envelope: signed_by("landing", run),
        found: format!("the fake landing's record of test on {build}"),
        files: Vec::new(),
        replays: Vec::new(),
    }
}

#[test]
fn sync_with_one_entry_gone_prints_one_rendered_and_one_absent_and_exits_0() {
    let host = Host::new();
    passed(&host, "b7e1");
    passed(&host, "c3d4");
    let site = Output {
        name: OutputName::new("site"),
        files: vec![],
    };
    let c3d4 = BuildId::new("c3d4");
    let written = write(&host.fakes.seams(), &site, &c3d4).unwrap();
    // The pass names the file, and the policy lists its signer.
    host.fakes.landing.pushed(&c3d4, &written.entry.digest);
    host.fakes.policy.signers(&[NamedSigner {
        id: SignerId::new("landing"),
        verified_by: "landing's key".into(),
        kinds: vec![ClaimKind::Verdict],
        checks: vec![Check::new("test")],
        root: None,
        installations: None,
        machines: None,
    }]);

    let (code, printed) = host.run(&["sync", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let entries = &printed["value"]["entries"];
    assert_eq!(entries[0]["build"], "b7e1");
    assert_eq!(entries[0]["error"]["kind"], "absent");
    assert_eq!(entries[1]["build"], "c3d4");
    assert_eq!(entries[1]["answer"], "ok");
    assert_eq!(printed["value"]["revision"], host.head.as_str());

    let history = host.history();
    let core = sync_checkout(
        &host.fakes.seams(),
        &history,
        &Layouts::at(&history),
        &CheckoutAsk {
            branch: Branch::new("main"),
            revision: host.head.clone(),
            tree: history.workdir().unwrap(),
            when: 0,
            trusted: vec![],
            repository: Ok(RepositoryName {
                owner: "agentplot".into(),
                name: "timber".into(),
            }),
            upstreams: Default::default(),
            fetcher: None,
        },
    );
    assert_eq!(printed, answer_json(&core));
    assert_eq!(printed["value"]["layouts"], serde_json::json!([]));

    let (code, printed) = host.run(&["sync"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert!(lines[0].starts_with("b7e1 absent: "), "{printed}");
    assert!(
        lines[1].starts_with("c3d4 rendered by eco, sha256:"),
        "{printed}"
    );
}

#[test]
fn sync_on_a_branch_the_repository_lacks_is_absent_and_one_that_did_not_land_it_refuses() {
    let host = Host::new();
    let (code, printed) = host.run(&["sync", "--branch", "release", "--json"]);
    assert_eq!(code, 4, "the repository holds no branch release: {printed}");
    let (code, printed) = host.run(&["sync", "HEAD", "--branch", "release", "--json"]);
    assert_eq!(code, 1, "{printed}");
    let json: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(json["error"]["why"]["not_landed"]["branch"], "release");
}

/// `version` of `name` in `eco` put in the host's store with its index,
/// the name a pin resolves through moved to it, and, where `promoted`,
/// a promotion by `ci` attached to the index, as a counted move leaves
/// one: the policy's move about the index naming its asker's kind, `ci`,
/// made in a run on `main` at the version's revision, and its artifact
/// `ci`'s provenance made in the same run.
fn published(host: &Host, name: &str, version: &str, promoted: bool) {
    let store = &host.fakes.store;
    let meta = ArtifactMeta::new(
        Ecosystem::new("eco"),
        EcosystemName::new(name),
        Version::new(version),
    )
    .unwrap();
    let layer = store
        .put_bytes(format!("{name} {version}").as_bytes())
        .unwrap()
        .digest;
    let artifact = store
        .put_artifact(&Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![layer],
        })
        .unwrap()
        .digest;
    let index = IndexMeta::new(
        ComponentName::new(name),
        Version::new(version),
        vec![Artifact {
            digest: artifact.clone(),
            meta,
        }],
    )
    .unwrap();
    let index = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
    let pointer = artifact_name(
        &Ecosystem::new("eco"),
        &EcosystemName::new(name),
        &Version::new(version),
    );
    store.name(&pointer, &index, None).unwrap();
    if promoted {
        let ci = SignerId::new("ci");
        let theirs = timber_fakes::FakeSigner::new();
        theirs.hold(&ci);
        let claim = Promotion {
            channel: ChannelName::new("beta"),
            component: ComponentName::new(name),
            to: timber_seams::Moved {
                version: Version::new(version),
                index: index.clone(),
            },
            from: None,
            predecessor: None,
            asker: timber_seams::Asker::Ci,
            cause: Some(timber_seams::Cause::Publish {
                revision: Revision::new("p1b11s4"),
                index: index.clone(),
            }),
            executor: None,
            policy: timber_seams::Satisfied {
                revision: Revision::new("p1b11s4"),
                claims: vec![],
            },
            at: 1_793_000_000,
        }
        .claim(Revision::new("p1b11s4"));
        // A move each apply counts: made in a run of main's workflow on
        // `main` at the version's revision, each artifact of the index
        // carrying its provenance of that revision made in the same run
        // (a-given-layout-admits-what-a-counted-move-reached).
        let ran = timber_seams::Ran {
            branch: Some(timber_seams::Branch::new("main")),
            revision: Revision::new("p1b11s4"),
        };
        let forged = |envelope| timber_fakes::FakeSigner::forge_run(&envelope, Some(&ran));
        let moves = forged(theirs.sign(&claim, &ci).unwrap());
        store.attach(&index, &moves).unwrap();
        let built = Claim {
            subject: artifact.clone(),
            kind: ClaimKind::Provenance,
            revision: Revision::new("p1b11s4"),
            build: None,
            body: json!({ "buildDefinition": { "buildType": "https://example.com/build/v1", "resolvedDependencies": [timber_seams::catalogue::source(&ran.revision)] } }),
        };
        store
            .attach(&artifact, &forged(theirs.sign(&built, &ci).unwrap()))
            .unwrap();
    }
}

/// The host's checkout pinning `pkg 1.1.0`, which `ci` promoted,
/// `lib 2.0.0`, which it did not, and `left-pad 1.3.0`, which the store
/// does not name, under a policy for layouts requiring a promotion by
/// `ci`.
fn pinning_one_of_each(host: &Host) {
    pinning_one_of_each_served(host);
    // The fake stands for a projection whose clients read files, so the
    // sync names no address and starts no process on the host running
    // the test.
    host.fakes.projections[&Ecosystem::new("eco")].serves_none();
}

/// What [`pinning_one_of_each`] stages, the projection serving its
/// layout.
fn pinning_one_of_each_served(host: &Host) {
    published(host, "pkg", "1.1.0", true);
    published(host, "lib", "2.0.0", false);
    let tree = host.history().workdir().unwrap();
    let pin = |name: &str, version: &str| Pinned {
        name: EcosystemName::new(name),
        version: Version::new(version),
    };
    host.fakes.projections[&Ecosystem::new("eco")].lockfile(
        &tree.display().to_string(),
        &[
            pin("pkg", "1.1.0"),
            pin("lib", "2.0.0"),
            pin("left-pad", "1.3.0"),
        ],
    );
    host.fakes.policy.require(
        Audience::Layout,
        Required::Layout {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Promotion,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: vec![NamedSigner {
                    id: SignerId::new("ci"),
                    verified_by: "ci's key".into(),
                    kinds: vec![ClaimKind::Promotion],
                    checks: vec![],
                    root: None,
                    installations: None,
                    machines: None,
                }],
                asked_of: AskedOf::Every,
            }],
            given: false,
            signers: vec![],
        },
    );
}

#[test]
fn sync_with_a_version_refused_prints_the_cores_answer_and_exits_1() {
    let host = Host::new();
    pinning_one_of_each(&host);
    let (code, printed) = host.run(&["sync", "--json"]);
    assert_eq!(code, 1, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let layout = &printed["value"]["layouts"][0];
    assert_eq!(layout["ecosystem"], "eco");
    let pins = &layout["value"]["refreshed"]["pins"];
    let answers: Vec<(&str, &str)> = pins
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["name"].as_str().unwrap(), kind(p)))
        .collect();
    assert_eq!(
        answers,
        [("pkg", "ok"), ("lib", "refused"), ("left-pad", "absent")]
    );
    let wanting = &pins[1]["error"]["why"]["version_wanting"];
    assert_eq!(wanting["version"]["version"], "2.0.0");
    assert_eq!(wanting["wanting"]["kind"], "promotion");
    assert_eq!(wanting["checked"], serde_json::json!(["ci"]));

    let history = host.history();
    let when = moment(&layout["value"]["refreshed"]["rendered_at"]);
    let core = sync_checkout(
        &host.fakes.seams(),
        &history,
        &Layouts::at(&history),
        &CheckoutAsk {
            branch: Branch::new("main"),
            revision: host.head.clone(),
            tree: history.workdir().unwrap(),
            when,
            trusted: vec![],
            repository: Ok(RepositoryName {
                owner: "agentplot".into(),
                name: "timber".into(),
            }),
            upstreams: Default::default(),
            fetcher: None,
        },
    );
    assert_eq!(printed, answer_json(&core));

    let (code, printed) = host.run(&["sync"]);
    assert_eq!(code, 1, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert!(
        lines[1].starts_with("layout eco at ")
            && lines[1].ends_with(&format!(", rendered under its own policy at {}", host.head)),
        "{printed}"
    );
    assert!(
        lines[2].starts_with("  pkg 1.1.0 held, sha256:"),
        "{printed}"
    );
    assert!(lines[3].starts_with("  lib 2.0.0: "), "{printed}");
    assert!(lines[3].contains("promotion"), "{printed}");
    assert_eq!(lines[4], "  1 pin the store does not name", "{printed}");
}

#[test]
fn sync_whose_layout_cannot_be_refreshed_prints_what_it_holds_and_the_stores_words_and_exits_3() {
    let host = Host::new();
    pinning_one_of_each(&host);
    let (code, printed) = host.run(&["sync"]);
    assert_eq!(code, 1, "{printed}");
    host.fakes.store.fault(
        StoreOp::Resolve,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    let (code, printed) = host.run(&["sync"]);
    assert_eq!(code, 3, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert!(
        lines[1].contains(" left as it was, rendered 20")
            && lines[1].ends_with(&format!("Z under its own policy at {}", host.head)),
        "{printed}"
    );
    assert!(
        lines[2].starts_with("  pkg 1.1.0 held, sha256:"),
        "{printed}"
    );
    assert!(lines.contains(&"connection refused"), "{printed}");
    assert!(
        !printed.contains("lib 2.0.0"),
        "a refusal was printed: {printed}"
    );
}

// Requirement: Push takes a landed revision

/// `fakes` with the host's head landed and passing verdicts on `b7e1`
/// and `c3d4` there.
fn landed_with_two_passing(fakes: &mut Fakes, head: &Revision) {
    fakes.landing.land(&Branch::new("main"), head);
    for build in ["b7e1", "c3d4"] {
        fakes.landing.verdict(head, verdict(head, build));
    }
}

/// `fakes` landed as [`landed_with_two_passing`] lands them, the run in
/// `tree` having left both builds with a pass, and no archive of `b7e1`
/// on the host.
fn landed_with_one_archive_missing(fakes: &mut Fakes, head: &Revision, tree: &Path) {
    landed_with_two_passing(fakes, head);
    let left = |build: &str| Left {
        build: BuildId::new(build),
        tasks: vec!["test".into()],
        outcome: Outcome::Pass,
        files: vec![tree.join(format!("{build}.out")).display().to_string()],
    };
    fakes.build.left_in(
        &tree.display().to_string(),
        vec![left("b7e1"), left("c3d4")],
    );
    fakes
        .projection(&Ecosystem::new("eco"))
        .no_archive(&BuildId::new("b7e1"));
}

#[test]
fn push_with_one_archive_missing_prints_one_written_and_one_absent_and_exits_0() {
    let mut host = Host::new();
    let head = host.head.clone();
    let tree = host.repo.canonicalize().unwrap();
    landed_with_one_archive_missing(&mut host.fakes, &head, &tree);

    let (code, printed) = host.run(&["push", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let entries = &printed["value"]["entries"];
    assert_eq!(entries[0]["build"], "b7e1");
    assert_eq!(entries[0]["error"]["kind"], "absent");
    assert_eq!(entries[1]["build"], "c3d4");
    assert_eq!(entries[1]["answer"], "ok");
    assert_eq!(entries[1]["value"]["held_at"], Value::Null);
    let digest = entries[1]["value"]["entry"]["digest"].as_str().unwrap();
    assert!(digest.starts_with("sha256:"), "{printed}");
    assert_eq!(printed["value"]["revision"], host.head.as_str());

    let mut twin = Fakes::new();
    landed_with_one_archive_missing(&mut twin, &head, &tree);
    let core = push(
        &twin.seams(),
        &PushAsk {
            branch: Branch::new("main"),
            revision: head,
            at: tree.display().to_string(),
        },
    );
    assert_eq!(printed, answer_json(&core));

    let (code, printed) = host.run(&["push"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(lines[0], "b7e1 absent: the archive of b7e1", "{printed}");
    assert_eq!(
        lines[1],
        format!("c3d4 held already at {digest}"),
        "{printed}"
    );
}

#[test]
fn a_push_in_a_checkout_whose_run_left_nothing_writes_nothing_and_exits_0() {
    let mut host = Host::new();
    let head = host.head.clone();
    let tree = host.repo.canonicalize().unwrap();
    landed_with_two_passing(&mut host.fakes, &head);

    let (code, printed) = host.run(&["push", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let entries = &printed["value"]["entries"];
    for (i, build) in ["b7e1", "c3d4"].iter().enumerate() {
        assert_eq!(entries[i]["build"], *build, "{printed}");
        assert_eq!(entries[i]["error"]["kind"], "absent", "{printed}");
        let what = entries[i]["error"]["what"].as_str().unwrap();
        assert!(what.contains(&tree.display().to_string()), "{printed}");
    }
    let puts: Vec<StoreOp> = host
        .fakes
        .store
        .calls()
        .into_iter()
        .map(|c| c.op)
        .filter(|op| {
            matches!(
                op,
                StoreOp::PutBytes | StoreOp::PutArtifact | StoreOp::PutCopy | StoreOp::Name
            )
        })
        .collect();
    assert_eq!(puts, [], "the store was asked to put something");
}

// Requirement: Push takes what the checkout left with --left

/// The two passing build identities a check job's run in `tree` left.
fn left_by_a_job(fakes: &Fakes, tree: &Path) {
    let left = |build: &str, task: &str| Left {
        build: BuildId::new(build),
        tasks: vec![task.into()],
        outcome: Outcome::Pass,
        files: vec![tree.join(format!("{task}.out")).display().to_string()],
    };
    fakes.build.left_in(
        &tree.display().to_string(),
        vec![left("b7e1", "web:build"), left("c3d4", "app:test")],
    );
}

#[test]
fn a_check_jobs_push_prints_the_cores_answer_and_asks_no_landing() {
    let host = Host::new();
    let tree = host.repo.canonicalize().unwrap();
    left_by_a_job(&host.fakes, &tree);

    let (code, printed) = host.run(&["push", "--left", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(printed["value"]["at"], tree.display().to_string());
    let entries = &printed["value"]["entries"];
    for (i, build) in ["b7e1", "c3d4"].iter().enumerate() {
        assert_eq!(entries[i]["build"], *build, "{printed}");
        assert_eq!(entries[i]["answer"], "ok", "{printed}");
        assert_eq!(entries[i]["value"]["held_at"], Value::Null);
        let digest = entries[i]["value"]["entry"]["digest"].as_str().unwrap();
        assert!(digest.starts_with("sha256:"), "{printed}");
    }
    assert_eq!(host.fakes.landing.calls(), [], "the landing was asked");

    let twin = Host::new();
    left_by_a_job(&twin.fakes, &tree);
    let core = push_left(
        &twin.fakes.seams(),
        &LeftAsk {
            at: tree.display().to_string(),
        },
    );
    assert_eq!(printed, answer_json(&core));

    let (code, printed) = host.run(&["push", "--left"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert!(
        lines[0].starts_with("b7e1 held already at sha256:"),
        "{printed}"
    );
    assert!(
        lines[1].starts_with("c3d4 held already at sha256:"),
        "{printed}"
    );
}

#[test]
fn a_check_job_whose_run_left_nothing_pushes_nothing_and_exits_0() {
    let host = Host::new();
    let (code, printed) = host.run(&["push", "--left"]);
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("left no build that passed"), "{printed}");
    assert_eq!(host.fakes.store.calls(), [], "the store was asked");
}

// Requirement: Push takes the folder of a run's files

#[test]
fn a_push_of_a_folder_exits_0_only_once_each_file_is_held() {
    let host = Host::new();
    let folder = TempDir::new().unwrap();
    let given = folder.path().to_str().unwrap();
    let (code, printed) = host.run(&["push", given]);
    assert_eq!((code, printed), (0, format!("{given} holds no file\n")));

    // The name as sluice writes it, and the key alone.
    fs::write(folder.path().join("b7e1.tar.gz"), "one").unwrap();
    fs::write(folder.path().join("c3d4"), "two").unwrap();
    fs::write(folder.path().join("signed-result.json"), "signed").unwrap();
    let fault = Fault::Refused("quota exceeded".into());
    host.fakes
        .store
        .fault(StoreOp::PutBytes, fault, Times::AfterNext);
    let (code, printed) = host.run(&["push", given, "--json"]);
    assert_eq!(code, crate::render::REFUSED, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let entries = &printed["value"]["entries"];
    assert_eq!(entries[0]["build"], "b7e1", "{printed}");
    assert_eq!(entries[0]["answer"], "ok", "{printed}");
    assert_eq!(entries[1]["build"], "c3d4", "{printed}");
    assert_eq!(entries[1]["error"]["kind"], "refused", "{printed}");
    assert_eq!(printed["value"]["result"], Value::Null, "{printed}");

    // The files are held, and the result is not.
    host.fakes.store.heal(StoreOp::PutBytes);
    let result = Digest::of(b"signed");
    host.fakes.store.corrupt(&result, b"broken");
    let (code, printed) = host.run(&["push", given]);
    assert_eq!(code, crate::render::REFUSED, "{printed}");
    host.fakes.store.corrupt(&result, b"signed");

    let (code, printed) = host.run(&["push", given]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert!(
        lines[0].starts_with("b7e1 held already at sha256:"),
        "{printed}"
    );
    assert!(
        lines[1].starts_with("c3d4 held already at sha256:"),
        "{printed}"
    );
    assert_eq!(
        lines[2],
        format!("the signed result held already at {result}")
    );
    assert_eq!(host.fakes.landing.calls(), [], "the landing was asked");

    fs::write(folder.path().join("README.md"), "no build").unwrap();
    assert_eq!(host.run(&["push", given]).0, crate::render::REFUSED);
}

// Requirement: Rebuild takes a landed revision

#[test]
fn rebuild_after_the_drives_store_is_deleted_records_its_publish_and_status_answers_as_before() {
    let host = Host::new();
    assert_eq!(host.run(&["publish", "HEAD"]).0, 0);
    let published = || {
        let (code, printed) = host.run(&["status", "--json"]);
        assert_eq!(code, 0, "{printed}");
        let json: Value = serde_json::from_str(&printed).unwrap();
        json["value"]["published"].clone()
    };
    let before = published();
    assert_eq!(before["answer"], "ok", "{before}");
    host.fakes.drive_store.deleted();
    assert_eq!(
        published()["error"]["kind"],
        "absent",
        "the record was not deleted"
    );

    let (code, printed) = host.run(&["rebuild", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let json: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(json["answer"], "ok");
    let entries = &json["value"]["entries"];
    assert_eq!(entries.as_array().map(Vec::len), Some(1), "{printed}");
    assert_eq!(entries[0]["answer"], "ok");
    assert_eq!(entries[0]["value"], "recorded");
    assert_eq!(entries[0]["entry"]["tag"], "v0.1.0");
    assert_eq!(entries[0]["entry"]["revision"], host.head.as_str());

    assert_eq!(
        published(),
        before,
        "status answers otherwise after the rebuild"
    );

    let (code, printed) = host.run(&["rebuild"]);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(
        printed.trim_end(),
        format!(
            "repository 0.1.0 (v0.1.0) from {}: held\ndrive local",
            host.head
        )
    );
}

// Requirement: Every answer is readable by a program on request

#[test]
fn a_refusal_is_one_json_document_naming_what_its_clause_says() {
    let host = Host::new();
    let (code, printed) = host.run(&["publish", "HEAD", "--branch", "bolt/x", "--json"]);
    assert_eq!(code, 1);
    let json: Value = serde_json::from_str(&printed).expect("one JSON document");
    assert_eq!(json["error"]["kind"], "refused");
    let refused = &json["error"];
    assert_eq!(refused["source"]["seam"], "landing");
    assert_eq!(refused["why"]["not_landed"]["branch"], "bolt/x");
    assert_eq!(refused["why"]["not_landed"]["revision"], host.head.as_str());
}

/// `args` asked with `--json`: its exit code and its one document.
fn asked_as_json(host: &Host, args: &[&str]) -> (i32, Value) {
    let (code, printed) = host.run(&[args, &["--json"]].concat());
    let json = serde_json::from_str(&printed).unwrap_or_else(|e| panic!("{e}: {printed}"));
    (code, json)
}

// Requirement: An error's message is the reason in timber's words and the
// source's; An error's further members stand beside its message

#[test]
fn error_form_of_a_publish_not_landed_is_its_text_and_tells_its_reason() {
    let host = Host::new();
    let args = ["publish", "HEAD", "--branch", "bolt/x"];
    let (code, json) = asked_as_json(&host, &args);
    assert_eq!(code, 1, "{json}");
    assert!(json.get("answer").is_none() && json.get("refused").is_none());
    let error = &json["error"];
    assert_eq!(error["kind"], "refused", "{json}");
    assert_eq!(error["next"], json!([]), "{json}");
    assert_eq!(error["source"]["seam"], "landing", "{json}");
    assert_eq!(
        error["why"],
        json!({ "not_landed": { "branch": "bolt/x", "revision": host.head } })
    );
    let (code, text) = host.run(&args);
    assert_eq!(code, 1, "{text}");
    let message = error["message"].as_str().unwrap();
    // The text names the drive on its last line, as `drive` does in the JSON.
    assert_eq!(text, format!("{message}\ndrive local\n"));
    assert_eq!(json["drive"], "local", "{json}");
}

#[test]
fn error_form_of_one_chain_unreadable_stands_inside_a_status() {
    let host = Host::new();
    declared(&host.fakes, "preview");
    host.fakes.drive_store.fault(
        timber_fakes::DriveStoreOp::Chain,
        Fault::Unreadable("the chain cannot be told".into()),
        Times::UntilHealed,
    );
    let (code, json) = asked_as_json(&host, &["status"]);
    assert_eq!(code, 0, "{json}");
    assert_eq!(json["answer"], "ok", "{json}");
    let channel = &json["value"]["channels"]["value"]["channels"][0];
    assert_eq!(channel["channel"]["name"], "preview", "{json}");
    let error = &channel["at"]["error"];
    assert_eq!(error["kind"], "unreadable", "{json}");
    assert_eq!(error["said"], "the chain cannot be told", "{json}");
}

// Requirement: An error names the commands that help

#[test]
fn error_form_of_a_channel_the_policy_does_not_declare_names_timber_policy() {
    let host = Host::new();
    let second = grown(&host);
    promotable(&host, &host.fakes, &second);
    let (code, json) = asked_as_json(&host, &["promote", "0.2.0", "--to", "stabel"]);
    assert_eq!(code, 4, "{json}");
    assert_eq!(json["error"]["kind"], "absent", "{json}");
    assert_eq!(json["error"]["next"], json!(["timber policy"]), "{json}");
}

#[test]
fn error_form_of_a_store_that_cannot_be_read_ends_with_its_words() {
    let host = Host::new();
    assert_eq!(host.run(&["publish", "HEAD"]).0, 0);
    host.fakes.store.fault(
        StoreOp::ClaimsOf,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    let (code, json) = asked_as_json(&host, &["verify", "0.1.0"]);
    assert_eq!(code, 3, "{json}");
    let error = &json["error"];
    assert_eq!(error["kind"], "unreadable", "{json}");
    assert_eq!(error["next"], json!([]), "{json}");
    let message: Vec<&str> = error["message"].as_str().unwrap().lines().collect();
    assert_eq!(message.len(), 2, "{json}");
    let what = error["what"].as_str().unwrap();
    assert!(message[0].starts_with("the store ") && message[0].ends_with(what));
    assert_eq!(message[1], "connection refused", "{json}");
}

// Requirement: Absent, refused and unreadable are three exits

#[test]
fn three_answers_exit_three_ways_and_the_sources_words_are_printed() {
    let host = Host::new();
    let (refused, _) = host.run(&["publish", "HEAD", "--branch", "bolt/x"]);
    let (absent, _) = host.run(&["verify", "9.9.9"]);
    assert_eq!(host.run(&["publish", "HEAD"]).0, 0);
    host.fakes.store.fault(
        StoreOp::ClaimsOf,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    let (unreadable, printed) = host.run(&["verify", "0.1.0"]);
    assert_eq!((refused, absent, unreadable), (1, 4, 3));
    assert!(
        printed.lines().any(|l| l == "connection refused"),
        "{printed}"
    );
}

// Requirement: Status needs no seam

// Requirement: Verify shows the notes the index names

#[test]
fn verify_prints_the_notes_after_the_claims() {
    let host = Host::new();
    let (code, published) = host.run(&["publish", "HEAD", "--json"]);
    assert_eq!(code, 0, "{published}");
    let published: Value = serde_json::from_str(&published).unwrap();
    let notes = &published["value"]["components"][0]["value"]["notes"];
    let text = notes["text"].as_str().expect("the notes' text");

    let (code, printed) = host.run(&["verify", "0.1.0"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == format!("notes {}", notes["digest"].as_str().unwrap()))
        .expect(&printed);
    assert!(
        lines[1..at].iter().all(|l| l.starts_with("  ")) && at > 1,
        "the notes are not after the claims: {printed}"
    );
    let shown: Vec<String> = text
        .lines()
        .map(|l| format!("  {l}").trim_end().to_string())
        .collect();
    assert_eq!(lines[at + 1..], shown, "{printed}");

    let (code, json) = host.run(&["verify", "0.1.0", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(json["value"]["notes"]["value"]["text"], text);
}

// Requirement: Verify names the revision it read the policy at

/// The landing of 0.1.0 names a judging revision: the first line says that
/// the policy for acceptance was read there, and the JSON names it.
#[test]
fn verify_names_the_revision_its_policy_was_read_at() {
    let host = Host::new();
    let (code, published) = host.run(&["publish", "HEAD"]);
    assert_eq!(code, 0, "{published}");
    let judging = Revision::new("4f2a9c1");
    host.fakes
        .landing
        .land_judged(&Branch::new("main"), &host.head, &judging);
    let (code, printed) = host.run(&["verify", "0.1.0"]);
    assert_eq!(code, 0, "{printed}");
    let first = printed.lines().next().unwrap();
    assert!(
        first.ends_with("under the policy for acceptance at 4f2a9c1"),
        "{first}"
    );
    let (code, json) = host.run(&["verify", "0.1.0", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(json["value"]["policy_at"], "4f2a9c1");
    assert_eq!(json["value"]["revision"], host.head.as_str());
}

// Requirement: Verify lists reports as it lists every claim

#[test]
fn verify_lists_a_report_with_its_signer_and_the_installation_it_reports() {
    let host = Host::new();
    let (code, published) = host.run(&["publish", "HEAD", "--json"]);
    assert_eq!(code, 0, "{published}");
    let published: Value = serde_json::from_str(&published).unwrap();
    let index = Digest::parse(
        published["value"]["components"][0]["value"]["index"]
            .as_str()
            .expect("the index"),
    )
    .unwrap();
    let srv = InstallationName::new("srv");
    let report = Reported {
        installation: srv.clone(),
        component: ComponentName::new("repository"),
        channel: ChannelName::new("stable"),
        version: Version::new("0.1.0"),
        index: index.clone(),
        runs: index.clone(),
        converged_at: "2026-11-05T09:00:00Z".into(),
        at: 1_793_000_000,
        credentials: Default::default(),
    };
    let envelope = host
        .fakes
        .signer
        .sign(&report.claim(host.head.clone()), &SignerId::new("host"))
        .unwrap();
    host.fakes.store.attach(&index, &envelope).unwrap();
    host.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Report,
                check: None,
                installation: Some(srv),
                suite: None,
                soak_time: None,
                signers: vec![NamedSigner {
                    id: SignerId::new("host"),
                    verified_by: "the host's key".into(),
                    kinds: vec![ClaimKind::Report],
                    checks: vec![],
                    root: None,
                    installations: None,
                    machines: None,
                }],
                asked_of: AskedOf::Every,
            }],
        },
    );

    let (code, printed) = host.run(&["verify", "0.1.0"]);
    assert_eq!(code, 0, "{printed}");
    let line = format!("  report of srv on {index}: made by host; counts");
    assert!(printed.lines().any(|l| l == line), "{printed}");

    let (code, json) = host.run(&["verify", "0.1.0", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let claims = json["value"]["claims"].as_array().expect("the claims");
    let told = claims
        .iter()
        .find(|c| c["kind"] == "report")
        .expect("no report listed");
    assert_eq!(told["installation"], "srv", "{told}");
    assert_eq!(told["made_by"], "host", "{told}");
    assert_eq!(told["counts"], true, "{told}");
    assert_eq!(told["envelope"], envelope.digest().as_str(), "{told}");
    assert!(
        claims
            .iter()
            .filter(|c| c["kind"] != "report")
            .all(|c| c.get("installation").is_none()),
        "a claim other than the report names an installation: {json}"
    );
}

// Requirement: Apply's answer carries the report and moves no channel

/// When the fake target's apply converges.
const CONVERGED: &str = "2026-11-06T09:00:00Z";

/// The host as the policy names it: it may claim provenance, promote and
/// report.
fn host_signer() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("host"),
        verified_by: "the host's key".into(),
        kinds: vec![
            ClaimKind::Provenance,
            ClaimKind::Promotion,
            ClaimKind::Report,
        ],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// The person who signs each person's move here on their own device: a
/// member under `acme`, whom every binding's fake signer tells as
/// `sha256:7c2f…`.
const CHUCK: &str = "chuck";

/// The id of [`CHUCK`]'s principal.
pub(super) const MEMBER: &str =
    "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f";

/// The id of `alice`'s principal.
pub(super) const ALICE: &str =
    "sha256:a11c06c97f0e00af1a1fc3328fa763a9269723c8db8fac4f93af71db186d6e90";

/// The root `acme`, as a policy over the fakes holds it.
pub(super) fn acme() -> timber_seams::Root {
    timber_seams::Root {
        name: "acme".into(),
        domain: Digest::of(b"acme's first entry"),
    }
}

/// [`CHUCK`] as a policy lists it, `sha256:7c2f…` under `acme`, who may claim
/// a promotion.
pub(super) fn chuck() -> NamedSigner {
    NamedSigner {
        id: SignerId::new(CHUCK),
        verified_by: "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f@acme"
            .into(),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: Some(acme()),
        installations: None,
        machines: None,
    }
}

/// The statement of the move `asked` answered, signed by `signer` on a
/// device of its own, as a member signs on theirs.
fn signed_move(asked: &timber_core::Asked, signer: &str) -> timber_seams::Envelope {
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
    let device = timber_fakes::FakeSigner::new();
    device.hold(&SignerId::new(signer));
    device.sign(&claim, &SignerId::new(signer)).unwrap()
}

/// The person's move `ask` asks over `fakes`, signed by [`CHUCK`] on a
/// device of their own and recorded.
pub(super) fn chuck_moves(
    host: &Host,
    fakes: &Fakes,
    ask: &PromoteAsk,
) -> timber_seams::SeamResult<timber_core::Promoted> {
    let asked = promote(&fakes.seams(), &host.history(), ask)?;
    timber_core::record_signed(
        &fakes.seams(),
        &host.history(),
        &timber_core::RecordAsk {
            branch: ask.branch.clone(),
            envelope: signed_move(&asked, CHUCK),
            at: ask.at,
        },
    )
}

/// A channel's policy requiring the host's provenance, which its publish
/// signs, promoted by the host, and moved by a person through [`CHUCK`],
/// bound to `promotes_from` where given.
fn by_the_host(promotes_from: Option<&str>) -> Required {
    Required::Channel {
        claims: vec![RequiredClaim {
            kind: ClaimKind::Provenance,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![host_signer()],
            asked_of: AskedOf::Every,
        }],
        promotes_from: promotes_from.map(ChannelName::new),
        promoted_by: vec![host_signer()],
        approvers: Approvers::NoneNamed(vec![chuck()]),
    }
}

/// A channel's policy requiring no claim of its own, the host its one
/// promoter, bound to `promotes_from` where given.
fn moved_by_the_host(promotes_from: Option<&str>) -> Required {
    Required::Channel {
        claims: vec![],
        promotes_from: promotes_from.map(ChannelName::new),
        promoted_by: vec![host_signer()],
        approvers: Approvers::NoneNamed(vec![host_signer()]),
    }
}

fn second() -> ChannelId {
    ChannelId::new(None, ChannelName::new("second"))
}

/// The host signing from now as main's CI job does, in a run on `main`,
/// so a move it makes for the policy counts and the provenance it signs
/// is a build record of the revision it is at.
fn in_mains_job(host: &Host) {
    host.fakes
        .signer
        .in_run(&SignerId::new("host"), Some(&Branch::new("main")));
}

/// The host signing from now in no run, as a person's key does.
fn in_no_job(host: &Host) {
    host.fakes.signer.in_no_run(&SignerId::new("host"));
}

/// The host's head published as 0.1.0 in main's CI job, its artifact
/// carrying the host's provenance made in a run on `main`; `stable`
/// promoted to it by the host in no run, a person's move it may sign;
/// each of `declared`
/// declared on `stable`, `srv` with the fake target, converging at
/// [`CONVERGED`]; and `second`, which comes after `after`, bound to
/// `stable`. The host signs in no run after. The index and the fake
/// target.
fn applicable(host: &mut Host, declared: &[&str], after: &[&str]) -> (Digest, FakeTarget) {
    in_mains_job(host);
    let (code, published) = host.run(&["publish", "HEAD", "--json"]);
    assert_eq!(code, 0, "{published}");
    let published: Value = serde_json::from_str(&published).unwrap();
    let index = Digest::parse(
        published["value"]["components"][0]["value"]["index"]
            .as_str()
            .expect("the index"),
    )
    .unwrap();
    host.fakes
        .policy
        .require(Audience::Channel(stable()), by_the_host(None));
    in_no_job(host);
    let promoted = chuck_moves(
        host,
        &host.fakes,
        &PromoteAsk {
            branch: Branch::new("main"),
            component: None,
            channel: ChannelName::new("stable"),
            to: To::Version(Version::new("0.1.0")),
            from: None,
            at: 1_793_000_000,
        },
    );
    assert!(promoted.is_ok(), "{promoted:?}");
    for name in declared {
        host.fakes.policy.declares_at(
            &host.head,
            DeclaredInstallation {
                name: InstallationName::new(*name),
                channel: stable(),
                waits: false,
                approvers: vec![],
                target: Some(TargetTable {
                    profile: TargetProfile::new("fake"),
                    settings: serde_json::json!({}),
                    definition: None,
                }),
                applied_by: None,
                setup: vec![],
                address: None,
                agents: AgentRules::default(),
            },
        );
    }
    let (component, channel) = (stable().component_name(), stable().name);
    let names: Vec<InstallationName> = declared.iter().map(|n| InstallationName::new(*n)).collect();
    let follows: Vec<_> = names.iter().map(|n| (&component, n, &channel)).collect();
    host.fakes.drive_store.declares(&follows);
    let after: Vec<InstallationName> = after.iter().map(|e| InstallationName::new(*e)).collect();
    host.fakes.policy.after(
        &second(),
        &after,
        &[host_signer()],
        moved_by_the_host(Some("stable")),
    );
    let target = host.fakes.target(&TargetProfile::new("fake"));
    target.at(CONVERGED);
    (index, target)
}

/// How many times the policy was asked for the channels since its
/// `before`th call: once by an apply, to check the head's move against
/// the channel's policy, and never again for a move after its report.
fn channels_asked(host: &Host, before: usize) -> usize {
    host.fakes.policy.calls()[before..]
        .iter()
        .filter(|c| c.op == PolicyOp::Channels)
        .count()
}

/// The promotions `channel`'s chain holds, none where it holds none.
fn promotions(fakes: &Fakes, channel: &ChannelId) -> Vec<timber_core::AskedMove> {
    match timber_core::channel(&fakes.drive_store, channel) {
        Ok(timber_core::Channel::At { chain, .. }) => {
            chain.into_iter().map(|(_, made)| made).collect()
        }
        Ok(timber_core::Channel::Empty { .. }) | Err(_) => vec![],
    }
}

#[test]
fn srv_applied_moves_no_channel_after_it_and_names_no_move() {
    let mut host = Host::new();
    applicable(&mut host, &["srv"], &["srv"]);
    let before = host.fakes.policy.calls().len();
    let (code, printed) = run_over(&host, host.binding(), &["apply", "srv", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(printed["value"]["report"]["answer"], "ok", "{printed}");
    assert!(printed["value"].get("after").is_none(), "{printed}");
    assert!(
        promotions(&host.fakes, &second()).is_empty(),
        "second moved"
    );
    assert_eq!(
        channels_asked(&host, before),
        1,
        "the channels were asked beyond the head's check, for a move"
    );
    let (code, printed) = host.run(&["apply", "srv"]);
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed.lines().all(|l| !l.starts_with("  after")),
        "{printed}"
    );
}

// Requirement: Apply's exit is the worst of its parts

#[test]
fn a_report_the_target_answers_unread_moves_no_channel_and_exits_as_unreadable() {
    let mut host = Host::new();
    let (_, target) = applicable(&mut host, &["srv"], &["srv"]);
    target.holds_no_marker();
    let before = host.fakes.policy.calls().len();
    let (code, printed) = run_over(&host, host.binding(), &["apply", "srv", "--json"]);
    assert_eq!(code, 3, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(printed["answer"], "ok", "{printed}");
    assert_eq!(
        printed["value"]["report"]["error"]["kind"], "unreadable",
        "{printed}"
    );
    assert!(printed["value"].get("after").is_none(), "{printed}");
    assert!(
        promotions(&host.fakes, &second()).is_empty(),
        "second moved"
    );
    assert_eq!(
        channels_asked(&host, before),
        1,
        "the channels were asked beyond the head's check, for a move"
    );
}

// Requirement: Follow takes a version, or none for the reports

/// `timber follow --help` says what it moves with no version: each channel
/// an `after` makes on its installations' reports, and each auto channel
/// bound to another on its requirements, which waits on them.
#[test]
fn follows_help_says_it_moves_on_the_reports_and_on_the_requirements() {
    let help = match Cli::try_parse_from(["timber", "follow", "--help"]) {
        Err(e) if e.kind() == clap::error::ErrorKind::DisplayHelp => e.to_string(),
        other => panic!("follow --help answered {other:?}"),
    };
    let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
    for words in [
        "each channel an `after` makes follows what its installations last reported",
        "each auto channel bound to another moves to the newest version its bound channel held whose requirements hold, or waits on them",
    ] {
        assert!(help.contains(words), "follow's help does not say {words:?}: {help}");
    }
}

/// `channel` follows each publish, requiring nothing of its own, promoted
/// by `promoters`.
fn following(host: &Host, channel: &str, promoters: Vec<NamedSigner>) {
    let id = ChannelId::new(None, ChannelName::new(channel));
    host.fakes.policy.require(
        Audience::Channel(id.clone()),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            approvers: Approvers::NoneNamed(promoters.clone()),
            promoted_by: promoters,
        },
    );
    host.fakes.policy.auto(&id, false);
}

/// The host's head published as 0.1.0; its index.
fn published_head(host: &Host) -> Digest {
    let (code, published) = host.run(&["publish", "HEAD", "--json"]);
    assert_eq!(code, 0, "{published}");
    let published: Value = serde_json::from_str(&published).unwrap();
    Digest::parse(
        published["value"]["components"][0]["value"]["index"]
            .as_str()
            .expect("the index"),
    )
    .unwrap()
}

// Requirement: A move is judged by the newest landing that is known

/// Another clone's merge makes `beta` manual, which this checkout's `main` does
/// not hold: the move on a publish and the move on the reports read it there,
/// with the remote's answer and, as of when, without it.
#[test]
fn follow_behind_another_clones_merge_reads_the_policy_there() {
    let host = Host::new();
    following(&host, "beta", vec![host_signer()]);
    in_mains_job(&host);
    published_head(&host);
    let newest = grown(&host);
    host.fakes.landing.land(&Branch::new("main"), &newest);
    host.falls_behind();
    let (code, printed) = host.run(&["follow", "0.1.0", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(printed["value"]["policy_at"], newest.as_str(), "{printed}");
    assert_eq!(printed.get("warnings"), None, "{printed}");

    host.fakes.landing.unreachable(UNREACHABLE);
    let lines = as_last_read(&newest);
    for args in [&["follow", "0.1.0"][..], &["follow"]] {
        let (code, printed) = host.run(args);
        assert_eq!(code, 0, "{args:?}: {printed}");
        for line in &lines {
            let line = format!("warning: {line}\n");
            assert_eq!(printed.matches(&line).count(), 1, "{args:?}: {printed}");
        }
        let (code, printed) = host.run(&[args, &["--json"]].concat());
        assert_eq!(code, 0, "{args:?}: {printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(printed["warnings"], json!(lines), "{args:?}: {printed}");
    }
}

/// The remote's default branch is `develop`, and the team publishes `main`: the
/// publish is refused with nothing made, and names the channel that nothing moves
/// and which branch decides, as text and as JSON.
#[test]
fn a_publish_of_a_branch_that_is_neither_the_default_one_nor_a_bolt_is_refused() {
    let host = Host::new();
    following(&host, "beta", vec![host_signer()]);
    in_mains_job(&host);
    let develop = Branch::new("develop");
    host.fakes.landing.land(&develop, &host.head);
    host.fakes.landing.defaults_to(&develop);
    let builds = host.fakes.build.calls().len();
    let held = host.fakes.store.contents();
    for args in [&["publish"][..], &["publish", "HEAD"]] {
        let (code, printed) = host.run(args);
        assert_eq!(code, 1, "{printed}");
        let neither = "Timber makes versions of develop and of bolts. main is neither.";
        assert!(printed.contains(neither), "{printed}");
    }
    assert_eq!(host.fakes.build.calls().len(), builds);
    assert_eq!(host.fakes.store.contents(), held);
    let (code, printed) = host.run(&["publish", "HEAD"]);
    assert_eq!(code, 1, "{printed}");
    let advice = "develop is the remote's default branch, so its policy decides. To release \
                  from main, make main the remote's default branch.";
    let mut warnings = printed.lines().filter(|l| l.starts_with("warning: "));
    let warning = warnings.next().expect(&printed);
    assert!(warning.contains("beta"), "{printed}");
    assert!(warning.ends_with(advice), "{printed}");
    assert_eq!(warnings.next(), None, "{printed}");

    let (code, printed) = host.run(&["publish", "HEAD", "--json"]);
    assert_eq!(code, 1, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let words = warning.strip_prefix("warning: ").unwrap();
    assert_eq!(printed["warnings"], json!([words]), "{printed}");
}

/// After a pull with the remote away, git's copy alone holds the head: status
/// says when that commit merged, and never that it was fetched then.
#[test]
fn status_after_a_pull_with_the_remote_away_says_when_the_head_merged() {
    let host = Host::new();
    declared(&host.fakes, "beta");
    let landing = &host.fakes.landing;
    timber_seams::Landing::newest(landing).unwrap();
    let pulled = host.commit_all("chore: a landing that was pulled");
    let main = Branch::new("main");
    landing.land(&main, &pulled);
    landing.read_by_git(&main, &pulled, timber_fakes::NOW - 60);
    landing.unreachable(UNREACHABLE);

    let at = crate::render::utc(timber_fakes::NOW - 60);
    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let line = format!("  landing: merged {at}\n{UNREACHABLE}");
    assert!(printed.contains(&line), "{printed}");
    assert!(!printed.contains("last fetched"), "{printed}");
    let (code, printed) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let read = json!({ "merged": { "merged_at": at, "said": UNREACHABLE } });
    assert_eq!(printed["value"]["channels"]["value"]["landing"], read);
}

/// With the remote away, the policy of a move and of an ask is the one that git
/// pulled, and never the one of a commit that this checkout's `main` alone holds.
#[test]
fn follow_and_promote_with_the_remote_away_read_the_pulled_policy_and_no_unlanded_one() {
    let host = Host::new();
    let second = grown(&host);
    promotable(&host, &host.fakes, &second);
    let main = Branch::new("main");
    let pulled = host.commit_all("chore: a policy that landed");
    let own = host.commit_all("chore: a policy that never landed");
    assert_eq!(host.history().head(&main), Ok(own));
    let landing = &host.fakes.landing;
    timber_seams::Landing::newest(landing).unwrap();
    landing.land(&main, &pulled);
    landing.read_by_git(&main, &pulled, timber_fakes::NOW - 60);
    landing.unreachable(UNREACHABLE);

    let at = crate::render::utc(timber_fakes::NOW - 60);
    let line = format!(
        "The policy and its roots are from {pulled}, merged {at}. A newer one may have merged."
    );
    for args in [
        &["follow", "0.2.0", "--json"][..],
        &["promote", "0.2.0", "--to", "stable", "--json"],
    ] {
        let (code, printed) = host.run(args);
        assert_eq!(code, 0, "{args:?}: {printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(printed["warnings"][1], line.as_str(), "{printed}");
    }
}

/// The two lines of an act that goes on by the policy at `revision` while the
/// remote answers [`UNREACHABLE`].
pub(super) fn as_last_read(revision: &Revision) -> [String; 2] {
    let at = crate::render::utc(timber_fakes::NOW);
    [
        UNREACHABLE.trim_end().replace('\n', " "),
        format!(
            "The policy and its roots are from {revision}, read {at}. A newer one may have merged."
        ),
    ]
}

#[test]
fn follow_of_a_publish_moves_beta_naming_its_index_and_claim_in_json_and_exits_0() {
    let host = Host::new();
    following(&host, "beta", vec![host_signer()]);
    in_mains_job(&host);
    let index = published_head(&host);
    let (code, printed) = host.run(&["follow", "0.1.0", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let mut printed: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(kept_in(&mut printed), [Some(json!("local")), None]);
    assert_eq!(printed["answer"], "ok", "{printed}");
    let value = &printed["value"];
    assert_eq!(value["index"], index.as_str(), "{printed}");
    let channels = value["channels"].as_array().expect("the channels");
    assert_eq!(channels.len(), 1, "{printed}");
    assert_eq!(
        channels[0]["channel"],
        json!(ChannelId::new(None, ChannelName::new("beta")))
    );
    assert_eq!(channels[0]["value"]["after"], "promoted", "{printed}");
    assert_eq!(channels[0]["value"]["promoted"], "moved", "{printed}");
    assert_eq!(channels[0]["value"]["to"]["index"], index.as_str());
    let chain = promotions(&host.fakes, &ChannelId::new(None, ChannelName::new("beta")));
    assert_eq!(chain.len(), 1);
    assert_eq!(chain[0].asker, timber_seams::Asker::Ci);
    assert_eq!(chain[0].asked_by, Some(SignerId::new("host")));

    // Again: beta is there, nothing is appended, and the exit is 0.
    let (code, printed) = host.run(&["follow", "0.1.0"]);
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("beta is at 0.1.0"), "{printed}");
    assert_eq!(
        promotions(&host.fakes, &ChannelId::new(None, ChannelName::new("beta"))).len(),
        1
    );
    assert!(printed.ends_with("drive local\n"), "{printed}");
}

#[test]
fn follow_prints_a_line_for_each_channel_and_exits_1_where_one_is_refused() {
    let host = Host::new();
    following(&host, "beta", vec![host_signer()]);
    let release = NamedSigner {
        id: SignerId::new("release"),
        ..host_signer()
    };
    following(&host, "edge", vec![release]);
    in_mains_job(&host);
    published_head(&host);
    let (code, printed) = host.run(&["follow", "0.1.0"]);
    assert_eq!(code, 1, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert!(
        lines.iter().any(|l| l.starts_with("  beta moved to 0.1.0")),
        "{printed}"
    );
    let edge = lines.iter().position(|l| *l == "  edge:").expect(&printed);
    assert!(
        lines[edge + 1].contains("host may not promote edge; its promoters are release"),
        "{printed}"
    );
}

#[test]
fn follow_on_the_reports_moves_second_after_srvs_report_naming_it() {
    let mut host = Host::new();
    let (index, _target) = applicable(&mut host, &["srv"], &["srv"]);
    let (code, printed) = host.run(&["apply", "srv", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let applied: Value = serde_json::from_str(&printed).unwrap();
    let report = Digest::parse(applied["value"]["report"]["value"].as_str().unwrap()).unwrap();
    assert!(
        promotions(&host.fakes, &second()).is_empty(),
        "the apply moved second"
    );

    in_mains_job(&host);
    let (code, printed) = host.run(&["follow", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let channels = printed["value"]["channels"].as_array().expect("channels");
    assert_eq!(channels.len(), 1, "{printed}");
    assert_eq!(channels[0]["channel"], json!(second()));
    assert_eq!(channels[0]["value"]["promoted"], "moved", "{printed}");
    assert_eq!(channels[0]["value"]["to"]["index"], index.as_str());
    let chain = promotions(&host.fakes, &second());
    assert_eq!(chain.len(), 1);
    assert_eq!(
        chain[0].cause,
        Some(timber_seams::Cause::Reports(vec![report.clone()]))
    );
    assert!(chain[0].policy.claims.contains(&report), "{chain:?}");
}

/// A soak of `staging` for `soak_time` by the host, which may claim a
/// report.
fn soak_of_staging(soak_time: &str) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Report,
        check: None,
        installation: Some(InstallationName::new("staging")),
        suite: None,
        soak_time: Some(timber_seams::SoakTime::parse(soak_time).unwrap()),
        signers: vec![host_signer()],
        asked_of: AskedOf::Every,
    }
}

/// The host's head published as 0.1.0 in main's CI job and `beta`, which
/// follows each publish, moved to it; then `stable`, auto, bound to `beta`
/// and requiring a soak of `staging` for `soak_time`, promoted by the host;
/// `staging` declared following `beta`, its one report of 0.1.0 converged
/// `ran` seconds before [`MOMENT`]. The index, and `beta`'s promotion and
/// the report by their digests.
fn stable_soaking_on_beta(host: &Host, soak_time: &str, ran: u64) -> (Digest, Digest, Digest) {
    let beta = ChannelId::new(None, ChannelName::new("beta"));
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    following(host, "beta", vec![host_signer()]);
    in_mains_job(host);
    let index = published_head(host);
    let (code, printed) = host.run(&["follow", "0.1.0"]);
    assert_eq!(code, 0, "{printed}");
    let betas = host.fakes.drive_store.chain(&beta).unwrap().claims;
    host.fakes.policy.require(
        Audience::Channel(stable.clone()),
        Required::Channel {
            claims: vec![soak_of_staging(soak_time)],
            promotes_from: Some(ChannelName::new("beta")),
            approvers: Approvers::NoneNamed(vec![host_signer()]),
            promoted_by: vec![host_signer()],
        },
    );
    host.fakes.policy.auto(&stable, false);
    host.fakes.policy.declares_at(
        &host.head,
        DeclaredInstallation {
            name: InstallationName::new("staging"),
            channel: beta,
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: None,
            setup: vec![],
            address: None,
            agents: AgentRules::default(),
        },
    );
    reported_on(
        host,
        "staging",
        ("0.1.0", index.clone()),
        &crate::render::utc(MOMENT - ran),
        MOMENT - ran - 300,
    );
    let report = host
        .fakes
        .drive_store
        .reports_recorded()
        .last()
        .expect("staging's report")
        .envelope
        .digest();
    (index, betas[0].digest(), report)
}

/// `timber follow --json` with no version moves `stable` on its
/// requirements, `staging`'s soak holding, and prints the core's answer
/// value for value, naming `stable` moved to 0.1.0's index; its promotion
/// names `ci` and as its cause `beta`'s promotion and the report; and the
/// exit is 0 (stable-moves-once-every-requirement-of-its-policy-holds).
#[test]
fn follow_moves_stable_on_its_requirements_in_json_and_exits_0() {
    let host = Host::new();
    let (index, promotion, report) = stable_soaking_on_beta(&host, "1h", 2 * 3_600);
    let (code, printed) = host.run(&["follow", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(printed["answer"], "ok", "{printed}");
    let channels = printed["value"]["channels"].as_array().expect("channels");
    assert_eq!(channels.len(), 1, "{printed}");
    assert_eq!(
        channels[0]["channel"],
        json!(ChannelId::new(None, ChannelName::new("stable")))
    );
    assert_eq!(channels[0]["value"]["after"], "promoted", "{printed}");
    assert_eq!(channels[0]["value"]["promoted"], "moved", "{printed}");
    assert_eq!(channels[0]["value"]["to"]["index"], index.as_str());
    let chain = promotions(
        &host.fakes,
        &ChannelId::new(None, ChannelName::new("stable")),
    );
    assert_eq!(chain.len(), 1);
    assert_eq!(chain[0].asker, timber_seams::Asker::Ci);
    assert_eq!(
        chain[0].cause,
        Some(timber_seams::Cause::Requirements(vec![promotion, report]))
    );
    assert_eq!(
        channels[0]["value"]["policy"],
        serde_json::to_value(&chain[0].policy).unwrap(),
        "{printed}"
    );
}

/// The computer whose key the policy lists for a promotion.
const STUDIO: &str = "studio";

/// `studio` as the policy lists it, by a key.
fn studio() -> NamedSigner {
    NamedSigner {
        id: SignerId::new(STUDIO),
        verified_by: "studio's key".into(),
        kinds: vec![ClaimKind::Promotion],
        ..host_signer()
    }
}

/// `args` asked over the host's fakes by `studio`, which signs by its key,
/// the policy pinning `domain`.
fn run_as_studio(host: &Host, domain: &Digest, args: &[&str]) -> (i32, String) {
    let studio = studio().id;
    host.fakes.signer.by_key(&studio);
    host.fakes.signer.hold(&studio);
    host.fakes.policy.pins("acme", domain.clone());
    let binding = Binding {
        state: None,
        signer: Some(studio),
        ..host.binding()
    };
    run_over(host, binding, args)
}

/// `stable` as [`stable_soaking_on_beta`] leaves it, its soak met, promoted
/// by the host and by `studio`; the channel.
fn stable_of_two_promoters(host: &Host) -> ChannelId {
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    stable_soaking_on_beta(host, "1h", 2 * 3_600);
    host.fakes.policy.require(
        Audience::Channel(stable.clone()),
        Required::Channel {
            claims: vec![soak_of_staging("1h")],
            promotes_from: Some(ChannelName::new("beta")),
            approvers: Approvers::NoneNamed(vec![chuck()]),
            promoted_by: vec![host_signer(), studio()],
        },
    );
    stable
}

/// `timber follow` with no version, over a head of `stable` that `studio`'s
/// key signed: once the ledger holds the key as revoked with no head before,
/// `studio` moves the channel no more, and the host moves it anew to the
/// version that it is at, once.
#[test]
fn follow_on_requirements_moves_a_channel_anew_from_a_head_that_does_not_count() {
    let host = Host::new();
    let stable = stable_of_two_promoters(&host);
    let domain = Digest::of(b"the first entry of a ledger here");
    let held = timber_seams::Member {
        key: timber_seams::domain::KeyLine::new(format!("the key of {STUDIO}")),
        ..timber_fakes::person(Digest::of(b"the machine studio").as_str())
    };
    let machine = timber_seams::keys::PrincipalKind::Machine;
    host.fakes.keys.holds_as(&domain, &held, machine, 12);
    let (code, printed) = run_as_studio(&host, &domain, &["follow"]);
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("  stable moved to 0.1.0"), "{printed}");
    let (code, printed) = run_as_studio(&host, &domain, &["follow"]);
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("stable is at 0.1.0"), "{printed}");
    assert!(!printed.contains("warning: "), "{printed}");

    host.fakes.keys.revokes(&domain, &held.key, 28);
    let (code, printed) = run_as_studio(&host, &domain, &["follow"]);
    assert_eq!(code, 1, "{printed}");
    for named in [STUDIO, "28"] {
        assert!(printed.contains(named), "{named} is not in {printed}");
    }
    assert_eq!(promotions(&host.fakes, &stable).len(), 1);

    host.fakes.signer.hold(&SignerId::new("host"));
    let (code, printed) = host.run(&["follow", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let answer = &printed["value"]["channels"][0]["value"];
    assert_eq!(answer["promoted"], "moved", "{printed}");
    assert_eq!(answer["to"]["version"], "0.1.0", "{printed}");
    let chain = promotions(&host.fakes, &stable);
    assert_eq!(chain.len(), 2);
    assert_eq!(chain[1].asked_by, Some(SignerId::new("host")));

    let (code, printed) = host.run(&["follow"]);
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("stable is at 0.1.0"), "{printed}");
    assert_eq!(promotions(&host.fakes, &stable).len(), 2);
}

/// The first entry of a domain's ledger that no test host holds.
fn held_elsewhere() -> Digest {
    Digest::of(b"the first entry of a ledger held elsewhere")
}

/// `args` prints, by `studio`, the one warning that a revocation of `named`'s
/// key can't be seen on this host, naming the domain, as text and in the
/// member `warnings` of its JSON, and exits `code` each time.
fn warns_of_a_revocation(host: &Host, named: &str, args: &[&str], code: i32) {
    let domain = held_elsewhere();
    let told = |warning: &str| {
        let key = format!("a revocation of the key that [signers.{named}] lists can't be seen");
        warning.contains(&key) && warning.contains(domain.as_str())
    };
    let (exit, printed) = run_as_studio(host, &domain, args);
    assert_eq!(exit, code, "{args:?}: {printed}");
    let lines: Vec<&str> = printed
        .lines()
        .filter_map(|line| line.strip_prefix("warning: "))
        .collect();
    assert!(lines.len() == 1 && told(lines[0]), "{args:?}: {printed}");

    let (exit, printed) = run_as_studio(host, &domain, &[args, &["--json"]].concat());
    assert_eq!(exit, code, "{args:?}: {printed}");
    let json: Value = serde_json::from_str(&printed).expect("one JSON document");
    assert_eq!(json["warnings"], json!(lines), "{args:?}: {printed}");
}

/// `timber follow` with no version, on a host with no ledger of the pinned
/// domain: the policy alone counts the key, and each answer warns.
#[test]
fn follow_on_requirements_warns_that_a_revocation_cannot_be_seen() {
    let host = Host::new();
    let stable = stable_of_two_promoters(&host);
    warns_of_a_revocation(&host, STUDIO, &["follow"], 0);
    assert_eq!(promotions(&host.fakes, &stable).len(), 1);
}

/// `live`, which requires a check, moved to 0.1.0 by `studio`'s key: `verify`
/// and `status` tell the move that counted the check as an apply does, and
/// each warns on a host with no ledger of the pinned domain; with no domain
/// pinned neither says a word of it.
#[test]
fn verify_and_status_warn_that_a_revocation_cannot_be_seen() {
    for pinned in [true, false] {
        let host = Host::new();
        let live = ChannelId::new(None, ChannelName::new("live"));
        in_mains_job(&host);
        published_head(&host);
        host.fakes.policy.require(
            Audience::Channel(live.clone()),
            Required::Channel {
                claims: vec![check_required(LOAD)],
                promotes_from: None,
                approvers: Approvers::NoneNamed(vec![chuck()]),
                promoted_by: vec![host_signer(), studio()],
            },
        );
        host.fakes.policy.auto(&live, false);
        check_recorded(&host, LOAD, Outcome::Pass);
        if !pinned {
            let (code, printed) = host.run(&["follow", "0.1.0"]);
            assert_eq!(code, 0, "{printed}");
            for args in [vec!["verify", "0.1.0"], vec!["status"]] {
                let (code, printed) = host.run(&args);
                assert_eq!(code, 0, "{args:?}: {printed}");
                assert!(!printed.contains("warning: "), "{args:?}: {printed}");
                let (_, printed) = host.run(&[args, vec!["--json"]].concat());
                let json: Value = serde_json::from_str(&printed).unwrap();
                assert_eq!(json.get("warnings"), None, "{printed}");
            }
            continue;
        }
        warns_of_a_revocation(&host, STUDIO, &["follow", "0.1.0"], 0);
        let moved = promotions(&host.fakes, &live);
        assert_eq!(moved.len(), 1);
        assert_eq!(moved[0].asked_by, Some(studio().id));
        warns_of_a_revocation(&host, STUDIO, &["verify", "0.1.0"], 0);
        warns_of_a_revocation(&host, STUDIO, &["status"], 0);
    }
}

/// A layout whose pin a listed key's promotion admits: `sync` warns beside
/// its answer, whatever that is.
#[test]
fn sync_warns_that_a_revocation_cannot_be_seen() {
    let host = Host::new();
    pinning_one_of_each(&host);
    host.fakes.signer.by_key(&SignerId::new("ci"));
    warns_of_a_revocation(&host, "ci", &["sync"], 1);
}

/// `stable`, alone answered and waiting on `staging`'s soak, prints its
/// line naming the version, the soak of `staging`, 48h and the 20h it
/// ran, its JSON waiting, and the exit is 0.
#[test]
fn follow_exits_0_where_a_channel_waits_alone() {
    let host = Host::new();
    let (index, _, _) = stable_soaking_on_beta(&host, "48h", 20 * 3_600);
    let (code, printed) = host.run(&["follow"]);
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed.lines().any(|l| l
            == format!(
                "  stable waits for 0.1.0 ({index}): soak of staging for 48h, which ran 20h"
            )),
        "{printed}"
    );
    let (code, printed) = host.run(&["follow", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let waits = &printed["value"]["channels"][0]["value"];
    assert_eq!(waits["after"], "waits", "{printed}");
    assert_eq!(waits["version"], "0.1.0", "{printed}");
    assert_eq!(waits["wanting"]["soak_time"], "48h", "{printed}");
    assert_eq!(waits["ran"], 72_000, "{printed}");
    assert!(promotions(
        &host.fakes,
        &ChannelId::new(None, ChannelName::new("stable"))
    )
    .is_empty());
}

/// `stable`'s line, waiting for 1.4.3 on a soak of `staging` for 48h that
/// ran 20h, names each; one no report started says so.
#[test]
fn follow_prints_stables_wait_naming_its_version_the_soak_and_the_time_it_ran() {
    let index = Digest::of(b"1.4.3's index");
    let waits = |ran| {
        Ok(timber_core::release::Followed::Reports(
            timber_core::Follows {
                channels: vec![(
                    ChannelId::new(None, ChannelName::new("stable")),
                    Ok(timber_core::After::Waits {
                        waits: timber_seams::Waits {
                            version: Version::new("1.4.3"),
                            index: index.clone(),
                            wanting: soak_of_staging("48h"),
                            ran,
                            checks: vec![],
                        },
                        unknown_keys: vec![],
                    }),
                )],
            },
        ))
    };
    let printed = |ran| {
        let mut out = Vec::new();
        crate::commands::follow::text(&mut out, &waits(ran)).unwrap();
        String::from_utf8(out).unwrap()
    };
    assert_eq!(
        printed(Some(72_000)),
        format!("the reports:\n  stable waits for 1.4.3 ({index}): soak of staging for 48h, which ran 20h\n")
    );
    assert!(
        printed(None).contains("soak of staging for 48h, which no report started"),
        "{}",
        printed(None)
    );
}

/// An auto `stable` bound to `beta` and requiring two checks, one with no
/// result and one failed at the version's revision, waits as `beta` moves:
/// its line names the version and each check's standing, its JSON the
/// same, and the exit is 0, on the publish and on the requirements alike
/// (stable-moves-once-every-requirement-of-its-policy-holds).
#[test]
fn follow_prints_each_check_a_channel_waits_for() {
    let host = Host::new();
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    following(&host, "beta", vec![host_signer()]);
    in_mains_job(&host);
    let index = published_head(&host);
    host.fakes.policy.require(
        Audience::Channel(stable.clone()),
        Required::Channel {
            claims: ["cli:test-tools", "cli:test-e2e"]
                .map(check_required)
                .to_vec(),
            promotes_from: Some(ChannelName::new("beta")),
            approvers: Approvers::NoneNamed(vec![host_signer()]),
            promoted_by: vec![host_signer()],
        },
    );
    host.fakes.policy.auto(&stable, false);
    check_recorded(&host, "cli:test-e2e", Outcome::Fail);
    let line = format!(
        "  stable waits for 0.1.0 ({index}): check cli:test-tools missing (counted from forge), check cli:test-e2e failed by forge"
    );
    for args in [vec!["follow", "0.1.0"], vec!["follow"]] {
        let (code, printed) = host.run(&args);
        assert_eq!(code, 0, "{args:?}: {printed}");
        assert!(printed.lines().any(|l| l == line), "{args:?}: {printed}");

        let (code, printed) = host.run(&[args, vec!["--json"]].concat());
        assert_eq!(code, 0, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        let answered = printed["value"]["channels"].as_array().expect("channels");
        let waits = &answered.last().expect("stable's answer")["value"];
        assert_eq!(waits["after"], "waits", "{printed}");
        assert_eq!(waits["version"], "0.1.0", "{printed}");
        assert_eq!(
            waits["checks"],
            json!([
                { "check": "cli:test-tools", "signers": ["forge"], "standing": "missing" },
                { "check": "cli:test-e2e", "signers": ["forge"], "standing": "failed", "by": "forge" },
            ]),
            "{printed}"
        );
    }
    assert!(promotions(&host.fakes, &stable).is_empty(), "stable moved");
}

#[test]
fn follow_holds_a_channel_whose_installations_disagree_naming_each_and_exits_0() {
    let mut host = Host::new();
    let (index, _target) = applicable(&mut host, &["srv", "eu"], &["srv", "eu"]);
    let (code, printed) = host.run(&["apply", "srv"]);
    assert_eq!(code, 0, "{printed}");
    let (code, printed) = host.run(&["follow"]);
    assert_eq!(code, 0, "{printed}");
    let line = printed
        .lines()
        .find(|l| l.starts_with("  second held"))
        .unwrap_or_else(|| panic!("no held line: {printed}"));
    assert!(
        line.contains(&format!("srv last reported 0.1.0 ({index})")),
        "{line}"
    );
    assert!(line.contains("eu: "), "{line}");
    assert!(
        promotions(&host.fakes, &second()).is_empty(),
        "second moved"
    );
}

#[test]
fn promote_of_a_channel_an_after_makes_exits_1_naming_it_and_its_installations() {
    let mut host = Host::new();
    applicable(&mut host, &["srv"], &["srv"]);
    let (code, printed) = host.run(&["promote", "0.1.0", "--to", "second"]);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.contains(
            "second comes after srv, and the policy's move moves it on their reports; no person's move may move it"
        ),
        "{printed}"
    );
    let (code, printed) = host.run(&["promote", "0.1.0", "--to", "second", "--json"]);
    assert_eq!(code, 1, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(printed["error"]["kind"], "refused", "{printed}");
    assert_eq!(
        printed["error"]["why"]["moves_on_reports"]["after"],
        serde_json::json!(["srv"]),
        "{printed}"
    );
    assert!(
        promotions(&host.fakes, &second()).is_empty(),
        "second moved"
    );
}

// Requirement: Status shows each version's notes from git

#[test]
fn status_prints_the_notes_beneath_the_versions_line_and_carries_them_in_its_json() {
    let host = Host::new();
    let (code, published) = host.run(&["publish", "HEAD", "--json"]);
    assert_eq!(code, 0, "{published}");
    let published: Value = serde_json::from_str(&published).unwrap();
    let carried = published["value"]["components"][0]["value"]["notes"]["text"]
        .as_str()
        .expect("the notes' text")
        .to_string();

    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("  repository 0.1.0 (v0.1.0) from "))
        .expect(&printed);
    let shown: Vec<String> = carried
        .lines()
        .map(|l| format!("    {l}").trim_end().to_string())
        .collect();
    // The notes run to the drive's line, which ends the text after a
    // blank line.
    assert_eq!(lines[lines.len() - 2..], ["", "drive local"], "{printed}");
    assert_eq!(lines[at + 1..lines.len() - 2], shown, "{printed}");

    let (code, json) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let version = &json["value"]["published"]["value"]["components"][0]["versions"][0];
    assert_eq!(version["version"], "0.1.0");
    assert_eq!(version["notes"]["answer"], "ok");
    assert_eq!(version["notes"]["value"], carried.as_str());
}

// Requirement: An unbound host answers absent

/// `channel` declared over `fakes`' policy in the one component, bound
/// to nothing.
fn declared(fakes: &Fakes, channel: &str) {
    fakes.policy.require(
        Audience::Channel(ChannelId::new(None, ChannelName::new(channel))),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
}

/// `channel` promoted over `fakes`' drive store to each version in turn, each
/// from the one before, signed by the host as the fake signer signs,
/// each satisfied by its version's acceptance; every claim's digest.
fn chained(host: &Host, channel: &str, versions: &[&str]) -> Vec<Digest> {
    let channel = ChannelId::new(None, ChannelName::new(channel));
    let moved = |v: &str| timber_seams::Moved {
        version: Version::new(v),
        index: Digest::of(format!("{v}'s index").as_bytes()),
    };
    let mut predecessor: Option<Digest> = None;
    let mut claims = Vec::new();
    for (i, version) in versions.iter().enumerate() {
        let promotion = Promotion {
            channel: channel.name.clone(),
            component: ComponentName::new("repository"),
            to: moved(version),
            from: i.checked_sub(1).map(|j| moved(versions[j])),
            predecessor: predecessor.clone(),
            asker: timber_seams::Asker::Ci,
            cause: None,
            executor: None,
            policy: timber_seams::Satisfied {
                revision: host.head.clone(),
                claims: vec![acceptance(version)],
            },
            at: 1_793_000_000 + i as u64,
        };
        let envelope = host
            .fakes
            .signer
            .sign(&promotion.claim(host.head.clone()), &SignerId::new("host"))
            .unwrap();
        let digest = timber_seams::DriveStore::append(
            &host.fakes.drive_store,
            &channel,
            &envelope,
            predecessor.as_ref(),
        )
        .unwrap();
        claims.push(digest.clone());
        predecessor = Some(digest);
    }
    claims
}

/// The digest `chained` names as the claim that satisfied the policy for
/// `version`'s promotion.
fn acceptance(version: &str) -> Digest {
    Digest::of(format!("{version}'s acceptance").as_bytes())
}

#[test]
fn status_through_the_command_line_prints_the_cores_overview_value_for_value() {
    let host = Host::new();
    assert_eq!(host.run(&["publish", "HEAD"]).0, 0);
    declared(&host.fakes, "beta");
    declared(&host.fakes, "stable");
    chained(&host, "stable", &["0.1.0", "0.2.0"]);
    let (code, printed) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let mut printed: Value = serde_json::from_str(&printed).unwrap();
    // Beside the core's answer: the drive status read, and its store.
    assert_eq!(
        kept_in(&mut printed),
        [Some(json!("local")), Some(json!("timber_local"))]
    );
    let asked_at = moment(&printed["value"]["asked_at"]);
    assert_eq!(asked_at, MOMENT, "{printed}");

    let history = host.history();
    let core = timber_core::overview(
        &host.fakes.seams(),
        &history,
        &timber_core::OverviewAsk {
            branch: Branch::new("main"),
            component: None,
            revision: None,
            at: asked_at,
        },
    );
    assert_eq!(
        printed,
        answer_json(&Ok::<_, timber_seams::SeamError>(core))
    );
    let channels = &printed["value"]["channels"]["value"]["channels"];
    assert_eq!(channels[1]["at"]["value"]["head"]["to"]["version"], "0.2.0");
    assert_eq!(printed["value"]["published"]["answer"], "ok");
}

/// The installations a channel's followers see print on its line after
/// its policy, joined by `and`, and nothing of them on a channel whose
/// followers see none; the JSON carries them as `followers_see` with the
/// channel, and none for a channel that names none
/// (a-follow-carries-where-the-publisher-runs-each-version).
#[test]
fn the_installations_a_channels_followers_see_print_on_its_line_and_in_its_json() {
    let host = Host::new();
    declared(&host.fakes, "beta");
    declared(&host.fakes, "stable");
    host.fakes.policy.followers_see_at(
        &host.head,
        &ChannelId::new(None, ChannelName::new("stable")),
        &[
            timber_seams::InstallationName::new("production"),
            timber_seams::InstallationName::new("staging"),
        ],
    );
    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let line = |starts: &str| {
        printed
            .lines()
            .find(|l| l.starts_with(starts))
            .unwrap_or_else(|| panic!("no line starts {starts:?}: {printed}"))
    };
    assert!(
        line("  stable ").ends_with("empty, manual, followers see production and staging"),
        "{printed}"
    );
    assert!(line("  beta ").ends_with("empty, manual"), "{printed}");

    let (code, json) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let channel = |name: &str| {
        json["value"]["channels"]["value"]["channels"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["channel"]["name"] == name)
            .unwrap_or_else(|| panic!("no {name} in {json}"))
            .clone()
    };
    assert_eq!(
        channel("stable")["followers_see"],
        json!(["production", "staging"]),
        "{json}"
    );
    assert!(channel("beta").get("followers_see").is_none(), "{json}");
}

#[test]
fn status_as_text_names_each_channel_its_chain_newest_first_and_each_answer_apart() {
    let host = Host::new();
    for channel in ["edge", "preview", "stable"] {
        declared(&host.fakes, channel);
    }
    let claims = chained(&host, "stable", &["0.1.0", "0.2.0"]);
    // The first chain asked, edge's, cannot be read.
    host.fakes.drive_store.fault(
        timber_fakes::DriveStoreOp::Chain,
        Fault::Unreadable("fatal: unable to access".into()),
        Times::Once,
    );
    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert!(
        lines[0].starts_with(&format!("main at {}, as of 20", host.head)),
        "{printed}"
    );
    let at = |starts: &str| {
        lines
            .iter()
            .position(|l| l.starts_with(starts))
            .unwrap_or_else(|| panic!("no line starts {starts:?}: {printed}"))
    };
    assert_eq!(lines[at("repository")], "repository");
    let edge = at("  edge ");
    assert!(lines[edge].contains("could not read"), "{printed}");
    assert_eq!(lines[edge + 1], "fatal: unable to access", "{printed}");
    assert!(
        lines[at("  preview ")].ends_with("empty, manual"),
        "{printed}"
    );
    let stable = at("  stable ");
    assert!(
        lines[stable].contains(&format!(
            "0.2.0 ({})",
            Digest::of("0.2.0's index".as_bytes())
        )),
        "{printed}"
    );
    assert_eq!(
        lines[stable + 1].trim_start(),
        format!(
            "0.2.0 from 0.1.0, asked by host, under the policy at {} satisfied by {}, \
             2026-10-26T07:33:21Z, claim {} after {}",
            host.head,
            acceptance("0.2.0"),
            claims[1],
            claims[0]
        ),
        "{printed}"
    );
    // Neither version was ever tagged here: each promotion's notes are
    // unreadable beneath it, two spaces in, naming the tag, with the
    // history's words on a line of their own.
    let indent = lines[stable + 1].len() - lines[stable + 1].trim_start().len();
    let unread = |version: &str| {
        [
            format!(
                "{}the history (git, local) could not read the notes of repository {version}",
                " ".repeat(indent + 2)
            ),
            format!(
                "the history holds no tag v{version} reached from {}",
                host.head
            ),
        ]
    };
    assert_eq!(lines[stable + 2..stable + 4], unread("0.2.0"), "{printed}");
    assert_eq!(
        lines[stable + 4].trim_start(),
        format!(
            "0.1.0, the first, asked by host, under the policy at {} satisfied by {}, \
             2026-10-26T07:33:20Z, claim {}",
            host.head,
            acceptance("0.1.0"),
            claims[0]
        ),
        "{printed}"
    );
    assert_eq!(lines[stable + 5..stable + 7], unread("0.1.0"), "{printed}");
    // The policy declares no installation: four counts of none.
    let installations = at("installations");
    assert_eq!(
        lines[installations + 1],
        "  0 running what they should, 0 behind, 0 waiting, 0 unreadable",
        "{printed}"
    );
    let published = at("published from this host");
    assert!(lines[published + 1].contains("holds no"), "{printed}");
}

// Requirement: The installations on the command line

/// The fake store's index of `version`, which the fake chains move to.
/// The members `drive` and `store` of a command's JSON document, taken
/// out of it, so what remains is the core's answer.
pub(super) fn kept_in(printed: &mut Value) -> [Option<Value>; 2] {
    let document = printed.as_object_mut().expect("a JSON document");
    [document.remove("drive"), document.remove("store")]
}

fn index_of(version: &str) -> Digest {
    Digest::of(format!("{version}'s index").as_bytes())
}

/// The fakes' report of `srv`, which follows `stable`, running `version`,
/// converged at `converged_at`, from an apply at `at`, signed by the host,
/// recorded through the drive store and attached to the version's index, as an
/// apply makes it.
fn reported(host: &Host, version: &str, converged_at: &str, at: u64) {
    reported_on(host, "srv", (version, index_of(version)), converged_at, at);
}

/// The fakes' report of `installation`, which follows `stable`, as
/// [`reported`] makes one, running `version` at `index`.
fn reported_on(
    host: &Host,
    installation: &str,
    (version, index): (&str, Digest),
    converged_at: &str,
    at: u64,
) {
    let report = Reported {
        installation: InstallationName::new(installation),
        component: ComponentName::new("repository"),
        channel: ChannelName::new("stable"),
        version: Version::new(version),
        index: index.clone(),
        runs: index.clone(),
        converged_at: converged_at.into(),
        at,
        credentials: Default::default(),
    };
    let envelope = host
        .fakes
        .signer
        .sign(&report.claim(host.head.clone()), &SignerId::new("host"))
        .unwrap();
    timber_seams::DriveStore::record(
        &host.fakes.drive_store,
        &timber_seams::Record::Report(timber_seams::InstallationReport {
            installation: report.installation.clone(),
            component: report.component.clone(),
            channel: report.channel.clone(),
            index: index.clone(),
            envelope: envelope.clone(),
        }),
    )
    .unwrap();
    host.fakes.store.attach(&index, &envelope).unwrap();
}

/// Over the host's fakes: 0.2.0 tagged at the head, 0.3.0 and 0.4.0 each
/// at a feature of its own landed on `main` in turn; `stable` promoted
/// to each in turn, every index held in the store; `srv` declared at the
/// landed head following `stable`; and the policy letting the host
/// report, whose one report says `srv` runs 0.2.0. The landed head and
/// the revisions of 0.3.0 and 0.4.0.
fn srv_behind(host: &Host) -> (Revision, [Revision; 2]) {
    host.tag("v0.2.0", &host.head);
    let mut revisions = Vec::new();
    for version in ["0.3.0", "0.4.0"] {
        fs::write(
            host.repo.join("site/index.html"),
            format!("<p>hello, {version}</p>"),
        )
        .unwrap();
        let revision = host.commit_all(&format!("feat: the site at {version}"));
        host.tag(&format!("v{version}"), &revision);
        host.fakes.landing.land(&Branch::new("main"), &revision);
        revisions.push(revision);
    }
    let landed = revisions[1].clone();
    declared(&host.fakes, "stable");
    for version in ["0.2.0", "0.3.0", "0.4.0"] {
        let held = host
            .fakes
            .store
            .put_bytes(format!("{version}'s index").as_bytes())
            .unwrap();
        assert_eq!(held.digest, index_of(version));
    }
    chained(host, "stable", &["0.2.0", "0.3.0", "0.4.0"]);
    host.fakes.policy.declares_at(
        &landed,
        DeclaredInstallation {
            name: InstallationName::new("srv"),
            channel: stable(),
            waits: false,
            approvers: vec![],
            target: None,
            applied_by: None,
            setup: vec![],
            address: None,
            agents: AgentRules::default(),
        },
    );
    host.fakes.policy.require(
        Audience::Layout,
        Required::Layout {
            claims: vec![],
            given: false,
            signers: vec![NamedSigner {
                id: SignerId::new("host"),
                verified_by: "the host's key".into(),
                kinds: vec![ClaimKind::Report],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            }],
        },
    );
    reported(host, "0.2.0", "2026-11-05T09:00:00Z", 1_793_000_100);
    (landed, [revisions[0].clone(), revisions[1].clone()])
}

/// Each installation that runs a version prints beneath the version's
/// line and above its notes, `runs on <installation> since
/// <converged_at>`, and the JSON carries the version's `runs` in the one
/// answer form, value for value with the core's overview
/// (a-follow-carries-where-the-publisher-runs-each-version).
#[test]
fn where_each_version_runs_prints_beneath_its_line_and_in_its_json() {
    let host = Host::new();
    host.tag("v0.3.0", &host.head);
    fs::write(host.repo.join("site/index.html"), "<p>hello, 0.4.0</p>").unwrap();
    let landed = host.commit_all("feat: the site at 0.4.0");
    host.fakes.landing.land(&Branch::new("main"), &landed);
    host.fakes.build.made(
        &landed,
        &OutputName::new("site"),
        Report {
            build: timber_seams::BuildId::new("site-build-0.4.0"),
            outcome: timber_seams::Outcome::Pass,
            files: vec!["dist/site.tar".into()],
        },
    );
    let (code, published) = host.run(&["publish", "HEAD", "--json"]);
    assert_eq!(code, 0, "{published}");
    let published: Value = serde_json::from_str(&published).unwrap();
    let version = &published["value"]["components"][0]["value"];
    assert_eq!(version["version"], "0.4.0", "{published}");
    let index = Digest::parse(version["index"].as_str().expect("the index")).unwrap();

    declared(&host.fakes, "stable");
    chained(&host, "stable", &["0.4.0"]);
    for name in ["production", "staging"] {
        host.fakes.policy.declares_at(
            &landed,
            DeclaredInstallation {
                name: InstallationName::new(name),
                channel: stable(),
                waits: false,
                approvers: vec![],
                target: None,
                applied_by: None,
                setup: vec![],
                address: None,
                agents: AgentRules::default(),
            },
        );
    }
    host.fakes.policy.require(
        Audience::Layout,
        Required::Layout {
            claims: vec![],
            given: false,
            signers: vec![NamedSigner {
                id: SignerId::new("host"),
                verified_by: "the host's key".into(),
                kinds: vec![ClaimKind::Report],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            }],
        },
    );
    reported_on(
        &host,
        "production",
        ("0.4.0", index.clone()),
        "2026-12-05T14:02:11Z",
        1_796_480_531,
    );
    reported_on(
        &host,
        "staging",
        ("0.4.0", index.clone()),
        "2026-12-04T09:00:00Z",
        1_796_374_800,
    );

    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("  repository 0.4.0 (v0.4.0) from "))
        .expect(&printed);
    assert_eq!(
        lines[at + 1..at + 3],
        [
            "    runs on production since 2026-12-05T14:02:11Z",
            "    runs on staging since 2026-12-04T09:00:00Z",
        ],
        "{printed}"
    );
    let notes = version["notes"]["text"].as_str().expect("the notes' text");
    let first = format!("    {}", notes.lines().next().unwrap());
    assert_eq!(lines[at + 3], first.trim_end(), "{printed}");

    let (code, json) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let part = &json["value"]["published"];
    let shown = &part["value"]["components"][0]["versions"][0];
    assert_eq!(shown["version"], "0.4.0", "{json}");
    assert_eq!(
        shown["runs"],
        json!({ "answer": "ok", "value": [
            { "installation": "production", "converged_at": "2026-12-05T14:02:11Z", "reported_at": "2026-12-05T14:22:11Z" },
            { "installation": "staging", "converged_at": "2026-12-04T09:00:00Z", "reported_at": "2026-12-04T09:00:00Z" },
        ] }),
        "{json}"
    );
    let history = host.history();
    let core = timber_core::overview(
        &host.fakes.seams(),
        &history,
        &timber_core::OverviewAsk {
            branch: Branch::new("main"),
            component: None,
            revision: None,
            at: moment(&json["value"]["asked_at"]),
        },
    );
    assert_eq!(
        *part,
        answer_json(&Ok::<_, timber_seams::SeamError>(core))["value"]["published"]
    );
}

/// `srv`'s line among `lines`: where it is.
fn srv_line(lines: &[&str], printed: &str) -> usize {
    lines
        .iter()
        .position(|l| l.starts_with("  srv  "))
        .unwrap_or_else(|| panic!("no line for srv: {printed}"))
}

#[test]
fn an_installation_behind_prints_its_line_and_the_notes_between_and_its_json_is_the_cores() {
    let host = Host::new();
    let (_, revisions) = srv_behind(&host);

    let (code, json) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let part = &json["value"]["installations"];
    assert_eq!(part["answer"], "ok", "{json}");
    for (count, n) in [
        ("converged", 0),
        ("behind", 1),
        ("waiting", 0),
        ("unreadable", 0),
    ] {
        assert_eq!(part["value"][count], n, "{count}: {json}");
    }
    let srv = &part["value"]["installations"][0];
    assert_eq!(srv["installation"], "srv");
    assert_eq!(srv["state"]["value"], "behind", "{json}");
    assert_eq!(srv["runs"]["value"]["version"], "0.2.0", "{json}");
    assert_eq!(srv["should"]["value"]["version"], "0.4.0", "{json}");
    let between = &srv["between"]["value"];
    assert_eq!(between["direction"], "ahead", "{json}");
    let versions = between["versions"]
        .as_array()
        .expect("the versions between");
    assert_eq!(versions.len(), 2, "{json}");
    let notes: Vec<String> = versions
        .iter()
        .zip(["0.3.0", "0.4.0"])
        .zip(&revisions)
        .map(|((v, version), revision)| {
            assert_eq!(v["version"], version, "{json}");
            assert_eq!(v["revision"], revision.as_str(), "{json}");
            assert_eq!(v["notes"]["answer"], "ok", "{json}");
            v["notes"]["value"].as_str().unwrap().to_string()
        })
        .collect();
    assert!(notes[0].contains("- The site at 0.3.0"), "{}", notes[0]);
    assert!(notes[1].contains("- The site at 0.4.0"), "{}", notes[1]);

    // The JSON's part is the core's, value for value.
    let history = host.history();
    let core = timber_core::overview(
        &host.fakes.seams(),
        &history,
        &timber_core::OverviewAsk {
            branch: Branch::new("main"),
            component: None,
            revision: None,
            at: moment(&json["value"]["asked_at"]),
        },
    );
    assert_eq!(
        *part,
        answer_json(&Ok::<_, timber_seams::SeamError>(core))["value"]["installations"]
    );

    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    let installations = lines
        .iter()
        .position(|l| *l == "installations")
        .expect(&printed);
    assert_eq!(
        lines[installations + 1],
        "  0 running what they should, 1 behind, 0 waiting, 0 unreadable",
        "{printed}"
    );
    let srv = srv_line(&lines, &printed);
    assert_eq!(srv, installations + 2, "{printed}");
    assert_eq!(
        lines[srv],
        format!(
            "  srv  behind on repository/stable: runs 0.2.0 ({}) since 2026-11-05T09:00:00Z; \
             should run 0.4.0 ({})",
            index_of("0.2.0"),
            index_of("0.4.0")
        ),
        "{printed}"
    );
    assert_eq!(
        lines[srv + 1],
        "       ahead, the versions between:",
        "{printed}"
    );
    let mut beneath = srv + 2;
    for ((version, revision), text) in ["0.3.0", "0.4.0"].iter().zip(&revisions).zip(&notes) {
        assert_eq!(
            lines[beneath],
            format!("         {version} at {revision}"),
            "{printed}"
        );
        let shown: Vec<String> = text
            .lines()
            .map(|l| format!("           {l}").trim_end().to_string())
            .collect();
        assert_eq!(
            lines[beneath + 1..beneath + 1 + shown.len()],
            shown,
            "{printed}"
        );
        beneath += 1 + shown.len();
    }
    assert_eq!(lines[beneath], "", "{printed}");
}

#[test]
fn what_runs_an_installations_apply_prints_on_its_line_and_in_its_json() {
    let host = Host::new();
    let (landed, _) = srv_behind(&host);
    for (name, applied_by) in [
        ("srv", Some(AppliedBy::Kind("timber/apply".into()))),
        ("desk", None),
    ] {
        host.fakes.policy.declares_at(
            &landed,
            DeclaredInstallation {
                name: InstallationName::new(name),
                channel: stable(),
                waits: false,
                approvers: vec![],
                target: None,
                applied_by,
                setup: vec![],
                address: None,
                agents: AgentRules::default(),
            },
        );
    }

    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    let srv = srv_line(&lines, &printed);
    assert!(
        lines[srv].ends_with("; applied by kind timber/apply"),
        "{printed}"
    );
    let desk = lines
        .iter()
        .find(|l| l.starts_with("  desk  "))
        .unwrap_or_else(|| panic!("no line for desk: {printed}"));
    assert!(!desk.contains("applied by"), "{printed}");

    let (code, json) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let installations = json["value"]["installations"]["value"]["installations"]
        .as_array()
        .unwrap_or_else(|| panic!("no installations: {json}"));
    let named = |name: &str| {
        installations
            .iter()
            .find(|e| e["installation"] == name)
            .unwrap_or_else(|| panic!("no {name}: {json}"))
    };
    assert_eq!(
        named("srv")["applied_by"],
        serde_json::json!({ "kind": "timber/apply" }),
        "{json}"
    );
    assert!(named("desk").get("applied_by").is_none(), "{json}");
}

// Requirement: Each setup on the command line

#[test]
fn each_installations_setup_prints_on_its_line_and_in_its_json() {
    let host = Host::new();
    let (landed, _) = srv_behind(&host);
    for (name, applied_by, setup) in [
        (
            "srv",
            Some(AppliedBy::Ci("github-actions".into())),
            vec![SetupName::new("mise"), SetupName::new("proto")],
        ),
        ("desk", None, vec![]),
    ] {
        host.fakes.policy.declares_at(
            &landed,
            DeclaredInstallation {
                name: InstallationName::new(name),
                channel: stable(),
                waits: false,
                approvers: vec![],
                target: None,
                applied_by,
                setup,
                address: None,
                agents: AgentRules::default(),
            },
        );
    }

    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    let srv = srv_line(&lines, &printed);
    assert!(
        lines[srv].ends_with("; applied by ci github-actions; setup mise, proto"),
        "{printed}"
    );
    let desk = lines
        .iter()
        .find(|l| l.starts_with("  desk  "))
        .unwrap_or_else(|| panic!("no line for desk: {printed}"));
    assert!(!desk.contains("setup"), "{printed}");

    let (code, json) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let installations = json["value"]["installations"]["value"]["installations"]
        .as_array()
        .unwrap_or_else(|| panic!("no installations: {json}"));
    let named = |name: &str| {
        installations
            .iter()
            .find(|e| e["installation"] == name)
            .unwrap_or_else(|| panic!("no {name}: {json}"))
    };
    assert_eq!(
        named("srv")["setup"],
        serde_json::json!(["mise", "proto"]),
        "{json}"
    );
    assert!(named("desk").get("setup").is_none(), "{json}");
}

// Requirement: The drive store answers the reports as it last read them

#[test]
fn the_drive_store_cut_off_after_a_read_prints_what_each_installation_ran_as_last_read() {
    let host = Host::new();
    srv_behind(&host);
    let (code, first) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{first}");
    let first: Value = serde_json::from_str(&first).unwrap();
    let fetched = timber_fakes::NOW;
    let srv = &first["value"]["installations"]["value"]["installations"][0];
    assert_eq!(srv["runs"]["value"]["read"], "source", "{first}");

    const WORDS: &str = "dial tcp 10.0.0.1:443: connect: connection refused";
    host.fakes.drive_store.unreachable(WORDS);
    let (code, json) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let again = &json["value"]["installations"]["value"]["installations"][0];
    assert_eq!(again["state"], srv["state"], "{json}");
    assert_eq!(again["between"], srv["between"], "{json}");
    for key in [
        "version",
        "index",
        "converged_at",
        "reported_at",
        "claim",
        "signer",
    ] {
        assert_eq!(
            again["runs"]["value"][key], srv["runs"]["value"][key],
            "{key}"
        );
    }
    assert_eq!(
        again["runs"]["value"]["read"],
        serde_json::json!({ "kept": { "read_at": crate::render::utc(fetched), "said": WORDS } }),
        "{json}"
    );

    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    let srv = srv_line(&lines, &printed);
    assert!(
        lines[srv].starts_with("  srv  behind on repository/stable: runs 0.2.0 ("),
        "{printed}"
    );
    assert!(
        lines[srv].ends_with(&format!(
            "; reports as last read {}",
            crate::render::utc(fetched)
        )),
        "{printed}"
    );
    assert_eq!(lines[srv + 1], WORDS, "{printed}");
    assert_eq!(
        lines[srv + 2],
        "       ahead, the versions between:",
        "{printed}"
    );
}

// Requirement: A channel's changelog is its chain read with each
// promotion's notes

#[test]
fn status_prints_each_promotions_notes_beneath_it_and_carries_them_beside_the_channel() {
    let host = Host::new();
    let second = grown(&host);
    promotable(&host, &host.fakes, &second);
    for (version, at) in [("0.1.0", 1_793_000_000), ("0.2.0", 1_793_000_060)] {
        let moved = chuck_moves(&host, &host.fakes, &stable_to(version, at));
        assert!(moved.is_ok(), "{moved:?}");
    }

    let (code, json) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let channel = &json["value"]["channels"]["value"]["channels"][0];
    assert_eq!(channel["channel"]["name"], "stable", "{json}");
    let notes = channel["notes"]
        .as_array()
        .expect("the notes beside the channel");
    assert_eq!(notes.len(), 2, "{json}");
    let published = &json["value"]["published"]["value"]["components"][0]["versions"];
    let mut texts = Vec::new();
    for (i, version) in ["0.1.0", "0.2.0"].into_iter().enumerate() {
        assert_eq!(notes[i]["version"], version, "{json}");
        assert_eq!(notes[i]["index"], published[i]["index"], "{json}");
        assert_eq!(notes[i]["notes"]["answer"], "ok", "{json}");
        // The same text as the notes of the version this host published.
        assert_eq!(
            notes[i]["notes"]["value"], published[i]["notes"]["value"],
            "{json}"
        );
        texts.push(notes[i]["notes"]["value"].as_str().unwrap().to_string());
    }
    assert_ne!(texts[0], texts[1]);

    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    let stable = lines
        .iter()
        .position(|l| l.starts_with("  stable "))
        .unwrap_or_else(|| panic!("no stable line: {printed}"));
    let mut at = stable + 1;
    for (version, text) in [("0.2.0", &texts[1]), ("0.1.0", &texts[0])] {
        assert!(
            lines[at].trim_start().starts_with(version) && lines[at].contains("asked by chuck"),
            "{printed}"
        );
        let indent = " ".repeat(lines[at].len() - lines[at].trim_start().len() + 2);
        let shown: Vec<String> = text
            .lines()
            .map(|l| format!("{indent}{l}").trim_end().to_string())
            .collect();
        assert_eq!(lines[at + 1..at + 1 + shown.len()], shown, "{printed}");
        at += 1 + shown.len();
    }
}

// Requirement: Status says when the landing was fetched

/// What the fake landing's remote says once it is cut off: git's words
/// over two lines, as a remote that cannot be reached answers.
pub(super) const UNREACHABLE: &str = "fatal: unable to access 'https://forge.example/o/r.git/': \
                           Could not resolve host: forge.example\n\
                           fatal: Could not read from remote repository.\n";

#[test]
fn status_says_the_landing_was_read_as_last_fetched_and_shows_every_channel() {
    let host = Host::new();
    declared(&host.fakes, "beta");
    declared(&host.fakes, "stable");
    chained(&host, "stable", &["0.1.0", "0.2.0"]);
    let (code, first) = host.run(&["status"]);
    assert_eq!(code, 0, "{first}");
    assert!(
        !first.contains("landing:"),
        "a landing read from itself was named: {first}"
    );
    host.fakes.landing.unreachable(UNREACHABLE);

    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert!(
        lines[0].starts_with(&format!("main at {}, as of 20", host.head)),
        "{printed}"
    );
    let at = lines[1]
        .strip_prefix("  landing: as last fetched ")
        .unwrap_or_else(|| panic!("the landing's read is not under the branch: {printed}"));
    assert_eq!(
        at,
        crate::render::utc(timber_fakes::NOW),
        "fetched at {at}, not when the fake landing first answered"
    );
    assert!(
        printed.contains(&format!("{at}\n{UNREACHABLE}")),
        "the remote's words are not beneath, unchanged: {printed}"
    );
    let shown: Vec<&str> = first.lines().filter(|l| l.starts_with("  ")).collect();
    for line in shown {
        assert!(printed.contains(line), "{line:?} is not shown: {printed}");
    }
    assert!(!printed.contains("refused"), "{printed}");

    let (code, json) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let channels = &json["value"]["channels"];
    assert_eq!(channels["answer"], "ok", "{json}");
    let kept = &channels["value"]["landing"]["kept"];
    assert_eq!(kept["said"], UNREACHABLE, "{json}");
    assert_eq!(kept["read_at"].as_str(), Some(at), "{json}");
    assert_eq!(
        channels["value"]["channels"][1]["at"]["value"]["head"]["to"]["version"],
        "0.2.0"
    );
}

/// `stable` requires two checks of the version `beta` holds: its line is
/// followed by the version and each check's standing, the missing one's
/// with the command that asks for it, `beta`'s by none,
/// and the JSON carries the same; read as last fetched, they are printed
/// with when and the landing's words; and the exit is 0 each time.
#[test]
fn status_prints_each_required_check_and_carries_it_in_its_json() {
    let host = Host::new();
    following(&host, "beta", vec![host_signer()]);
    in_mains_job(&host);
    published_head(&host);
    let (code, printed) = host.run(&["follow", "0.1.0"]);
    assert_eq!(code, 0, "{printed}");
    host.fakes.policy.require(
        Audience::Channel(ChannelId::new(None, ChannelName::new("stable"))),
        Required::Channel {
            claims: ["cli:test-tools", "cli:test-e2e"]
                .map(check_required)
                .to_vec(),
            promotes_from: Some(ChannelName::new("beta")),
            approvers: Approvers::NoneNamed(vec![chuck()]),
            promoted_by: vec![host_signer()],
        },
    );
    let pass = check_recorded(&host, "cli:test-tools", Outcome::Pass);

    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    let stable = lines
        .iter()
        .position(|l| l.starts_with("  stable  empty"))
        .unwrap_or_else(|| panic!("no line of stable: {printed}"));
    assert_eq!(
        lines[stable + 1..stable + 4],
        [
            format!("            checks required of 0.1.0 at {}:", host.head).as_str(),
            "              check cli:test-tools passed by forge",
            "              check cli:test-e2e missing (counted from forge): timber qualify 0.1.0 --for stable",
        ],
        "{printed}"
    );
    assert_eq!(
        printed.matches("checks required of").count(),
        1,
        "{printed}"
    );

    let (code, json) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let channels = &json["value"]["channels"]["value"]["channels"];
    assert_eq!(channels[0]["channel"]["name"], "beta", "{json}");
    assert!(channels[0].get("checks").is_none(), "{json}");
    assert_eq!(
        channels[1]["checks"],
        json!({ "answer": "ok", "value": {
            "version": "0.1.0",
            "revision": host.head,
            "landing": "source",
            "checks": [
                { "check": "cli:test-tools", "signers": ["forge"], "standing": "passed", "by": "forge", "envelope": pass },
                { "check": "cli:test-e2e", "signers": ["forge"], "standing": "missing" },
            ],
            "ask": "timber qualify 0.1.0 --for stable",
        }}),
        "{json}"
    );

    host.fakes.landing.unreachable(UNREACHABLE);
    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let fetched = format!(
        "checks required of 0.1.0 at {}, as last fetched {}:\n{UNREACHABLE}",
        host.head,
        crate::render::utc(timber_fakes::NOW)
    );
    assert!(printed.contains(&fetched), "{printed}");
    assert!(
        printed.contains("check cli:test-tools passed by forge"),
        "{printed}"
    );
}

#[test]
fn status_prints_an_empty_channel_read_from_the_copy_as_last_read_with_its_words() {
    let host = Host::new();
    declared(&host.fakes, "preview");
    assert_eq!(host.run(&["status"]).0, 0);
    host.fakes
        .drive_store
        .unreachable("fatal: unable to access");

    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    let preview = lines
        .iter()
        .position(|l| l.starts_with("  preview "))
        .unwrap_or_else(|| panic!("no preview line: {printed}"));
    let (said, when) = lines[preview]
        .split_once("empty, manual, as last read ")
        .unwrap_or_else(|| panic!("preview is not empty as last read: {printed}"));
    assert!(said.trim() == "preview", "{printed}");
    assert!(when.starts_with("20") && when.ends_with('Z'), "{printed}");
    assert_eq!(
        lines[preview + 1].trim(),
        "fatal: unable to access",
        "{printed}"
    );

    let (code, printed) = host.run(&["status", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let at = &printed["value"]["channels"]["value"]["channels"][0]["at"]["value"];
    assert_eq!(at["state"], "empty", "{printed}");
    let kept = &at["read"]["kept"];
    assert_eq!(kept["said"], "fatal: unable to access", "{printed}");
    assert_eq!(
        kept["read_at"],
        crate::render::utc(timber_fakes::NOW),
        "{printed}"
    );
}

// Requirement: Policy shows the policy in force

/// `id` as the policy names a signer, verified by a key of its name,
/// claiming `kinds` and, of verdicts, `checks`.
fn signer(id: &str, kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: checks.iter().map(|c| Check::new(*c)).collect(),
        root: None,
        installations: None,
        machines: None,
    }
}

/// `channel`'s policy scripted on the host's fake policy: no claim of its
/// own, bound to `promotes_from` where it names a channel, promoted by
/// `promoters`, and a person's move of it signed by `members`, each a
/// member under `acme`, or by no member where it names none,
/// the channel naming no approvers.
fn channel_policy(
    host: &Host,
    channel: &str,
    promotes_from: Option<&str>,
    promoters: &[&str],
    members: &[&str],
) -> ChannelId {
    let id = ChannelId::new(None, ChannelName::new(channel));
    let promoting = |p: &&str| signer(p, &[ClaimKind::Promotion], &[]);
    let member = |m: &&str| NamedSigner {
        verified_by: format!("{}@acme", Digest::of(m.as_bytes())),
        root: Some(timber_seams::Root {
            name: "acme".into(),
            domain: Digest::of(b"acme's first entry"),
        }),
        ..promoting(m)
    };
    host.fakes.policy.require(
        Audience::Channel(id.clone()),
        Required::Channel {
            claims: vec![],
            promotes_from: promotes_from.map(ChannelName::new),
            promoted_by: promoters.iter().map(promoting).collect(),
            approvers: Approvers::NoneNamed(members.iter().map(member).collect()),
        },
    );
    id
}

/// The lines `timber policy` prints over the host's fakes, and its JSON
/// compared value for value with the core's answer.
fn policy_lines(host: &Host) -> (Vec<String>, Value) {
    let (code, printed) = host.run(&["policy"]);
    assert_eq!(code, 0, "{printed}");
    let (code, json) = host.run(&["policy", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let history = host.history();
    let core = in_force(
        &host.fakes.seams(),
        &history,
        &InForceAsk {
            branch: Branch::new("main"),
        },
    );
    assert_eq!(json, answer_json(&core));
    (printed.lines().map(str::to_string).collect(), json)
}

#[test]
fn policy_shows_a_verdict_asked_of_built_artifacts_alone() {
    let host = Host::new();
    host.fakes.policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![
                RequiredClaim {
                    kind: ClaimKind::Provenance,
                    check: None,
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: vec![signer("laptop", &[ClaimKind::Provenance], &[])],
                    asked_of: AskedOf::Every,
                },
                RequiredClaim {
                    kind: ClaimKind::Verdict,
                    check: Some(Check::new("cli:test")),
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: vec![signer("box", &[ClaimKind::Verdict], &["cli:test"])],
                    asked_of: AskedOf::Built,
                },
            ],
        },
    );

    let (lines, json) = policy_lines(&host);
    let printed = lines.join("\n");
    let acceptance = lines
        .iter()
        .position(|l| l == "acceptance")
        .unwrap_or_else(|| panic!("no acceptance: {printed}"));
    assert_eq!(
        lines[acceptance + 1..acceptance + 3],
        [
            "  provenance by laptop",
            "  verdict of cli:test by box, of built artifacts alone",
        ],
        "{printed}"
    );
    let claims = &json["value"]["acceptance"]["value"]["acceptance"]["claims"];
    assert!(claims[0].get("asked_of").is_none(), "{claims}");
    assert_eq!(claims[1]["asked_of"], "built", "{claims}");
}

/// The head's landing names a judging revision: the text says acceptance
/// was read there, and the JSON carries it as `acceptance_at`, the core's
/// answer value for value.
#[test]
fn policy_names_the_revision_that_judged_the_head() {
    let host = Host::new();
    let (lines, json) = policy_lines(&host);
    assert!(lines.contains(&"acceptance".to_string()), "{lines:?}");
    assert_eq!(json["value"]["acceptance_at"], host.head.as_str());

    let judging = Revision::new("4f2a9c1");
    host.fakes
        .landing
        .land_judged(&Branch::new("main"), &host.head, &judging);
    let (lines, json) = policy_lines(&host);
    let line = format!("acceptance, read at 4f2a9c1, which judged {}", host.head);
    assert!(lines.contains(&line), "{lines:?}");
    assert_eq!(json["value"]["acceptance_at"], "4f2a9c1");
}

#[test]
fn policy_shows_the_givens_held_off_beneath_the_table_with_their_lines() {
    let host = Host::new();
    let beta = channel_policy(&host, "beta", None, &["main"], &[]);
    host.fakes.policy.auto(&beta, false);
    channel_policy(&host, "stable", Some("beta"), &["main"], &[]);
    host.fakes.policy.holds(
        DeclaredChannel {
            channel: ChannelId::new(None, ChannelName::new("canary")),
            policy: PromotionPolicy::Auto,
            promotes_from: None,
            after: vec![],
            soak_time: None,
            prereleases: true,
            followers_see: vec![],
        },
        "[channels.canary]",
    );
    host.fakes.policy.holds(
        DeclaredChannel {
            channel: ChannelId::new(None, ChannelName::new("extended")),
            policy: PromotionPolicy::Manual,
            promotes_from: Some(ChannelName::new("stable")),
            after: vec![],
            soak_time: None,
            prereleases: false,
            followers_see: vec![],
        },
        "[channels.extended]",
    );

    let (lines, json) = policy_lines(&host);
    let printed = lines.join("\n");
    let at = |line: &str| {
        lines
            .iter()
            .position(|l| l == line)
            .unwrap_or_else(|| panic!("no line {line:?}: {printed}"))
    };
    let held = at("held off");
    assert!(at("  beta, auto") < held, "{printed}");
    assert!(at("  stable, manual, bound to beta") < held, "{printed}");
    assert_eq!(
        lines[held + 1..],
        [
            "  canary, auto, prereleases too, switch on with [channels.canary]",
            "  extended, manual, bound to stable, switch on with [channels.extended]",
        ],
        "{printed}"
    );

    let channels = &json["value"]["channels"]["value"];
    assert_eq!(
        channels["held"],
        serde_json::json!([
            {
                "channel": { "component": null, "name": "canary" },
                "policy": "auto",
                "prereleases": true,
                "switch": "[channels.canary]",
            },
            {
                "channel": { "component": null, "name": "extended" },
                "policy": "manual",
                "promotes_from": "stable",
                "switch": "[channels.extended]",
            },
        ])
    );
}

#[test]
fn policy_shows_alpha_taking_prereleases_and_stables_team_value_for_value() {
    let host = Host::new();
    let alpha = channel_policy(&host, "alpha", None, &["main", "desk"], &[]);
    host.fakes.policy.auto(&alpha, true);
    let beta = channel_policy(&host, "beta", None, &["main", "desk"], &[]);
    host.fakes.policy.auto(&beta, false);
    let stable = channel_policy(&host, "stable", Some("beta"), &["ci", "main"], &[]);
    host.fakes.policy.require(
        Audience::Channel(stable),
        Required::Channel {
            claims: vec![],
            promotes_from: Some(ChannelName::new("beta")),
            promoted_by: ["ci", "main"]
                .iter()
                .map(|p| signer(p, &[ClaimKind::Promotion], &[]))
                .collect(),
            approvers: Approvers::Named(vec![timber_seams::Team::new("@release")]),
        },
    );

    let (lines, json) = policy_lines(&host);
    let printed = lines.join("\n");
    let at = |line: &str| {
        lines
            .iter()
            .position(|l| l == line)
            .unwrap_or_else(|| panic!("no line {line:?}: {printed}"))
    };
    let alpha = at("  alpha, auto, prereleases too");
    assert_eq!(
        lines[alpha + 3],
        "    signed for a person by any member that may claim a promotion",
        "{printed}"
    );
    let stable = at("  stable, manual, bound to beta");
    assert_eq!(lines[stable + 2], "    promoted by ci, main", "{printed}");
    assert_eq!(lines[alpha + 2], "    promoted by main, desk", "{printed}");
    assert!(
        lines.iter().all(|l| !l.contains("gate")),
        "the policy names a gate: {printed}"
    );
    assert_eq!(
        lines[stable + 3],
        "    signed for a person by a member of @release, and timber reads no team's members, so no one counts",
        "{printed}"
    );

    let channels = json["value"]["channels"]["value"]["in_force"]
        .as_array()
        .expect("the channels");
    assert_eq!(
        (&channels[0]["policy"], &channels[0]["prereleases"]),
        (&serde_json::json!("auto"), &serde_json::json!(true))
    );
    let stable = channels
        .iter()
        .find(|c| c["channel"]["name"] == "stable")
        .expect("stable");
    assert_eq!(
        stable["required"]["value"]["channel"]["approvers"]["named"],
        serde_json::json!(["@release"])
    );
}

// Requirement: Status names the page

// Requirement: A host with no bindings file is bound to the defaults

// Requirement: A host with no bindings file is bound to the defaults, a
// broken file

// Requirement: The host's bindings are one file beside the landing's own

// Requirement: Promote takes a version and a channel

pub(super) fn stable() -> ChannelId {
    ChannelId::new(None, ChannelName::new("stable"))
}

/// A second feature committed on `main` after the host's head, and its
/// revision.
pub(super) fn grown(host: &Host) -> Revision {
    fs::write(host.repo.join("site/index.html"), "<p>hello again</p>").unwrap();
    host.commit_all("feat: the site grows")
}

/// The site built at `revision`, over `fakes`.
pub(super) fn built(fakes: &Fakes, revision: &Revision) {
    fakes.build.made(
        revision,
        &OutputName::new("site"),
        Report {
            build: BuildId::new("site-build-2"),
            outcome: Outcome::Pass,
            files: vec!["dist/site.tar".into()],
        },
    );
}

/// The version that a landing of `branch` makes at `revision`, published over
/// `fakes` by the host.
pub(super) fn published_on(host: &Host, fakes: &Fakes, branch: &Branch, revision: &Revision) {
    let history = host.history();
    let published = publish(
        &fakes.seams(),
        &history,
        &Ask {
            branch: branch.clone(),
            revision: revision.clone(),
            component: None,
            signer: SignerId::new("host"),
            store: store(),
            tree: history.workdir().unwrap().display().to_string(),
            at: crate::commands::now(),
            drive: None,
            fresh_mark: timber_seams::Mark::of([7; 16]),
            visibility: Ok(timber_core::Visibility::Private),
        },
    )
    .unwrap();
    let Ok(timber_core::Published::Version { .. }) = &published.components[0].1 else {
        panic!("nothing was published: {published:?}")
    };
}

/// Over `fakes`, the host's head published as 0.1.0 and `second`, landed
/// and built, as 0.2.0, by the host as main's CI job in a run on `main`,
/// each artifact carrying the provenance its publish signs; and the policy
/// for `stable` requiring it of the host, which it names for provenance
/// and promotion, and moved by a person through [`CHUCK`].
pub(super) fn promotable(host: &Host, fakes: &Fakes, second: &Revision) {
    fakes.landing.land(&Branch::new("main"), second);
    fakes
        .signer
        .in_run(&SignerId::new("host"), Some(&Branch::new("main")));
    built(fakes, second);
    for revision in [&host.head, second] {
        published_on(host, fakes, &Branch::new("main"), revision);
    }
    let host_signer = NamedSigner {
        id: SignerId::new("host"),
        verified_by: "the host's key".into(),
        kinds: vec![ClaimKind::Provenance, ClaimKind::Promotion],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![RequiredClaim {
                kind: ClaimKind::Provenance,
                check: None,
                installation: None,
                suite: None,
                soak_time: None,
                signers: vec![host_signer.clone()],
                asked_of: AskedOf::Every,
            }],
            promotes_from: None,
            promoted_by: vec![host_signer],
            approvers: Approvers::NoneNamed(vec![chuck()]),
        },
    );
}

/// What `stable`'s person's move to `version` is asked, at `at`.
pub(super) fn stable_to(version: &str, at: u64) -> PromoteAsk {
    PromoteAsk {
        branch: Branch::new("main"),
        component: None,
        channel: stable().name,
        to: To::Version(Version::new(version)),
        from: None,
        at,
    }
}

// Requirement: Promote names each check that a version lacks; the refusal
// gives the command that asks for the missing checks

/// `check` required of a version itself, from `forge`.
fn check_required(check: &str) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Check,
        check: Some(Check::new(check)),
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![NamedSigner {
            id: SignerId::new("forge"),
            verified_by: "forge's key".into(),
            kinds: vec![ClaimKind::Verdict],
            checks: vec![Check::new(check)],
            root: None,
            installations: None,
            machines: None,
        }],
        asked_of: AskedOf::Version,
    }
}

/// `check`'s result at the host's head itself, recorded there by `forge`;
/// its envelope's digest.
fn check_recorded(host: &Host, check: &str, outcome: Outcome) -> Digest {
    check_recorded_by(host, "forge", check, outcome)
}

/// [`check_recorded`], recorded by `signer`.
fn check_recorded_by(host: &Host, signer: &str, check: &str, outcome: Outcome) -> Digest {
    let build = BuildId::new(format!("{check} on x86_64-linux"));
    let run = ran(host.head.as_str(), build.as_str(), &[(check, outcome)]);
    let envelope = signed_by(signer, run);
    let digest = envelope.digest();
    host.fakes.landing.check(
        &host.head,
        Verdict {
            check: Check::new(check),
            build,
            outcome,
            signer: SignerId::new(signer),
            envelope,
            found: format!("the fake landing's record of {check}"),
            files: Vec::new(),
            replays: Vec::new(),
        },
    );
    digest
}

/// The host's head published as 0.1.0 of `component`, or of the one
/// component of a repository that declares none, and its manual `stable`
/// requiring each of `checks` from `forge`.
fn stable_requiring(component: Option<&str>, checks: &[&str]) -> Host {
    let host = Host::new();
    if let Some(name) = component {
        let mut declared = policy_declared();
        declared.components[0].name = ComponentName::new(name);
        let packed = std::mem::take(&mut declared.projections).into_values();
        declared.projections = packed.map(|p| (ComponentName::new(name), p)).collect();
        host.fakes.policy.declares(declared);
    }
    in_mains_job(&host);
    published_head(&host);
    let Required::Channel {
        promoted_by,
        approvers,
        ..
    } = by_the_host(None)
    else {
        unreachable!("a channel's policy")
    };
    host.fakes.policy.require(
        Audience::Channel(ChannelId::new(
            component.map(ComponentName::new),
            ChannelName::new("stable"),
        )),
        Required::Channel {
            claims: checks.iter().map(|check| check_required(check)).collect(),
            promotes_from: None,
            promoted_by,
            approvers,
        },
    );
    host
}

/// A move of `stable` to a version that lacks one check and failed another
/// is refused in text and in JSON naming each, and the command that asks
/// for the missing one, naming no component where the repository declares
/// none; one whose checks not met all failed names no command; and
/// each exits 1.
#[test]
fn promote_names_each_check_missing_and_the_command() {
    let checks = ["cli:test-tools", "cli:test-e2e", "cli:test-perf"];
    for (component, command) in [
        (
            Some("cli"),
            "`timber qualify 0.1.0 --for stable --component cli`",
        ),
        (None, "`timber qualify 0.1.0 --for stable`"),
    ] {
        let host = stable_requiring(component, &checks);
        check_recorded(&host, "cli:test-tools", Outcome::Pass);
        check_recorded(&host, "cli:test-perf", Outcome::Fail);
        let (code, printed) = host.run(&["promote", "0.1.0", "--to", "stable"]);
        assert_eq!(code, 1, "{printed}");
        for named in [
            "check cli:test-e2e missing (counted from forge)",
            "check cli:test-perf failed by forge",
            command,
        ] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
        assert!(!printed.contains("cli:test-tools"), "{printed}");

        let (code, printed) = host.run(&["promote", "0.1.0", "--to", "stable", "--json"]);
        assert_eq!(code, 1, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(
            printed["error"]["why"]["checks_wanting"]["checks"],
            json!([
                { "check": "cli:test-e2e", "signers": ["forge"], "standing": "missing" },
                { "check": "cli:test-perf", "signers": ["forge"], "standing": "failed", "by": "forge" },
            ]),
            "{printed}"
        );
        let stable = ChannelId::new(
            component.map(ComponentName::new),
            ChannelName::new("stable"),
        );
        assert!(
            promotions(&host.fakes, &stable).is_empty(),
            "stable moved: {printed}"
        );
    }

    let host = stable_requiring(None, &["cli:test-perf"]);
    check_recorded(&host, "cli:test-perf", Outcome::Fail);
    let (code, printed) = host.run(&["promote", "0.1.0", "--to", "stable"]);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.contains("check cli:test-perf failed by forge"),
        "{printed}"
    );
    assert!(!printed.contains("timber qualify"), "{printed}");
    assert!(
        printed.contains("a later version starts with no check passed"),
        "{printed}"
    );
}

// Requirement: The answer gives each check and what the landing said; a CI
// job asks for no check; a landing that cannot run a check refuses

const LOAD: &str = "shop:load-test";
const ACCESSIBILITY: &str = "shop:accessibility";

/// 0.1.0 of `shop` published, and its `live` requiring each of `checks`
/// from `ci`.
fn live_requiring(checks: &[&str]) -> Host {
    let host = stable_requiring(Some("shop"), &[]);
    let from_ci = |check: &&str| {
        let mut required = check_required(check);
        required.signers[0].id = SignerId::new("ci");
        required.signers[0].verified_by = "ci's key".into();
        required
    };
    host.fakes.policy.require(
        Audience::Channel(ChannelId::new(
            Some(ComponentName::new("shop")),
            ChannelName::new("live"),
        )),
        Required::Channel {
            claims: checks.iter().map(from_ci).collect(),
            promotes_from: None,
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![chuck()]),
        },
    );
    host
}

/// `check` answered with `state` where the landing is asked for it.
fn landing_says(host: &Host, check: &str, state: timber_seams::AskState) {
    host.fakes.landing.asked(&Check::new(check), state);
}

#[test]
fn timber_qualify_prints_each_check_and_what_the_landing_said() {
    use timber_seams::AskState::{Running, Waiting};
    let host = live_requiring(&["shop:unit", LOAD, ACCESSIBILITY]);
    let pass = check_recorded_by(&host, "ci", "shop:unit", Outcome::Pass);
    landing_says(&host, LOAD, Running);
    let why = Some("no machine may run it now".to_string());
    landing_says(&host, ACCESSIBILITY, Waiting { why });
    let (code, printed) = host.run(&["qualify", "0.1.0", "--for", "live"]);
    assert_eq!(code, 0, "{printed}");
    let expected = [
        format!("shop 0.1.0 at {} needs 3 checks for live", host.head),
        "  shop:unit           passed by ci".into(),
        "  shop:load-test      missing; asked of fake, running".into(),
        "  shop:accessibility  missing; asked of fake, waiting: no machine may run it now".into(),
        "drive local".into(),
    ];
    assert_eq!(printed.lines().collect::<Vec<_>>(), expected);

    let (code, printed) = host.run(&["qualify", "0.1.0", "--for", "live", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    let by = json!({ "seam": "landing", "profile": "fake" });
    assert_eq!(
        printed,
        json!({ "answer": "ok", "drive": "local", "value": {
            "component": "shop",
            "channel": "live",
            "version": "0.1.0",
            "revision": host.head,
            "checks": [
                { "check": "shop:unit", "signers": ["ci"], "standing": "passed", "by": "ci", "envelope": pass },
                { "check": LOAD, "signers": ["ci"], "standing": "missing",
                  "asked": { "by": by, "state": "running" } },
                { "check": ACCESSIBILITY, "signers": ["ci"], "standing": "missing",
                  "asked": { "by": by, "state": "waiting", "why": "no machine may run it now" } },
            ],
        }})
    );
}

/// A failed check says that the version cannot meet it: with a version
/// named the missing one is asked for beside it, and with `--due` nothing
/// is; each exits 0.
#[test]
fn timber_qualify_prints_a_failure_as_one_the_version_cannot_meet() {
    let host = live_requiring(&[LOAD, ACCESSIBILITY]);
    check_recorded_by(&host, "ci", LOAD, Outcome::Fail);
    let failed = "  shop:load-test      failed by ci; 0.1.0 cannot meet it";
    for (which, missing) in [
        (
            "0.1.0",
            "  shop:accessibility  missing; asked of fake, waiting",
        ),
        ("--due", "  shop:accessibility  missing"),
    ] {
        let (code, printed) = host.run(&["qualify", which, "--for", "live"]);
        assert_eq!(code, 0, "{printed}");
        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(lines[1..3], [failed, missing], "{which}");
    }
}

#[test]
fn timber_qualify_prints_that_a_channel_requires_no_check() {
    let host = live_requiring(&[]);
    let (code, printed) = host.run(&["qualify", "0.1.0", "--for", "live"]);
    assert_eq!(code, 0, "{printed}");
    let says = format!(
        "shop 0.1.0 at {}: live requires no check of a version",
        host.head
    );
    assert_eq!(printed.lines().next(), Some(says.as_str()));
}

#[test]
fn timber_qualify_prints_a_refusal_naming_each_check_and_exits_1() {
    use timber_seams::NoAsk;
    let host = live_requiring(&[LOAD, ACCESSIBILITY]);
    let because = [
        (NoAsk::CiJob, None),
        (NoAsk::NoAct, None),
        (NoAsk::Refused, Some("no task of it is shop:load-test")),
    ];
    for (because, said) in because {
        host.fakes.landing.refuse_asks(because, said);
        let (code, printed) = host.run(&["qualify", "0.1.0", "--for", "live"]);
        assert_eq!(code, 1, "{printed}");
        let revision = host.head.as_str();
        for named in [LOAD, ACCESSIBILITY, revision, said.unwrap_or("fake")] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
        assert!(printed.contains(&because.to_string()), "{printed}");

        let (code, printed) = host.run(&["qualify", "0.1.0", "--for", "live", "--json"]);
        assert_eq!(code, 1, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        let not_asked = &printed["error"]["why"]["not_asked"];
        assert_eq!(not_asked["because"], json!(because), "{printed}");
        assert_eq!(not_asked["checks"], json!([LOAD, ACCESSIBILITY]));
    }
}

/// Exactly one of a version and `--due`, and the channel, are the command
/// line, and each wrong one exits 2 as clap ends it, naming what is wrong.
#[test]
fn timber_qualify_prints_what_is_wrong_with_its_command_line() {
    for (args, named) in [
        (vec!["--for", "live"], "--due"),
        (
            vec!["0.1.0", "--due", "--for", "live"],
            "cannot be used with",
        ),
        (vec!["0.1.0"], "--for"),
        (vec!["--due"], "--for"),
    ] {
        let refused = Cli::try_parse_from(["timber", "qualify"].into_iter().chain(args.clone()))
            .expect_err("a wrong command line parsed");
        assert_eq!(refused.exit_code(), 2, "{args:?}");
        let words = refused.to_string();
        assert!(words.contains(named), "{args:?}: {words}");
    }
}

#[test]
fn promote_from_a_version_the_channel_has_left_exits_1_naming_where_it_is() {
    let host = Host::new();
    let second = grown(&host);
    promotable(&host, &host.fakes, &second);
    let moved = chuck_moves(&host, &host.fakes, &stable_to("0.2.0", 1_793_000_000));
    assert!(moved.is_ok(), "{moved:?}");
    let (code, printed) = host.run(&["promote", "0.1.0", "--to", "stable", "--from", "0.1.0"]);
    assert_eq!(code, 1, "{printed}");
    assert!(printed.contains("stable is at 0.2.0"), "{printed}");
    let (code, printed) = host.run(&["promote", "--back", "--to", "stable"]);
    assert_eq!(code, 4, "{printed}");
    assert!(printed.contains("a version stable moved from"), "{printed}");
}

/// `payload`, a statement a person was asked to sign, signed by the key in
/// software of the person whose principal is `principal`
/// ([`timber_fakes::person`]), as DSSE's JSON as the cloud's page writes it,
/// in the host's scratch directory; its path.
pub(super) fn signed_file(host: &Host, payload: &str, principal: &str) -> PathBuf {
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    let seed = u8::from_str_radix(&principal["sha256:".len()..][..2], 16).unwrap();
    let key = timber_fakes::SoftKey::new(timber_fakes::SoftType::Plain, seed.clamp(1, 254));
    let armored = key
        .sign(
            "timber-claim",
            &timber_verify::profiles::signer::host_key::pae(
                timber_seams::IN_TOTO,
                payload.as_bytes(),
            ),
        )
        .unwrap();
    let signed = json!({
        "payloadType": timber_seams::IN_TOTO,
        "payload": STANDARD.encode(payload),
        "signatures": [{
            "keyid": timber_core::domain::fingerprint(&key.line()),
            "sig": STANDARD.encode(armored),
        }],
    });
    let path = host.root().join("yes.json");
    fs::write(&path, signed.to_string()).unwrap();
    path
}

// Requirement: A prerelease moves only the channels that take prereleases

// Requirement: Who may ask for a channel

// Requirement: Policy shows the policy in force

/// `args` asked through `run` over `binding`, as [`Host::run`] asks
/// them: the exit code and what it printed.
fn run_over(host: &Host, binding: Binding, args: &[&str]) -> (i32, String) {
    let cli = Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
        .expect("the arguments parse");
    let _git = crate::profiles::landing::checkout::git();
    let mut out = Vec::new();
    let code = run(&cli, &Ok(binding), &host.repo, &mut out);
    (code, String::from_utf8(out).unwrap())
}

#[test]
fn policy_as_text_shows_the_layout_absent_beside_the_channels_and_exits_0() {
    let host = Host::new();
    declared(&host.fakes, "beta");
    host.fakes
        .policy
        .auto(&ChannelId::new(None, ChannelName::new("beta")), false);
    host.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![],
            promotes_from: Some(ChannelName::new("beta")),
            promoted_by: vec![],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
    let (code, printed) = host.run(&["policy"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(lines[0], format!("main at {}", host.head), "{printed}");
    let at = |line: &str| {
        lines
            .iter()
            .position(|l| *l == line)
            .unwrap_or_else(|| panic!("no line {line:?}: {printed}"))
    };
    assert_eq!(
        lines[at("acceptance") + 1],
        "  requires no claim",
        "{printed}"
    );
    let layout = lines[at("layout") + 1];
    assert!(
        layout.starts_with("  ") && layout.contains("holds no") && layout.contains("layout"),
        "{printed}"
    );
    let channels = at("channels");
    assert_eq!(lines[channels + 1], "  beta, auto", "{printed}");
    assert_eq!(
        lines[channels + 5],
        "  stable, manual, bound to beta",
        "{printed}"
    );
    assert_eq!(
        lines[channels + 7],
        "    promoted by no signer",
        "{printed}"
    );
    assert_eq!(
        lines[channels + 8],
        "    signed for a person by any member that may claim a promotion",
        "{printed}"
    );
    assert!(
        !lines.contains(&"held off"),
        "a policy holding nothing off showed a held part: {printed}"
    );
}

/// The line of `channel`'s claims `timber policy` prints.
fn requires_line(printed: &str, channel: &str) -> String {
    let lines: Vec<&str> = printed.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with(&format!("  {channel},")))
        .unwrap_or_else(|| panic!("no line of {channel}: {printed}"));
    lines[at + 1].to_string()
}

/// `stable`'s lines show a test of `e2e` on `staging` by `qa`, asked of
/// built artifacts alone, then a soak of `staging` for 48h by `deployer`,
/// each in its kind's words, and the JSON carries each suite,
/// installation and soak time.
#[test]
fn policy_words_stables_suite_and_soak() {
    let host = Host::new();
    let qa = NamedSigner {
        id: SignerId::new("qa"),
        kinds: vec![ClaimKind::Test],
        ..host_signer()
    };
    let deployer = NamedSigner {
        id: SignerId::new("deployer"),
        kinds: vec![ClaimKind::Report],
        ..host_signer()
    };
    host.fakes.policy.require(
        Audience::Channel(stable()),
        Required::Channel {
            claims: vec![
                RequiredClaim {
                    kind: ClaimKind::Test,
                    check: None,
                    installation: Some(InstallationName::new("staging")),
                    suite: Some(timber_seams::Suite::new("e2e")),
                    soak_time: None,
                    signers: vec![qa],
                    asked_of: AskedOf::Built,
                },
                RequiredClaim {
                    kind: ClaimKind::Report,
                    check: None,
                    installation: Some(InstallationName::new("staging")),
                    suite: None,
                    soak_time: Some(timber_seams::SoakTime::parse("48h").unwrap()),
                    signers: vec![deployer],
                    asked_of: AskedOf::Every,
                },
            ],
            promotes_from: Some(ChannelName::new("beta")),
            promoted_by: vec![host_signer()],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
    let (code, printed) = host.run(&["policy"]);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(
        requires_line(&printed, "stable"),
        "    requires test of e2e on staging by qa, of built artifacts alone, then soak of staging for 48h by deployer",
        "{printed}"
    );
    let (code, json) = host.run(&["policy", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    let claims = json["value"]["channels"]["value"]["in_force"]
        .as_array()
        .and_then(|channels| {
            channels
                .iter()
                .find(|c| c["channel"]["name"] == "stable")
                .map(|c| c["required"]["value"]["channel"]["claims"].clone())
        })
        .unwrap_or_else(|| panic!("no stable in {json}"));
    assert_eq!(claims[0]["suite"], "e2e", "{json}");
    assert_eq!(claims[0]["installation"], "staging", "{json}");
    assert_eq!(claims[1]["soak_time"], "48h", "{json}");
}

/// `eu`, coming after `us` with no soak time, shows a report of `us` by
/// the signers that may claim a report.
#[test]
fn policy_words_eus_report_of_us() {
    let host = Host::new();
    host.fakes
        .policy
        .require(Audience::Channel(stable()), by_the_host(None));
    host.fakes.policy.after(
        &ChannelId::new(None, ChannelName::new("eu")),
        &[InstallationName::new("us")],
        &[host_signer()],
        moved_by_the_host(Some("stable")),
    );
    let (code, printed) = host.run(&["policy"]);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(
        requires_line(&printed, "eu"),
        "    requires report of us by host",
        "{printed}"
    );
}

#[test]
fn an_unreadable_channels_answer_is_shown_once_in_place_of_the_channels_and_the_held_part() {
    let host = Host::new();
    host.fakes.policy.holds(
        DeclaredChannel {
            channel: ChannelId::new(None, ChannelName::new("canary")),
            policy: PromotionPolicy::Manual,
            promotes_from: None,
            after: vec![],
            soak_time: None,
            prereleases: false,
            followers_see: vec![],
        },
        "[channels.canary]",
    );
    host.fakes.policy.fault(
        timber_fakes::PolicyOp::Channels,
        Fault::Unreadable("the channels' table cannot be read".into()),
        Times::Once,
    );
    let (code, printed) = host.run(&["policy"]);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(
        printed
            .matches("the channels' table cannot be read")
            .count(),
        1,
        "{printed}"
    );
    assert!(printed.contains("\nchannels\n"), "{printed}");
    assert!(!printed.contains("held off"), "{printed}");
    assert!(!printed.contains("canary"), "{printed}");
    assert!(
        printed.contains("acceptance\n  requires no claim"),
        "{printed}"
    );
}

#[test]
fn policy_at_a_head_not_landed_exits_1_naming_the_branch_and_the_revision() {
    let host = Host::new();
    let second = grown(&host);
    let (code, printed) = host.run(&["policy"]);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.contains("main") && printed.contains(second.as_str()),
        "{printed}"
    );
    assert!(
        host.fakes.policy.calls().is_empty(),
        "the policy was asked of a head not landed"
    );
}

// Requirement: The binary names its revision and its build

// Requirement: An argument a command does not take is refused before the
// core is asked

/// What the command line answers for `case`'s arguments, the words after
/// `timber` on its lines that are no comment: the exit and clap's words
/// where it refuses them.
fn parsed(case: &str) -> String {
    let args: Vec<&str> = case
        .lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(str::split_whitespace)
        .collect();
    let answer = Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
        .map_err(|not| format!("exit {}\n{not}", not.exit_code()));
    timber_fakes::wrong::answers([(format!("timber {}", args.join(" ")), answer)])
}

/// Each case of `wrong/`, a command line with one kind of refusal,
/// parsed and the answer compared with its snapshot
/// (wrong-input-is-one-table-of-cases-for-each-input). Parsing asks the
/// core nothing.
#[test]
fn each_wrong_command_line_answers_as_its_snapshot() {
    insta::with_settings!({ prepend_module_to_snapshot => false }, {
        insta::glob!("wrong/*.args", |case| {
            let case = fs::read_to_string(case).unwrap();
            insta::assert_snapshot!(parsed(&case));
        });
    });
}

// Requirement: Serve is a command

/// `timber serve --help` says what `--managed` is for, and names no service
/// manager.
#[test]
fn serves_help_says_what_managed_is_for() {
    insta::with_settings!({ prepend_module_to_snapshot => false }, {
        insta::assert_snapshot!("serves_help", parsed("serve --help"));
    });
}

// Requirement: Each command that records or reads takes its drive

#[test]
fn each_command_that_records_or_reads_takes_drive_and_names_its_drive() {
    for args in [
        &["publish", "HEAD", "--drive", "d1"][..],
        &["promote", "0.1.0", "--to", "stable", "--drive", "d1"],
        &["apply", "srv", "--drive", "d1"],
        &["rebuild", "--drive", "d1"],
        &["status", "--drive", "d1"],
    ] {
        let cli = Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
            .unwrap_or_else(|e| panic!("{args:?}: {e}"));
        assert_eq!(cli.command.drive(), Some("d1"), "{args:?}");
    }
    let cli = Cli::try_parse_from(["timber", "verify", "0.1.0"]).unwrap();
    assert_eq!(cli.command.drive(), None);
}

#[test]
fn a_drive_of_no_drives_form_is_refused_naming_it_before_anything_is_read() {
    let dir = tempfile::TempDir::new().unwrap();
    let cli = Cli::try_parse_from(["timber", "status", "--drive", "a b"]).unwrap();
    match cli.command.binding(dir.path()) {
        Err(timber_seams::SeamError::Refused(r)) => {
            assert!(
                r.said.as_deref().is_some_and(|s| s.contains("a b")),
                "{r:?}"
            );
        }
        Err(other) => panic!("a drive of no drive's form answered {other:?}"),
        Ok(_) => panic!("a drive of no drive's form was bound"),
    }
    assert_eq!(
        std::fs::read_dir(dir.path()).unwrap().count(),
        0,
        "the refusal wrote in the checkout"
    );
}

#[test]
fn status_names_the_drive_its_store_and_the_stores_sync_as_text_and_json() {
    let host = Host::new();
    let mut d1 = host.binding();
    d1.drive = crate::profiles::drive_store::drive::open::drive(Some("d1"), None).unwrap();
    let (code, json) = run_over(&host, d1, &["status", "--json"]);
    assert_eq!(code, 0, "{json}");
    let json: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        (&json["drive"], &json["store"]),
        (&json!("d1"), &json!("timber_d1"))
    );
    assert_eq!(
        json["value"]["sync"]["value"]["sync"], "no_backend",
        "{json}"
    );

    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed
            .lines()
            .any(|line| line == "drive local, store timber_local: no backend"),
        "{printed}"
    );

    host.fakes
        .drive_store
        .set_sync(timber_seams::StoreSync::Cloud(timber_seams::CloudSync {
            connected: false,
            waiting: 1,
            last_error: Some(timber_seams::SyncFailure {
                words: "connection refused".into(),
                at: 1_767_225_600,
            }),
            token_refusal: None,
            push_refusal: None,
        }));
    let (_, printed) = host.run(&["status"]);
    let lines: Vec<&str> = printed.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.starts_with("drive local, store timber_local:"))
        .unwrap_or_else(|| panic!("{printed}"));
    assert_eq!(
        lines[at..at + 3],
        [
            "drive local, store timber_local: not connected, 1 event waiting to go",
            "  last failed 2026-01-01T00:00:00Z",
            "connection refused",
        ],
        "{printed}"
    );

    host.fakes.drive_store.fault(
        timber_fakes::DriveStoreOp::Sync,
        timber_fakes::Fault::Unreadable("database disk image is malformed".into()),
        timber_fakes::Times::Once,
    );
    let (code, printed) = host.run(&["status"]);
    assert_eq!(
        code, 0,
        "a sync that cannot be read took status down: {printed}"
    );
    assert!(
        printed.contains("database disk image is malformed"),
        "{printed}"
    );
}

#[test]
fn every_command_that_records_names_its_drive_last_and_in_its_json() {
    let host = Host::new();
    let (code, printed) = host.run(&["publish", "HEAD"]);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(printed.lines().last(), Some("drive local"), "{printed}");
    let (code, printed) = host.run(&["status"]);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(printed.lines().last(), Some("drive local"), "{printed}");
    let (_, json) = host.run(&["rebuild", "--json"]);
    let json: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(json["drive"], "local", "{json}");
}

// Requirement: Verify checks an export with what it is given alone

/// The key of the stage that signs the heads of the exports the tests
/// write, and a key the trusted root does not give.
const STAGE: [u8; 32] = [7; 32];
const OTHER: [u8; 32] = [9; 32];

/// The public key of `seed` in base64, as the trusted root gives it.
fn head_key(seed: [u8; 32]) -> String {
    use base64::Engine as _;
    let public = ed25519_dalek::SigningKey::from_bytes(&seed).verifying_key();
    base64::engine::general_purpose::STANDARD.encode(public.as_bytes())
}

/// The checkpoint of `origin` at `size` with `root`, signed by `seed` as
/// a C2SP signed note under the origin, as the cloud's object signs one.
fn signed_head(origin: &str, size: u64, root: [u8; 32], seed: [u8; 32]) -> String {
    use base64::Engine as _;
    let b64 = base64::engine::general_purpose::STANDARD;
    let signing = ed25519_dalek::SigningKey::from_bytes(&seed);
    let public = [&[1u8][..], signing.verifying_key().as_bytes()].concat();
    let skey = format!(
        "PRIVATE+KEY+{origin}+{:08x}+{}",
        signed_note::key_id(origin, &public),
        b64.encode([&[1u8][..], &seed[..]].concat())
    );
    let signer = signed_note::StandardSigner::new(&skey).unwrap();
    let text = format!("{origin}\n{size}\n{}\n", b64.encode(root));
    let mut note = signed_note::Note::new(text.as_bytes(), &[]).unwrap();
    note.add_sigs(&[&signer]).unwrap();
    String::from_utf8(note.to_bytes()).unwrap()
}

/// The document of `store`, of `class`, with events 1 to `events` and a
/// head at each of `heads`' sizes signed by its key, written as
/// `<store>.json` in `folder`. timber's store's events are each the start
/// of an apply, as the store writes it, which carries no claim, so no step;
/// another store's are each a note.
fn write_store(folder: &Path, store: &str, class: &str, events: u64, heads: &[(u64, [u8; 32])]) {
    use crate::profiles::drive_store::drive::events::{v1, Event as Written};
    use timber_core::export::{
        chain_of, document_text, Document, Event, HEADS_DOMAIN, TIMBER_STORE,
    };
    let written = |number: u64| -> (String, Value) {
        if class != TIMBER_STORE {
            return ("v1.Noted".into(), json!({ "n": number }));
        }
        let started = Written::from(v1::ApplyStarted {
            asked: None,
            at: "2026-12-03T12:34:56Z".into(),
            by: v1::ApplyStartedBy::Cloud,
            channel: v1::Channel("stable".into()),
            component: v1::Component("lib".into()),
            id: v1::Start("0194f3c2-7a10-7c3e-9b52-3d6f1a2b4c5d".into()),
            index: v1::Digest(Digest::of(b"an index").to_string()),
            installation: v1::Installation("production".into()),
            replaces: None,
            repository: v1::Repository("acme/app".into()),
            try_: i64::try_from(number).unwrap(),
            wait_until: "2026-12-03T12:34:56Z".into(),
        });
        (started.name().into(), started.args())
    };
    let mut document = Document {
        store: store.into(),
        class: class.into(),
        events: (1..=events)
            .map(|number| {
                let (name, args) = written(number);
                Event {
                    number,
                    parent: number - 1,
                    name,
                    args,
                    client: "c1".into(),
                    session: "s1".into(),
                }
            })
            .collect(),
        heads: Vec::new(),
        before: Vec::new(),
        consistency: Vec::new(),
        included: Vec::new(),
    };
    let roots = chain_of(&document).roots;
    let origin = document.origin(HEADS_DOMAIN);
    document.heads = heads
        .iter()
        .map(|(size, seed)| {
            let root = roots.get(size).map_or([0; 32], |root| root.0);
            signed_head(&origin, *size, root, *seed)
        })
        .collect();
    fs::write(
        folder.join(format!("{store}.json")),
        document_text(&document),
    )
    .unwrap();
}

/// A folder for an export and a trusted root that gives the stage's key.
struct Export {
    dir: TempDir,
}

impl Export {
    fn new() -> Export {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("export")).unwrap();
        fs::write(
            dir.path().join("trust.toml"),
            format!("[heads]\nkeys = [\"{}\"]\n", head_key(STAGE)),
        )
        .unwrap();
        Export { dir }
    }

    fn folder(&self) -> PathBuf {
        self.dir.path().join("export")
    }

    /// `timber verify --export <folder> --trust <file>` and `more`, over
    /// `binding`: its exit and what it printed.
    fn verify(&self, binding: &timber_seams::SeamResult<Binding>, more: &[&str]) -> (i32, String) {
        let folder = self.folder();
        let trust = self.dir.path().join("trust.toml");
        let mut args = vec![
            "timber",
            "verify",
            "--export",
            folder.to_str().unwrap(),
            "--trust",
            trust.to_str().unwrap(),
        ];
        args.extend(more);
        let cli = Cli::try_parse_from(args).unwrap();
        let mut out = Vec::new();
        let code = run(&cli, binding, self.dir.path(), &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    /// No binding, as on a host with no bindings file.
    fn unbound() -> timber_seams::SeamResult<Binding> {
        Err(timber_seams::SeamError::absent(
            &Source::host("/home/ops/.config/timber/config.toml"),
            "bindings file",
        ))
    }
}

#[test]
fn verify_export_with_no_bindings_file_answers_the_export() {
    let export = Export::new();
    write_store(&export.folder(), "flume_d1", "FlumeStore", 3, &[(3, STAGE)]);
    let folder = export.folder();
    let cli = Cli::try_parse_from([
        "timber",
        "verify",
        "--export",
        folder.to_str().unwrap(),
        "--trust",
        "trust.toml",
    ])
    .unwrap();
    // The export binds nothing, and reads no bindings file.
    match cli.command.binding(export.dir.path()) {
        Err(timber_seams::SeamError::Absent(a)) => {
            assert_eq!(
                a.what,
                "binding, since verify of an export binds nothing it is not given"
            );
        }
        Err(other) => panic!("an export's binding answered {other}"),
        Ok(_) => panic!("an export was bound"),
    }
    let (code, printed) = export.verify(&Export::unbound(), &[]);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(
        printed.lines().collect::<Vec<_>>(),
        [
            "flume_d1 (FlumeStore, flume_d1.json): holds",
            "  its steps are not checked here",
            "the export holds",
        ],
        "{printed}"
    );
}

// Requirement: Verify of an export exits by the worst of its stores

#[test]
fn verify_export_failed_head_exits_1_naming_it() {
    let export = Export::new();
    write_store(&export.folder(), "flume_d1", "FlumeStore", 3, &[(3, STAGE)]);
    write_store(
        &export.folder(),
        "timber_d1",
        "TimberStore",
        3,
        &[(3, STAGE), (2, OTHER)],
    );
    let (code, printed) = export.verify(&Export::unbound(), &[]);
    assert_eq!(code, 1, "{printed}");
    assert_eq!(
        printed.lines().collect::<Vec<_>>(),
        [
            "flume_d1 (FlumeStore, flume_d1.json): holds",
            "  its steps are not checked here",
            "timber_d1 (TimberStore, timber_d1.json): does not hold",
            "  head 2 at size 2: fails: no head key that the trusted root gives signed it",
            "the export does not hold",
        ],
        "{printed}"
    );
    // A head beyond the events with no proof is unproved, and exits 1 too.
    write_store(
        &export.folder(),
        "timber_d1",
        "TimberStore",
        3,
        &[(5, STAGE)],
    );
    let (code, printed) = export.verify(&Export::unbound(), &[]);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.contains("  head 1 at size 5: unproved: "),
        "{printed}"
    );
}

#[test]
fn verify_export_unreadable_document_exits_3_naming_it() {
    let export = Export::new();
    write_store(&export.folder(), "flume_d1", "FlumeStore", 3, &[(3, STAGE)]);
    fs::write(
        export.folder().join("boom_d1.json"),
        "{\"format\": \"boomdrive-export/1\", \"store\": \"boom_d1\"}",
    )
    .unwrap();
    let (code, printed) = export.verify(&Export::unbound(), &[]);
    assert_eq!(code, 3, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert!(
        lines[0].contains("could not read the export's document boom_d1.json"),
        "{printed}"
    );
    assert!(lines[1].contains("missing field `class`"), "{printed}");
    assert!(
        lines.contains(&"flume_d1 (FlumeStore, flume_d1.json): holds"),
        "{printed}"
    );
    // A trusted root that does not read exits 3, naming it.
    fs::write(
        export.dir.path().join("trust.toml"),
        "[heads]\nkeys = [\"AAAA\"]\n",
    )
    .unwrap();
    let (code, printed) = export.verify(&Export::unbound(), &[]);
    assert_eq!(code, 3, "{printed}");
    assert!(printed.contains("trust.toml, [heads] keys"), "{printed}");
}

// Requirement: A later format is answered as needing a newer timber

#[test]
fn verify_export_later_format_exits_3_naming_it() {
    let export = Export::new();
    write_store(&export.folder(), "flume_d1", "FlumeStore", 3, &[(3, STAGE)]);
    fs::write(
        export.folder().join("timber_d1.json"),
        r#"{"format": "boomdrive-export/2", "store": "timber_d1", "anchors": []}"#,
    )
    .unwrap();
    let (code, printed) = export.verify(&Export::unbound(), &[]);
    assert_eq!(code, 3, "{printed}");
    assert_eq!(
        printed.lines().collect::<Vec<_>>(),
        [
            "flume_d1 (FlumeStore, flume_d1.json): holds",
            "  its steps are not checked here",
            "the host (timber_d1.json) could not read the export's document timber_d1.json",
            "its format is `boomdrive-export/2`, and this timber reads `boomdrive-export/1`: \
             check the export with a newer timber",
            "the export does not hold",
        ],
        "{printed}"
    );
}

// Requirement: The answer names a document by its file name

#[test]
fn verify_export_names_a_document_by_its_file_name() {
    let export = Export::new();
    write_store(&export.folder(), "flume_d1", "FlumeStore", 3, &[(3, STAGE)]);
    fs::write(export.folder().join("timber_d1.json"), "no JSON").unwrap();
    let (code, printed) = export.verify(&Export::unbound(), &["--json"]);
    assert_eq!(code, 3, "{printed}");
    let json: Value = serde_json::from_str(&printed).unwrap();
    let unread = &json["value"]["stores"][1];
    assert_eq!(unread["error"]["kind"], "unreadable", "{json}");
    assert_eq!(
        unread["error"]["source"],
        json!({ "seam": "host", "profile": "timber_d1.json" }),
        "{json}"
    );
    assert_eq!(
        unread["error"]["what"], "the export's document timber_d1.json",
        "{json}"
    );
    assert_eq!(
        json["value"]["stores"][0]["value"]["file"], "flume_d1.json",
        "{json}"
    );
    // No part of the answer names the folder that the binary read.
    let folder = export.dir.path().display().to_string();
    assert!(!printed.contains(&folder), "{printed}");
}

// Requirement: Both builds are held to the example exports

/// The example exports the binary answers as the module does: each but
/// `sigstore-in-files`, whose `[sigstore]` names files that the module
/// reads none of and the binary reads.
fn example_exports() -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../timber-verify/tests/exports");
    let mut cases: Vec<PathBuf> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|case| case.is_dir() && !case.ends_with("sigstore-in-files"))
        .collect();
    cases.sort();
    cases
}

#[test]
fn verify_export_prints_each_examples_answer() {
    let cases = example_exports();
    assert!(cases.len() > 1, "{cases:?}");
    for case in cases {
        let (export, trust) = (case.join("export"), case.join("trust.toml"));
        let cli = Cli::try_parse_from([
            "timber",
            "verify",
            "--export",
            export.to_str().unwrap(),
            "--trust",
            trust.to_str().unwrap(),
            "--json",
        ])
        .unwrap();
        let mut out = Vec::new();
        run(&cli, &Export::unbound(), &case, &mut out);
        let printed = String::from_utf8(out).unwrap();
        let written = fs::read_to_string(case.join("answer.json")).unwrap();
        let differ = printed
            .lines()
            .zip(written.lines())
            .position(|(ours, theirs)| ours != theirs);
        assert!(
            printed == written,
            "{}: line {}: printed {:?}, written {:?}",
            case.display(),
            differ.unwrap_or(printed.lines().count().min(written.lines().count())) + 1,
            differ.map(|n| printed.lines().nth(n)),
            differ.map(|n| written.lines().nth(n)),
        );
    }
}

#[test]
fn verify_export_empty_folder_exits_4() {
    let export = Export::new();
    fs::write(export.folder().join("notes.txt"), "no document").unwrap();
    let (code, printed) = export.verify(&Export::unbound(), &[]);
    assert_eq!(code, 4, "{printed}");
    assert!(
        printed.contains(&format!(
            "holds no document of the export {}",
            export.folder().display()
        )),
        "{printed}"
    );
    fs::remove_dir_all(export.folder()).unwrap();
    let (code, printed) = export.verify(&Export::unbound(), &[]);
    assert_eq!(code, 4, "{printed}");
}

#[test]
fn verify_export_that_holds_exits_0_and_prints_its_json() {
    let export = Export::new();
    write_store(
        &export.folder(),
        "timber_d1",
        "TimberStore",
        4,
        &[(2, STAGE), (4, STAGE)],
    );
    write_store(&export.folder(), "flume_d1", "FlumeStore", 1, &[(1, STAGE)]);
    let (code, printed) = export.verify(&Export::unbound(), &["--json"]);
    assert_eq!(code, 0, "{printed}");
    let json: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(json["answer"], "ok", "{json}");
    assert_eq!(json["value"]["holds"], true, "{json}");
    let stores = json["value"]["stores"].as_array().unwrap();
    let named: Vec<(&Value, &Value)> = stores
        .iter()
        .map(|s| (&s["value"]["store"], &s["value"]["holds"]))
        .collect();
    assert_eq!(
        named,
        [
            (&json!("flume_d1"), &json!(true)),
            (&json!("timber_d1"), &json!(true))
        ],
        "{json}"
    );
    assert_eq!(stores[0]["value"]["steps"], "not_checked_here", "{json}");
    assert_eq!(
        stores[1]["value"]["steps"],
        json!({"checked": []}),
        "{json}"
    );
    assert_eq!(stores[1]["value"]["heads"][1]["size"], 4, "{json}");
    assert_eq!(stores[1]["value"]["heads"][1]["answer"], "holds", "{json}");
}

// Requirement: Policy shows the counted approvers and each change that
// waits

/// `alice`, listed as `sha256:a11c…` under `acme`, who may claim a promotion.
pub(super) fn alice() -> NamedSigner {
    NamedSigner {
        id: SignerId::new("alice"),
        verified_by: "sha256:a11c06c97f0e00af1a1fc3328fa763a9269723c8db8fac4f93af71db186d6e90@acme"
            .into(),
        kinds: vec![ClaimKind::Promotion],
        checks: vec![],
        root: Some(acme()),
        installations: None,
        machines: None,
    }
}

/// `stable`, promoted by `main` and signed for a person by `chuck` at the
/// host's head, the repository's first policy; then a commit, landed,
/// letting `alice` claim a promotion too, so adding her to who signs a
/// person's move, with no signed policy over it. The new
/// head, and what a signature over it is about.
pub(super) fn alice_waits(host: &Host) -> (Revision, timber_seams::SignedOver) {
    let stable = channel_policy(host, "stable", None, &["main"], &[]);
    let Required::Channel {
        claims,
        promotes_from,
        promoted_by,
        ..
    } = timber_seams::Policy::policy_for(
        &host.fakes.policy,
        &host.head,
        &Audience::Channel(stable.clone()),
    )
    .unwrap()
    else {
        unreachable!("stable's policy is a channel's")
    };
    host.fakes.policy.require(
        Audience::Channel(stable.clone()),
        Required::Channel {
            claims: claims.clone(),
            promotes_from: promotes_from.clone(),
            promoted_by: promoted_by.clone(),
            approvers: Approvers::NoneNamed(vec![chuck()]),
        },
    );
    let named = vec![chuck(), alice()];
    fs::write(host.repo.join("site/index.html"), "<p>alice too</p>").unwrap();
    let head = host.commit_all("chore: alice approves stable");
    host.fakes.landing.land(&Branch::new("main"), &head);
    host.fakes.policy.first_policy(&host.head);
    host.fakes.policy.require_at(
        &head,
        Audience::Channel(stable),
        Required::Channel {
            claims,
            promotes_from,
            promoted_by,
            approvers: Approvers::NoneNamed(named.clone()),
        },
    );
    let over = timber_seams::SignedOver {
        policy: Digest::of(b"the policy file with alice"),
        roots: vec![],
        members: named,
    };
    host.fakes.policy.signs_over(&head, over.clone());
    (head, over)
}

/// `timber policy` on a host whose binding names a store and a signer
/// asks the store nothing, signs nothing, writes nothing to the drive store,
/// and exits 0.
#[test]
fn policy_asks_the_store_nothing_signs_nothing_and_writes_nothing() {
    let host = Host::new();
    alice_waits(&host);
    let (code, printed) = host.run(&["policy"]);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(host.fakes.store.calls().len(), 0, "the store was asked");
    assert!(
        host.fakes
            .signer
            .calls()
            .iter()
            .all(|c| c.op != timber_fakes::SignerOp::Sign),
        "the signer signed"
    );
    assert!(
        host.fakes.drive_store.calls().iter().all(|c| !matches!(
            c.op,
            timber_fakes::DriveStoreOp::Record | timber_fakes::DriveStoreOp::Append
        )),
        "the drive store was written"
    );
}

/// The change adding `alice` waits: `stable` is signed for a person by
/// each member that may claim a promotion, `chuck` alone as counted, and
/// beneath the channels the change is
/// shown at the head with the policy's digest, `alice` added and `chuck`
/// as who may sign it; its JSON is the core's answer, the statement to
/// sign among it.
#[test]
fn policy_shows_the_counted_approvers_and_the_change_that_waits() {
    let host = Host::new();
    let (head, over) = alice_waits(&host);
    let (lines, json) = policy_lines(&host);
    let printed = lines.join("\n");
    let stable = lines
        .iter()
        .position(|l| l == "  stable, manual")
        .unwrap_or_else(|| panic!("no stable: {printed}"));
    assert_eq!(
        lines[stable + 3],
        "    signed for a person by any member that may claim a promotion",
        "{printed}"
    );
    let waits = lines
        .iter()
        .position(|l| *l == format!("changes that wait at {head}, the policy {}", over.policy))
        .unwrap_or_else(|| panic!("no change that waits: {printed}"));
    assert_eq!(
        lines[waits + 1],
        "  stable adds alice; signed by one of chuck",
        "{printed}"
    );

    let stable = json["value"]["channels"]["value"]["in_force"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["channel"]["name"] == "stable")
        .unwrap()
        .clone();
    let statement = &stable["counted"]["value"]["waits"]["statement"];
    assert_eq!(statement["payload_type"], timber_seams::IN_TOTO, "{json}");
    let payload: Value = serde_json::from_str(statement["payload"].as_str().unwrap()).unwrap();
    assert_eq!(
        payload["predicateType"], "https://timber.dev/claim/policy_change/v1",
        "{json}"
    );
    assert_eq!(payload["predicate"]["revision"], head.as_str(), "{json}");
}

/// The drive store answers the signed policies as last read: `timber policy`
/// shows each channel's counted approvers as read, says when they were
/// last read with the drive store's words, and exits 0.
#[test]
fn policy_shows_the_signed_policies_as_last_read_and_exits_0() {
    let host = Host::new();
    alice_waits(&host);
    host.fakes.drive_store.read().unwrap();
    host.fakes
        .drive_store
        .unreachable("the drive's sync is not connected");
    let (code, printed) = host.run(&["policy"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    let read = lines
        .iter()
        .position(|l| {
            *l == format!(
                "signed policies as last read {}",
                crate::render::utc(timber_fakes::NOW)
            )
        })
        .unwrap_or_else(|| panic!("the signed policies are not shown as last read: {printed}"));
    assert_eq!(lines[read + 1], "  the drive's sync is not connected");
    assert!(
        lines.contains(&"    signed for a person by any member that may claim a promotion"),
        "{printed}"
    );
}

/// Where the head's approvers of each channel are its counted ones, no
/// change that waits is shown.
#[test]
fn policy_shows_no_change_where_nothing_waits() {
    let host = Host::new();
    channel_policy(&host, "stable", None, &["main"], &["chuck"]);
    host.fakes.policy.first_policy(&host.head);
    let (lines, json) = policy_lines(&host);
    assert!(
        lines.iter().all(|l| !l.starts_with("changes that wait")),
        "{lines:?}"
    );
    let stable = json["value"]["channels"]["value"]["in_force"][0].clone();
    assert!(stable["counted"]["value"].get("waits").is_none(), "{json}");
}

// Requirement: A person's move is asked and recorded through the counted
// approvers

/// The host's head published as 0.1.0 and a second revision as 0.2.0, as
/// [`promotable`] makes them; the host's head the first policy, `stable`
/// signed for a person by `chuck`, and the second adding `alice` with no
/// signed policy over it. The second revision.
pub(super) fn promotable_while_alice_waits(host: &Host) -> Revision {
    let second = grown(host);
    promotable(host, &host.fakes, &second);
    let Required::Channel {
        claims,
        promotes_from,
        promoted_by,
        ..
    } = timber_seams::Policy::policy_for(&host.fakes.policy, &second, &Audience::Channel(stable()))
        .unwrap()
    else {
        unreachable!("stable's policy is a channel's")
    };
    host.fakes.policy.first_policy(&host.head);
    host.fakes.policy.require_at(
        &second,
        Audience::Channel(stable()),
        Required::Channel {
            claims,
            promotes_from,
            promoted_by,
            approvers: Approvers::NoneNamed(vec![chuck(), alice()]),
        },
    );
    second
}

// Requirement: Init actions writes the workflow from the checkout's
// policy

/// The workflow's path in `host`'s checkout.
fn workflow(host: &Host) -> PathBuf {
    host.repo.join(".github/workflows/timber.yml")
}

/// The workflow that GitHub's profile makes over `host`'s fakes for pushes
/// of main.
fn made_workflow(host: &Host) -> String {
    crate::profiles::workflow::github::workflow(&host.fakes.seams(), &Branch::new("main"))
        .unwrap()
        .text
}

/// One step of the repository's own, its action at a full commit.
const OWN_STEP: &str = "      - uses: 1password/load-secrets-action@8d0f2d5c1b7e4a6f9c3b2a1d0e9f8a7b6c5d4e3f # v2\n        with:\n          export-env: true\n";

/// The installation `name` of the one component, run by
/// `github-actions`, its target the profile `profile` with `settings`.
fn in_ci(name: &str, profile: &str, settings: Value) -> DeclaredInstallation {
    DeclaredInstallation {
        name: InstallationName::new(name),
        channel: ChannelId::new(None, ChannelName::new("stable")),
        waits: false,
        approvers: vec![],
        target: Some(TargetTable {
            profile: TargetProfile::new(profile),
            settings,
            definition: None,
        }),
        applied_by: Some(AppliedBy::Ci("github-actions".into())),
        setup: vec![],
        address: None,
        agents: AgentRules::default(),
    }
}

/// `installation` declared by the policy in `host`'s checkout, which no
/// revision declares.
fn in_checkout(host: &Host, installation: DeclaredInstallation) {
    host.fakes
        .policy
        .in_checkout(|checkout| checkout.installations.push(installation));
}

/// The pattern `alpha/*`, moved by each `bolt/*`, declared by the policy
/// in `host`'s checkout, which no revision declares.
fn with_alpha(host: &Host) {
    host.fakes.policy.in_checkout(|checkout| {
        checkout.patterns.push(timber_seams::ChannelPattern {
            component: None,
            name: "alpha/*".into(),
            branches: timber_seams::BranchPattern::new("bolt/*"),
        })
    });
}

/// `host`, whose checkout's policy declares `cache-darwin`, run by `github-actions`,
/// its Nix cache target naming the credential `CACHIX_BOOMDRIVE` in its
/// `credentials`, for `CACHIX_AUTH_TOKEN`.
fn with_cache_darwin(host: &mut Host) {
    let target = host.fakes.target(&TargetProfile::new("nix_cache"));
    target.credentials(&InstallationName::new("cache-darwin"), ["CACHIX_BOOMDRIVE"]);
    in_checkout(
        host,
        in_ci(
            "cache-darwin",
            "nix_cache",
            json!({
                "cachix": "boomdrive",
                "build": "packages",
                "list": "set-aarch64-darwin",
                "credentials": { "CACHIX_AUTH_TOKEN": "CACHIX_BOOMDRIVE" },
            }),
        ),
    );
}

#[test]
fn init_actions_no_workflow_yet() {
    let host = Host::new();
    assert!(!host.repo.join(".github").exists());
    let (code, printed) = host.run(&["init", "actions"]);
    assert_eq!(code, 0, "{printed}");
    let written = fs::read_to_string(workflow(&host)).unwrap();
    assert_eq!(written, made_workflow(&host));
    for line in [
        "      name: ${{ inputs.environment && format('{0}-{1}', inputs.component || 'repository', inputs.environment) || '' }}", // boom: allow environment
        "      SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }}",
    ] {
        assert!(written.lines().any(|l| l == line), "{line} is not in\n{written}");
    }
    assert_eq!(
        printed,
        "wrote .github/workflows/timber.yml: from the policy in this checkout\n"
    );
}

/// `main`'s head is a commit that it has not landed: the workflow is
/// written all the same, and the landing is asked nothing.
#[test]
fn init_actions_a_head_not_landed() {
    let host = Host::new();
    fs::write(host.repo.join("site/index.html"), "<p>again</p>").unwrap();
    host.commit_all("feat: the site again");
    let landing = host.fakes.landing.calls().len();
    let (code, printed) = host.run(&["init", "actions"]);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(
        fs::read_to_string(workflow(&host)).unwrap(),
        made_workflow(&host)
    );
    assert_eq!(
        host.fakes.landing.calls().len(),
        landing,
        "the landing was asked"
    );
}

/// The checkout's policy declares a channel pattern that no landed
/// revision does: the workflow names its branches, and `timber policy`,
/// which reads the landed policy, does not name it.
#[test]
fn init_actions_a_policy_edited_and_not_landed() {
    let host = Host::new();
    with_alpha(&host);
    let (code, printed) = host.run(&["init", "actions"]);
    assert_eq!(code, 0, "{printed}");
    let written = fs::read_to_string(workflow(&host)).unwrap();
    assert!(
        written
            .lines()
            .any(|l| l == "    branches: [main, 'bolt/**']"),
        "{written}"
    );
    let (code, printed) = host.run(&["policy"]);
    assert_eq!(code, 0, "{printed}");
    assert!(!printed.contains("alpha"), "{printed}");
}

/// `--branch` names the branch whose pushes the workflow runs on, here
/// one that the repository does not hold.
#[test]
fn init_actions_another_branch() {
    let host = Host::new();
    let (code, printed) = host.run(&["init", "actions", "--branch", "trunk"]);
    assert_eq!(code, 0, "{printed}");
    let written = fs::read_to_string(workflow(&host)).unwrap();
    assert!(
        written.lines().any(|l| l == "    branches: [trunk]"),
        "{written}"
    );
}

/// A bare repository has no working tree, which is the answer before the
/// policy is asked, and never a policy that declares nothing.
#[test]
fn init_actions_a_bare_repository() {
    let host = Host::new();
    let cli = Cli::try_parse_from(["timber", "init", "actions"]).unwrap();
    let mut out = Vec::new();
    let bare = host.root().join("shared.git");
    let code = run(&cli, &Ok(host.binding()), &bare, &mut out);
    let printed = String::from_utf8(out).unwrap();
    assert_eq!(code, 4, "{printed}");
    assert!(printed.contains("working tree"), "{printed}");
    assert!(
        host.fakes.policy.calls().is_empty(),
        "the policy was asked with no checkout"
    );
}

// Requirement: Init actions names what each installation's store holds

#[test]
fn init_actions_the_caches_credential_named() {
    let mut host = Host::new();
    with_cache_darwin(&mut host);
    let (code, printed) = host.run(&["init", "actions"]);
    assert_eq!(code, 0, "{printed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines[1..],
        ["  cache-darwin: its place, which its SECRETSPEC_PROVIDER names, holds CACHIX_BOOMDRIVE"],
        "{printed}"
    );
    let written = fs::read_to_string(workflow(&host)).unwrap();
    assert!(
        !written.contains("CACHIX_BOOMDRIVE") && !written.contains("cache-darwin"),
        "{written}"
    );
}

// Requirement: Init actions leaves a workflow as timber writes it

#[test]
fn init_actions_run_again_on_the_same_policy() {
    let host = Host::new();
    assert_eq!(host.run(&["init", "actions"]).0, 0);
    let first = fs::read(workflow(&host)).unwrap();
    for args in [&["init", "actions"][..], &["init", "actions", "--force"]] {
        let (code, printed) = host.run(args);
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed
                .starts_with(".github/workflows/timber.yml is as timber writes it, left as it is:"),
            "{printed}"
        );
        assert_eq!(fs::read(workflow(&host)).unwrap(), first);
    }
}

// Requirement: Init actions leaves a workflow that differs, unless forced

#[test]
fn init_actions_a_workflow_kept_by_hand() {
    let host = Host::new();
    let by_hand = "name: release\non: push\njobs: {}\n";
    fs::create_dir_all(host.repo.join(".github/workflows")).unwrap();
    fs::write(workflow(&host), by_hand).unwrap();
    let (code, printed) = host.run(&["init", "actions"]);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.starts_with(
            "left .github/workflows/timber.yml as it is: line 1 holds \"name: release\", where timber writes"
        ),
        "{printed}"
    );
    assert!(
        printed.contains("timber init actions --force writes timber's file in its place"),
        "{printed}"
    );
    assert_eq!(fs::read_to_string(workflow(&host)).unwrap(), by_hand);
}

#[test]
fn init_actions_a_rewrite_after_the_policy_changes() {
    let host = Host::new();
    assert_eq!(host.run(&["init", "actions"]).0, 0);
    let first = fs::read_to_string(workflow(&host)).unwrap();
    let line = first
        .lines()
        .position(|l| l == "    branches: [main]")
        .expect("the push's branches")
        + 1;
    with_alpha(&host);
    let (code, printed) = host.run(&["init", "actions"]);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.starts_with(&format!(
            "left .github/workflows/timber.yml as it is: line {line} holds \"    branches: [main]\", where timber writes \"    branches: [main, 'bolt/**']\""
        )),
        "{printed}"
    );
    assert_eq!(fs::read_to_string(workflow(&host)).unwrap(), first);
    let (code, printed) = host.run(&["init", "actions", "--force"]);
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed.starts_with("wrote .github/workflows/timber.yml: from the policy"),
        "{printed}"
    );
    let rewritten = fs::read_to_string(workflow(&host)).unwrap();
    assert!(
        rewritten
            .lines()
            .any(|l| l == "    branches: [main, 'bolt/**']"),
        "{rewritten}"
    );
    assert_eq!(rewritten, made_workflow(&host));
}

#[test]
fn init_actions_a_file_with_a_step_of_its_own() {
    let host = Host::new();
    assert_eq!(host.run(&["init", "actions"]).0, 0);
    let written = fs::read_to_string(workflow(&host)).unwrap();
    let own = written.replacen("    steps:\n", &format!("    steps:\n{OWN_STEP}"), 1);
    fs::write(workflow(&host), &own).unwrap();
    let line = own
        .lines()
        .position(|l| l == OWN_STEP.lines().next().unwrap())
        .unwrap()
        + 1;
    let (code, printed) = host.run(&["init", "actions"]);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.starts_with(&format!(
            "left .github/workflows/timber.yml as it is: line {line} holds \"      - uses: 1password/load-secrets-action@"
        )),
        "{printed}"
    );
    assert_eq!(fs::read_to_string(workflow(&host)).unwrap(), own);
    let (code, printed) = host.run(&["init", "actions", "--force"]);
    assert_eq!(code, 0, "{printed}");
    let rewritten = fs::read_to_string(workflow(&host)).unwrap();
    assert_eq!(rewritten, written);
    let steps: Vec<&str> = rewritten
        .lines()
        .skip_while(|l| *l != "    steps:")
        .skip(1)
        .filter(|l| l.starts_with("      - "))
        .collect();
    assert_eq!(steps, ["      - uses: boomdrivedev/timber-action@v1"]);
}

// Requirement: Init actions writes nothing where an answer it needs is
// missing

#[test]
fn init_actions_a_target_that_cannot_read_its_settings() {
    let mut host = Host::new();
    let target = host.fakes.target(&TargetProfile::new("github_release"));
    target.reads(["credential", "files"]);
    in_checkout(
        &host,
        in_ci(
            "github",
            "github_release",
            json!({ "credential": "GH_RELEASE", "files": [], "token": "ghp_abc" }),
        ),
    );
    let (code, printed) = host.run(&["init", "actions"]);
    assert_eq!(code, 3, "{printed}");
    assert!(
        printed.contains("github") && printed.contains("token"),
        "{printed}"
    );
    assert!(!printed.contains("ghp_abc"), "{printed}");
    assert!(!workflow(&host).exists());
}

#[test]
fn init_actions_a_target_profile_not_bound() {
    let host = Host::new();
    in_checkout(&host, in_ci("github", "nowhere", json!({})));
    let (code, printed) = host.run(&["init", "actions"]);
    assert_eq!(code, 4, "{printed}");
    assert!(printed.contains("target profile nowhere"), "{printed}");
    assert!(!workflow(&host).exists());
}

/// The checkout's policy cannot be read: the answer is the policy's own
/// words, and nothing is written.
#[test]
fn init_actions_a_policy_file_that_cannot_be_read() {
    let host = Host::new();
    host.fakes.policy.fault(
        PolicyOp::Workflow,
        Fault::Unreadable("expected `]`".into()),
        Times::Once,
    );
    let (code, printed) = host.run(&["init", "actions"]);
    assert_eq!(code, 3, "{printed}");
    assert!(printed.contains("expected `]`"), "{printed}");
    assert!(!workflow(&host).exists());
}

// Requirement: Init actions' answer is readable by a program

#[test]
fn init_actions_a_written_file_as_json() {
    let mut host = Host::new();
    with_cache_darwin(&mut host);
    let (code, printed) = host.run(&["init", "actions", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(printed["answer"], "ok", "{printed}");
    assert_eq!(
        (&printed["value"]["path"], &printed["value"]["written"]),
        (&json!(".github/workflows/timber.yml"), &json!(true)),
        "{printed}"
    );
    assert_eq!(printed["value"]["branch"], "main", "{printed}");
    assert!(printed["value"].get("revision").is_none(), "{printed}");
    assert_eq!(
        printed["value"]["installations"],
        json!([{
            "component": null,
            "name": "cache-darwin",
            "credentials": ["CACHIX_BOOMDRIVE"],
            "job_token": [],
        }]),
        "{printed}"
    );
}

#[test]
fn init_actions_a_file_left_as_json() {
    let host = Host::new();
    assert_eq!(host.run(&["init", "actions"]).0, 0);
    let written = fs::read_to_string(workflow(&host)).unwrap();
    let mut lines: Vec<&str> = written.lines().collect();
    let wants = lines[2].to_string();
    lines[2] = "# a line of the repository's own";
    fs::write(workflow(&host), lines.join("\n") + "\n").unwrap();
    let (code, printed) = host.run(&["init", "actions", "--json"]);
    assert_eq!(code, 1, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(printed["error"]["kind"], "refused", "{printed}");
    assert_eq!(
        printed["error"]["left"],
        json!({
            "path": ".github/workflows/timber.yml",
            "line": 3,
            "holds": "# a line of the repository's own",
            "timber_writes": wants,
        }),
        "{printed}"
    );
    assert!(printed.get("left").is_none(), "{printed}");
    assert_eq!(
        printed["error"]["next"],
        json!(["timber init actions --force"])
    );
    let message = printed["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with("left .github/workflows/timber.yml as it is: "),
        "{printed}"
    );
}

/// The command in `next`, run as it is given, writes the file of the branch
/// asked for, and the text names that command too.
#[test]
fn error_form_a_file_left_names_the_command_that_writes_its_branch() {
    for (branch, command) in [
        ("main", "timber init actions --force"),
        ("trunk", "timber init actions --branch=trunk --force"),
        ("-x", "timber init actions --branch=-x --force"),
        ("--force", "timber init actions --branch=--force --force"),
        (
            "two words",
            "timber init actions --branch='two words' --force",
        ),
        (
            "release/o'brien",
            "timber init actions --branch=\"release/o'brien\" --force",
        ),
    ] {
        let named = format!("--branch={branch}");
        let asked = ["init", "actions", &named];
        let host = Host::new();
        assert_eq!(host.run(&asked).0, 0);
        let wanted = fs::read_to_string(workflow(&host)).unwrap();
        fs::write(workflow(&host), "name: release\n").unwrap();

        let (code, said) = host.run(&asked);
        assert_eq!(code, 1, "{said}");
        let (code, printed) = host.run(&[&asked[..], &["--json"]].concat());
        assert_eq!(code, 1, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        let next = printed["error"]["next"].as_array().unwrap();
        assert_eq!(next.len(), 1, "{printed}");
        let next = next[0].as_str().unwrap();
        assert_eq!(next, command);
        for words in [&said, printed["error"]["message"].as_str().unwrap()] {
            assert!(words.contains(&format!("; {next} writes")), "{words}");
        }

        let typed = shlex::split(next).unwrap();
        assert_eq!(typed[0], "timber", "{next}");
        let typed: Vec<&str> = typed[1..].iter().map(String::as_str).collect();
        let (code, written) = host.run(&typed);
        assert_eq!(code, 0, "{written}");
        assert_eq!(
            fs::read_to_string(workflow(&host)).unwrap(),
            wanted,
            "{next}"
        );
    }
}

// Requirement: Init sets up each installation

/// Every file under `at`, with its bytes, git's own folder left out.
fn working_tree(at: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    for entry in fs::read_dir(at).unwrap() {
        let path = entry.unwrap().path();
        if path.ends_with(".git") {
            continue;
        }
        if path.is_dir() {
            files.extend(working_tree(&path));
        } else {
            let bytes = fs::read(&path).unwrap();
            files.push((path, bytes));
        }
    }
    files.sort();
    files
}

#[test]
fn init_with_no_installation_says_so() {
    let host = Host::new();
    let before = working_tree(&host.repo);
    let (code, printed) = host.run(&["init"]);
    assert_eq!(code, 0, "{printed}");
    assert_eq!(
        printed,
        format!(
            "from the policy at main's landed head, {}\nthe policy declares no installation\n",
            host.head
        )
    );
    assert_eq!(working_tree(&host.repo), before);

    let (code, printed) = host.run(&["init", "--drive", "d1", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(printed["answer"], "ok", "{printed}");
    assert_eq!(printed["value"]["branch"], "main", "{printed}");
    assert_eq!(printed["value"]["installations"], json!([]), "{printed}");
}

#[test]
fn init_takes_no_flag_of_the_setup_before_a_subcommand() {
    for flags in [&["--drive", "d1"][..], &["--branch", "main"], &["--json"]] {
        let args = [&["timber", "init"], flags, &["actions"]].concat();
        let refused = Cli::try_parse_from(&args).expect_err("the flag was taken");
        assert_eq!(refused.exit_code(), 2, "{args:?}: {refused}");
    }
    let cli = Cli::try_parse_from(["timber", "init", "--drive", "d1"]).unwrap();
    assert_eq!(cli.command.drive(), Some("d1"));
}

#[test]
fn init_a_head_not_landed() {
    let host = Host::new();
    fs::write(host.repo.join("site/index.html"), "<p>again</p>").unwrap();
    let unlanded = host.commit_all("feat: the site again");
    let (code, printed) = host.run(&["init"]);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.contains("main") && printed.contains(unlanded.as_str()),
        "{printed}"
    );
    assert!(
        host.fakes.policy.calls().is_empty(),
        "the policy was asked of a head not landed"
    );
}

#[test]
fn inits_help_says_what_it_does_and_names_no_provider() {
    use clap::CommandFactory;
    let mut cli = Cli::command();
    let init = cli.find_subcommand_mut("init").unwrap();
    let help = init.render_long_help().to_string();
    let words = help.split_whitespace().collect::<Vec<_>>().join(" ");
    for named in ["[secrets]", "sign-in", "TIMBER_DRIVE", "--json", "--branch"] {
        assert!(words.contains(named), "{named} is not in\n{help}");
    }
    let lower = words.to_lowercase();
    for provider in [
        "1password",
        "onepassword",
        "bitwarden",
        "vault",
        "aws",
        "keychain",
    ] {
        assert!(!lower.contains(provider), "{provider} is in\n{help}");
    }
}

/// `args` asked in a repository whose remote is GitHub's and whose policy
/// answers that it cannot be read, in its own words: the exit code and
/// what it printed.
pub(super) fn over_an_unreadable_policy(args: &[&str]) -> (i32, String) {
    let host = Host::new();
    let repo = git2::Repository::open(&host.repo).unwrap();
    repo.remote_set_url("origin", "https://github.com/Acme/shop.git")
        .unwrap();
    let words = "the policy's own words".to_string();
    host.fakes.policy.fault(
        PolicyOp::Installations,
        Fault::Unreadable(words),
        Times::UntilHealed,
    );
    host.run(args)
}

// Requirement: A release's table is an installation of its component

/// The policy file of `cli`, whose release `github` makes from `beta`.
const RELEASED: &str = "\
[[component]]
name = \"cli\"
outputs = [\"site\"]
paths = [\"site/**\"]
prefix = \"cli-v\"
projections = { site = \"file\" }

[signers.host]
workflow = \"https://github.com/acme/cli/.github/workflows/timber.yml\"
kinds = [\"provenance\", \"promotion\", \"report\"]

[acceptance]
require = []

[integrations.github.releases.cli]
channel = \"beta\"
files = [\"site\"]
";

/// `args` over `host`'s fakes, the policy read from the file at the landed
/// head: the answer's document, its exit 0.
fn over_the_file(host: &Host, args: &[&str]) -> Value {
    let mut binding = host.binding();
    binding.seams.policy = Box::new(crate::profiles::policy::file::PolicyFile::new(&host.repo));
    let (code, printed) = run_over(host, binding, args);
    assert_eq!(code, 0, "{args:?}: {printed}");
    serde_json::from_str(&printed).unwrap()
}

/// `cli` 0.1.0 published, and `beta` moved to it, over the policy file
/// [`RELEASED`]; and the target that makes GitHub's releases, which finds the
/// job's token.
fn released(host: &mut Host) -> FakeTarget {
    fs::write(host.repo.join(".config/timber.toml"), RELEASED).unwrap();
    host.head = host.commit_all("feat: the site is released");
    host.fakes = fakes_at(&host.head);
    host.fakes.projection(&Ecosystem::new("file"));
    let target = host.fakes.target(&TargetProfile::new("github_release"));
    target.names_credential_in("credential");
    let job = timber_seams::AppliedBy::Ci("github-actions".into());
    target.fills(job.clone(), "credential", "TIMBER_GITHUB_TOKEN");
    target.credentials_given_by(job);
    target.names_outputs("files", false);
    target.at(CONVERGED);
    host.fakes.credentials.holds(
        &timber_seams::CredentialName::of("TIMBER_GITHUB_TOKEN").unwrap(),
        "the-jobs-token",
        "hmac-sha256:none",
    );
    in_mains_job(host);
    over_the_file(host, &["publish", "HEAD", "--json"]);
    over_the_file(host, &["follow", "0.1.0", "--component", "cli", "--json"]);
    target
}

/// `timber status` lists a release as it lists an installation, with what
/// runs it.
#[test]
fn integration_release_is_listed_by_status_with_what_runs_it() {
    let mut host = Host::new();
    released(&mut host);
    let status = over_the_file(&host, &["status", "--json"]);
    let listed = &status["value"]["installations"]["value"]["installations"];
    assert_eq!(listed.as_array().map(Vec::len), Some(1), "{status}");
    let github = &listed[0];
    assert_eq!(github["installation"], "github", "{status}");
    assert_eq!(github["component"], "cli", "{status}");
    assert_eq!(
        github["applied_by"],
        json!({ "ci": "github-actions" }),
        "{status}"
    );
}

/// `timber apply` applies it and signs its report, and a second one asks the
/// target again what it runs.
#[test]
fn integration_release_is_applied_and_asked_again() {
    let mut host = Host::new();
    let target = released(&mut host);
    let asked = |op| target.calls().iter().filter(|c| c.op == op).count();
    let apply = ["apply", "github", "--component", "cli", "--json"];
    let first = over_the_file(&host, &apply);
    assert_eq!(first["value"]["applied"], true, "{first}");
    assert_eq!(first["value"]["report"]["answer"], "ok", "{first}");
    let current = asked(TargetOp::Current);
    let again = over_the_file(&host, &apply);
    assert_eq!(again["value"]["applied"], false, "{again}");
    assert!(asked(TargetOp::Current) > current, "it was not asked again");
    assert_eq!(asked(TargetOp::Apply), 1);
}
