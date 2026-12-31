use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use serde_json::{json, Value};
use tempfile::TempDir;
use timber_conformance::seams::target::{self, TargetRig};
use timber_conformance::Rig;
use timber_fakes::{FakeStore, OneStore};
use timber_seams::{
    Artifact, ArtifactMeta, ChannelId, ChannelName, ComponentName, Ecosystem, EcosystemName,
    Envelope, Given, Held, InstallationName, Manifest, Name, OutputName, Put, Version,
};

use super::scripted::{Asked, Scripted, BEFORE, CLOCK};
use super::*;
use crate::profiles::run::stand_in::StandIn;
use crate::profiles::run::Call;

const VERSION: &str = "0.4.0";
const COMPONENT: &str = "swancloud-srv";
const MACHINE: &str = "swancloud-srv";

/// The one commit the checkout holds.
const COMMIT: &str = "4f2a9c1d8e0b7a6c5f4e3d2c1b0a998877665544";

/// The machine's closure root, under this host's store directory.
fn root() -> String {
    format!(
        "{}/0c7yzjm6jy3dxfyb8zd6x0fv1r6l1sbm-nixos-system-swancloud-srv-25.05",
        nix_closure::store_dir()
    )
}

/// Another closure's root.
fn other_root() -> String {
    format!(
        "{}/9kn2wd8q1ycx0l6hzm4fjrb3gv5sap7i-nixos-system-swancloud-srv-25.05",
        nix_closure::store_dir()
    )
}

fn closure_of(roots: &[String]) -> String {
    let mut text = roots.join("\n");
    text.push('\n');
    text
}

fn repository() -> RepositoryName {
    RepositoryName {
        owner: "afterthought".into(),
        name: "swancloud".into(),
    }
}

fn installation(name: &str, settings: Value) -> Installation {
    Installation {
        name: InstallationName::new(name),
        channel: ChannelId::new(
            Some(ComponentName::new(COMPONENT)),
            ChannelName::new("stable"),
        ),
        waits: true,
        settings,
    }
}

fn srv() -> Installation {
    installation("srv", json!({ "machine": MACHINE, "closure": COMPONENT }))
}

fn marker_of(installation: &Installation) -> MarkerPath {
    MarkerPath::of(&repository(), installation, &ClanPush::source()).unwrap()
}

/// git played by a stand-in for the checkout at `checkout`, which holds
/// the one commit [`COMMIT`]: it answers the checkout's common directory,
/// its `.git`; verifies `COMMIT` and no other revision; and makes a
/// revision's worktree by writing the `.git` file git writes there. The
/// profile's commands are answered from the test's own setup, and what
/// git makes of a worktree is proved in the binary tier, by `clan_push`
/// (logic-is-tested-as-units-and-few-tests-run-the-binary).
fn git(checkout: &Path) -> StandIn {
    let checkout = checkout.to_path_buf();
    StandIn::new("git", move |call| {
        let Some(args) = crate::profiles::tree::stand_in::asked(call) else {
            return Ok(Ran::exited(1, "", ""));
        };
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        let ["-C", dir, rest @ ..] = words.as_slice() else {
            panic!("git was run in no checkout: {words:?}");
        };
        assert_eq!(Path::new(dir), checkout, "git was run in another checkout");
        let common = checkout.join(".git");
        match rest {
            ["rev-parse", "--path-format=absolute", "--git-common-dir"] => {
                Ok(Ran::exited(0, format!("{}\n", common.display()), ""))
            }
            ["rev-parse", "--verify", "--quiet", revision] => {
                if *revision == format!("{COMMIT}^{{commit}}") {
                    Ok(Ran::exited(0, format!("{COMMIT}\n"), ""))
                } else {
                    Ok(Ran::exited(1, "", ""))
                }
            }
            ["worktree", "add", "--quiet", "--detach", "--force", at, commit]
                if *commit == COMMIT =>
            {
                fs::create_dir_all(at)?;
                let gitdir = common.join("worktrees").join(COMMIT);
                fs::write(
                    Path::new(at).join(".git"),
                    format!("gitdir: {}\n", gitdir.display()),
                )?;
                Ok(Ran::exited(0, "", ""))
            }
            other => panic!("the stand-in git answers no {other:?}"),
        }
    })
}

/// A store that answers a read of a digest it was told stands for another
/// with what that other holds, so the suite can hand the target a
/// version at a digest of its own choosing, as the conformance rig of a
/// fake target does.
#[derive(Clone, Default)]
struct Aliased {
    store: FakeStore,
    aliases: Rc<RefCell<BTreeMap<Digest, Digest>>>,
}

impl Store for Aliased {
    fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
        self.store.put_bytes(bytes)
    }
    fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
        self.store.put_artifact(manifest)
    }
    fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
        self.store.put_copy(manifest, digest)
    }
    fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
        self.store.attach(subject, attestation)
    }
    fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
        self.store.claims_of(digest)
    }
    fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
        self.store.name(name, to, expected)
    }
    fn resolve(&self, name: &Name) -> SeamResult<Digest> {
        self.store.resolve(name)
    }
    fn read(&self, digest: &Digest) -> SeamResult<Held> {
        let to = self.aliases.borrow().get(digest).cloned();
        self.store.read(to.as_ref().unwrap_or(digest))
    }
    fn bytes_of(&self, digest: &Digest) -> SeamResult<Vec<u8>> {
        let to = self.aliases.borrow().get(digest).cloned();
        self.store.bytes_of(to.as_ref().unwrap_or(digest))
    }
    fn versions(&self, ecosystem: &Ecosystem, name: &EcosystemName) -> SeamResult<Vec<Version>> {
        self.store.versions(ecosystem, name)
    }
    fn cache_entries(
        &self,
    ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
        self.store.cache_entries()
    }
    fn remove_cache_entry(
        &self,
        build: &timber_seams::BuildId,
        listed: &timber_seams::Pushed,
    ) -> SeamResult<()> {
        self.store.remove_cache_entry(build, listed)
    }
}

/// A checkout of a fleet holding one commit, whose git a stand-in plays;
/// a store; a scripted fleet whose machine's toplevel evaluates to
/// [`root`]; and the target over them.
struct World {
    _dir: TempDir,
    checkout: PathBuf,
    commit: String,
    store: Aliased,
    fleet: Scripted,
    target: ClanPush,
    git: StandIn,
}

impl World {
    fn new() -> World {
        World::of(Ok(repository()))
    }

    fn of(repository: SeamResult<RepositoryName>) -> World {
        let dir = TempDir::new().unwrap();
        let checkout = dir.path().join("fleet");
        fs::create_dir_all(checkout.join(".git")).unwrap();
        fs::write(checkout.join("flake.nix"), "{ outputs = _: { }; }\n").unwrap();
        let store = Aliased::default();
        let fleet = Scripted::new(&ClanPush::source());
        fleet.evaluates(MACHINE, &root());
        let target = ClanPush::with_fleet(
            Box::new(OneStore(store.clone())),
            &checkout,
            repository,
            Box::new(fleet.clone()),
        );
        World {
            _dir: dir,
            git: git(&checkout),
            checkout,
            commit: COMMIT.into(),
            store,
            fleet,
            target,
        }
    }

    /// Where the revision's worktree is kept.
    fn worktree(&self) -> PathBuf {
        self.checkout.join(".git/timber/fleet").join(&self.commit)
    }

    /// A version of `COMPONENT` published from the checkout's commit,
    /// each of `files` an artifact of the ecosystem it names, packed as
    /// the file projection packs one; and the version verified.
    fn publish(&self, files: &[(&str, &str, &str)]) -> Verified {
        self.publish_from(files, Some(Revision::new(&self.commit)), Some(repository()))
    }

    fn publish_from(
        &self,
        files: &[(&str, &str, &str)],
        revision: Option<Revision>,
        repository: Option<RepositoryName>,
    ) -> Verified {
        let store = &self.store.store;
        let mut artifacts = Vec::new();
        for (ecosystem, name, text) in files {
            let layer = store.put_bytes(text.as_bytes()).unwrap().digest;
            let meta = ArtifactMeta::new(
                Ecosystem::new(*ecosystem),
                EcosystemName::new(*name),
                Version::new(VERSION),
            )
            .unwrap();
            let manifest = Manifest::Artifact {
                meta: meta.clone(),
                layers: vec![layer],
            };
            let digest = store.put_artifact(&manifest).unwrap().digest;
            artifacts.push(Artifact { digest, meta });
        }
        let index = IndexMeta::new(
            ComponentName::new(COMPONENT),
            Version::new(VERSION),
            artifacts,
        )
        .unwrap()
        .with(revision, repository);
        let digest = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
        Verified::new(
            digest,
            Version::new(VERSION),
            format!("{COMPONENT}-v{VERSION}"),
            timber_seams::Source::new(timber_seams::Seam::Store, "fake"),
        )
    }

    /// The machine's closure published as its one root.
    fn version(&self) -> Verified {
        self.publish(&[("file", COMPONENT, &closure_of(&[root()]))])
    }
}

fn refused_said<T: std::fmt::Debug>(answer: SeamResult<T>) -> String {
    match answer {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.source, ClanPush::source());
            assert_eq!(r.why, Why::Said);
            r.said.expect("the target's words")
        }
        other => panic!("answered {other:?}, not refused"),
    }
}

fn unreadable<T: std::fmt::Debug>(answer: SeamResult<T>) -> (String, String) {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, ClanPush::source());
            (u.what, u.said.expect("the words"))
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

// Requirement: Apply switches the machine to the one root its closure
// artifact names

#[test]
fn a_closure_of_two_roots_is_refused_naming_the_artifact_and_both_and_clan_is_not_run() {
    let world = World::new();
    let version = world.publish(&[("file", COMPONENT, &closure_of(&[root(), other_root()]))]);
    let said = refused_said(world.target.apply(&srv(), &version, &Given::none()));
    assert!(
        said.starts_with("the closure file swancloud-srv@0.4.0"),
        "{said}"
    );
    assert!(
        said.contains(&format!("names 2 roots, {}, {}", root(), other_root())),
        "{said}"
    );
    assert!(world.fleet.ran().is_empty(), "{:?}", world.fleet.ran());
}

#[test]
fn no_artifact_of_the_output_is_absent_naming_it_and_the_index_and_nothing_runs() {
    let world = World::new();
    let version = world.publish(&[("file", "notes", &closure_of(&[root()]))]);
    match world.target.apply(&srv(), &version, &Given::none()) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source, ClanPush::source());
            assert_eq!(
                a.what,
                format!(
                    "the file artifact of the output swancloud-srv in the index {} of version \
                     0.4.0",
                    version.index()
                )
            );
        }
        other => panic!("answered {other:?}, not absent"),
    }
    assert!(world.fleet.ran().is_empty(), "{:?}", world.fleet.ran());
}

#[test]
fn an_index_of_another_repository_or_of_no_revision_is_refused_and_nothing_runs() {
    let world = World::new();
    let text = closure_of(&[root()]);
    let files = [("file", COMPONENT, text.as_str())];
    let other = RepositoryName {
        owner: "someone".into(),
        name: "else".into(),
    };
    let elsewhere = world.publish_from(&files, Some(Revision::new(&world.commit)), Some(other));
    let said = refused_said(world.target.apply(&srv(), &elsewhere, &Given::none()));
    assert!(
        said.contains(
            "names the publishing repository someone/else, and this checkout is of \
                       afterthought/swancloud"
        ),
        "{said}"
    );
    let unrevised = world.publish_from(&files, None, None);
    let said = refused_said(world.target.apply(&srv(), &unrevised, &Given::none()));
    assert!(said.contains("names no revision"), "{said}");
    assert!(world.fleet.ran().is_empty(), "{:?}", world.fleet.ran());
}

#[test]
fn a_revision_the_checkout_lacks_is_absent_naming_it_and_nothing_runs() {
    let world = World::new();
    let text = closure_of(&[root()]);
    let files = [("file", COMPONENT, text.as_str())];
    let missing = "0123456789abcdef0123456789abcdef01234567";
    let version = world.publish_from(&files, Some(Revision::new(missing)), Some(repository()));
    match world.target.apply(&srv(), &version, &Given::none()) {
        Err(SeamError::Absent(a)) => {
            assert!(a.what.starts_with(&format!("revision {missing}")), "{a:?}")
        }
        other => panic!("answered {other:?}, not absent"),
    }
    assert!(world.fleet.ran().is_empty());
}

#[test]
fn a_checkout_whose_repository_is_unread_answers_so_at_every_operation_and_nothing_runs() {
    let words = SeamError::absent(
        &Source::history("fleet"),
        "remote of the landing, which neither [landing] nor the repository names",
    );
    let world = World::of(Err(words.clone()));
    let version = world.version();
    assert_eq!(
        world.target.apply(&srv(), &version, &Given::none()),
        Err(words.clone())
    );
    assert_eq!(
        world.target.current(&srv(), &Given::none()),
        Err(words.clone())
    );
    assert_eq!(
        world.target.report(&srv(), &Given::none()).map(drop),
        Err(words)
    );
    assert!(world.fleet.ran().is_empty());
}

// Requirement: Apply runs only what the version's closure names

#[test]
fn a_flake_evaluating_to_another_path_is_refused_naming_both_and_no_update_runs() {
    let world = World::new();
    world.fleet.evaluates(MACHINE, &other_root());
    let said = refused_said(world.target.apply(&srv(), &world.version(), &Given::none()));
    assert_eq!(
        said,
        format!(
            "the flake at revision {} evaluates the toplevel of swancloud-srv to {}, and \
             version 0.4.0 names {}",
            world.commit,
            other_root(),
            root()
        )
    );
    assert_eq!(world.fleet.ran(), ["eval"]);
}

// Requirement: Apply realises the root from substituters alone

#[test]
fn a_path_no_substituter_holds_is_refused_in_nixs_words_and_clan_is_not_run() {
    let world = World::new();
    let words = format!(
        "error: path '{}' is required, but there is no substituter that can build it",
        root()
    );
    world.fleet.lacks(&root(), &words);
    let said = refused_said(world.target.apply(&srv(), &world.version(), &Given::none()));
    let (nixs, timbers) = said.split_once('\n').unwrap();
    assert_eq!(nixs, words);
    assert!(timbers.contains("pass_env"), "{said}");
    assert_eq!(world.fleet.ran(), ["eval", "realise"]);
}

// Requirement: Apply is one update of the machine

#[test]
fn an_update_clan_refuses_answers_its_words_verbatim() {
    let world = World::new();
    let words = "error: switch-to-configuration failed: unit sshd.service failed to start";
    world.fleet.update_fails(words);
    let (what, said) = unreadable(world.target.apply(&srv(), &world.version(), &Given::none()));
    assert_eq!(said, words);
    assert_eq!(what, "clan machines update swancloud-srv");
    assert_eq!(world.fleet.ran(), ["eval", "realise", "update"]);
}

#[test]
fn a_converged_update_runs_once_from_the_revisions_worktree_and_reuses_it() {
    let world = World::new();
    let version = world.version();
    assert_eq!(world.target.apply(&srv(), &version, &Given::none()), Ok(()));
    assert_eq!(
        world.fleet.ran(),
        ["eval", "realise", "update", "mark", "read"]
    );
    let worktree = world.worktree();
    let added = |calls: Vec<Call>| -> Vec<Vec<String>> {
        calls
            .iter()
            .filter_map(crate::profiles::tree::stand_in::asked)
            .filter(|args| args[2] == "worktree")
            .collect()
    };
    let checkout = world.checkout.display().to_string();
    let at = worktree.display().to_string();
    assert_eq!(
        added(world.git.calls()),
        [[
            "-C",
            &checkout,
            "worktree",
            "add",
            "--quiet",
            "--detach",
            "--force",
            &at,
            &world.commit
        ]]
    );
    let asked = world.fleet.asked();
    assert_eq!(
        asked[..3],
        [
            Asked::Eval {
                flake: worktree.clone(),
                machine: MACHINE.into()
            },
            Asked::Realise(root()),
            Asked::Update {
                flake: worktree.clone(),
                machine: MACHINE.into()
            },
        ]
    );
    assert_eq!(world.target.apply(&srv(), &version, &Given::none()), Ok(()));
    assert_eq!(
        world.fleet.ran().iter().filter(|r| **r == "update").count(),
        2
    );
    assert_eq!(
        added(world.git.calls()).len(),
        1,
        "the worktree was made again"
    );
}

// Requirement: Apply leaves a marker of what it applied

#[test]
fn the_marker_names_the_index_the_version_the_root_and_the_time_of_the_switch() {
    let world = World::new();
    let version = world.version();
    world
        .target
        .apply(&srv(), &version, &Given::none())
        .unwrap();
    let bytes = world.fleet.marker(MACHINE, &marker_of(&srv())).unwrap();
    let marker: Marker = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        marker,
        Marker {
            index: version.index().clone(),
            version: Version::new(VERSION),
            closure: root(),
            at: CLOCK.into(),
        }
    );
    assert_eq!(
        marker_of(&srv()).to_string(),
        "${XDG_STATE_HOME:-$HOME/.local/state}/timber/markers/afterthought/swancloud/\
         swancloud-srv/srv.json"
    );
}

// Requirement: A marker that cannot be written is said

#[test]
fn a_marker_that_cannot_be_written_is_unreadable_naming_it_and_saying_the_switch_was_made() {
    let world = World::new();
    let words = "mkdir: cannot create directory '/root/.local/state/timber': Read-only file system";
    world.fleet.mark_fails(words);
    let (what, said) = unreadable(world.target.apply(&srv(), &world.version(), &Given::none()));
    assert_eq!(
        what,
        format!("the marker {} on swancloud-srv", marker_of(&srv()))
    );
    assert_eq!(
        said,
        format!(
            "the switch to {} was made, and the marker could not be written: {words}",
            root()
        )
    );
    assert_eq!(world.fleet.ran(), ["eval", "realise", "update", "mark"]);
}

#[test]
fn a_read_back_naming_another_closure_is_unread_naming_what_runs() {
    let world = World::new();
    world.fleet.switches_to(MACHINE, &other_root());
    let (what, said) = unreadable(world.target.apply(&srv(), &world.version(), &Given::none()));
    assert_eq!(what, "what installation srv of swancloud-srv runs");
    assert!(
        said.starts_with(&format!(
            "swancloud-srv runs {}, and its marker",
            other_root()
        )),
        "{said}"
    );
    assert!(said.contains(&root()), "{said}");
}

// Requirement: current is unread where the marker does not say what runs

#[test]
fn a_machine_deployed_by_hand_after_timber_is_unread_naming_both() {
    let world = World::new();
    let version = world.version();
    world
        .target
        .apply(&srv(), &version, &Given::none())
        .unwrap();
    world.fleet.runs(MACHINE, &other_root());
    for (what, said) in [
        unreadable(world.target.current(&srv(), &Given::none())),
        unreadable(world.target.report(&srv(), &Given::none())),
    ] {
        assert_eq!(what, "what installation srv of swancloud-srv runs");
        assert_eq!(
            said,
            format!(
                "swancloud-srv runs {}, and its marker at {} names {}, so it was switched since \
                 timber applied it",
                other_root(),
                marker_of(&srv()),
                root()
            )
        );
        assert!(!said.contains(version.index().as_str()), "{said}");
    }
}

#[test]
fn a_machine_timber_never_applied_is_unread_naming_what_it_runs_and_no_marker() {
    let world = World::new();
    for (what, said) in [
        unreadable(world.target.current(&srv(), &Given::none())),
        unreadable(world.target.report(&srv(), &Given::none())),
    ] {
        assert_eq!(what, "what installation srv of swancloud-srv runs");
        assert_eq!(
            said,
            format!(
                "swancloud-srv runs {BEFORE}, and holds no marker of timber's at {}",
                marker_of(&srv())
            )
        );
    }
    assert_eq!(world.fleet.ran(), ["read", "read"]);
}

#[test]
fn a_marker_timber_did_not_write_is_unreadable_naming_it() {
    let world = World::new();
    world.fleet.holds(MACHINE, &marker_of(&srv()), b"not json");
    let (what, said) = unreadable(world.target.current(&srv(), &Given::none()));
    assert_eq!(
        what,
        format!("the marker {} on swancloud-srv", marker_of(&srv()))
    );
    assert!(said.starts_with("it is no marker timber wrote"), "{said}");
}

// Requirement: The profile passes the target group

/// The target group's rig over the profile and the scripted fleet: the
/// target holds a marker, each installation is one of its own on the one
/// machine, the unreadable one a machine ssh cannot reach, and the
/// foreign settings add a `host` (timber-keeps-no-credential).
struct ClanRig {
    world: World,
    installations: Cell<u32>,
}

impl ClanRig {
    const UNREACHABLE: &'static str = "gone";
    const WORDS: &'static str = "ssh: connect to host 192.0.2.1 port 22: Connection refused";

    fn new() -> ClanRig {
        let world = World::new();
        world.fleet.unreachable(Self::UNREACHABLE, Self::WORDS);
        ClanRig {
            world,
            installations: Cell::new(0),
        }
    }

    fn next(&self, machine: &str) -> Installation {
        self.installations.set(self.installations.get() + 1);
        installation(
            &format!("installation-{}", self.installations.get()),
            json!({ "machine": machine, "closure": COMPONENT }),
        )
    }
}

impl Rig for ClanRig {
    fn profile(&self) -> String {
        PROFILE.into()
    }
}

impl TargetRig for ClanRig {
    fn target(&self) -> &dyn Target {
        &self.world.target
    }

    /// The machine's closure published, and read at `digest` as a store
    /// holds an index at its own: the suite stands in the core's place,
    /// which makes a `Verified` after its verify
    /// (a-reconciler-verifies-before-every-apply).
    fn verified(&self, digest: &Digest) -> Verified {
        let published = self.world.version();
        let mut aliases = self.world.store.aliases.borrow_mut();
        aliases.insert(digest.clone(), published.index().clone());
        Verified::new(
            digest.clone(),
            published.version().clone(),
            published.tag(),
            timber_seams::Source::new(timber_seams::Seam::Store, "fake"),
        )
    }

    /// The target is pushed to, handed the head at desired, so `head` is
    /// left unread.
    fn installation(&self, _head: Option<&Digest>) -> Installation {
        self.next(MACHINE)
    }

    fn unreadable_installation(&self) -> (Installation, String) {
        (self.next(Self::UNREACHABLE), Self::WORDS.into())
    }

    fn foreign_settings(&self) -> (Installation, String) {
        let mut installation = self.next(MACHINE);
        installation.settings["host"] = json!("root@192.168.1.172");
        (installation, "host".into())
    }

    /// The one closure, which every table names.
    fn output_settings(&self) -> (Installation, Vec<OutputSetting>) {
        let mut installation = self.next(MACHINE);
        installation.settings["closure"] = json!("srv-closure");
        let setting = OutputSetting {
            key: "closure".into(),
            required: true,
            names: vec![OutputName::new("srv-closure")],
        };
        (installation, vec![setting])
    }
}

#[test]
fn the_target_group_passes_over_the_scripted_fleet_holding_a_marker() {
    let report = timber_conformance::run(target::GROUP, &target::scenarios(), &|| {
        Box::new(ClanRig::new()) as Box<dyn TargetRig>
    });
    report.assert();
    let inapplicable: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
    assert_eq!(
        inapplicable,
        [
            "applied where no marker is held",
            "handed the credentials it answered"
        ],
        "{report}"
    );
}

// Requirement: A target answers the credentials its installation names

/// The clan push takes no credential of the host's: it answers none once
/// its table is read, and nothing runs (timber-keeps-no-credential).
#[test]
fn credentials_of_a_clan_push_are_none() {
    let world = World::new();
    assert_eq!(world.target.credentials(&srv()), Ok(vec![]));
    assert!(world.fleet.asked().is_empty(), "the fleet was asked");
}

// Requirement: A target answers which of its settings name outputs

#[test]
fn the_closure_is_the_one_output_setting() {
    let world = World::new();
    let table = json!({ "machine": "srv", "closure": "srv-closure" });
    assert_eq!(
        world.target.outputs(&installation("srv", table)),
        Ok(vec![OutputSetting {
            key: "closure".into(),
            required: true,
            names: vec![OutputName::new("srv-closure")],
        }])
    );
    assert!(world.fleet.asked().is_empty(), "the fleet was asked");
}

// Requirement: No hook runs where timber has git write a tree

/// The filters that a bolt's tree picks see what clan does for its version: what
/// the installation names alone.
#[test]
fn git_writes_a_bolts_tree_seeing_what_the_installation_names_alone() {
    let named = json!({ "machine": MACHINE, "closure": COMPONENT, "pass_env": ["ACME_NAMED"] });
    let host = [("ACME_NAMED", "theirs"), ("SSH_AUTH_SOCK", "/run/agent")];
    let bolts = Given::none().for_a_bolts_version(BTreeSet::new());
    for (given, expected) in [(Given::none(), [true, true]), (bolts, [true, false])] {
        let world = World::new();
        crate::profiles::run::under_env(&host, || {
            let srv = installation("srv", named.clone());
            world.target.apply(&srv, &world.version(), &given).unwrap();
        });
        let calls = world.git.calls();
        let adds =
            |call: &&crate::profiles::run::Call| call.args_text().iter().any(|arg| arg == "add");
        let add = calls.iter().find(adds).unwrap();
        assert_eq!(host.map(|(name, _)| add.var(name).is_some()), expected);
    }
}
