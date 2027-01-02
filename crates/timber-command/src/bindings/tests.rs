//! The host's bindings file read from a temporary directory, its path and
//! the home directory passed in, never read from the process's
//! environment; each checkout made in it with libgit2, and every run of
//! git the binding and its profiles make answered for it by a stand-in
//! reading it in the test's own process
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use tempfile::TempDir;
use timber_seams::domain::Ledger as _;
use timber_seams::{ChannelId, ChannelName, SignedAs, SignerId};

use super::*;
use crate::profiles::drive_store::drive::job::{self, stand_ins};
use crate::profiles::drive_store::drive::open;
use crate::profiles::drive_store::drive::protocol::{Answer, Ask, Asked, PROTOCOL};
use crate::profiles::drive_store::drive::stand_in::{self as serving, Does};
use crate::profiles::landing::checkout;
use crate::profiles::repository_address::tests::ssh_with;
use crate::profiles::run::stand_in::StandIn;
use crate::profiles::run::Ran;
use crate::profiles::signer::workflow::{TOKEN_BEARER, TOKEN_URL};

mod changed_registry;

/// A configuration directory and a home in a temporary directory, and
/// git answered for every checkout made there.
struct Host {
    dir: TempDir,
    _git: StandIn,
}

impl Host {
    fn new() -> Host {
        Host {
            dir: TempDir::new().unwrap(),
            _git: checkout::git(),
        }
    }

    fn home(&self) -> PathBuf {
        self.dir.path().join("home")
    }

    fn file(&self) -> PathBuf {
        path(Some(self.dir.path().join("config").as_os_str()), None).unwrap()
    }

    /// `text` as the bindings file.
    fn write(&self, text: &str) {
        let file = self.file();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    /// The user's data directory, `XDG_DATA_HOME`.
    fn data(&self) -> PathBuf {
        self.dir.path().join("data")
    }

    /// Where the given layout is, under the data directory.
    fn given_layout(&self) -> PathBuf {
        self.data().join("timber/layout")
    }

    fn read(&self) -> SeamResult<Bindings> {
        read(&self.file(), Some(&self.home()))
    }

    /// timber's state folder of the host, where the drive's store is.
    fn state(&self) -> PathBuf {
        self.dir.path().join("state/timber")
    }

    /// The binding the host's file, or its lack, makes for `command` in
    /// the repository at `repository`, its drive store the drive `local`'s
    /// store in the host's own state folder, synced nowhere, and starting
    /// no serving process.
    fn bind(&self, repository: &Path, command: For) -> SeamResult<Binding> {
        self.bind_under(repository, command, Some(self.data().as_os_str()))
    }

    /// [`Host::bind`] with timber's state folder at `state`.
    fn bind_at(&self, repository: &Path, command: For, state: &Path) -> SeamResult<Binding> {
        bind_in(
            &self.file(),
            Some(&self.home()),
            Some(self.data().as_os_str()),
            repository,
            command,
            &crate::profiles::drive_store::drive::open::local(),
            &DriveStorePlace {
                state: state.to_path_buf(),
                accounts: None,
                job: None,
                start: std::sync::Arc::new(|| panic!("a binding's test started a serving process")),
                cloud: None,
                run_registry: None,
            },
        )
    }

    /// [`Host::bind`] with `xdg_data_home` in place of the host's data
    /// folder. Its drive store is the host's own whatever this process's
    /// settings say, so a run in a GitHub Actions job binds no job's store.
    fn bind_under(
        &self,
        repository: &Path,
        command: For,
        xdg_data_home: Option<&OsStr>,
    ) -> SeamResult<Binding> {
        bind_in(
            &self.file(),
            Some(&self.home()),
            xdg_data_home,
            repository,
            command,
            &crate::profiles::drive_store::drive::open::local(),
            &DriveStorePlace {
                state: self.state(),
                accounts: None,
                job: None,
                start: std::sync::Arc::new(|| panic!("a binding's test started a serving process")),
                cloud: None,
                run_registry: None,
            },
        )
    }
}

impl Host {
    /// The binding for `command` in the job `job`, its drive store the drive
    /// `d1`'s store in the host's own state folder.
    fn bind_job(&self, repository: &Path, command: For, job: JobSync) -> SeamResult<Binding> {
        self.bind_job_of(repository, command, job, &d1())
    }

    /// The binding for `command` of the drive `d1` outside a job, on a host
    /// whose accounts folder is `accounts`.
    fn bind_attached(
        &self,
        repository: &Path,
        command: For,
        accounts: &Path,
    ) -> SeamResult<Binding> {
        self.bind_attached_with(repository, command, accounts, None, None)
    }

    /// [`Host::bind_attached`] with `cloud` as `TIMBER_CLOUD`, where a
    /// run gives `run_registry`.
    fn bind_attached_with(
        &self,
        repository: &Path,
        command: For,
        accounts: &Path,
        cloud: Option<&str>,
        run_registry: Option<RunRegistry>,
    ) -> SeamResult<Binding> {
        bind_in(
            &self.file(),
            Some(&self.home()),
            Some(self.data().as_os_str()),
            repository,
            command,
            &d1(),
            &DriveStorePlace {
                state: self.state(),
                accounts: Some(accounts.to_path_buf()),
                job: None,
                start: std::sync::Arc::new(|| panic!("a binding's test started a serving process")),
                cloud: cloud.map(str::to_string),
                run_registry,
            },
        )
    }

    /// The binding for `command` of `drive` outside a job, on a computer
    /// whose accounts folder is `accounts`, where a run gives `run_registry`.
    fn bind_place(
        &self,
        repository: &Path,
        command: For,
        drive: &weir_resident::store::DriveId,
        accounts: Option<&Path>,
        run_registry: Option<RunRegistry>,
    ) -> SeamResult<Binding> {
        bind_in(
            &self.file(),
            Some(&self.home()),
            Some(self.data().as_os_str()),
            repository,
            command,
            drive,
            &DriveStorePlace {
                state: self.state(),
                accounts: accounts.map(Path::to_path_buf),
                job: None,
                start: std::sync::Arc::new(|| panic!("a binding's test started a serving process")),
                cloud: None,
                run_registry,
            },
        )
    }

    /// [`Host::bind_job`] for the drive `drive`.
    fn bind_job_of(
        &self,
        repository: &Path,
        command: For,
        job: JobSync,
        drive: &weir_resident::store::DriveId,
    ) -> SeamResult<Binding> {
        self.bind_run_of(repository, command, job, drive, None)
    }

    /// [`Host::bind_job_of`] in a job whose run gives `run_registry`.
    fn bind_run_of(
        &self,
        repository: &Path,
        command: For,
        job: JobSync,
        drive: &weir_resident::store::DriveId,
        run_registry: Option<RunRegistry>,
    ) -> SeamResult<Binding> {
        bind_in(
            &self.file(),
            Some(&self.home()),
            Some(self.data().as_os_str()),
            repository,
            command,
            drive,
            &DriveStorePlace {
                state: self.state(),
                accounts: None,
                job: Some(job),
                start: std::sync::Arc::new(|| panic!("a job's binding started a serving process")),
                cloud: None,
                run_registry,
            },
        )
    }
}

fn d1() -> weir_resident::store::DriveId {
    weir_resident::store::DriveId::new("d1").unwrap()
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Remote {
    remote: Option<String>,
}

#[test]
fn the_file_is_under_the_configuration_directory_or_the_home() {
    let home = Path::new("/home/a");
    assert_eq!(
        path(Some(OsStr::new("/xdg")), Some(home)),
        Some(PathBuf::from("/xdg/timber/config.toml"))
    );
    assert_eq!(
        path(Some(OsStr::new("")), Some(home)),
        Some(PathBuf::from("/home/a/.config/timber/config.toml"))
    );
    assert_eq!(
        path(None, Some(home)),
        Some(PathBuf::from("/home/a/.config/timber/config.toml"))
    );
    assert_eq!(
        path(Some(OsStr::new("/xdg")), None),
        Some(PathBuf::from("/xdg/timber/config.toml"))
    );
    assert_eq!(path(None, None), None);
}

/// The files timber's flake module renders for a laptop and for a fleet
/// (nix/tests/files, which the flake's cases hold the module's text to
/// byte for byte), read as a host's bindings file: every table the module
/// names is one the reader binds, as the settings name it
/// (the-host-binds-its-seams-in-one-file;
/// timbers-flake-gives-a-module-for-the-bindings-file).
#[test]
fn the_modules_files_are_read_as_written() {
    let host = Host::new();
    host.write(include_str!("../../../../nix/tests/files/laptop.toml"));
    let laptop = host.read().unwrap();
    let store = laptop.store.unwrap();
    assert_eq!(store.key(), "layout");
    assert_eq!(
        store.path(),
        Ok(host.home().join(".local/share/timber/layout"))
    );
    let landing = laptop.landing.unwrap();
    assert_eq!(landing.key(), "branch");
    assert_eq!(landing.options::<Remote>(), Ok(Remote { remote: None }));
    assert_eq!(
        laptop.signing,
        Some(Signing::HostKey {
            signer: SignerId::new("host-a"),
            key: host.home().join(".config/timber/signing"),
        })
    );
    assert_eq!(
        laptop.trust,
        [NamedSigner {
            id: SignerId::new("host-b"),
            verified_by: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGt host-b".into(),
            kinds: vec![],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }]
    );

    host.write(include_str!("../../../../nix/tests/files/fleet.toml"));
    let fleet = host.read().unwrap();
    let store = fleet.store.unwrap();
    assert_eq!(store.key(), "registry");
    assert_eq!(store.value().as_str(), Some("registry.example.com/timber"));
    let landing = fleet.landing.unwrap();
    assert_eq!(landing.key(), "sluice");
    assert_eq!(
        landing.options::<Remote>(),
        Ok(Remote {
            remote: Some("origin".into())
        })
    );
    assert_eq!(
        fleet.signing,
        Some(Signing::Kms(
            profiles::signer::kms::KeyArn::parse(ARN).unwrap()
        ))
    );
    assert_eq!(fleet.trust, []);

    host.write(include_str!("../../../../nix/tests/files/workflow.toml"));
    let workflow = host.read().unwrap();
    assert_eq!(
        workflow.signing,
        Some(Signing::Workflow {
            signer: SignerId::new("main"),
        })
    );
    assert_eq!(
        workflow.sigstore,
        Some(profiles::signer::Sigstore {
            root: host
                .home()
                .join(".config/timber/sigstore/trusted_root.json"),
            signing: host
                .home()
                .join(".config/timber/sigstore/signing_config.json"),
        })
    );
}

// Requirement: The file names an upstream for each ecosystem the
// pull-through cache serves

/// `[cache.npm]` and `[cache.cargo]` are read as written, each upstream
/// for its ecosystem
/// (timber-reads-public-packages-through-a-pull-through-cache).
#[test]
fn two_upstreams_are_read_as_written() {
    let host = Host::new();
    host.write(
        "[cache.npm]\nupstream = \"https://registry.npmjs.org\"\n\n\
         [cache.cargo]\nupstream = \"sparse+https://index.crates.io/\"\n",
    );
    assert_eq!(
        host.read().unwrap().upstreams,
        BTreeMap::from([
            (
                Ecosystem::new("cargo"),
                Upstream::new("sparse+https://index.crates.io/")
            ),
            (
                Ecosystem::new("npm"),
                Upstream::new("https://registry.npmjs.org")
            ),
        ])
    );
}

// Requirement: A `[cache]` the file leaves out binds no upstream

/// A host with no file, and a file naming no `[cache]`, bind no
/// upstream; one naming `[cache.npm]` alone binds none for Cargo.
#[test]
fn no_cache_table_binds_no_upstream() {
    let host = Host::new();
    assert_eq!(host.read().unwrap().upstreams, BTreeMap::new());
    host.write("[store]\nlayout = \"/srv/timber/layout\"\n");
    assert_eq!(host.read().unwrap().upstreams, BTreeMap::new());
    host.write("[cache.npm]\nupstream = \"http://127.0.0.1:4873\"\n");
    assert_eq!(
        host.read().unwrap().upstreams,
        BTreeMap::from([(
            Ecosystem::new("npm"),
            Upstream::new("http://127.0.0.1:4873")
        )])
    );
}

// Requirement: Sync and a served miss alone carry the upstreams and sign
// a fetch

/// A host whose file names `[signing]` for `box` and `[cache.npm]` binds
/// sync with npm's upstream and `box` to sign a fetch, and verify and
/// status with no upstream
/// (timber-reads-public-packages-through-a-pull-through-cache).
#[test]
fn upstreams_are_carried_to_sync_alone() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    own_public_half(&host);
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n\
         [signing]\nsigner = \"box\"\nkey = \"~/.config/timber/signing\"\n\n\
         [cache.npm]\nupstream = \"https://registry.npmjs.org\"\n",
        layout.display()
    ));
    let sync = host.bind(host.dir.path(), For::Sync).unwrap();
    assert_eq!(
        sync.upstreams,
        BTreeMap::from([(
            Ecosystem::new("npm"),
            Upstream::new("https://registry.npmjs.org")
        )])
    );
    assert_eq!(sync.signer, Some(SignerId::new("box")));
    for command in [For::Verify, For::Status] {
        let binding = host.bind(host.dir.path(), command).unwrap();
        assert_eq!(binding.upstreams, BTreeMap::new(), "{command:?}");
    }
}

/// A host whose file names `[cache.npm]` and no `[signing]` binds sync
/// with npm's upstream and no signer that signs, and reads or makes no
/// given host key for it.
#[test]
fn upstreams_and_no_signer_bind_no_key() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n\
         [cache.npm]\nupstream = \"https://registry.npmjs.org\"\n",
        layout.display()
    ));
    let sync = host.bind(host.dir.path(), For::Sync).unwrap();
    assert_eq!(
        sync.upstreams,
        BTreeMap::from([(
            Ecosystem::new("npm"),
            Upstream::new("https://registry.npmjs.org")
        )])
    );
    assert_eq!(sync.signer, None);
    assert!(
        !host.data().join("timber/host").exists(),
        "sync made the given host key"
    );
    assert!(!host.data().exists(), "sync wrote under the data directory");
}

/// The host's directory made a git checkout on `main` whose `origin` is
/// at `url`, in the test's own process.
fn checkout_of(host: &Host, url: &str) {
    let git = git2::Repository::init_opts(
        host.dir.path(),
        git2::RepositoryInitOptions::new().initial_head("main"),
    )
    .unwrap();
    git.remote("origin", url).unwrap();
}

/// The repository each request `stub` was asked since its request
/// `since` was for.
fn asked_of(
    stub: &crate::profiles::store::registry::stub::Stub,
    since: usize,
) -> Vec<Option<String>> {
    stub.asked()[since..]
        .iter()
        .map(|a| a.repository().map(str::to_string))
        .collect()
}

#[test]
fn a_pushs_store_puts_bytes_into_its_cache_repository_and_every_other_commands_into_its_own() {
    use crate::profiles::store::registry::stub::{Behaviour, Stub};
    let stub = Stub::start(Behaviour::default(), &[]);
    let host = Host::new();
    checkout_of(&host, "https://github.com/Acme/Site.git");
    host.write(&format!(
        "[store]\nregistry = \"{}\"\n\n[landing]\nbranch = {{ remote = \"origin\" }}\n",
        stub.repository("acme/store")
    ));
    for (command, repository) in [
        (For::Push, "acme/store/acme/site/cache/moon"),
        (For::Left, "acme/store/acme/site/cache/moon"),
        (For::Publish, "acme/store/acme/site"),
        (For::Sync, "acme/store/acme/site"),
    ] {
        let binding = host.bind(host.dir.path(), command).unwrap();
        let before = stub.asked().len();
        let bytes = format!("{command:?}'s bytes");
        binding.seams.store.put_bytes(bytes.as_bytes()).unwrap();
        let asked = asked_of(&stub, before);
        assert!(
            !asked.is_empty() && asked.iter().all(|r| r.as_deref() == Some(repository)),
            "{command:?}: {asked:?}"
        );
    }
}

#[test]
fn a_push_of_a_folder_asks_a_registry_for_its_cache_repository_alone() {
    use crate::profiles::store::registry::stub::{Behaviour, Stub};
    let stub = Stub::start(Behaviour::default(), &[]);
    let host = Host::new();
    checkout_of(&host, "https://github.com/Acme/Site.git");
    host.write(&format!(
        "[store]\nregistry = \"{}\"\n",
        stub.repository("acme/store")
    ));
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("b7e1.tar.gz"), "an archive").unwrap();
    std::fs::write(folder.path().join("signed-result.json"), "signed").unwrap();
    let store = host.bind(host.dir.path(), For::Left).unwrap().seams.store;
    let identity = profiles::build::identity_of;
    for held in [false, true] {
        let pushed = timber_core::push_folder(store.as_ref(), folder.path(), identity).unwrap();
        assert_eq!(pushed.entries[0].1.as_ref().unwrap().held_already, held);
        assert_eq!(pushed.result.unwrap().unwrap().held_already, held);
    }
    let cache = "acme/store/acme/site/cache/moon";
    let runs = "acme/store/acme/site/cache/runs";
    let mut asked = asked_of(&stub, 0);
    asked.sort();
    asked.dedup();
    assert_eq!(asked, [Some(cache.to_string()), Some(runs.to_string())]);
    let result = format!("sha256-{}", Digest::of(b"signed").hex());
    let tags = stub.held(runs).unwrap().tags;
    assert_eq!(tags.keys().collect::<Vec<_>>(), [&result]);
    let tag = format!("b7e1-{}", &Digest::of(b"an archive").hex()[..32]);
    let tags = stub.held(cache).unwrap().tags;
    assert_eq!(tags.keys().collect::<Vec<_>>(), [&tag]);
}

#[test]
fn a_store_whose_landing_names_no_remote_resolves_an_artifacts_name_and_refuses_a_put() {
    use crate::profiles::store::registry::stub::{Behaviour, Stub};
    let stub = Stub::start(Behaviour::default(), &[]);
    let host = Host::new();
    host.write(&format!(
        "[store]\nregistry = \"{}\"\n\n[landing]\nbranch = {{}}\n",
        stub.repository("acme/store")
    ));
    let sync = host.bind(host.dir.path(), For::Sync).unwrap();
    let name = Name::new("artifact/eco/site@1.3.0");
    assert!(matches!(
        sync.seams.store.resolve(&name),
        Err(SeamError::Absent(_))
    ));
    let asked = asked_of(&stub, 0);
    assert!(
        !asked.is_empty()
            && asked
                .iter()
                .all(|r| r.as_deref() == Some("acme/store/artifact/eco/site")),
        "{asked:?}"
    );

    let publish = host.bind(host.dir.path(), For::Publish).unwrap();
    let before = stub.asked().len();
    match publish.seams.store.put_bytes(b"site") {
        Err(SeamError::Absent(a)) => {
            assert!(a.what.contains("remote of the landing"), "{}", a.what)
        }
        other => panic!("a put with no remote answered {other:?}"),
    }
    assert_eq!(stub.asked().len(), before, "the stub was asked");
}

/// A file binding the layout at `layout`, a branch with no remote and,
/// where `signing`, the signer `laptop`; and the binding it makes for
/// `command`.
fn bound(host: &Host, layout: &Path, signing: bool, command: For) -> SeamResult<Binding> {
    let signing = if signing {
        "\n[signing]\nsigner = \"laptop\"\nkey = \"~/.config/timber/signing\"\n"
    } else {
        ""
    };
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n{signing}",
        layout.display()
    ));
    host.bind(host.dir.path(), command)
}

fn claim() -> timber_seams::Claim {
    timber_seams::Claim {
        subject: Digest::of(b"an artifact"),
        kind: timber_seams::ClaimKind::Provenance,
        revision: timber_seams::Revision::new("4f2a9c1"),
        build: None,
        body: serde_json::json!({}),
    }
}

/// A version's tag is claimed at it, and a publish of a branch asks it, to
/// refuse where a newer landing could be at a remote that the landing does not
/// read. git's own setting is not there, as in a bare clone.
#[test]
fn a_binding_and_its_history_name_the_remote_that_the_landing_reads() {
    let host = Host::new();
    let repo = repository(&host);
    named_acme_app(&repo);
    let layout = host.dir.path().join("layout");
    let store = format!("[store]\nlayout = \"{}\"\n", layout.display());
    for (landing, remote) in [
        ("", Some("origin")),
        (
            "\n[landing]\nbranch = { remote = \"origin\" }\n",
            Some("origin"),
        ),
        ("\n[landing]\nbranch = {}\n", None),
    ] {
        host.write(&format!("{store}{landing}"));
        let binding = host.bind(&repo, For::Publish).unwrap();
        assert_eq!(binding.landing_remote.as_deref(), remote, "{landing}");
        let history = binding.history(&repo).unwrap();
        let shared = history.remote(&timber_seams::Branch::new("main")).unwrap();
        assert_eq!(shared.as_deref(), remote, "{landing}");
    }
}

/// The core's own git is started as each other program is, so the hour of a run
/// and timber's end hold it too.
#[test]
fn a_binding_starts_the_cores_git_as_each_other_program() {
    let host = Host::new();
    let repo = repository(&host);
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    let binding = bound(&host, &layout, true, For::Apply).unwrap();
    let git = StandIn::new("git", |_| {
        Ok(Ran::exited(0, "4f2a9c1\trefs/timber/root\n", ""))
    });
    let listed = binding
        .shared
        .list(&repo, "origin", "refs/timber/root", "the roots");
    let held = ("refs/timber/root".to_string(), "4f2a9c1".to_string());
    assert_eq!(listed.unwrap(), [held]);
    let first = timber_seams::Revision::new("4f2a9c1");
    let merged = binding.merges.merged(&repo, &first, &first).unwrap();
    assert!(merged.tree.starts_with("4f2a9c1"), "{merged:?}");
    let calls = git.calls();
    let asked: Vec<String> = calls
        .iter()
        .map(|call| call.args_text()[2].clone())
        .collect();
    assert_eq!(asked, ["ls-remote", "merge-tree"]);
    let prompt = calls[0].var("GIT_TERMINAL_PROMPT");
    assert_eq!(prompt, Some(OsStr::new("0")));
}

#[test]
fn a_file_naming_no_drive_store_binds_the_drive_store_to_the_drives_store() {
    let host = Host::new();
    let repo = repository(&host);
    named_acme_app(&repo);
    let layout = host.dir.path().join("layout");
    host.write(&format!("[store]\nlayout = \"{}\"\n", layout.display()));
    let binding = host.bind(&repo, For::Publish).unwrap();
    assert!(
        !host.state().join("stores").exists(),
        "binding the drive store opened its store"
    );
    match binding.seams.drive_store.chain(&stable()) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source.seam, Seam::DriveStore);
            assert!(a.what.contains("stable"), "{a:?}");
        }
        other => panic!("the drive store answered {other:?}"),
    }
    assert!(
        host.state().join("stores").join("timber_local").exists(),
        "the drive store is not the drive local's store in the state folder"
    );
    let refs = git2::Repository::open(&repo).unwrap();
    assert!(
        refs.references_glob("refs/timber/*")
            .unwrap()
            .next()
            .is_none(),
        "the drive store wrote a ref of the repository"
    );
    assert!(binding.seams.targets.is_empty());
    let ecosystems: Vec<&str> = binding
        .seams
        .projections
        .keys()
        .map(|e| e.as_str())
        .collect();
    assert_eq!(ecosystems, ["cargo", "file", "image", "moon-cache", "npm"]);
}

#[test]
fn an_apply_binds_every_target_built_through_a_store_it_never_writes() {
    let host = Host::new();
    let layout = host.dir.path().join("layouts").join("laptop");
    profiles::store::layout::Layout::create(&layout).unwrap();
    let before = files(&layout);
    let binding = bound(&host, &layout, true, For::Apply).unwrap();
    let profiles: Vec<&str> = binding.seams.targets.keys().map(|p| p.as_str()).collect();
    assert_eq!(
        profiles,
        [
            "alchemy",
            "clan",
            "cloudflare_workers",
            "dash0",
            "github_release",
            "jira_version",
            "nix_cache",
            "onepassword"
        ]
    );
    assert!(binding
        .seams
        .target(&timber_seams::TargetProfile::new("nix_cache"))
        .is_some());
    assert!(binding.seams.projections.is_empty());
    assert_eq!(files(&layout), before, "binding an apply wrote the layout");
}

// Requirement: The binding holds the host's trust domain's ledger

/// The host's own ledger, where its binding looks for it.
fn ledger_of(host: &Host) -> profiles::domain::LocalLedger {
    profiles::domain::LocalLedger::under(Some(&host.data()), &host.state())
}

/// A binding for status, made in a state folder whose `ledger_local`
/// another opening holds, is made at once: the binding's trust domain's
/// ledger is opened at its first read, and status reads none
/// (seam-contracts: The binding holds the host's trust domain's ledger).
#[test]
fn a_binding_for_status_opens_no_ledger_another_process_holds() {
    weir_resident::kit::run(weir_resident::kit::Setup::default(), |kit| async move {
        let state = kit.state().to_path_buf();
        tokio::task::spawn_blocking(move || {
            let host = Host::new();
            let (repo, _) = with_remotes(&host, &["origin"]);
            let holder = profiles::domain::LocalLedger::under(Some(&host.data()), &state);
            assert_eq!(holder.entries().unwrap(), [], "the holder opened no ledger");
            let started = std::time::Instant::now();
            let binding = host
                .bind_at(&repo, For::Status, &state)
                .unwrap_or_else(|not| panic!("status bound nothing: {not}"));
            let took = started.elapsed();
            assert!(
                took < profiles::domain::WAIT / 10,
                "the binding waited {took:?} for the held ledger_local"
            );
            drop(binding);
            assert_eq!(holder.entries().unwrap(), [], "the held ledger was written");
        })
        .await
        .expect("the test ran")
    })
}

/// A binding for apply, made on a host that holds no `ledger_local`, makes
/// none
/// (seam-contracts: The binding holds the host's trust domain's ledger).
#[test]
fn a_binding_for_apply_makes_no_ledger_in_its_state_folder() {
    let host = Host::new();
    let layout = host.dir.path().join("layouts").join("laptop");
    profiles::store::layout::Layout::create(&layout).unwrap();
    let folder = ledger_of(&host).folder().unwrap();
    assert!(
        !folder.exists(),
        "the host held a ledger before its binding"
    );
    let binding = bound(&host, &layout, true, For::Apply)
        .unwrap_or_else(|not| panic!("apply bound nothing: {not}"));
    drop(binding);
    assert!(
        !folder.exists(),
        "binding an apply made {}",
        folder.display()
    );
}

/// Who signs: status, policy and prune name no signer whatever
/// `[signing]` names, and bind every signer profile verify-only
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target); a
/// promote names none either, since a person signs their move with their
/// own key (a-person-signs-each-act-with-the-key-itself); a publish, a
/// follow and an apply sign as the signer `[signing]` names, and each
/// signer profile they bind but the first, the one they sign with, signs
/// as no one (timber-signs-only-what-its-own-party-observed). Every
/// command binds every signer profile. The other
/// commands sign nothing, so what signer their binding names is no one's
/// to rely on.
#[test]
fn status_policy_prune_and_promote_name_no_signer_and_the_signing_commands_sign_as_signing_names() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    own_public_half(&host);
    for (name, command) in COMMANDS {
        let binding = bound(&host, &layout, true, command)
            .unwrap_or_else(|not| panic!("{name} bound nothing: {not}"));
        assert_eq!(binding.seams.signers.len(), 4, "{name}");
        let verify_only = match command {
            For::Status | For::Policy | For::Prune | For::Promote => {
                assert_eq!(binding.signer, None, "{name}");
                &binding.seams.signers[..]
            }
            For::Publish | For::Follow | For::Apply => {
                assert_eq!(binding.signer, Some(SignerId::new("laptop")), "{name}");
                &binding.seams.signers[1..]
            }
            _ => continue,
        };
        for signer in verify_only {
            match signer.sign(&claim(), &SignerId::new("laptop")) {
                Err(SeamError::Absent(a)) => assert_eq!(a.source.seam, Seam::Signer, "{name}"),
                other => panic!("{name}: a signer that only verifies answered {other:?}"),
            }
        }
    }
}

/// Over every command, a layout the file names that is not there is
/// made by the first put of a command that writes, publish or push, and
/// never by a binding; a rebuild, which writes the record from it, is
/// unreadable in the opening's words; every other command binds over it,
/// makes nothing and reads it as a store that holds nothing.
#[test]
fn only_a_put_of_publish_or_push_makes_a_missing_layout() {
    let host = Host::new();
    let layout = host.dir.path().join("layouts").join("laptop");
    own_public_half(&host);
    for (name, command) in COMMANDS {
        let rebuilds = command == For::Rebuild;
        match bound(&host, &layout, true, command) {
            Err(SeamError::Unreadable(u)) if rebuilds => {
                assert_eq!(u.source.seam, Seam::Store, "{name}");
                assert!(
                    u.said
                        .as_deref()
                        .is_some_and(|s| s.contains("No such file or directory")),
                    "{name}: {u:?}"
                );
            }
            Ok(binding) if !rebuilds => {
                assert!(!layout.exists(), "binding {name} made {}", layout.display());
                if matches!(command, For::Publish | For::Push | For::Left) {
                    binding.seams.store.put_bytes(b"abc").unwrap();
                    assert!(
                        profiles::store::layout::Layout::open(&layout).is_ok(),
                        "{name}'s first put made no layout"
                    );
                    fs::remove_dir_all(&layout).unwrap();
                } else if command != For::Policy {
                    holds_nothing(binding.seams.store.as_ref(), &layout);
                }
            }
            other => panic!("{name} over no layout answered {:?}", other.err()),
        }
        assert!(!layout.exists(), "{name} made {}", layout.display());
    }
}

// Requirement: The file defines adapters under `[adapters.<name>]`

#[test]
fn a_hosts_adapter_is_bound_by_its_name() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n\
         [adapters.fly]\ncredentials = \"value\"\n\
         apply = [[\"flyctl\", \"deploy\", \"--app\", \"{{{{app}}}}\"]]\n\
         settings = {{ app = {{}} }}\n",
        layout.display()
    ));
    let read = host.read().unwrap();
    let names: Vec<(&str, &str)> = read
        .adapters
        .iter()
        .map(|d| (d.name.as_str(), d.origin.as_str()))
        .collect();
    let file = host.file().display().to_string();
    assert_eq!(names, [("fly", file.as_str())]);
    let binding = host.bind(host.dir.path(), For::Apply).unwrap();
    let profiles: Vec<&str> = binding.seams.targets.keys().map(|p| p.as_str()).collect();
    assert_eq!(
        profiles,
        [
            "alchemy",
            "clan",
            "cloudflare_workers",
            "dash0",
            "fly",
            "github_release",
            "jira_version",
            "nix_cache",
            "onepassword"
        ]
    );
}

// Requirement: Only timber's own definition makes a thing

/// A host's file that defines `fly`, with `more` after its apply.
fn making(more: &str) -> (String, SeamResult<Bindings>) {
    let host = Host::new();
    host.write(&format!(
        "[landing]\nbranch = {{}}\n\n[adapters.fly]\napply = [[\"flyctl\", \"deploy\"]]\n{more}"
    ));
    (host.file().display().to_string(), host.read())
}

/// What a host says of a key's rights, in each of its three words.
const FLY_KEY: &str = "[adapters.fly.keys.FLY_API_TOKEN]\nprovider = \"Fly.io\"\n\
                       rights = \"Deploy, on one app\"\n\
                       page = \"https://fly.io/dashboard/personal/tokens\"\n";

#[test]
fn making_words_of_a_hosts_key_are_read() {
    let (_, read) = making(FLY_KEY);
    let read = read.unwrap();
    let key = &read.adapters[0].making.keys["FLY_API_TOKEN"];
    assert_eq!(key.words.provider, "Fly.io");
    assert_eq!(key.words.rights, "Deploy, on one app");
    let page = key.words.page.as_deref();
    assert_eq!(page, Some("https://fly.io/dashboard/personal/tokens"));
    assert!(key.makes.is_none() && key.tries.is_none());
}

#[test]
fn making_a_thing_is_refused_in_a_hosts_file() {
    let table = "[adapters.fly.keys.FLY_API_TOKEN]";
    let mut cases = vec![
        (
            "[adapters.fly.place]\nnoun = \"app\"\n".to_string(),
            "[adapters.fly]",
            "place",
        ),
        (
            "[adapters.fly.programs]\nflyctl = { version = \"1.*\" }\n".to_string(),
            "[adapters.fly]",
            "programs",
        ),
    ];
    for key in ["consent", "env", "session", "accounts", "create", "try"] {
        cases.push((format!("{FLY_KEY}{key} = {{}}\n"), table, key));
    }
    for (more, table, key) in cases {
        let (file, read) = making(&more);
        let Err(SeamError::Unreadable(not)) = read else {
            panic!("{more} read");
        };
        let said = not.said.unwrap();
        for words in [
            format!("{table} in {file} names {key},"),
            "only a definition that timber ships makes a place, a key or a sign-in".into(),
        ] {
            assert!(said.contains(&words), "{words} is not in: {said}");
        }
    }
}

// Requirement: Apply binds the host's signer to sign its report

// Requirement: `timber follow` binds as promote does

// Requirement: Every host binds every signer profile for verify

const ARN: &str = "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";

/// `claim()` in an envelope signed with a P-256 key, as KMS signs one,
/// its signature naming `ARN`.
fn p256_signed() -> Envelope {
    use p256::ecdsa::signature::Signer as _;
    let key = p256::ecdsa::SigningKey::from_slice(&[7; 32]).unwrap();
    let payload = claim().payload();
    let sig: p256::ecdsa::Signature = key.sign(&profiles::signer::host_key::pae(
        timber_seams::IN_TOTO,
        &payload,
    ));
    Envelope::signed(
        timber_seams::IN_TOTO,
        payload,
        timber_seams::Signature {
            signer: SignerId::new(ARN),
            keyid: ARN.into(),
            sig: sig.to_der().as_bytes().to_vec(),
            material: None,
        },
    )
}

#[test]
fn a_key_service_host_asking_status_binds_both_verify_only_reaching_no_service() {
    let host = Host::new();
    let repo = repository(&host);
    host.write(&format!(
        "[landing]\nbranch = {{}}\n\n[signing]\nkms = \"{ARN}\"\n"
    ));
    let binding = host
        .bind(&repo, For::Status)
        .unwrap_or_else(|not| panic!("status bound nothing: {not}"));
    assert_eq!(binding.signer, None, "status names a signer");
    assert_eq!(binding.seams.signers.len(), 4);
    for signer in &binding.seams.signers {
        for identity in [ARN, "laptop"] {
            match signer.sign(&claim(), &SignerId::new(identity)) {
                Err(SeamError::Absent(a)) => assert_eq!(a.source.seam, Seam::Signer),
                other => panic!("status's signer signed as {identity}: {other:?}"),
            }
        }
    }
    // The host key first, verify-only, which tells no KMS key's signature;
    // then the key service profile, which answers the key the policy lists
    // unreadable where it would read its public half, reaching nothing.
    let envelope = p256_signed();
    let fleet = NamedSigner {
        id: SignerId::new("fleet"),
        verified_by: ARN.into(),
        kinds: Vec::new(),
        checks: Vec::new(),
        root: None,
        installations: None,
        machines: None,
    };
    let host_key =
        binding.seams.signers[0].verify(&envelope, std::slice::from_ref(&fleet), SignedAs::Claim);
    assert!(
        matches!(host_key, Err(SeamError::Refused(_))),
        "{host_key:?}"
    );
    match binding.seams.signers[1].verify(&envelope, &[fleet], SignedAs::Claim) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(
                u.source,
                profiles::signer::kms::Kms::source(),
                "the key service profile is second"
            );
            assert_eq!(
                u.what,
                format!("the key {ARN} the policy lists for the signer fleet")
            );
            assert_eq!(
                u.said.as_deref(),
                Some(
                    "status reaches no key service, and a key-service signer's public half is \
                     read from the service until the policy carries it"
                )
            );
        }
        other => panic!("status's key service profile answered {other:?}"),
    }
    assert!(
        !host.data().exists(),
        "binding status made the data directory"
    );
}

/// A repository in the host's directory on `main`, made in the test's
/// own process, and its path.
fn repository(host: &Host) -> PathBuf {
    let repo = host.dir.path().join("repo");
    git2::Repository::init_opts(
        &repo,
        git2::RepositoryInitOptions::new().initial_head("main"),
    )
    .unwrap();
    repo.canonicalize().unwrap()
}

/// `repo`'s remote `origin` set to an address naming `acme/app`, so its
/// drive store keeps that repository's records.
fn named_acme_app(repo: &Path) {
    git2::Repository::open(repo)
        .unwrap()
        .remote("origin", "https://github.com/acme/app.git")
        .unwrap();
}

/// The host's key for the gate, as `[trust.gate]` names it.
const GATE_KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGt gate@box";

#[test]
fn a_signer_trusted_is_named_with_its_key_and_no_claim_of_its_own() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n[trust.gate]\nssh = \"{GATE_KEY}\"\n",
        layout.display()
    ));
    let gate = NamedSigner {
        id: SignerId::new("gate"),
        verified_by: GATE_KEY.into(),
        kinds: vec![],
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    };
    assert_eq!(host.read().unwrap().trust, std::slice::from_ref(&gate));
    let binding = host.bind(host.dir.path(), For::Sync).unwrap();
    assert_eq!(binding.trust, [gate]);
}

/// A fresh host key's public half written beside `[signing] key` as
/// [`bound`] names it, `~/.config/timber/signing.pub`; answers its line.
fn own_public_half(host: &Host) -> String {
    use ssh_key::rand_core::OsRng;
    use ssh_key::{Algorithm, PrivateKey};
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    let line = format!("{} laptop@host", key.public_key().to_openssh().unwrap());
    let public = host.home().join(".config/timber/signing.pub");
    fs::create_dir_all(public.parent().unwrap()).unwrap();
    fs::write(&public, format!("{line}\n")).unwrap();
    line
}

#[test]
fn a_sync_trusts_the_hosts_own_signer_by_its_public_half_before_the_files() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    let line = own_public_half(&host);
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n\
         [signing]\nsigner = \"laptop\"\nkey = \"~/.config/timber/signing\"\n\n\
         [trust.gate]\nssh = \"{GATE_KEY}\"\n",
        layout.display()
    ));
    let binding = host.bind(host.dir.path(), For::Sync).unwrap();
    let trusted: Vec<(&str, &str)> = binding
        .trust
        .iter()
        .map(|t| (t.id.as_str(), t.verified_by.as_str()))
        .collect();
    assert_eq!(trusted, [("laptop", line.as_str()), ("gate", GATE_KEY)]);
    assert!(binding.trust.iter().all(|t| t.kinds.is_empty()));
    let publish = host.bind(host.dir.path(), For::Publish).unwrap();
    assert_eq!(
        publish
            .trust
            .iter()
            .map(|t| t.id.as_str())
            .collect::<Vec<_>>(),
        ["gate"],
        "a command that reads through no trusted signer read the host's own"
    );
}

#[test]
fn sync_with_no_public_half_beside_the_signing_key_is_unreadable_and_makes_nothing() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    match bound(&host, &layout, true, For::Sync) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Signer);
            assert!(u.what.contains(".config/timber/signing.pub"), "{}", u.what);
            assert!(u.what.contains("own signer laptop"), "{}", u.what);
        }
        other => panic!("answered {:?}", other.err()),
    }
    assert!(!layout.exists(), "sync made {}", layout.display());
    own_public_half(&host);
    profiles::store::layout::Layout::create(&layout).unwrap();
    let binding = bound(&host, &layout, true, For::Sync).unwrap();
    assert_eq!(binding.trust.len(), 1);
}

#[test]
fn a_push_before_a_landing_binds_with_a_store_alone() {
    let host = Host::new();
    let layout = host.dir.path().join("layouts").join("job");
    host.write(&format!("[store]\nlayout = \"{}\"\n", layout.display()));
    let binding = host.bind(host.dir.path(), For::Left).unwrap();
    assert!(!layout.exists(), "binding the push made the layout");
    assert_eq!(binding.signer, None);
    let absent = SeamError::absent(
        &Source::new(Seam::Landing, "unbound"),
        "binding of the landing",
    );
    let main = timber_seams::Branch::new("main");
    let revision = timber_seams::Revision::new("4f2a9c1");
    assert_eq!(
        binding.seams.landing.landed(&main, &revision),
        Err(absent.clone())
    );
    assert_eq!(binding.seams.landing.verdicts_of(&revision), Err(absent));
    let digest = binding.seams.store.put_bytes(b"an archive").unwrap().digest;
    assert_eq!(digest, Digest::of(b"an archive"));
    assert!(
        profiles::store::layout::Layout::open(&layout).is_ok(),
        "the push before a landing made no layout"
    );
    assert!(
        binding
            .seams
            .projection(&timber_seams::Ecosystem::new("moon-cache"))
            .is_some(),
        "the moon cache is not bound"
    );
}

// Requirement: Status needs only what it asks

/// Every file under `dir` with its contents, to tell nothing was made.
fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(at) = dirs.pop() {
        for entry in fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                all.push((path.clone(), Vec::new()));
                dirs.push(path);
            } else {
                all.push((path.clone(), fs::read(&path).unwrap()));
            }
        }
    }
    all.sort();
    all
}

fn stable() -> ChannelId {
    ChannelId::new(None, ChannelName::new("stable"))
}

/// What opening the layout at `layout` answers, which a store status
/// binds over it answers at every operation where it cannot be opened.
fn opening(layout: &Path) -> SeamError {
    profiles::store::layout::Layout::open(layout)
        .err()
        .unwrap_or_else(|| panic!("the layout at {} opened", layout.display()))
}

/// That `store`, bound over the layout at `layout`, which nobody has made,
/// is read as one that holds nothing, and answers each write unreadable in
/// the opening's words.
fn holds_nothing(store: &dyn Store, layout: &Path) {
    let digest = Digest::of(b"an index");
    let name = Name::new("v0.1.0");
    let eco = Ecosystem::new("eco");
    for read in [
        store.claims_of(&digest).map(|_| ()),
        store.resolve(&name).map(|_| ()),
        store.read(&digest).map(|_| ()),
        store.bytes_of(&digest).map(|_| ()),
    ] {
        assert!(matches!(read, Err(SeamError::Absent(_))), "{read:?}");
    }
    let named = EcosystemName::new("timber");
    assert_eq!(store.versions(&eco, &named), Ok(Vec::new()));
    assert_eq!(store.cache_entries(), Ok(Vec::new()));
    let not = opening(layout);
    for write in [
        store.put_bytes(b"abc").map(|_| ()),
        store.name(&name, &digest, None),
    ] {
        assert_eq!(write.as_ref().err(), Some(&not), "{write:?}");
    }
}

/// A layout that is there and cannot be read is no store that holds nothing:
/// each command that reads one answers so in the opening's words, and status,
/// qualify and prune at each operation.
#[test]
fn a_layout_that_is_there_and_broken_is_unreadable_for_every_command() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    fs::create_dir_all(&layout).unwrap();
    fs::write(layout.join("oci-layout"), "no layout's").unwrap();
    own_public_half(&host);
    let not = opening(&layout);
    for (name, command) in COMMANDS {
        if command == For::Policy {
            continue;
        }
        let read = bound(&host, &layout, true, command)
            .and_then(|binding| binding.seams.store.resolve(&Name::new("v0.1.0")));
        assert_eq!(read.err().as_ref(), Some(&not), "{name}");
    }
}

#[test]
fn status_opens_the_layout_the_file_names_and_reads_from_it_writing_nothing() {
    let host = Host::new();
    let repo = repository(&host);
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    let held = profiles::store::layout::Layout::open(&layout)
        .unwrap()
        .put_bytes(b"an index")
        .unwrap();
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n",
        layout.display()
    ));
    let before = files(&layout);
    let binding = host.bind(&repo, For::Status).unwrap();
    assert_eq!(binding.seams.store.claims_of(&held.digest), Ok(Vec::new()));
    assert_eq!(files(&layout), before, "status's store wrote the layout");
}

#[test]
fn the_policy_command_binds_no_store_and_no_signer_whatever_the_file_names() {
    let host = Host::new();
    let repo = repository(&host);
    let layout = host.dir.path().join("layout");
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n\
         [signing]\nsigner = \"laptop\"\nkey = \"/keys/laptop\"\n",
        layout.display()
    ));
    let no_store = || {
        Err(SeamError::absent(
            &Source::new(Seam::Store, "unbound"),
            "binding of the store, which timber policy binds none",
        ))
    };
    let binding = host
        .bind(&repo, For::Policy)
        .unwrap_or_else(|not| panic!("policy bound nothing: {not}"));
    assert_eq!(
        binding.seams.store.resolve(&Name::new("v0.1.0")),
        no_store()
    );
    assert_eq!(binding.store, Source::new(Seam::Store, "unbound"));
    assert_eq!(binding.signer, None);
    assert!(binding.seams.projections.is_empty() && binding.seams.targets.is_empty());
    assert!(!layout.exists(), "policy made {}", layout.display());

    fs::remove_file(host.file()).unwrap();
    let before = files(host.dir.path());
    let binding = host
        .bind(&repo, For::Policy)
        .unwrap_or_else(|not| panic!("policy on a host with no file bound nothing: {not}"));
    assert_eq!(
        binding.seams.store.resolve(&Name::new("v0.1.0")),
        no_store()
    );
    assert_eq!(binding.signer, None);
    assert_eq!(files(host.dir.path()), before, "binding policy made a file");
}

// Requirement: The binding gives the core the words about its CI service

#[test]
fn an_apply_and_an_init_are_given_githubs_words() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    for command in [For::Apply, For::Init] {
        let binding = bound(&host, &layout, false, command).unwrap();
        assert_eq!(binding.seams.ci, profiles::workflow::github::WORDS);
    }
}

// Requirement: Init actions is bound to the landing, the policy, the
// targets and the tools alone

/// Init binds every target profile, each answering the credentials an
/// installation names from its table alone, over no store, with no drive
/// store and no signer to sign, whatever the file names, and nothing is
/// made (timber-keeps-no-credential).
#[test]
fn init_binds_the_targets_and_no_store_and_no_signer() {
    let host = Host::new();
    let repo = repository(&host);
    let layout = host.dir.path().join("layout");
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n\
         [signing]\nsigner = \"laptop\"\nkey = \"/keys/laptop\"\n",
        layout.display()
    ));
    let before = files(host.dir.path());
    let binding = host
        .bind(&repo, For::Init)
        .unwrap_or_else(|not| panic!("init bound nothing: {not}"));
    assert_eq!(binding.signer, None);
    assert_eq!(binding.store, Source::new(Seam::Store, "unbound"));
    for signer in &binding.seams.signers {
        match signer.sign(&claim(), &SignerId::new("laptop")) {
            Err(SeamError::Absent(a)) => assert_eq!(a.source.seam, Seam::Signer),
            other => panic!("init's signer signed: {other:?}"),
        }
    }
    match binding.seams.store.resolve(&Name::new("v0.1.0")) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source.seam, Seam::Store);
            assert!(a.what.contains("timber init binds none"), "{a:?}");
        }
        other => panic!("init's store answered {other:?}"),
    }
    match binding
        .seams
        .drive_store
        .chain(&ChannelId::new(None, ChannelName::new("stable")))
    {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source.seam, Seam::DriveStore);
            assert!(a.what.contains("timber init binds none"), "{a:?}");
        }
        other => panic!("init's drive store answered {other:?}"),
    }
    assert!(binding.seams.projections.is_empty());
    let github = binding
        .seams
        .target(&TargetProfile::new("github_release"))
        .expect("the GitHub release target is bound");
    let installation = timber_seams::Installation {
        name: timber_seams::InstallationName::new("github"),
        channel: ChannelId::new(None, ChannelName::new("stable")),
        waits: false,
        settings: serde_json::json!({ "credential": "GH_RELEASE", "files": [] }),
    };
    assert_eq!(
        github.credentials(&installation),
        Ok(vec![timber_seams::CredentialName::of("GH_RELEASE").unwrap()])
    );
    assert!(!layout.exists(), "init made {}", layout.display());
    assert_eq!(files(host.dir.path()), before, "binding init made a file");
}

/// `repo`'s index committed on its `HEAD`, after the commit `HEAD` names
/// where it names one, by a fixed author at a fixed moment; the commit.
fn commit(repo: &Path, message: &str) -> git2::Oid {
    let git = git2::Repository::open(repo).unwrap();
    let tree = git
        .find_tree(git.index().unwrap().write_tree().unwrap())
        .unwrap();
    let author = git2::Signature::new(
        "A. Uthor",
        "author@example.com",
        &git2::Time::new(1_767_225_600, 0),
    )
    .unwrap();
    let parent = git.head().ok().and_then(|head| head.peel_to_commit().ok());
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    git.commit(Some("HEAD"), &author, &author, message, &tree, &parents)
        .unwrap()
}

/// A repository in the host's directory with one commit on `main`, its
/// remote `origin` at `origin` where one is given, and its path and the
/// commit.
fn committed(host: &Host, origin: Option<&Path>) -> (PathBuf, timber_seams::Revision) {
    let repo = repository(host);
    let head = commit(&repo, "feat: a start\n");
    if let Some(origin) = origin {
        let git = git2::Repository::open(&repo).unwrap();
        git.remote("origin", origin.to_str().unwrap()).unwrap();
    }
    (repo, timber_seams::Revision::new(head.to_string()))
}

#[test]
fn the_landings_remote_is_the_files_or_the_given_one_with_the_file_there_or_not() {
    let host = Host::new();
    let gone = host.dir.path().join("gone.git");
    let (repo, _) = committed(&host, Some(&gone));
    let remote = || landing_remote(&host.file(), Some(&host.home()), &repo);
    assert_eq!(remote(), Ok(Some("origin".to_string())));
    host.write("[store]\nlayout = \"/layout\"\n");
    assert_eq!(
        remote(),
        Ok(Some("origin".to_string())),
        "a file naming no [landing]"
    );
    host.write("[landing]\nbranch = { remote = \"upstream\" }\n");
    assert_eq!(remote(), Ok(Some("upstream".to_string())));
    host.write("[landing]\nsluice = {}\n");
    assert_eq!(remote(), Ok(None));
    host.write("[landing]\nqueue = {}\n");
    assert!(matches!(remote(), Err(SeamError::Unreadable(_))));

    let one = Host::new();
    let (repo, _) = with_remotes(&one, &["github"]);
    assert_eq!(
        landing_remote(&one.file(), Some(&one.home()), &repo),
        Ok(Some("github".to_string()))
    );
    let several = Host::new();
    let (repo, _) = with_remotes(&several, &["github", "gitlab"]);
    match landing_remote(&several.file(), Some(&several.home()), &repo) {
        Err(SeamError::Unreadable(u)) => {
            let said = u.said.unwrap_or_default();
            assert!(
                said.contains("github, gitlab") && said.contains("[landing]"),
                "{said}"
            );
        }
        other => panic!("several remotes answered {other:?}"),
    }
    let bare = Host::new();
    let (repo, _) = committed(&bare, None);
    assert_eq!(
        landing_remote(&bare.file(), Some(&bare.home()), &repo),
        Ok(None)
    );
}

// Requirement: The given landing is sluice where the repository is set up
// for it

/// sluice's policy file written into `repo`'s working tree.
fn sluice_file(repo: &Path) {
    fs::create_dir_all(repo.join(".config")).unwrap();
    fs::write(repo.join(".config/sluice.toml"), "[branches.main]\n").unwrap();
}

/// Which profile `landing` is, by the source of its answer once the
/// repository at `repo` is moved away and git cannot open it.
fn landing_source(landing: &dyn timber_seams::Landing, repo: &Path) -> Source {
    let moved = repo.with_extension("moved");
    fs::rename(repo, &moved).unwrap();
    let answer = landing.landed(
        &timber_seams::Branch::new("main"),
        &timber_seams::Revision::new("HEAD"),
    );
    fs::rename(&moved, repo).unwrap();
    match answer {
        Err(SeamError::Unreadable(u)) => u.source,
        other => panic!("a landing over no repository answered {other:?}"),
    }
}

fn sluice() -> Source {
    Source::new(Seam::Landing, "sluice")
}

fn branch() -> Source {
    Source::new(Seam::Landing, "branch")
}

#[test]
fn sluices_file_in_the_head_commit_binds_sluice() {
    let host = Host::new();
    let repo = repository(&host);
    sluice_file(&repo);
    let git = git2::Repository::open(&repo).unwrap();
    let mut index = git.index().unwrap();
    index.add_path(Path::new(".config/sluice.toml")).unwrap();
    index.write().unwrap();
    commit(&repo, "chore: sluice gates main");
    let (landing, _) = profiles::landing::given(&host.file(), &repo).unwrap();
    assert_eq!(landing_source(landing.as_ref(), &repo), sluice());
}

#[test]
fn sluices_file_only_in_the_working_tree_no_file_and_no_commit_bind_a_branch() {
    let host = Host::new();
    let repo = repository(&host);
    // No commit yet, sluice's file in the working tree alone.
    sluice_file(&repo);
    let (landing, _) = profiles::landing::given(&host.file(), &repo).unwrap();
    assert_eq!(landing_source(landing.as_ref(), &repo), branch());
    // A commit that holds no sluice file, with one in the working tree.
    commit(&repo, "feat: a start");
    let (landing, _) = profiles::landing::given(&host.file(), &repo).unwrap();
    assert_eq!(landing_source(landing.as_ref(), &repo), branch());
    // No file anywhere.
    fs::remove_dir_all(repo.join(".config")).unwrap();
    let (landing, _) = profiles::landing::given(&host.file(), &repo).unwrap();
    assert_eq!(landing_source(landing.as_ref(), &repo), branch());
}

// Requirement: The given landing remote is the checkout's origin or its
// one remote

/// A repository in the host's directory with one commit on `main` and
/// each of `remotes`, each at a path in the host's directory named for
/// it and holding nothing, so a landing that reads one names its path;
/// its path and the commit.
fn with_remotes(host: &Host, remotes: &[&str]) -> (PathBuf, timber_seams::Revision) {
    let (repo, head) = committed(host, None);
    let git = git2::Repository::open(&repo).unwrap();
    for remote in remotes {
        let at = host.dir.path().join(format!("{remote}.git"));
        git.remote(remote, at.to_str().unwrap()).unwrap();
    }
    (repo, head)
}

/// The remote `landing` reads, by the path its answer of `head` on
/// `main` names, or none where it reads the repository's own refs and
/// finds `head` landed, saying it read the landing itself.
fn remote_read(
    host: &Host,
    landing: &dyn timber_seams::Landing,
    head: &timber_seams::Revision,
) -> Option<String> {
    match landing.landed(&timber_seams::Branch::new("main"), head) {
        Ok(timber_seams::IsLanded {
            landed: true,
            judging: None,
            read: timber_seams::Read::Source,
            ..
        }) => None,
        Err(SeamError::Unreadable(u)) => Some(remote_named(host, &u.said.unwrap_or_default())),
        other => panic!("the landing answered {other:?}"),
    }
}

/// The one remote at a path in `host`'s directory whose address `said`
/// names, as git names a remote that does not answer.
fn remote_named(host: &Host, said: &str) -> String {
    let read: Vec<&str> = ["origin", "upstream", "github", "gitlab"]
        .into_iter()
        .filter(|remote| {
            let at = host.dir.path().join(format!("{remote}.git"));
            said.contains(&at.display().to_string())
        })
        .collect();
    match read.as_slice() {
        [remote] => remote.to_string(),
        _ => panic!("no one remote was read: {said}"),
    }
}

#[test]
fn a_clone_reads_origin_beside_another_remote() {
    let host = Host::new();
    let (repo, head) = with_remotes(&host, &["upstream", "origin"]);
    assert_eq!(
        profiles::landing::given_remote(&host.file(), &repo),
        Ok(Some("origin".to_string()))
    );
    let (landing, _) = profiles::landing::given(&host.file(), &repo).unwrap();
    assert_eq!(
        remote_read(&host, landing.as_ref(), &head).as_deref(),
        Some("origin")
    );
}

// Requirement: A table the file leaves out is bound to its given profile,
// the drive store timber's store for the drive

/// The binding the host makes for a promote in `repo`, its given layout
/// made first, since a promote never makes it.
fn promote(host: &Host, repo: &Path) -> Binding {
    profiles::store::layout::Layout::create(host.given_layout()).unwrap();
    host.bind(repo, For::Promote)
        .unwrap_or_else(|not| panic!("promote bound nothing: {not}"))
}

/// The name of every ref of the repository at `repo`.
fn refs(repo: &Path) -> Vec<String> {
    let git = git2::Repository::open(repo).unwrap();
    let mut names: Vec<String> = git
        .references()
        .unwrap()
        .filter_map(|r| Some(r.ok()?.name().ok()?.to_string()))
        .collect();
    names.sort();
    names
}

/// That `binding`'s drive store answers `stable`'s chain from the drive
/// `local`'s store in `host`'s state folder, holding none, with no ref of
/// the repository at `repo` fetched or written: no remote is reached for
/// a chain.
fn reads_the_drives_store(host: &Host, repo: &Path, binding: &Binding) {
    let before = refs(repo);
    match binding.seams.drive_store.chain(&stable()) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(
                a.source,
                Source::new(Seam::DriveStore, "drive, timber_local")
            );
        }
        other => panic!("the drive store answered {other:?}"),
    }
    assert!(
        host.state().join("stores").join("timber_local").exists(),
        "the drive store is not the drive local's store in the state folder"
    );
    assert_eq!(refs(repo), before, "a chain's read fetched or wrote a ref");
}

#[test]
fn a_file_with_no_drive_store_keeps_the_chain_in_the_drives_store_and_reaches_no_remote() {
    let host = Host::new();
    let (repo, _) = committed(&host, None);
    git2::Repository::open(&repo)
        .unwrap()
        .remote("origin", "https://unreachable.invalid/acme/app.git")
        .unwrap();
    // Each holds the store for its act alone, so a second command reads the
    // chain while the first still stands.
    let first = promote(&host, &repo);
    reads_the_drives_store(&host, &repo, &first);
    for command in [For::Publish, For::Follow, For::Promote, For::Qualify] {
        let standing = host.bind(&repo, command).unwrap();
        reads_the_drives_store(&host, &repo, &standing);
        let second = host.bind(&repo, For::Status).unwrap();
        reads_the_drives_store(&host, &repo, &second);
    }
}

// Requirement: A host with no bindings file is bound to the given
// profiles

/// The store's name for the given layout under the host's data
/// directory.
fn given_store(host: &Host) -> Source {
    Source::new(
        Seam::Store,
        format!("layout {}", host.given_layout().display()),
    )
}

/// The signer the given host key signs as on this host.
fn given_signer(host: &Host) -> SignerId {
    profiles::signer::given(&host.data()).unwrap().signer()
}

/// That `binding`, in `repo`, a repository with no remote and no file
/// of the landing's own, at `head`, is bound to the given profiles: the
/// given layout, a plain branch reading the repository's own refs, the
/// drive store the drive's store, which keeps no records for a checkout whose
/// remote names no repository, every signer profile, and the host's own
/// publish telling its gate.
fn assert_given(host: &Host, binding: &Binding, repo: &Path, head: &timber_seams::Revision) {
    assert_eq!(binding.store, given_store(host));
    assert_eq!(
        remote_read(host, binding.seams.landing.as_ref(), head),
        None
    );
    assert_eq!(
        landing_source(binding.seams.landing.as_ref(), repo),
        branch()
    );
    unnamed_drive_store(binding);
    assert_eq!(binding.seams.signers.len(), 4);
}

/// That `binding`'s drive store, in a checkout whose remote names no
/// repository, answers unreadable naming the landing's remote, its store
/// unopened.
fn unnamed_drive_store(binding: &Binding) {
    match binding.seams.drive_store.chain(&stable()) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::DriveStore);
            assert!(u.what.contains("landing's remote"), "{u:?}");
        }
        other => panic!("the drive store of no named repository answered {other:?}"),
    }
}

#[test]
fn no_file_and_an_empty_file_bind_the_given_profiles() {
    for text in [None, Some("")] {
        let host = Host::new();
        let (repo, head) = committed(&host, None);
        if let Some(text) = text {
            host.write(text);
        }
        let publish = host.bind(&repo, For::Publish).unwrap();
        assert_given(&host, &publish, &repo, &head);
        assert_eq!(publish.signer, Some(given_signer(&host)), "{text:?}");
        publish.seams.store.put_bytes(b"abc").unwrap();
        for command in [
            For::Verify,
            For::Sync,
            For::Rebuild,
            For::Push,
            For::Promote,
        ] {
            let binding = host.bind(&repo, command).unwrap();
            assert_given(&host, &binding, &repo, &head);
            assert_eq!(binding.signer, None, "{command:?}");
        }
        for command in [For::Follow, For::Apply] {
            let binding = host.bind(&repo, command).unwrap();
            assert_given(&host, &binding, &repo, &head);
            assert_eq!(binding.signer, Some(given_signer(&host)), "{command:?}");
        }
        assert_eq!(host.file().exists(), text.is_some(), "a file was written");
        assert!(
            !host.data().join("timber/host").exists(),
            "binding made a key"
        );
    }
}

#[test]
fn status_with_no_file_binds_the_given_landing_and_the_drives_store_and_makes_nothing() {
    let host = Host::new();
    let (repo, head) = with_remotes(&host, &["origin"]);
    let before = files(host.dir.path());
    let binding = host
        .bind(&repo, For::Status)
        .unwrap_or_else(|not| panic!("status bound nothing: {not}"));
    assert_eq!(
        remote_read(&host, binding.seams.landing.as_ref(), &head).as_deref(),
        Some("origin")
    );
    unnamed_drive_store(&binding);
    assert_eq!(binding.store, given_store(&host));
    // A host that never published has no given layout: the store holds
    // nothing, and none is made.
    holds_nothing(binding.seams.store.as_ref(), &host.given_layout());
    assert_eq!(binding.signer, None);
    assert_eq!(binding.seams.signers.len(), 4);
    assert!(binding.seams.projections.is_empty() && binding.seams.targets.is_empty());
    assert_eq!(files(host.dir.path()), before, "binding status made a file");
}

#[test]
fn a_registry_alone_binds_it_and_the_given_rest() {
    let host = Host::new();
    let (repo, head) = committed(&host, None);
    host.write("[store]\nregistry = \"localhost:5000/timber\"\n");
    let binding = host.bind(&repo, For::Publish).unwrap();
    assert_eq!(
        binding.store,
        Source::new(Seam::Store, "registry localhost:5000/timber")
    );
    assert_eq!(
        remote_read(&host, binding.seams.landing.as_ref(), &head),
        None
    );
    assert_eq!(
        landing_source(binding.seams.landing.as_ref(), &repo),
        branch()
    );
    unnamed_drive_store(&binding);
    assert_eq!(binding.signer, Some(given_signer(&host)));
    assert!(
        !host.data().exists(),
        "a registry host made the given layout"
    );
}

#[test]
fn the_given_layout_and_key_are_under_the_data_directory_or_the_home() {
    let host = Host::new();
    let (repo, _) = committed(&host, None);
    let binding = host.bind(&repo, For::Publish).unwrap();
    assert_eq!(binding.store, given_store(&host));
    binding.seams.store.put_bytes(b"abc").unwrap();
    assert!(host.given_layout().join("oci-layout").is_file());
    let public = host
        .data()
        .join(format!("{}.pub", profiles::signer::HOST_KEY));
    assert!(!public.exists(), "binding made {}", public.display());
    let signer = binding.signer.clone().expect("a publish signs");
    binding.seams.signers[0].sign(&claim(), &signer).unwrap();
    assert!(
        public.is_file(),
        "the first sign wrote no public half at {}",
        public.display()
    );
    assert!(
        !host.data().join(profiles::signer::HOST_KEY).exists(),
        "the first sign wrote the key to a file"
    );
    assert!(
        !host.home().join(".local/share").exists(),
        "the home's data directory was written"
    );
    let home = host.home().join(".local/share/timber/layout");
    for data in [None, Some(OsStr::new(""))] {
        let binding = host.bind_under(&repo, For::Publish, data).unwrap();
        assert_eq!(
            binding.store,
            Source::new(Seam::Store, format!("layout {}", home.display()))
        );
    }
}

#[test]
fn several_remotes_none_origin_are_unreadable_for_every_command_but_a_push_before_a_landing() {
    let host = Host::new();
    let (repo, _) = with_remotes(&host, &["github", "gitlab"]);
    let said = format!(
        "the checkout has the remotes github, gitlab, none of them origin; name one in \
         [landing] remote of {}",
        host.file().display()
    );
    for command in [
        For::Publish,
        For::Verify,
        For::Sync,
        For::Rebuild,
        For::Push,
        For::Status,
    ] {
        match host.bind(&repo, command) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, branch(), "{command:?}");
                assert_eq!(u.said.as_deref(), Some(said.as_str()));
            }
            other => panic!("{command:?} answered {:?}", other.err()),
        }
    }
    assert!(!host.data().exists(), "an unreadable landing left a layout");
    // A check job's push before a landing asks no landing, so no remote.
    let left = host.bind(&repo, For::Left).unwrap();
    assert_eq!(
        left.seams.landing.landed(
            &timber_seams::Branch::new("main"),
            &timber_seams::Revision::new("4f2a9c1")
        ),
        Err(SeamError::absent(
            &Source::new(Seam::Landing, "unbound"),
            "binding of the landing"
        ))
    );
    host.write("[landing]\nbranch = { remote = \"github\" }\n");
    assert!(host.bind(&repo, For::Publish).is_ok());
}

#[test]
fn publish_makes_the_given_layout_with_its_parents_and_verify_over_none_makes_nothing() {
    let host = Host::new();
    let (repo, _) = committed(&host, None);
    let layout = host.given_layout();
    let verify = host.bind(&repo, For::Verify).unwrap();
    holds_nothing(verify.seams.store.as_ref(), &layout);
    assert!(
        !host.data().exists(),
        "verify made {}",
        host.data().display()
    );
    let binding = host.bind(&repo, For::Publish).unwrap();
    assert!(
        !host.data().exists(),
        "binding a publish made {}",
        host.data().display()
    );
    let held = binding.seams.store.put_bytes(b"abc").unwrap();
    assert_eq!(held.digest, Digest::of(b"abc"));
    assert!(
        layout.join("oci-layout").is_file(),
        "publish made no layout"
    );
    assert!(host.bind(&repo, For::Verify).is_ok());
}

#[test]
fn a_registrys_binding_answers_the_checkouts_root() {
    let host = Host::new();
    checkout_of(&host, "https://github.com/Acme/Site.git");
    host.write(
        "[store]\nregistry = \"localhost:5000/timber\"\n\n\
         [landing]\nbranch = { remote = \"origin\" }\n",
    );
    for command in [For::Publish, For::Promote, For::Status, For::Sync] {
        let binding = host.bind(host.dir.path(), command).unwrap();
        assert_eq!(
            binding.seams.roots.bound(),
            Ok(Some(RepositoryName {
                owner: "Acme".into(),
                name: "Site".into(),
            })),
            "{command:?}"
        );
    }
}

#[test]
fn a_root_left_is_bound_under_the_same_registry_and_root() {
    use crate::profiles::store::registry::stub::{Behaviour, Stub};
    use crate::profiles::store::registry::Registry;
    let stub = Stub::start(Behaviour::default(), &[]);
    let host = Host::new();
    checkout_of(&host, "https://github.com/acme/site.git");
    let root = stub.repository("acme/store");
    host.write(&format!(
        "[store]\nregistry = \"{root}\"\n\n[landing]\nbranch = {{ remote = \"origin\" }}\n"
    ));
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
    let writer = Registry::new(&root)
        .unwrap()
        .for_repository(Ok(app.clone()))
        .carrying_to(site.clone());
    let mark = writer
        .put_bytes(&timber_seams::MovedTo { to: site.clone() }.to_bytes())
        .unwrap()
        .digest;
    writer
        .name(&timber_seams::moved_name(), &mark, None)
        .unwrap();

    let binding = host.bind(host.dir.path(), For::Publish).unwrap();
    let left = binding.seams.roots.left(&app, &site).unwrap();
    assert_eq!(
        left.source,
        Source::new(Seam::Store, format!("registry {root}"))
    );
    let before = stub.asked().len();
    assert_eq!(left.store.resolve(&timber_seams::moved_name()), Ok(mark));
    left.store.put_bytes(b"carried").unwrap();
    let asked = asked_of(&stub, before);
    assert!(
        !asked.is_empty()
            && asked
                .iter()
                .all(|r| r.as_deref() == Some("acme/store/acme/app")),
        "{asked:?}"
    );

    // The bound root's own store reads past no mark: bound for acme/site,
    // it writes its own.
    assert!(binding.seams.store.put_bytes(b"bound").is_ok());
}

#[test]
fn a_root_left_reads_its_signed_results() {
    use crate::profiles::store::registry::stub::{Behaviour, Stub};
    use crate::profiles::store::registry::Registry;
    let stub = Stub::start(Behaviour::default(), &[]);
    let host = Host::new();
    checkout_of(&host, "https://github.com/acme/site.git");
    let root = stub.repository("acme/store");
    host.write(&format!(
        "[store]\nregistry = \"{root}\"\n\n[landing]\nbranch = {{ remote = \"origin\" }}\n"
    ));
    let named = |name: &str| RepositoryName {
        owner: "acme".into(),
        name: name.into(),
    };
    // The repository was `acme/old`, then `acme/app`, and is `acme/site`.
    let moves = [("old", "app"), ("app", "site")].map(|(from, to)| (named(from), named(to)));
    let binding = host.bind(host.dir.path(), For::Publish).unwrap();
    for (from, to) in &moves {
        let bound = || {
            Registry::new(&root)
                .unwrap()
                .for_repository(Ok(from.clone()))
        };
        let run = bound()
            .bound_for_any(Some(profiles::build::name()), true)
            .unwrap();
        let (file, result) = (format!("{from}'s file"), format!("{from}'s result"));
        let (at_file, at_result) = (Digest::of(file.as_bytes()), Digest::of(result.as_bytes()));
        let names = [
            timber_seams::cache_name_at(&BuildId::new("b7e1"), &at_file),
            timber_seams::result_name(&at_result),
        ];
        for (name, bytes) in names.iter().zip([&file, &result]) {
            let put = run.put_bytes(bytes.as_bytes()).unwrap();
            run.name(name, &put.digest, None).unwrap();
        }
        let writer = bound().carrying_to(to.clone());
        let mark = timber_seams::MovedTo { to: to.clone() }.to_bytes();
        let mark = writer.put_bytes(&mark).unwrap().digest;
        writer
            .name(&timber_seams::moved_name(), &mark, None)
            .unwrap();

        let left = binding.seams.roots.left(from, to).unwrap();
        for (name, bytes) in names.iter().zip([&file, &result]) {
            let digest = left.store.resolve(name).unwrap();
            assert_eq!(
                left.store.read(&digest),
                Ok(timber_seams::Held::Bytes(bytes.as_bytes().to_vec())),
                "{name}"
            );
        }
    }
}

// Requirement: Prune binds the landing, the policy and the store's cache alone

#[test]
fn prunes_registry_store_reaches_the_cache_repository_and_cache_runs_alone() {
    use crate::profiles::store::registry::stub::{Behaviour, Stub};
    let stub = Stub::start(Behaviour::default(), &[]);
    let host = Host::new();
    checkout_of(&host, "https://github.com/Acme/Site.git");
    host.write(&format!(
        "[store]\nregistry = \"{}\"\n\n[landing]\nbranch = {{ remote = \"origin\" }}\n",
        stub.repository("acme/store")
    ));
    let push = host.bind(host.dir.path(), For::Push).unwrap();
    let bytes = push.seams.store.put_bytes(b"an entry").unwrap().digest;
    push.seams
        .store
        .name(&Name::new("cache/b7e1"), &bytes, None)
        .unwrap();
    let result = push.seams.store.put_bytes(b"a signed result").unwrap();
    let name = timber_seams::result_name(&result.digest);
    push.seams.store.name(&name, &result.digest, None).unwrap();

    let prune = host.bind(host.dir.path(), For::Prune).unwrap();
    let before = stub.asked().len();
    let listed = prune.seams.store.cache_entries().unwrap();
    let builds: Vec<&str> = listed.iter().map(|(build, _)| build.as_str()).collect();
    let as_listed = format!("runs/sha256-{}", result.digest.hex());
    assert_eq!(builds, ["b7e1", &as_listed]);
    for (build, pushed) in &listed {
        let pushed = pushed.as_ref().unwrap();
        assert_eq!(prune.seams.store.remove_cache_entry(build, pushed), Ok(()));
    }
    let asked: std::collections::BTreeSet<_> = asked_of(&stub, before).into_iter().collect();
    let cache = ["moon", "runs"].map(|of| Some(format!("acme/store/acme/site/cache/{of}")));
    assert_eq!(asked, cache.into());
}

#[test]
fn prune_binds_no_drive_store_and_reaches_no_signer() {
    let host = Host::new();
    let repo = repository(&host);
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n[signing]\nkms = \"{ARN}\"\n",
        layout.display()
    ));
    let binding = host.bind(&repo, For::Prune).unwrap();
    assert_eq!(binding.signer, None, "prune names a signer");
    for signer in &binding.seams.signers {
        for identity in [ARN, "laptop"] {
            match signer.sign(&claim(), &SignerId::new(identity)) {
                Err(SeamError::Absent(a)) => assert_eq!(a.source.seam, Seam::Signer),
                other => panic!("prune's signer signed as {identity}: {other:?}"),
            }
        }
    }
    let stable = ChannelId::new(None, ChannelName::new("stable"));
    match binding.seams.drive_store.chain(&stable) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source.seam, Seam::DriveStore);
            assert!(a.what.contains("binding of the drive store"), "{a:?}");
        }
        other => panic!("prune's drive store answered {other:?}"),
    }
    assert!(binding.seams.projections.is_empty());
    assert!(binding.seams.targets.is_empty());
    assert_eq!(binding.seams.store.cache_entries(), Ok(vec![]));
    assert!(
        !host.data().exists(),
        "binding prune made the data directory"
    );
}

// Requirement: A file or a table that is there and cannot be read is
// unreadable, naming it, and binds nothing given in its place

/// Every command a binding is made for, as the command line names it.
const COMMANDS: [(&str, For); 12] = [
    ("publish", For::Publish),
    ("verify", For::Verify),
    ("sync", For::Sync),
    ("push", For::Push),
    ("push --left", For::Left),
    ("rebuild", For::Rebuild),
    ("promote", For::Promote),
    ("follow", For::Follow),
    ("status", For::Status),
    ("policy", For::Policy),
    ("apply", For::Apply),
    ("prune", For::Prune),
];

/// The binding the bindings file `text` makes for each command, in a
/// checkout that is not there, the scratch directory named `<scratch>`.
/// A file the reader reads names `[landing]`, so no binding asks git
/// which landing a checkout is set up for.
fn bound_for_each_command(text: &str) -> String {
    let host = Host::new();
    host.write(text);
    assert!(
        host.read().map_or(true, |read| read.landing.is_some()),
        "a case the reader reads names [landing], so its binding starts no git"
    );
    let checkout = host.dir.path().join("checkout");
    let asked =
        COMMANDS.map(|(command, of)| (command.to_string(), host.bind(&checkout, of).map(drop)));
    timber_fakes::wrong::answers(asked).replace(&host.dir.path().display().to_string(), "<scratch>")
}

/// Each case of `wrong/`, a bindings file with one kind of refusal,
/// bound for every command and the answers compared with its snapshot
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_wrong_bindings_file_answers_as_its_snapshot() {
    insta::with_settings!({ prepend_module_to_snapshot => false }, {
        insta::glob!("wrong/*.toml", |case| {
            let text = fs::read_to_string(case).unwrap();
            insta::assert_snapshot!(bound_for_each_command(&text));
        });
    });
}

// Requirement: Every host binds the profile of a person's key for verify;
// The binding holds the keys of the host's ledgers

/// A person's listing under a root that pins a domain, and that domain.
fn a_person() -> (NamedSigner, Digest) {
    let domain = Digest::of(b"an account's first entry");
    let person = NamedSigner {
        id: SignerId::new("chuck"),
        verified_by: format!("{}@acme", Digest::of(b"chuck's first key event")),
        kinds: vec![timber_seams::ClaimKind::Promotion],
        checks: Vec::new(),
        root: Some(timber_seams::Root {
            name: "acme".into(),
            domain: domain.clone(),
        }),
        machines: None,
        installations: None,
    };
    (person, domain)
}

/// What `binding`'s keys answer of a key of `domain`, unreadable: the
/// words.
fn unread_domain(binding: &Binding, domain: &Digest) -> String {
    let key = timber_seams::domain::KeyLine::new("ssh-ed25519 AAAA");
    match binding.seams.keys.holder(domain, &key) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Domain);
            assert!(u.what.contains(domain.as_str()), "{u:?}");
            u.said.unwrap_or_default()
        }
        other => panic!("the keys answered {other:?}"),
    }
}

#[test]
fn every_command_binds_the_profile_of_a_persons_key_last_and_reads_nothing_for_it() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    own_public_half(&host);
    let (person, _) = a_person();
    // The first binding writes the host's file, as each after it does.
    drop(bound(&host, &layout, true, For::Verify).unwrap());
    let before = files(host.dir.path());
    for (name, command) in COMMANDS {
        let binding = bound(&host, &layout, true, command)
            .unwrap_or_else(|not| panic!("{name} bound nothing: {not}"));
        let reads: Vec<bool> = binding
            .seams
            .signers
            .iter()
            .map(|signer| signer.reads(&person))
            .collect();
        assert_eq!(reads, [false, false, false, true], "{name}");
        match binding.seams.signers[3].sign(&claim(), &SignerId::new("laptop")) {
            Err(SeamError::Absent(a)) => assert_eq!(a.source, PersonKey::source(), "{name}"),
            other => panic!("{name}: a person's key signed: {other:?}"),
        }
    }
    assert!(!host.state().exists(), "a binding made the state folder");
    assert_eq!(files(host.dir.path()), before, "a binding wrote a file");
}

#[test]
fn an_attached_hosts_apply_binding_opens_no_ledger_and_starts_no_process() {
    let host = Host::new();
    let (repo, layout) = a_layout_host(&host);
    profiles::store::layout::Layout::create(&layout).unwrap();
    // A folder that no store opens, so a binding that read the host's own
    // ledger would say so; and a start that panics, so one that asked for
    // the serving process would too.
    let ledger = ledger_of(&host).folder().unwrap();
    fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    fs::write(&ledger, "no store").unwrap();
    let before = files(&host.data());
    let binding = host
        .bind_attached(&repo, For::Apply, &accounts(&host, true))
        .unwrap_or_else(|not| panic!("apply bound nothing: {not}"));
    assert_eq!(files(&host.data()), before, "the binding opened a store");
    assert!(!host.state().exists(), "the binding made the state folder");
    let key = timber_seams::domain::KeyLine::new("ssh-ed25519 AAAA");
    match binding.seams.keys.holder(&a_person().1, &key) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, profiles::domain::LocalLedger::source());
        }
        other => panic!("the first ask read no ledger: {other:?}"),
    }
}

#[test]
fn a_host_of_no_account_binds_the_keys_of_its_own_ledger_alone() {
    let host = Host::new();
    let (repo, _) = committed(&host, None);
    let binding = host.bind(&repo, For::Status).unwrap();
    let said = unread_domain(&binding, &a_person().1);
    assert!(said.contains("no host.toml attaches the host"), "{said}");
}

#[test]
fn a_ci_jobs_publish_binding_holds_no_accounts_ledger() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let binding = host
        .bind_job(&repo, For::Publish, JobSync::answered(acme_shop(), &[]))
        .unwrap_or_else(|not| panic!("the job's publish bound nothing: {not}"));
    let ledger = ledger_of(&host).folder().unwrap();
    assert!(!ledger.exists(), "the binding opened the host's ledger");
    let said = unread_domain(&binding, &a_person().1);
    assert!(said.contains("a CI job holds no copy"), "{said}");
}

// Requirement: Promote binds no signer to sign; A host signing as a
// workflow identity trusts it only through `[trust]`

/// main's workflow identity, as `[trust.main]` and a policy list it.
const MAIN_WORKFLOW: &str = "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main";

/// A host whose `[signing]` names `main` and a workflow identity, its
/// store a layout made at `layout`, `[trust.main]` naming main's workflow
/// where `trusted`.
fn a_ci_jobs_host(host: &Host, layout: &Path, trusted: bool) {
    if !layout.exists() {
        profiles::store::layout::Layout::create(layout).unwrap();
    }
    let trust = if trusted {
        format!("\n[trust.main]\nworkflow = \"{MAIN_WORKFLOW}\"\n")
    } else {
        String::new()
    };
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n\
         [signing]\nsigner = \"main\"\nworkflow = \"github-actions\"\n{trust}",
        layout.display()
    ));
}

/// That each signer `binding` binds answers absent asked to sign as
/// `identity`, so none signs a move, and the profiles it binds, in order.
fn none_signs_as(binding: &Binding, identity: &str) -> Vec<String> {
    binding
        .seams
        .signers
        .iter()
        .map(
            |signer| match signer.sign(&claim(), &SignerId::new(identity)) {
                Err(SeamError::Absent(a)) => {
                    assert_eq!(a.source.seam, Seam::Signer, "{a:?}");
                    a.source.profile
                }
                other => panic!("a signer bound for promote answered {other:?}"),
            },
        )
        .collect()
}

/// Every signer profile, verify-only, as a binding that signs nothing
/// orders them.
const VERIFY_ONLY: [&str; 4] = ["host key", "KMS key", "workflow identity", "person's key"];

#[test]
fn a_ci_jobs_promote_binds_no_signer_to_sign_and_its_follow_signs_as_main() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    a_ci_jobs_host(&host, &layout, false);
    let promote = host.bind(host.dir.path(), For::Promote).unwrap();
    assert_eq!(promote.signer, None, "a CI job's promote bound a signer");
    assert_eq!(none_signs_as(&promote, "main"), VERIFY_ONLY);
    let follow = host.bind(host.dir.path(), For::Follow).unwrap();
    assert_eq!(follow.signer, Some(SignerId::new("main")));
    assert_eq!(follow.seams.signers.len(), 4);
}

/// A promote whose given host key's public half reads as no key still
/// binds, signing no claim and binding no signer of its head, and makes
/// no key; a publish's binding answers the public half unreadable.
#[test]
fn a_promote_with_no_file_and_an_unreadable_given_key_binds_and_makes_no_host_key() {
    let host = Host::new();
    let (repo, _) = committed(&host, None);
    profiles::store::layout::Layout::create(host.given_layout()).unwrap();
    // A public half no read could parse, so a binding that relied on it
    // would say so.
    let public = host
        .data()
        .join(format!("{}.pub", profiles::signer::HOST_KEY));
    fs::create_dir_all(public.parent().unwrap()).unwrap();
    fs::write(&public, "no key here\n").unwrap();
    let promote = host
        .bind(&repo, For::Promote)
        .unwrap_or_else(|not| panic!("promote bound nothing: {not}"));
    assert_eq!(promote.signer, None);
    assert_eq!(none_signs_as(&promote, "laptop"), VERIFY_ONLY);
    assert!(
        promote.seams.heads.signing().is_none(),
        "a promote bound a head's signer by a key whose name reads as none"
    );
    assert!(
        matches!(
            host.bind(&repo, For::Publish),
            Err(SeamError::Unreadable(_))
        ),
        "a publish read no host key's public half"
    );
    assert!(
        !host.data().join(profiles::signer::HOST_KEY).exists(),
        "binding made a key"
    );
}

#[test]
fn a_ci_jobs_sync_trusts_main_only_through_trust_and_asks_no_token() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    a_ci_jobs_host(&host, &layout, false);
    let binding = host.bind(host.dir.path(), For::Sync).unwrap();
    assert_eq!(binding.trust, [], "a workflow-bound host trusted its own");
    a_ci_jobs_host(&host, &layout, true);
    let binding = host.bind(host.dir.path(), For::Sync).unwrap();
    assert_eq!(
        binding.trust,
        [NamedSigner {
            id: SignerId::new("main"),
            verified_by: MAIN_WORKFLOW.into(),
            kinds: vec![],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }]
    );
    let status = host.bind(host.dir.path(), For::Status).unwrap();
    assert_eq!(status.signer, None);
    assert_eq!(status.seams.signers.len(), 4);
}

// Requirement: The cloud's address is TIMBER_CLOUD, else timber's cloud

#[test]
fn a_jobs_status_with_a_timber_cloud_over_plain_http_is_refused_naming_it_before_anything_is_read()
{
    let host = Host::new();
    let job = stand_ins::job(&[
        (job::GITHUB_ACTIONS, "true"),
        (job::GITHUB_REPOSITORY_ID, "7"),
        (job::TIMBER_CLOUD, "http://cloud.example"),
        (TOKEN_URL, "http://127.0.0.1:9/token"),
        (TOKEN_BEARER, "the job's bearer"),
    ])
    .unwrap();
    match host.bind_job(host.dir.path(), For::Status, job) {
        Err(SeamError::Refused(refusal)) => {
            assert_eq!(refusal.source, job::cloud_source());
            let said = refusal.said.unwrap_or_default();
            assert!(said.contains("TIMBER_CLOUD"), "{said}");
            assert!(said.contains("http://cloud.example"), "{said}");
        }
        Err(other) => panic!("the job's status answered {other:?}"),
        Ok(_) => panic!("the job's status bound"),
    }
    assert!(!open::folder(&host.state(), &d1()).exists());
}

// Requirement: A job's command reaches its store before it acts

/// The CI job's host file, its landing the branch of `origin`, and a
/// checkout of `acme/app`.
fn a_jobs_checkout(host: &Host) -> PathBuf {
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{ remote = \"origin\" }}\n\n\
         [signing]\nsigner = \"main\"\nworkflow = \"github-actions\"\n",
        layout.display()
    ));
    let (repo, _) = committed(host, None);
    git2::Repository::open(&repo)
        .unwrap()
        .remote("origin", "https://github.com/acme/app.git")
        .unwrap();
    repo
}

#[test]
fn a_jobs_follow_binding_whose_trade_the_cloud_refuses_is_unreadable_with_its_words() {
    let host = Host::new();
    let repo = a_jobs_checkout(&host);
    let words = "No drive of yours holds this repository.";
    let (endpoint, cloud) = (
        stand_ins::token_endpoint(),
        stand_ins::cloud(
            404,
            serde_json::json!({ "refused": "store", "words": words }),
        ),
    );
    match host.bind_job(
        &repo,
        For::Follow,
        stand_ins::standing_in(&endpoint, &cloud),
    ) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.what.contains("timber_d1"), "{u:?}");
            assert!(u.said.unwrap_or_default().contains(words));
        }
        Err(other) => panic!("the job's follow answered {other:?}"),
        Ok(_) => panic!("the job's follow bound"),
    }
    assert_eq!(cloud.asked_at(job::TRADE).len(), 1);
}

#[test]
fn a_jobs_status_binding_binds_and_opens_no_store() {
    let host = Host::new();
    let repo = a_jobs_checkout(&host);
    let (endpoint, cloud) = (
        stand_ins::token_endpoint(),
        stand_ins::cloud(
            404,
            serde_json::json!({ "refused": "store", "words": "No." }),
        ),
    );
    let binding = host
        .bind_job(
            &repo,
            For::Status,
            stand_ins::standing_in(&endpoint, &cloud),
        )
        .unwrap_or_else(|not| panic!("the job's status bound nothing: {not}"));
    drop(binding);
    assert!(!open::folder(&host.state(), &d1()).exists());
    assert!(endpoint.asked().is_empty());
    assert!(cloud.asked().is_empty());
}

// Requirement: Qualify binds as status does, with a landing that can ask

/// `cli:test` asked of `binding`'s landing at `head` of `main`.
fn a_check_asked(
    binding: &Binding,
    head: &timber_seams::Revision,
) -> SeamResult<timber_seams::AsksAnswered> {
    let checks = [timber_seams::Check::new("cli:test")];
    let main = timber_seams::Branch::new("main");
    binding.seams.landing.ask_checks(&main, head, &checks)
}

/// A checkout sluice gates, its landing on `origin`, and its head.
fn gated_by_sluice(host: &Host) -> (PathBuf, timber_seams::Revision) {
    host.write("[landing]\nsluice = { remote = \"origin\" }\n");
    with_remotes(host, &["origin"])
}

/// On a host it binds what status binds, and an ask for a check runs
/// `sluice` once.
#[test]
fn timber_qualify_binds_what_status_binds_and_a_landing_that_asks_sluice() {
    let host = Host::new();
    let (repo, head) = gated_by_sluice(&host);
    let before = files(host.dir.path());
    let binding = host.bind(&repo, For::Qualify).unwrap();
    assert_eq!(binding.store, given_store(&host));
    unnamed_drive_store(&binding);
    holds_nothing(binding.seams.store.as_ref(), &host.given_layout());
    assert_eq!(binding.signer, None);
    assert_eq!(binding.seams.signers.len(), 4);
    assert!(binding.seams.projections.is_empty() && binding.seams.targets.is_empty());

    let answer = serde_json::json!({
        "branch": "main",
        "revision": head,
        "checks": [{ "check": "cli:test", "state": "running" }],
    });
    let sluice = StandIn::new("sluice", move |_| {
        Ok(Ran::exited(0, answer.to_string(), ""))
    });
    let answered = a_check_asked(&binding, &head).unwrap();
    assert_eq!(answered.checks[0].state, timber_seams::AskState::Running);
    assert_eq!(sluice.calls().len(), 1);
    assert_eq!(
        files(host.dir.path()),
        before,
        "binding qualify made a file"
    );
}

/// In a job, for an account's drive as for `local`, the ask is refused
/// with no `sluice` run, and landed answers as it does on a host.
#[test]
fn timber_qualify_binds_a_landing_that_asks_for_no_check_in_a_job() {
    for drive in [d1(), open::local()] {
        let host = Host::new();
        let (repo, head) = gated_by_sluice(&host);
        let (endpoint, cloud) = (
            stand_ins::token_endpoint(),
            stand_ins::cloud(
                404,
                serde_json::json!({ "refused": "store", "words": "No." }),
            ),
        );
        let job = stand_ins::standing_in(&endpoint, &cloud);
        let binding = host
            .bind_job_of(&repo, For::Qualify, job, &drive)
            .unwrap_or_else(|not| panic!("the job's qualify bound nothing: {not}"));
        let sluice = StandIn::quiet("sluice");
        match a_check_asked(&binding, &head) {
            Err(SeamError::Refused(refused)) => assert_eq!(
                refused.why,
                timber_seams::Why::NotAsked {
                    revision: head.clone(),
                    checks: vec![timber_seams::Check::new("cli:test")],
                    because: timber_seams::NoAsk::CiJob,
                }
            ),
            other => panic!("a job's ask for a check answered {other:?}"),
        }
        assert_eq!(sluice.calls().len(), 0, "a job ran sluice");
        let landing = binding.seams.landing.as_ref();
        assert_eq!(
            remote_read(&host, landing, &head).as_deref(),
            Some("origin")
        );
    }
}

// Requirement: An account's drive in a job is bound to its sign-in's registry
// Requirement: timber reads no registry variable

/// A CI job's host file naming `[store] registry = "localhost:5000/other"`,
/// its landing the branch of `origin`, signing as `main`'s workflow, and a
/// checkout of `Acme/Site`.
fn a_jobs_checkout_naming_another_registry(host: &Host) -> PathBuf {
    host.write(
        "[store]\nregistry = \"localhost:5000/other\"\n\n[landing]\nbranch = { remote = \"origin\" }\n\n\
         [signing]\nsigner = \"main\"\nworkflow = \"github-actions\"\n",
    );
    let (repo, _) = committed(host, None);
    git2::Repository::open(&repo)
        .unwrap()
        .remote("origin", "https://github.com/Acme/Site.git")
        .unwrap();
    repo
}

/// The registry a job's trade answers the drive `d1`'s path in.
fn acme_shop() -> JobRegistry {
    JobRegistry::Named(job::SignedIn {
        name: "localhost:5000/acme".into(),
        path: "shop".into(),
        hosted: false,
    })
}

#[test]
fn a_jobs_publish_of_an_accounts_drive_binds_its_trades_registry_and_not_the_files() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let binding = host
        .bind_job(&repo, For::Publish, JobSync::answered(acme_shop(), &[]))
        .unwrap_or_else(|not| panic!("the job's publish bound nothing: {not}"));
    assert_eq!(
        binding.store,
        Source::new(Seam::Store, "registry localhost:5000/acme/shop")
    );
    assert_eq!(
        binding.seams.roots.bound(),
        Ok(Some(RepositoryName {
            owner: "Acme".into(),
            name: "Site".into(),
        }))
    );
}

#[test]
fn a_jobs_timber_registry_changes_no_binding() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let job = JobSync::answered(acme_shop(), &[("TIMBER_REGISTRY", "localhost:5000/other")]);
    let binding = host
        .bind_job(&repo, For::Publish, job)
        .unwrap_or_else(|not| panic!("the job's publish bound nothing: {not}"));
    assert_eq!(
        binding.store,
        Source::new(Seam::Store, "registry localhost:5000/acme/shop")
    );
}

// Requirement: A job's hosted registry is signed in to as the job

/// A job of the drive `d1` whose trade answered the registry at `stub`'s
/// host, `acme` there and the path `shop`, `hosted` or not, its cloud the
/// realm served at `cloud` and its token endpoint `endpoint`'s.
fn a_job_of_the_registry_at(
    stub: &crate::profiles::store::registry::stub::Stub,
    hosted: bool,
    cloud: u16,
    endpoint: &crate::profiles::loopback::Loopback,
) -> JobSync {
    let (address, url) = (
        format!("http://127.0.0.1:{cloud}"),
        format!("{}/token?api-version=2.0", endpoint.address()),
    );
    JobSync::answered(
        JobRegistry::Named(job::SignedIn {
            name: format!("127.0.0.1:{}/acme", stub.port),
            path: "shop".into(),
            hosted,
        }),
        &[
            (job::TIMBER_CLOUD, address.as_str()),
            (TOKEN_URL, url.as_str()),
            (TOKEN_BEARER, "the job's bearer"),
        ],
    )
}

/// A stub registry asking a `Bearer` token of the realm served at
/// `realm`.
fn asking_a_token_of(realm: u16) -> crate::profiles::store::registry::stub::Stub {
    use crate::profiles::store::registry::stub::{Asks, Behaviour, Stub};
    Stub::start(
        Behaviour {
            asks: Some(Asks::TokenOf(realm)),
            ..Behaviour::default()
        },
        &[],
    )
}

#[test]
fn a_jobs_hosted_registry_signs_in_as_the_job() {
    use crate::profiles::store::registry::stand_ins::{audiences, passwords, realm};
    use crate::profiles::store::registry::under_docker_config;

    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let (cloud, asked) = realm();
    let stub = asking_a_token_of(cloud);
    let endpoint = stand_ins::token_endpoint();
    let job = a_job_of_the_registry_at(&stub, true, cloud, &endpoint);
    let login = passwords(&[&stub]);
    let root = format!("registry 127.0.0.1:{}/acme/shop", stub.port);

    let publish = host
        .bind_job(&repo, For::Publish, job.clone())
        .unwrap_or_else(|not| panic!("the job's publish bound nothing: {not}"));
    assert_eq!(publish.store, Source::new(Seam::Store, root.as_str()));
    under_docker_config(login.path(), || {
        publish.seams.store.put_bytes(b"an artifact")
    })
    .unwrap();
    let published = asked.lock().unwrap().len();
    assert!(published > 0, "the publish asked the cloud's realm nothing");
    drop(publish);

    let apply = host
        .bind_job(&repo, For::Apply, job)
        .unwrap_or_else(|not| panic!("the job's apply bound nothing: {not}"));
    let recorded = apply
        .seams
        .stores
        .open(&Source::new(Seam::Store, root.as_str()))
        .unwrap();
    let read = under_docker_config(login.path(), || recorded.resolve(&Name::new("v0.1.0")));
    assert!(matches!(read, Err(SeamError::Absent(_))), "{read:?}");

    let realmed = asked.lock().unwrap().clone();
    assert!(
        realmed.len() > published,
        "the record's store asked the realm nothing"
    );
    for (n, ask) in realmed.iter().enumerate() {
        assert_eq!(ask.method, "POST", "{ask:?}");
        assert_eq!(ask.field("grant_type").as_deref(), Some("refresh_token"));
        assert_eq!(ask.field("refresh_token"), Some(format!("id-{}", n + 1)));
    }
    assert_eq!(
        audiences(&endpoint),
        vec![format!("http://127.0.0.1:{cloud}"); realmed.len()]
    );
    let sent = stub.asked();
    assert!(
        sent.iter().all(|a| !a
            .authorization
            .as_deref()
            .is_some_and(|g| g.starts_with("Basic "))),
        "a password was sent: {sent:#?}"
    );
}

#[test]
fn a_jobs_outside_registry_signs_in_nowhere() {
    use crate::profiles::store::registry::stand_ins::{audiences, basic, passwords, realm};
    use crate::profiles::store::registry::under_docker_config;

    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let (other_realm, asked) = realm();
    let stub = asking_a_token_of(other_realm);
    let (cloud, at_cloud) = realm();
    let endpoint = stand_ins::token_endpoint();
    let job = a_job_of_the_registry_at(&stub, false, cloud, &endpoint);
    let login = passwords(&[&stub]);

    let publish = host
        .bind_job(&repo, For::Publish, job)
        .unwrap_or_else(|not| panic!("the job's publish bound nothing: {not}"));
    under_docker_config(login.path(), || {
        publish.seams.store.put_bytes(b"an artifact")
    })
    .unwrap();

    let realmed = asked.lock().unwrap().clone();
    assert!(
        !realmed.is_empty(),
        "the registry's realm was asked nothing"
    );
    for ask in &realmed {
        assert_eq!(ask.method, "GET", "{ask:?}");
        assert_eq!(
            ask.authorization.as_deref(),
            Some(format!("Basic {}", basic()).as_str())
        );
    }
    assert!(
        audiences(&endpoint).is_empty(),
        "an identity token was asked"
    );
    assert!(at_cloud.lock().unwrap().is_empty());
}

#[test]
fn a_jobs_push_of_an_accounts_drive_reaches_its_store_in_binding() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let words = "No drive of yours holds this repository.";
    let (endpoint, cloud) = (
        stand_ins::token_endpoint(),
        stand_ins::cloud(
            404,
            serde_json::json!({ "refused": "store", "words": words }),
        ),
    );
    match host.bind_job(&repo, For::Push, stand_ins::standing_in(&endpoint, &cloud)) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.what.contains("timber_d1"), "{u:?}");
            assert!(u.said.unwrap_or_default().contains(words));
        }
        Err(other) => panic!("the job's push answered {other:?}"),
        Ok(_) => panic!("the job's push bound with no trade"),
    }
    assert_eq!(cloud.asked_at(job::TRADE).len(), 1);
}

// Requirement: A job whose account names no registry writes none

#[test]
fn a_job_whose_account_names_no_registry_binds_a_store_refusing_each_put() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let binding = host
        .bind_job(
            &repo,
            For::Publish,
            JobSync::answered(JobRegistry::None, &[]),
        )
        .unwrap_or_else(|not| panic!("the job's publish bound nothing: {not}"));
    match binding.seams.store.put_bytes(b"an artifact") {
        Err(SeamError::Refused(r)) => {
            assert_eq!(r.why, Why::NoRegistry { drive: "d1".into() });
            let said = r.why.to_string();
            assert!(said.contains("d1"), "{said}");
            assert!(said.contains("account's settings"), "{said}");
        }
        other => panic!("the put answered {other:?}"),
    }
    assert!(matches!(
        binding.seams.roots.bound(),
        Err(SeamError::Refused(_))
    ));
}

// Requirement: A job whose cloud names no registry binds none

#[test]
fn a_job_whose_cloud_names_no_registry_is_unreadable_naming_the_cloud() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    match host.bind_job(
        &repo,
        For::Publish,
        JobSync::answered(JobRegistry::Unnamed(None), &[]),
    ) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, job::cloud_source());
            assert!(u.what.contains("https://app.timber.dev"), "{u:?}");
            assert!(u.what.contains("d1"), "{u:?}");
            let said = u.said.unwrap_or_default();
            assert!(said.contains("named no registry"), "{said}");
        }
        Err(other) => panic!("the job's publish answered {other:?}"),
        Ok(_) => panic!("the job's publish bound"),
    }
}

#[test]
fn a_job_whose_cloud_names_a_registry_in_version_1s_form_is_unreadable_naming_it() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let version_1 = JobRegistry::Unnamed(Some("\"localhost:5000/acme/shop\"".into()));
    match host.bind_job(&repo, For::Publish, JobSync::answered(version_1, &[])) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, job::cloud_source());
            assert!(u.what.contains("https://app.timber.dev"), "{u:?}");
            assert!(u.what.contains("d1"), "{u:?}");
            let said = u.said.unwrap_or_default();
            assert!(
                said.contains("https://app.timber.dev named \"localhost:5000/acme/shop\""),
                "{said}"
            );
            assert!(said.contains("name, path and hosted"), "{said}");
            assert!(said.contains("/ci/v2/sync-token"), "{said}");
        }
        Err(other) => panic!("the job's publish answered {other:?}"),
        Ok(_) => panic!("the job's publish bound"),
    }
}

// Requirement: A drive of no account is bound by the file

#[test]
fn a_jobs_publish_of_local_binds_the_files_store_and_makes_no_trade() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let (endpoint, cloud) = (
        stand_ins::token_endpoint(),
        stand_ins::cloud(200, serde_json::json!({})),
    );
    let binding = host
        .bind_job_of(
            &repo,
            For::Publish,
            stand_ins::standing_in(&endpoint, &cloud),
            &open::local(),
        )
        .unwrap_or_else(|not| panic!("the job's publish of local bound nothing: {not}"));
    assert_eq!(
        binding.store,
        Source::new(Seam::Store, "registry localhost:5000/other")
    );
    assert!(cloud.asked().is_empty(), "a trade was made for local");
    assert!(endpoint.asked().is_empty());
}

// Requirement: An attached host binds the registry of an account's drive
// Requirement: An attached host with no registry writes none
// Requirement: A consumer's layout reads through the host's store
// Requirement: A drive of no account is bound by the file

/// An accounts folder in the host's directory, one account's `host.toml`
/// naming the drive `d1` where `naming`, and none otherwise.
fn accounts(host: &Host, naming: bool) -> PathBuf {
    let accounts = host.dir.path().join("accounts");
    let folder = accounts.join("acc-a");
    fs::create_dir_all(&folder).unwrap();
    if naming {
        weir_attach::write_attachment(
            &folder.join(open::HOST_TOML),
            &weir_attach::Attachment {
                host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
                account_id: "acc-a".into(),
                cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
                drives: vec![weir_attach::Drive {
                    id: "d1".into(),
                    name: None,
                    stores: vec!["timber".into()],
                }],
                tools: Default::default(),
            },
        )
        .unwrap();
    }
    accounts
}

/// A host file naming `[store] layout` at `srv/timber` in the host's
/// directory, which is not there, its landing the branch of `origin`, and
/// a checkout of `acme/site`; the layout's path.
fn a_layout_host(host: &Host) -> (PathBuf, PathBuf) {
    let layout = host.dir.path().join("srv/timber");
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{ remote = \"origin\" }}\n",
        layout.display()
    ));
    let (repo, _) = committed(host, None);
    git2::Repository::open(&repo)
        .unwrap()
        .remote("origin", "https://github.com/acme/site.git")
        .unwrap();
    (repo, layout)
}

/// Every command that writes the registry of an account's drive.
const WRITERS: [For; 6] = [
    For::Publish,
    For::Rebuild,
    For::Push,
    For::Left,
    For::Folder,
    For::Prune,
];

/// The serving process of `host`, which answers each ask of a store with
/// `does`.
fn a_serving_process(
    host: &Host,
    does: impl Fn(&str) -> Does + Send + Sync + 'static,
) -> serving::StandIn {
    fs::create_dir_all(host.state()).unwrap();
    serving::StandIn::start(
        &host.state(),
        serving::hello(PROTOCOL, "0.51.0", true),
        None,
        does,
    )
}

/// The serving process of `host`, which answers that the cloud names the
/// registry `name` with the path `shop`, `hosted` or not, and gives its n-th
/// registry statement as `statement-<n>`.
fn a_serving_process_naming(host: &Host, name: &str, hosted: bool) -> serving::StandIn {
    let registry = serde_json::json!({ "name": name, "path": "shop", "hosted": hosted });
    let given = std::sync::atomic::AtomicUsize::new(0);
    a_serving_process(host, move |line| {
        match serde_json::from_str::<Asked>(line).unwrap().ask {
            Ask::Registry => serving::ok(registry.clone()),
            Ask::RegistryStatement { .. } => {
                let n = given.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                serving::ok(format!("statement-{n}").into())
            }
            other => panic!("the process was asked {other:?}"),
        }
    })
}

/// The origin of each registry statement that `process` was asked.
fn statements_asked(process: &serving::StandIn) -> Vec<String> {
    process
        .heard()
        .iter()
        .filter_map(
            |line| match serde_json::from_str::<Asked>(line).unwrap().ask {
                Ask::RegistryStatement { origin } => Some(origin),
                _ => None,
            },
        )
        .collect()
}

#[test]
fn an_attached_hosts_writers_bind_the_registry_that_the_serving_process_names() {
    let host = Host::new();
    let (repo, layout) = a_layout_host(&host);
    let accounts = accounts(&host, true);
    let process = a_serving_process_naming(&host, "localhost:5000/acme", true);
    for command in WRITERS {
        let binding = host
            .bind_attached(&repo, command, &accounts)
            .unwrap_or_else(|not| panic!("{command:?} bound nothing: {not}"));
        assert_eq!(
            binding.store,
            Source::new(Seam::Store, "registry localhost:5000/acme/shop"),
            "{command:?}"
        );
    }
    let asked: Vec<Ask> = process
        .heard()
        .iter()
        .map(|line| serde_json::from_str::<Asked>(line).unwrap().ask)
        .collect();
    assert_eq!(asked, WRITERS.map(|_| Ask::Registry));
    assert!(
        !layout.exists(),
        "a layout was made at {}",
        layout.display()
    );
}

#[test]
fn an_attached_host_whose_account_names_no_registry_binds_a_store_refusing_each_put() {
    let host = Host::new();
    let (repo, _) = a_layout_host(&host);
    let _process = a_serving_process(&host, |_| serving::ok(serde_json::Value::Null));
    let accounts = accounts(&host, true);
    for command in WRITERS {
        let binding = host
            .bind_attached(&repo, command, &accounts)
            .unwrap_or_else(|not| panic!("{command:?} bound nothing: {not}"));
        match binding.seams.store.put_bytes(b"an entry") {
            Err(SeamError::Refused(r)) => {
                assert_eq!(r.why, Why::NoRegistry { drive: "d1".into() }, "{command:?}")
            }
            other => panic!("the put of {command:?} answered {other:?}"),
        }
    }
}

#[test]
fn an_attached_host_whose_sync_gives_no_token_is_unreadable_in_its_words() {
    let host = Host::new();
    let (repo, _) = a_layout_host(&host);
    let _process = a_serving_process(&host, |_| {
        let answer = Err(SeamError::unreadable(
            &Source::new(Seam::DriveStore, "drive, timber_d1"),
            "the drive's registry",
            Some("the cloud answered 503".into()),
        ));
        Does::Says(serde_json::to_string(&Answer { answer }).unwrap())
    });
    let accounts = accounts(&host, true);
    for command in WRITERS {
        match host.bind_attached(&repo, command, &accounts) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.said.as_deref(), Some("the cloud answered 503"));
            }
            Err(other) => panic!("{command:?} answered {other:?}"),
            Ok(_) => panic!("{command:?} bound"),
        }
    }
}

// Requirement: An attached host's push refuses an outside registry

#[test]
fn an_attached_hosts_push_to_an_outside_registry_is_refused_naming_it() {
    use crate::profiles::store::registry::stand_ins::realm;
    use crate::profiles::store::registry::under_docker_config;

    let host = Host::new();
    let (repo, _) = a_layout_host(&host);
    let accounts = accounts(&host, true);
    let (port, asked) = realm();
    let stub = asking_a_token_of(port);
    let name = format!("127.0.0.1:{}/acme", stub.port);
    let process = a_serving_process_naming(&host, &name, false);
    // A Docker configuration that fails each read of it.
    let broken = TempDir::new().unwrap();
    fs::write(broken.path().join("config.json"), "no configuration").unwrap();
    under_docker_config(broken.path(), || {
        for command in [For::Push, For::Left, For::Folder] {
            match host.bind_attached(&repo, command, &accounts) {
                Err(SeamError::Refused(refused)) => {
                    let said = refused.said.unwrap();
                    assert!(said.contains(&format!("{name}/shop")), "{said}");
                }
                Err(other) => panic!("{command:?} answered {other:?}"),
                Ok(_) => panic!("{command:?} bound an outside registry"),
            }
        }
        assert!(stub.asked().is_empty(), "a push reached the registry");

        for command in [For::Publish, For::Rebuild, For::Prune] {
            let bound = host
                .bind_attached(&repo, command, &accounts)
                .unwrap_or_else(|not| panic!("{command:?} bound nothing: {not}"));
            let named = format!("registry {name}/shop");
            assert_eq!(bound.store, Source::new(Seam::Store, named));
            match bound.seams.store.resolve(&Name::new("v0.1.0")) {
                Err(SeamError::Unreadable(not)) => {
                    assert_eq!(not.said.as_deref(), Some("Unable to read config"))
                }
                other => panic!("{command:?} read no Docker configuration: {other:?}"),
            }
        }
    });
    assert!(statements_asked(&process).is_empty());
    assert!(asked.lock().unwrap().is_empty());
}

// Requirement: An attached host signs in to the hosted registry with its key

#[test]
fn an_attached_hosts_push_signs_in_with_its_statement_for_timbers_cloud() {
    use crate::profiles::store::registry::stand_ins::{passwords, realm};
    use crate::profiles::store::registry::under_docker_config;

    let host = Host::new();
    let (repo, _) = a_layout_host(&host);
    // Its host.toml names the origin http://127.0.0.1:9.
    let accounts = accounts(&host, true);
    let (port, asked) = realm();
    let cloud = format!("http://127.0.0.1:{port}");
    let stub = asking_a_token_of(port);
    let login = passwords(&[&stub]);
    let process = a_serving_process_naming(&host, &format!("127.0.0.1:{}/acme", stub.port), true);

    let push = host
        .bind_attached_with(&repo, For::Left, &accounts, Some(&cloud), None)
        .unwrap_or_else(|not| panic!("the push bound nothing: {not}"));
    under_docker_config(login.path(), || {
        let store = &push.seams.store;
        let entry = store.put_bytes(b"a cache entry").unwrap().digest;
        store.name(&Name::new("cache/b7e1"), &entry, None).unwrap();
    });
    let pushed = asked.lock().unwrap().clone();
    assert!(!pushed.is_empty(), "the push asked the cloud nothing");
    for ask in &pushed {
        let scope = ask.field("scope").unwrap();
        assert!(
            scope.starts_with("repository:acme/shop/acme/site/cache/moon:"),
            "{scope}"
        );
    }

    let root = format!("registry 127.0.0.1:{}/acme/shop", stub.port);
    let recorded = push.seams.stores.open(&Source::new(Seam::Store, root));
    let read = under_docker_config(login.path(), || {
        recorded.unwrap().resolve(&Name::new("v0.1.0"))
    });
    assert!(matches!(read, Err(SeamError::Absent(_))), "{read:?}");

    let realmed = asked.lock().unwrap().clone();
    assert!(
        realmed.len() > pushed.len(),
        "the record's store asked nothing"
    );
    for (n, ask) in realmed.iter().enumerate() {
        assert_eq!(ask.method, "POST", "{ask:?}");
        assert_eq!(ask.field("grant_type").as_deref(), Some("refresh_token"));
        let statement = format!("statement-{}", n + 1);
        assert_eq!(ask.field("refresh_token"), Some(statement));
    }
    assert_eq!(statements_asked(&process), vec![cloud; realmed.len()]);
    assert!(
        stub.asked().iter().all(|a| !a
            .authorization
            .as_deref()
            .is_some_and(|sent| sent.starts_with("Basic "))),
        "a person's login was sent"
    );

    // With TIMBER_CLOUD not set, the origin is timber's cloud, so the
    // stub's realm is refused.
    let push = host.bind_attached(&repo, For::Left, &accounts).unwrap();
    match push.seams.store.put_bytes(b"another entry") {
        Err(SeamError::Refused(refused)) => {
            let said = refused.said.unwrap();
            assert!(said.contains("https://app.timber.dev"), "{said}");
        }
        other => panic!("the realm of another cloud answered {other:?}"),
    }
    assert_eq!(asked.lock().unwrap().len(), realmed.len());
    match host.bind_attached_with(&repo, For::Left, &accounts, Some("http://c.example"), None) {
        Err(SeamError::Refused(refused)) => {
            assert!(refused.said.unwrap().contains("TIMBER_CLOUD"));
        }
        Err(other) => panic!("a cloud over plain http answered {other:?}"),
        Ok(_) => panic!("a cloud over plain http bound"),
    }
}

// Requirement: An attached host's reader signs in to the hosted registry
// Requirement: A cloud that is away stops no read of an outside registry

/// Every command that reads the versions of an account's drive where their
/// records name them, and sync, which binds the file's store.
const READERS: [For; 7] = [
    For::Promote,
    For::Follow,
    For::Apply,
    For::Verify,
    For::Status,
    For::Qualify,
    For::Sync,
];

/// What `binding` answers for the name `v0.1.0` in the store that a record
/// names `registry <root>`, under the Docker configuration in `login`.
fn read_at(binding: &Binding, root: &str, login: &Path) -> SeamResult<timber_seams::Digest> {
    let named = Source::new(Seam::Store, format!("registry {root}"));
    crate::profiles::store::registry::under_docker_config(login, || {
        let store = binding.seams.stores.open(&named)?;
        store.resolve(&Name::new("v0.1.0"))
    })
}

/// How many times `process` was asked for the drive's registry.
fn registries_asked(process: &serving::StandIn) -> usize {
    let asks = |line: &&String| {
        let asked = serde_json::from_str::<Asked>(line).unwrap();
        asked.ask == Ask::Registry
    };
    process.heard().iter().filter(asks).count()
}

#[test]
fn an_attached_hosts_readers_sign_in_with_its_statement_at_the_hosted_registry() {
    use crate::profiles::store::registry::stand_ins::{passwords, realm};

    let host = Host::new();
    let (repo, _) = a_layout_host(&host);
    let accounts = accounts(&host, true);
    let (port, asked) = realm();
    let cloud = format!("http://127.0.0.1:{port}");
    let stub = asking_a_token_of(port);
    let login = passwords(&[&stub]);
    let at = format!("127.0.0.1:{}/acme", stub.port);
    let process = a_serving_process_naming(&host, &at, true);
    for (n, command) in READERS.into_iter().enumerate() {
        let binding = host
            .bind_attached_with(&repo, command, &accounts, Some(&cloud), None)
            .unwrap_or_else(|not| panic!("{command:?} bound nothing: {not}"));
        assert_eq!(
            registries_asked(&process),
            n,
            "{command:?} asked in binding"
        );
        // The drive's own record, and one of another drive at the same host.
        for path in ["shop", "tools"] {
            let read = read_at(&binding, &format!("{at}/{path}"), login.path());
            assert!(
                matches!(read, Err(SeamError::Absent(_))),
                "{command:?}: {read:?}"
            );
        }
        assert_eq!(registries_asked(&process), n + 1, "{command:?}");
    }
    let realmed = asked.lock().unwrap().clone();
    let scopes: Vec<_> = realmed
        .iter()
        .filter_map(|ask| ask.field("scope"))
        .collect();
    let each = ["shop", "tools"].map(|path| format!("repository:acme/{path}/acme/site:pull"));
    assert_eq!(scopes, READERS.map(|_| each.clone()).concat());
    for (n, ask) in realmed.iter().enumerate() {
        assert_eq!(ask.method, "POST", "{ask:?}");
        let statement = format!("statement-{}", n + 1);
        assert_eq!(ask.field("refresh_token"), Some(statement));
    }
    assert_eq!(statements_asked(&process), vec![cloud; realmed.len()]);
    let sent = stub.asked();
    let basic = |sent: &str| sent.starts_with("Basic ");
    assert!(
        !sent
            .iter()
            .any(|a| a.authorization.as_deref().is_some_and(basic)),
        "a person's login was sent"
    );
}

#[test]
fn an_attached_hosts_reader_reads_an_outside_registry_with_its_docker_login_and_asks_no_cloud() {
    use crate::profiles::store::registry::stand_ins::{basic, passwords, realm};

    let host = Host::new();
    let (repo, _) = a_layout_host(&host);
    let accounts = accounts(&host, true);
    let (cloud, at_cloud) = realm();
    let cloud = format!("http://127.0.0.1:{cloud}");
    let (other, asked) = realm();
    let outside = asking_a_token_of(other);
    let login = passwords(&[&outside]);
    let process = a_serving_process_naming(&host, "registry.example/acme", true);
    for command in READERS {
        let binding = host
            .bind_attached_with(&repo, command, &accounts, Some(&cloud), None)
            .unwrap_or_else(|not| panic!("{command:?} bound nothing: {not}"));
        let root = format!("127.0.0.1:{}/r1", outside.port);
        let read = read_at(&binding, &root, login.path());
        assert!(
            matches!(read, Err(SeamError::Absent(_))),
            "{command:?}: {read:?}"
        );
    }
    let realmed = asked.lock().unwrap().clone();
    assert_eq!(realmed.len(), READERS.len());
    for ask in &realmed {
        assert_eq!(ask.method, "GET", "{ask:?}");
        let sent = format!("Basic {}", basic());
        assert_eq!(ask.authorization.as_deref(), Some(sent.as_str()));
    }
    assert!(process.heard().is_empty(), "the cloud was asked");
    assert!(at_cloud.lock().unwrap().is_empty());
}

#[test]
fn a_registry_that_names_the_clouds_realm_and_is_not_the_drives_gets_no_statement() {
    use crate::profiles::store::registry::stand_ins::{passwords, realm};

    let host = Host::new();
    let (repo, _) = a_layout_host(&host);
    let accounts = accounts(&host, true);
    let (port, asked) = realm();
    let cloud = format!("http://127.0.0.1:{port}");
    let other = asking_a_token_of(port);
    let login = passwords(&[&other]);
    let root = format!("127.0.0.1:{}/acme/shop", other.port);
    // Another host, and the same host where the cloud marks it not its own.
    for (name, hosted) in [
        ("registry.example/acme".to_string(), true),
        (format!("127.0.0.1:{}/acme", other.port), false),
    ] {
        let process = a_serving_process_naming(&host, &name, hosted);
        let verify = host
            .bind_attached_with(&repo, For::Verify, &accounts, Some(&cloud), None)
            .unwrap_or_else(|not| panic!("verify bound nothing: {not}"));
        let read = read_at(&verify, &root, login.path());
        assert!(matches!(read, Err(SeamError::Absent(_))), "{read:?}");
        assert_eq!(registries_asked(&process), 1);
        assert!(
            statements_asked(&process).is_empty(),
            "a statement was asked"
        );
    }
    let methods: Vec<_> = asked
        .lock()
        .unwrap()
        .iter()
        .map(|a| a.method.clone())
        .collect();
    assert_eq!(methods, ["GET", "GET"]);
}

#[test]
fn a_cloud_that_is_away_fails_the_hosted_registry_alone_and_says_so() {
    use crate::profiles::store::registry::stand_ins::{passwords, realm};
    use crate::profiles::store::registry::stub::{Behaviour, Stub};

    let host = Host::new();
    let (repo, _) = a_layout_host(&host);
    let accounts = accounts(&host, true);
    let (port, at_cloud) = realm();
    let cloud = format!("http://127.0.0.1:{port}");
    let hosted = asking_a_token_of(port);
    let open = Stub::start(Behaviour::default(), &[]);
    let (other, _) = realm();
    let outside = asking_a_token_of(other);
    let login = passwords(&[&hosted, &outside]);
    let process = a_serving_process(&host, |_| {
        let answer = Err(SeamError::unreadable(
            &Source::new(Seam::DriveStore, "drive, timber_d1"),
            "the drive's registry",
            Some("the cloud answered 503".into()),
        ));
        Does::Says(serde_json::to_string(&Answer { answer }).unwrap())
    });
    for command in READERS {
        let binding = host
            .bind_attached_with(&repo, command, &accounts, Some(&cloud), None)
            .unwrap_or_else(|not| panic!("{command:?} bound nothing: {not}"));
        for stub in [&open, &outside] {
            let read = read_at(
                &binding,
                &format!("127.0.0.1:{}/r1", stub.port),
                login.path(),
            );
            assert!(
                matches!(read, Err(SeamError::Absent(_))),
                "{command:?}: {read:?}"
            );
        }
        let at = format!("127.0.0.1:{}", hosted.port);
        let before = registries_asked(&process);
        for _ in 0..2 {
            match read_at(&binding, &format!("{at}/acme/shop"), login.path()) {
                Err(SeamError::Unreadable(not)) => {
                    let said = format!("{}: {}", not.what, not.said.unwrap());
                    for word in [&at, &cloud, "could not be asked", "the cloud answered 503"] {
                        assert!(said.contains(word), "no {word}: {said}");
                    }
                }
                other => panic!("{command:?} answered {other:?}"),
            }
        }
        assert_eq!(registries_asked(&process), before + 1, "{command:?}");
    }
    assert!(at_cloud.lock().unwrap().is_empty());
    assert!(
        hosted.asked().iter().all(|a| a.authorization.is_none()),
        "a login was sent to the hosted registry"
    );
}

#[test]
fn an_attached_hosts_reader_with_no_login_says_whose_sign_in_the_registry_wants() {
    use crate::profiles::store::registry::stub::{Asks, Behaviour, Stub};

    let host = Host::new();
    let (repo, _) = a_layout_host(&host);
    let accounts = accounts(&host, true);
    let none = TempDir::new().unwrap();
    let wants = Stub::start(
        Behaviour {
            asks: Some(Asks::Basic),
            ..Behaviour::default()
        },
        &[],
    );
    let verify = host.bind_attached(&repo, For::Verify, &accounts).unwrap();
    let at = format!("127.0.0.1:{}", wants.port);
    match read_at(&verify, &format!("{at}/r1"), none.path()) {
        Err(SeamError::Refused(refused)) => {
            let said = refused.said.unwrap();
            for word in [
                format!("{at} asks for a sign-in, and none was given"),
                format!("docker login {at}"),
                "authentication required".into(),
            ] {
                assert!(said.contains(&word), "no {word}: {said}");
            }
        }
        other => panic!("a registry with no login answered {other:?}"),
    }
}

// Requirement: A pool's push of a folder takes the registry its run gives

/// A Docker configuration of a run's: a folder whose `config.json` is
/// `config`.
fn a_runs_folder(config: serde_json::Value) -> TempDir {
    let folder = TempDir::new().unwrap();
    fs::write(folder.path().join("config.json"), config.to_string()).unwrap();
    folder
}

/// A run's folder that holds one login for the registry at `host`.
fn a_runs_login(host: &str) -> TempDir {
    a_runs_folder(serde_json::json!({
        "auths": { host: { "identitytoken": "the run's grant" } }
    }))
}

/// What a run gives its push: `address`, and `folder` as `DOCKER_CONFIG`.
fn given_by(address: impl AsRef<OsStr>, folder: Option<&Path>) -> Option<RunRegistry> {
    Some(RunRegistry {
        address: address.as_ref().to_os_string(),
        docker_config: folder.map(|folder| folder.as_os_str().to_os_string()),
    })
}

/// The binding of `command` for the drive `d1` in a pool's run that gives
/// `address` as `SLUICE_REGISTRY` and `folder` as `DOCKER_CONFIG`, the job's
/// trades answering [`acme_shop`].
fn in_a_run(
    host: &Host,
    repo: &Path,
    command: For,
    address: &str,
    folder: Option<&Path>,
) -> SeamResult<Binding> {
    let job = JobSync::answered(acme_shop(), &[]);
    host.bind_run_of(repo, command, job, &d1(), given_by(address, folder))
}

#[test]
fn a_pools_push_of_a_folder_binds_the_registry_its_run_gives_and_makes_no_trade() {
    const GIVEN: &str = "registry.timber.dev/acme/shop";
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let login = a_runs_login("registry.timber.dev");
    let (endpoint, cloud) = (
        stand_ins::token_endpoint(),
        stand_ins::cloud(200, serde_json::json!({})),
    );
    for drive in [d1(), open::local()] {
        let job = stand_ins::standing_in(&endpoint, &cloud);
        let run = given_by(GIVEN, Some(login.path()));
        let binding = host
            .bind_run_of(&repo, For::Folder, job, &drive, run)
            .unwrap_or_else(|not| panic!("the run's push bound nothing: {not}"));
        assert_eq!(
            binding.store,
            Source::new(Seam::Store, format!("registry {GIVEN}"))
        );
        assert_eq!(
            binding.seams.roots.bound(),
            Ok(Some(RepositoryName {
                owner: "Acme".into(),
                name: "Site".into(),
            }))
        );
    }
    assert!(cloud.asked().is_empty(), "a trade was made");
    assert!(
        endpoint.asked().is_empty(),
        "an identity token was asked for"
    );
    assert!(!open::folder(&host.state(), &d1()).exists());

    // A job whose run gives no address signs in by itself.
    let job = JobSync::answered(acme_shop(), &[]);
    let binding = host.bind_job(&repo, For::Folder, job).unwrap();
    assert_eq!(
        binding.store,
        Source::new(Seam::Store, "registry localhost:5000/acme/shop")
    );
}

#[test]
fn a_run_registry_that_is_empty_in_a_job_is_refused_by_name_and_asks_no_token() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let login = a_runs_login("localhost:5000");
    // The job has an identity token at hand, and a cloud that would trade it.
    let (endpoint, cloud) = (
        stand_ins::token_endpoint(),
        stand_ins::cloud(200, serde_json::json!({})),
    );
    for drive in [d1(), open::local()] {
        for folder in [None, Some(login.path())] {
            let job = stand_ins::standing_in(&endpoint, &cloud);
            let run = given_by("", folder);
            let said = refused_run(host.bind_run_of(&repo, For::Folder, job, &drive, run));
            assert!(said.contains("SLUICE_REGISTRY is set and empty"), "{said}");
        }
    }
    assert!(endpoint.asked().is_empty(), "an identity token was asked");
    assert!(cloud.asked().is_empty(), "a trade was made");

    // Outside a job the push has no job to sign in as, and takes the file's
    // store, as with no address.
    let push = host
        .bind_place(&repo, For::Folder, &open::local(), None, given_by("", None))
        .unwrap_or_else(|not| panic!("the push bound nothing: {not}"));
    let files = Source::new(Seam::Store, "registry localhost:5000/other");
    assert_eq!(push.store, files);
}

/// The words with which a run's push is refused in binding.
fn refused_run(bound: SeamResult<Binding>) -> String {
    match bound {
        Err(SeamError::Refused(refused)) => refused.said.unwrap(),
        Err(other) => panic!("the push answered {other:?}"),
        Ok(_) => panic!("the push bound"),
    }
}

#[test]
fn a_run_registry_that_is_no_text_is_given_and_unreadable_naming_the_variable() {
    use std::os::unix::ffi::OsStrExt as _;

    let address = OsStr::from_bytes(b"registry.timber.dev/acme\xff");
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let login = a_runs_login("registry.timber.dev");
    let run = RunRegistry::given(|setting| match setting {
        "SLUICE_REGISTRY" => Some(address.to_os_string()),
        "DOCKER_CONFIG" => Some(login.path().as_os_str().to_os_string()),
        _ => None,
    });
    assert_eq!(run, given_by(address, Some(login.path())));
    let job = JobSync::answered(acme_shop(), &[]);
    match host.bind_run_of(&repo, For::Folder, job, &d1(), run) {
        Err(SeamError::Unreadable(not)) => {
            assert!(not.what.contains("SLUICE_REGISTRY"), "{not:?}");
            assert!(not.what.contains("registry.timber.dev/acme"), "{not:?}");
            assert!(not.said.as_ref().unwrap().contains("UTF-8"), "{not:?}");
        }
        Err(other) => panic!("the push answered {other:?}"),
        Ok(_) => panic!("the push bound"),
    }
    assert_eq!(RunRegistry::given(|_| None), None);
}

#[test]
fn a_runs_docker_folder_that_is_relative_or_in_the_checkout_is_refused_by_name() {
    use std::os::unix::fs::symlink;

    const GIVEN: &str = "registry.timber.dev/acme/shop";
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let login = a_runs_login("registry.timber.dev");
    let within = repo.join("docker");
    fs::create_dir(&within).unwrap();
    let config = fs::read(login.path().join("config.json")).unwrap();
    fs::write(within.join("config.json"), config).unwrap();
    let links = TempDir::new().unwrap();
    let into = links.path().join("into");
    symlink(&within, &into).unwrap();
    let out_of = repo.join("out-of");
    symlink(login.path(), &out_of).unwrap();
    let around = Path::new("/any/..").join(within.strip_prefix("/").unwrap());

    let push = |at: &Path, folder: &Path| in_a_run(&host, at, For::Folder, GIVEN, Some(folder));
    let relative = Path::new("docker");
    let said = refused_run(push(&repo, relative));
    assert!(said.contains("DOCKER_CONFIG names docker"), "{said}");
    assert!(said.contains("no absolute path"), "{said}");
    for folder in [&within, &into, &out_of, &around, &repo, &repo.join("none")] {
        let said = refused_run(push(&repo, folder));
        assert!(said.contains("DOCKER_CONFIG"), "{said}");
        assert!(said.contains(&folder.display().to_string()), "{said}");
        assert!(said.contains("in the checkout"), "{said}");
    }
    // The checkout is the whole working tree, wherever in it the push runs.
    let deeper = repo.join("deeper");
    fs::create_dir(&deeper).unwrap();
    assert!(refused_run(push(&deeper, &within)).contains("in the checkout"));

    // A folder beside the checkout is outside it, by a symlink of no
    // checkout's too, and by a path that leaves the checkout.
    let beside = links.path().join("beside");
    symlink(login.path(), &beside).unwrap();
    let next_to = repo.parent().unwrap().join("docker-of-the-run");
    fs::create_dir(&next_to).unwrap();
    fs::copy(
        login.path().join("config.json"),
        next_to.join("config.json"),
    )
    .unwrap();
    let leaving = repo.join("../docker-of-the-run");
    for folder in [login.path(), &beside, &leaving] {
        push(&repo, folder).unwrap_or_else(|not| panic!("{folder:?} bound nothing: {not}"));
    }
}

#[test]
fn a_runs_docker_configuration_that_is_no_plain_file_is_refused_by_name() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let login = a_runs_login("registry.timber.dev");
    let (linked, folder) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let config = |of: &TempDir| of.path().join("config.json");
    std::os::unix::fs::symlink(config(&login), config(&linked)).unwrap();
    fs::create_dir(config(&folder)).unwrap();
    let socket = TempDir::new().unwrap();
    let _listener = std::os::unix::net::UnixListener::bind(config(&socket)).unwrap();
    for given in [&linked, &folder, &socket] {
        let address = "registry.timber.dev/acme/shop";
        let push = in_a_run(&host, &repo, For::Folder, address, Some(given.path()));
        let said = refused_run(push);
        assert!(said.contains("DOCKER_CONFIG"), "{said}");
        assert!(
            said.contains(&config(given).display().to_string()),
            "{said}"
        );
        assert!(said.contains("no plain file"), "{said}");
    }
}

#[test]
fn a_run_registry_of_another_form_is_unreadable_naming_the_variable() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let login = a_runs_login("registry.timber.dev");
    for address in ["registry.timber.dev", "https://registry.timber.dev/acme"] {
        match in_a_run(&host, &repo, For::Folder, address, Some(login.path())) {
            Err(SeamError::Unreadable(not)) => {
                assert!(not.what.contains("SLUICE_REGISTRY"), "{not:?}");
                assert!(not.what.contains(address), "{not:?}");
            }
            Err(other) => panic!("{address} answered {other:?}"),
            Ok(_) => panic!("{address} bound"),
        }
    }
}

#[test]
fn a_run_registry_changes_no_other_command_and_no_attached_host() {
    const OTHER: &str = "localhost:5000/elsewhere";
    let shop = Source::new(Seam::Store, "registry localhost:5000/acme/shop");
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let login = a_runs_login("localhost:5000");
    let folder = Some(login.path());
    for command in WRITERS.into_iter().filter(|c| *c != For::Folder) {
        let binding = in_a_run(&host, &repo, command, OTHER, folder)
            .unwrap_or_else(|not| panic!("{command:?} bound nothing: {not}"));
        assert_eq!(binding.store, shop, "{command:?}");
    }
    let sync = in_a_run(&host, &repo, For::Sync, OTHER, folder).unwrap();
    let files = Source::new(Seam::Store, "registry localhost:5000/other");
    assert_eq!(sync.store, files);

    let accounts = accounts(&host, true);
    let _process = a_serving_process_naming(&host, "localhost:5000/acme", true);
    let run = given_by(OTHER, folder);
    let push = host
        .bind_attached_with(&repo, For::Folder, &accounts, None, run.clone())
        .unwrap_or_else(|not| panic!("the host's push bound nothing: {not}"));
    assert_eq!(push.store, shop);

    // Of a drive that no account names, on the same computer.
    for drive in [
        open::local(),
        weir_resident::store::DriveId::new("d2").unwrap(),
    ] {
        let push = host
            .bind_place(&repo, For::Folder, &drive, Some(&accounts), run.clone())
            .unwrap_or_else(|not| panic!("the push of {drive:?} bound nothing: {not}"));
        assert_eq!(push.store, files, "{drive:?}");
    }
}

#[test]
fn a_push_of_a_folder_in_a_job_on_an_attached_computer_is_refused_and_asks_no_token() {
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let login = a_runs_login("localhost:5000");
    // The accounts folder that lies beside the bindings file.
    let beside = accounts_beside(&host.file()).unwrap();
    fs::create_dir_all(beside.parent().unwrap()).unwrap();
    fs::rename(accounts(&host, true), &beside).unwrap();
    // The job has an identity token at hand, and a cloud that would trade it.
    let (endpoint, cloud) = (
        stand_ins::token_endpoint(),
        stand_ins::cloud(200, serde_json::json!({})),
    );
    // The same with no address, and with an empty one.
    let given = given_by("localhost:5000/elsewhere", Some(login.path()));
    for run in [given, given_by("", None), None] {
        for drive in [d1(), open::local()] {
            let job = stand_ins::standing_in(&endpoint, &cloud);
            let push = host.bind_run_of(&repo, For::Folder, job, &drive, run.clone());
            let said = refused_run(push);
            assert!(said.contains("SLUICE_REGISTRY"), "{said}");
            assert!(said.contains("attached to an account"), "{said}");
        }
    }
    assert!(endpoint.asked().is_empty(), "an identity token was asked");
    assert!(cloud.asked().is_empty(), "a trade was made");
}

#[test]
fn a_runs_push_with_no_login_of_its_own_is_refused_and_sends_nothing() {
    use crate::profiles::store::registry::stand_ins::{passwords, realm};
    use crate::profiles::store::registry::under_docker_config;

    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let (port, asked) = realm();
    let stub = asking_a_token_of(port);
    let at = format!("127.0.0.1:{}", stub.port);
    let nothing = TempDir::new().unwrap();
    let another = a_runs_login("registry.example");
    let helped = a_runs_folder(serde_json::json!({
        "credsStore": "a-persons", "credHelpers": { &at: "a-persons" }
    }));
    let address = format!("{at}/acme/shop");
    // A person's own login for the host, which this process's setting names.
    let person = passwords(&[&stub]);
    for folder in [
        None,
        Some(Path::new("")),
        Some(nothing.path()),
        Some(another.path()),
        Some(helped.path()),
    ] {
        let bound = under_docker_config(person.path(), || {
            let push = in_a_run(&host, &repo, For::Folder, &address, folder)?;
            push.seams.store.put_bytes(b"a cache entry").map(drop)
        });
        match bound {
            Err(SeamError::Refused(refused)) => {
                let said = refused.said.unwrap();
                assert!(said.contains("DOCKER_CONFIG"), "{said}");
                assert!(said.contains(&at), "{said}");
            }
            other => panic!("a push with {folder:?} answered {other:?}"),
        }
    }
    assert!(stub.asked().is_empty(), "the registry was asked");
    assert!(asked.lock().unwrap().is_empty(), "the realm was asked");
}

// Requirement: An unreadable host.toml is no lack of an account

#[test]
fn an_unreadable_host_toml_is_unreadable_by_name_and_binds_no_writer() {
    let host = Host::new();
    let (repo, layout) = a_layout_host(&host);
    let accounts = accounts(&host, false);
    let path = accounts.join("acc-a").join(open::HOST_TOML);
    fs::write(&path, "drives = 5").unwrap();
    for command in WRITERS {
        match host.bind_attached(&repo, command, &accounts) {
            Err(SeamError::Unreadable(not)) => {
                let named = path.display().to_string();
                assert!(not.what.contains(&named), "{command:?}: {not:?}");
            }
            Err(other) => panic!("{command:?} answered {other:?}"),
            Ok(_) => panic!("{command:?} bound"),
        }
    }
    let status = host.bind_attached(&repo, For::Status, &accounts).unwrap();
    assert!(matches!(
        status.seams.store.resolve(&Name::new("v0.1.0")),
        Err(SeamError::Unreadable(_))
    ));
    assert!(!layout.exists(), "the file's layout was made");
}

// Requirement: One login of a registry's host serves each repository of a
// push

#[test]
fn a_pools_push_trades_one_login_for_each_repository_it_writes() {
    use crate::profiles::store::registry::stand_ins::realm;

    const MOON: &str = "acme/shop/acme/site/cache/moon";
    const RUNS: &str = "acme/shop/acme/site/cache/runs";
    let host = Host::new();
    let repo = a_jobs_checkout_naming_another_registry(&host);
    let (port, asked) = realm();
    let stub = asking_a_token_of(port);
    let at = format!("127.0.0.1:{}", stub.port);
    // The helpers named beside the login are not run: this process has none.
    let login = a_runs_folder(serde_json::json!({
        "auths": { &at: { "identitytoken": "the run's grant" } },
        "credsStore": "a-persons",
        "credHelpers": { &at: "a-persons" }
    }));
    let folder = TempDir::new().unwrap();
    let archive = format!("{}.tar.gz", "a1".repeat(32));
    fs::write(folder.path().join(archive), b"an archive").unwrap();
    fs::write(folder.path().join(timber_core::SIGNED_RESULT), b"a result").unwrap();

    let address = format!("{at}/acme/shop");
    let push = in_a_run(&host, &repo, For::Folder, &address, Some(login.path())).unwrap();
    let store = push.seams.store.as_ref();
    let pushed =
        timber_core::push_folder(store, folder.path(), profiles::build::identity_of).unwrap();
    assert!(pushed.entries.iter().all(|(_, entry)| entry.is_ok()));
    assert!(matches!(pushed.result, Some(Ok(_))), "{pushed:?}");
    for repository in [MOON, RUNS] {
        assert!(!stub.held(repository).unwrap().tags.is_empty());
    }
    let realmed = asked.lock().unwrap().clone();
    let mut scopes = std::collections::BTreeSet::new();
    for ask in &realmed {
        assert_eq!(ask.method, "POST", "{ask:?}");
        let token = ask.field("refresh_token");
        assert_eq!(token.as_deref(), Some("the run's grant"));
        scopes.insert(ask.field("scope").unwrap());
    }
    for repository in [MOON, RUNS] {
        assert!(
            scopes.contains(&format!("repository:{repository}:pull,push")),
            "{scopes:?}"
        );
    }
    assert!(
        scopes
            .iter()
            .all(|scope| scope.contains(MOON) || scope.contains(RUNS)),
        "{scopes:?}"
    );
}

#[test]
fn an_attached_hosts_sync_of_an_accounts_drive_binds_the_files_layout() {
    let host = Host::new();
    let (repo, layout) = a_layout_host(&host);
    profiles::store::layout::Layout::create(&layout).unwrap();
    let binding = host
        .bind_attached(&repo, For::Sync, &accounts(&host, true))
        .unwrap_or_else(|not| panic!("the sync bound nothing: {not}"));
    assert_eq!(
        binding.store,
        Source::new(Seam::Store, format!("layout {}", layout.display()))
    );
}

#[test]
fn a_jobs_promote_of_an_accounts_drive_binds_the_store_unbound_and_opens_no_file_store() {
    let host = Host::new();
    let (repo, layout) = a_layout_host(&host);
    let binding = host
        .bind_job(&repo, For::Promote, JobSync::answered(acme_shop(), &[]))
        .unwrap_or_else(|not| panic!("the job's promote bound nothing: {not}"));
    assert_eq!(binding.store, Source::new(Seam::Store, "unbound"));
    match binding.seams.store.resolve(&Name::new("v0.1.0")) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source, Source::new(Seam::Store, "unbound"));
            assert!(a.what.contains("record"), "{a:?}");
        }
        other => panic!("the unbound store answered {other:?}"),
    }
    assert!(matches!(
        binding.seams.store.put_bytes(b"a claim"),
        Err(SeamError::Absent(_))
    ));
    assert!(!layout.exists(), "the file's layout was opened or made");
}

#[test]
fn a_host_with_no_host_toml_binds_its_files_layout_for_a_publish_of_d1() {
    let host = Host::new();
    let (repo, layout) = a_layout_host(&host);
    let binding = host
        .bind_attached(&repo, For::Publish, &accounts(&host, false))
        .unwrap_or_else(|not| panic!("the publish bound nothing: {not}"));
    assert_eq!(
        binding.store,
        Source::new(Seam::Store, format!("layout {}", layout.display()))
    );
}

/// A signer profile that says nothing of a key.
struct Silent;

impl timber_seams::Signer for Silent {
    fn sign(&self, _: &timber_seams::Claim, _: &SignerId) -> SeamResult<timber_seams::Envelope> {
        Err(SeamError::absent(
            &Source::new(Seam::Signer, "silent"),
            "a key",
        ))
    }

    fn verify(
        &self,
        _: &timber_seams::Envelope,
        _: &[NamedSigner],
        _: SignedAs,
    ) -> SeamResult<timber_seams::Made> {
        Err(SeamError::absent(
            &Source::new(Seam::Signer, "silent"),
            "a key",
        ))
    }

    fn reads(&self, _: &NamedSigner) -> bool {
        true
    }
}

/// A host key's line and a key service's key are told as keys, by the
/// profile whose form each is and by no other, in this crate's half and in
/// timber-verify's; a workflow's identity and a person under a root are told
/// as none, a person's listing of any form among them; and a profile that
/// does not say tells none (a-channels-policy-says-which-executors-it-trusts).
#[test]
fn each_profile_says_whether_a_listing_names_a_key() {
    use crate::profiles::signer::host_key::HostKey;
    use crate::profiles::signer::kms::Kms;
    use crate::profiles::signer::person_key::PersonKey;
    use crate::profiles::signer::workflow::{Instance, Workflow};
    use timber_seams::Signer;
    use timber_verify::profiles::signer::{following, workflow::Root};

    let listed = |verified_by: &str| NamedSigner {
        id: SignerId::new("studio"),
        verified_by: verified_by.into(),
        kinds: vec![],
        checks: vec![],
        root: None,
        machines: None,
        installations: None,
    };
    let under_a_root = |verified_by: &str| NamedSigner {
        root: Some(timber_conformance::fakes::root("acme")),
        ..listed(verified_by)
    };
    let forms = [
        (listed(GATE_KEY), true),
        (listed(ARN), true),
        (
            listed("https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main"),
            false,
        ),
        (
            under_a_root(&format!("{}@acme", Digest::of(b"a person's first key"))),
            false,
        ),
        (under_a_root(GATE_KEY), false),
        (under_a_root(ARN), false),
    ];
    let bound: Vec<Box<dyn Signer>> = vec![
        Box::new(HostKey::verifying()),
        Box::new(Kms::verifying()),
        Box::new(Workflow::verifying(Instance::public_good())),
        Box::new(PersonKey::new(Box::new(timber_fakes::FakeKeys::new(
            &timber_fakes::FakeDriveStore::new(),
        )))),
    ];
    for signers in [bound, following(&Root::public_good(), 0)] {
        for (listing, key) in &forms {
            let saying = signers.iter().filter(|s| s.lists_a_key(listing)).count();
            assert_eq!(saying, usize::from(*key), "{listing:?}");
        }
    }
    for (listing, _) in &forms {
        assert!(!Silent.lists_a_key(listing), "{listing:?}");
    }
}

// Requirement: Promote binds the host's signer to sign its store's head
// alone; Each command that writes the drive's store binds the host's
// signer for its head

/// A promote on a host with no bindings file binds every signer a claim
/// is signed by verify-only, so it signs no claim, and its heads the given
/// host key, whose note's key, asked where no key is, makes none
/// (host-bindings: Promote binds the host's signer to sign its store's
/// head alone; command-line: Promote is bound by the drive's store and
/// signs nothing but its store's head).
#[test]
fn a_promote_with_no_file_signs_no_claim_and_its_heads_make_no_host_key() {
    let host = Host::new();
    let (repo, _) = committed(&host, None);
    let promote = promote(&host, &repo);
    assert_eq!(promote.signer, None, "promote bound a signer of claims");
    let (identity, signer) = promote
        .seams
        .heads
        .signing()
        .expect("promote binds the host's signer for its head");
    assert_eq!(none_signs_as(&promote, identity.as_str()), VERIFY_ONLY);
    match signer.note_key(identity) {
        Err(SeamError::Absent(a)) => assert!(a.what.contains(profiles::signer::HOST_KEY), "{a:?}"),
        other => panic!("the given key's note key answered {other:?}"),
    }
    assert!(
        !host.data().join("timber/host").exists(),
        "a promote's head made the given host key"
    );
}

/// A rebuild on a host with no bindings file signs its store's head by
/// the given host key a publish made, as the identity its public half
/// names, and binds no signer of claims (host-bindings: Each command that
/// writes the drive's store binds the host's signer for its head).
#[test]
fn a_rebuild_with_no_file_signs_its_head_by_the_given_host_key() {
    let host = Host::new();
    let (repo, _) = committed(&host, None);
    profiles::store::layout::Layout::create(host.given_layout()).unwrap();
    let publish = host
        .bind(&repo, For::Publish)
        .unwrap_or_else(|not| panic!("publish bound nothing: {not}"));
    let laptop = publish
        .signer
        .clone()
        .expect("publish signs as the given key");
    publish.seams.signers[0].sign(&claim(), &laptop).unwrap();
    let public = fs::read_to_string(
        host.data()
            .join(format!("{}.pub", profiles::signer::HOST_KEY)),
    )
    .unwrap();

    let rebuild = host
        .bind(&repo, For::Rebuild)
        .unwrap_or_else(|not| panic!("rebuild bound nothing: {not}"));
    let (identity, signer) = rebuild
        .seams
        .heads
        .signing()
        .expect("rebuild binds the host's signer for its head");
    assert_eq!(identity, &laptop);
    let key = signer.note_key(identity).unwrap();
    let words: Vec<&str> = public.split_whitespace().take(2).collect();
    assert_eq!(key.as_str(), words.join(" "));
    let origin = "boomdrive.dev/timber/local/hst-21fe31dfa154a261626bf854046fd227";
    let text = format!("{origin}\n1\nbQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8=\n");
    let note = signer.sign_note(identity, &text).unwrap();
    let head = timber_verify::export::head_key(key.as_str()).unwrap();
    let read = timber_verify::export::read_head(&note, origin, &[head]);
    assert_eq!(read.signed, Ok(()), "{note}");
}

// Requirement: The binding answers the repository's address

/// The address that the binding for `command` over `repo` answers, as text.
fn address_of(host: &Host, repo: &Path, command: For) -> SeamResult<Option<String>> {
    let binding = host.bind(repo, command).unwrap();
    let address = binding.seams.roots.address()?;
    Ok(address.map(|address| address.to_string()))
}

/// A checkout at a commit with no branch, as a job's is, answers its one
/// remote's address, for each command.
#[test]
fn names_a_detached_checkout_by_its_one_remote() {
    let host = Host::new();
    let (repo, head) = committed(&host, Some(Path::new("https://GitHub.com/acme/shop.git")));
    profiles::store::layout::Layout::create(host.given_layout()).unwrap();
    let git = git2::Repository::open(&repo).unwrap();
    git.set_head_detached(git2::Oid::from_str(head.as_str()).unwrap())
        .unwrap();
    for command in [For::Publish, For::Promote, For::Status, For::Apply] {
        assert_eq!(
            address_of(&host, &repo, command),
            Ok(Some("https://github.com/acme/shop".into())),
            "{command:?}"
        );
    }
}

#[test]
fn names_the_remote_that_the_landing_names() {
    let host = Host::new();
    let (repo, _) = committed(&host, Some(Path::new("https://github.com/acme/shop.git")));
    let git = git2::Repository::open(&repo).unwrap();
    git.remote("fork", "https://ci:s3cret@github.com/ann/shop.git")
        .unwrap();
    assert_eq!(
        address_of(&host, &repo, For::Status),
        Ok(Some("https://github.com/acme/shop".into()))
    );
    host.write("[landing]\nbranch = { remote = \"fork\" }\n");
    assert_eq!(
        address_of(&host, &repo, For::Status),
        Ok(Some("https://github.com/ann/shop".into()))
    );
}

/// The drive store keeps a repository's records by the owner and name that its
/// remote's address ends in. An address with neither, in git's settings or in
/// `[landing]`, is named with no token.
#[test]
fn names_a_remote_of_no_repository_with_no_secret() {
    let host = Host::new();
    let address = "https://t0ken@forge.example/shop.git";
    let (repo, _) = committed(&host, Some(Path::new(address)));
    for remote in ["origin", address] {
        let not = repository_named(&repo, Some(remote)).unwrap_err();
        for printed in [not.to_string(), serde_json::to_string(&not).unwrap()] {
            assert!(!printed.contains("t0ken"), "{printed}");
            assert!(
                printed.contains("https://forge.example/shop.git"),
                "{printed}"
            );
        }
    }
}

/// Where git goes to another repository than the remote's address names, no
/// address is signed or counted, and the answer names both and the setting.
#[test]
fn names_nothing_where_git_goes_to_another_repository() {
    let host = Host::new();
    let (repo, _) = committed(&host, Some(Path::new("https://github.com/acme/shop.git")));
    profiles::store::layout::Layout::create(host.given_layout()).unwrap();
    let git = git2::Repository::open(&repo).unwrap();
    let rule = "url.https://mirror.example/.insteadOf";
    let mut config = git.config().unwrap();
    config.set_str(rule, "https://github.com/").unwrap();
    for command in [For::Publish, For::Promote, For::Status, For::Apply] {
        let not = address_of(&host, &repo, command).unwrap_err();
        assert!(matches!(not, SeamError::Unreadable(_)), "{not:?}");
        for part in [
            "https://github.com/acme/shop",
            "https://mirror.example/acme/shop",
            "`url.https://mirror.example/.insteadOf = https://github.com/`",
        ] {
            assert!(not.to_string().contains(part), "{part} is not in: {not}");
        }
    }
}

/// A remote whose host is a name of the computer's SSH settings is at the host
/// that ssh says, which is asked once and only where the address is; where ssh
/// is not there, the address is unreadable with the name.
#[test]
fn names_an_ssh_remote_by_the_host_that_ssh_says() {
    let host = Host::new();
    let (repo, _) = committed(&host, Some(Path::new("git@gh-work:acme/shop")));
    {
        let ssh = ssh_with(&[("gh-work", "github.com", 22)]);
        let binding = host.bind(&repo, For::Status).unwrap();
        assert!(ssh.calls().is_empty(), "ssh is asked before the address is");
        for _ in 0..2 {
            let address = binding.seams.roots.address().unwrap().unwrap();
            assert_eq!(address.as_str(), "https://github.com/acme/shop");
        }
        assert_eq!(ssh.calls().len(), 1);
    }
    let _ssh = StandIn::missing("ssh");
    let not = address_of(&host, &repo, For::Status).unwrap_err();
    assert!(matches!(not, SeamError::Unreadable(_)), "{not:?}");
    assert!(not.to_string().contains("`gh-work`"), "{not}");
}

/// A computer whose git turns the forge's SSH addresses into HTTPS ones has
/// the same repository at each.
#[test]
fn names_the_same_address_where_git_turns_ssh_into_https() {
    for remote in [
        "git@github.com:acme/shop.git",
        "ssh://git@github.com/acme/shop.git",
    ] {
        let host = Host::new();
        let (repo, _) = committed(&host, Some(Path::new(remote)));
        let git = git2::Repository::open(&repo).unwrap();
        let mut config = git.config().unwrap();
        for prefix in ["git@github.com:", "ssh://git@github.com/"] {
            let rule = "url.https://github.com/.insteadOf";
            config.set_multivar(rule, "^$", prefix).unwrap();
        }
        let _ssh = ssh_with(&[]);
        assert_eq!(
            address_of(&host, &repo, For::Publish),
            Ok(Some("https://github.com/acme/shop".into())),
            "{remote}"
        );
    }
}

#[test]
fn names_no_address_for_no_remote_and_for_one_at_a_path() {
    let host = Host::new();
    let (repo, _) = committed(&host, None);
    assert_eq!(address_of(&host, &repo, For::Status), Ok(None));
    let host = Host::new();
    let (repo, _) = committed(&host, Some(Path::new("/srv/git/shop.git")));
    assert_eq!(address_of(&host, &repo, For::Status), Ok(None));
}

#[test]
fn names_nothing_for_a_configuration_that_does_not_read() {
    let host = Host::new();
    let (repo, _) = committed(&host, Some(Path::new("https://github.com/acme/shop.git")));
    fs::write(repo.join(".git/config"), "[remote \"origin\"\nurl = ").unwrap();
    assert!(matches!(
        address_named(&repo, Some("origin")),
        Err(SeamError::Unreadable(_))
    ));
}
