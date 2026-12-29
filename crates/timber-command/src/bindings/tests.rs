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
use crate::profiles::landing::checkout;
use crate::profiles::run::stand_in::StandIn;
use crate::profiles::run::Ran;
use crate::profiles::signer::workflow::{TOKEN_BEARER, TOKEN_URL};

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

// Requirement: A `[credentials]` table is unreadable

/// A file of before makes every command unreadable, naming the file,
/// `[credentials]` and SecretSpec and none of the table's names or paths;
/// a file it names, which no one may open, is not opened, and nothing is
/// made.
#[test]
fn a_file_of_before_naming_credentials_binds_nothing() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n\
         [credentials]\ndash0-dashboards = \"~/.local/share/secrets/dash0-dashboards\"\n",
        layout.display()
    ));
    let before = files(host.dir.path());
    for command in [For::Publish, For::Apply, For::Status, For::Init] {
        match host.bind(host.dir.path(), command) {
            Err(SeamError::Unreadable(u)) => {
                let answer = format!("{u:?}");
                for named in [
                    &*host.file().display().to_string(),
                    "[credentials]",
                    "SecretSpec",
                ] {
                    assert!(answer.contains(named), "{command:?}: {answer}");
                }
                assert!(!answer.contains("dash0"), "{command:?}: {answer}");
            }
            Err(other) => panic!("{command:?} answered {other:?}, not unreadable"),
            Ok(_) => panic!("{command:?} bound a file that holds [credentials]"),
        }
    }
    assert!(!layout.exists(), "a command made {}", layout.display());
    assert_eq!(files(host.dir.path()), before, "a command made a file");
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
    let store = host.bind(host.dir.path(), For::Left).unwrap().seams.store;
    let identity = profiles::build::identity_of;
    for held in [false, true] {
        let pushed = timber_core::push_folder(store.as_ref(), folder.path(), identity).unwrap();
        assert_eq!(pushed.entries[0].1.as_ref().unwrap().held_already, held);
    }
    let cache = "acme/store/acme/site/cache/moon";
    let asked = asked_of(&stub, 0);
    assert!(
        asked.iter().all(|r| r.as_deref() == Some(cache)),
        "{asked:?}"
    );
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
            "nix_cache"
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
/// never by a binding; a command that reads from it, verify, sync,
/// rebuild, promote, follow or apply, is unreadable in the opening's
/// words; and status, policy and prune bind over it and make nothing.
#[test]
fn only_a_put_of_publish_or_push_makes_a_missing_layout() {
    let host = Host::new();
    let layout = host.dir.path().join("layouts").join("laptop");
    own_public_half(&host);
    for (name, command) in COMMANDS {
        let reads = matches!(
            command,
            For::Verify | For::Sync | For::Rebuild | For::Promote | For::Follow | For::Apply
        );
        match bound(&host, &layout, true, command) {
            Err(SeamError::Unreadable(u)) if reads => {
                assert_eq!(u.source.seam, Seam::Store, "{name}");
                assert!(
                    u.said
                        .as_deref()
                        .is_some_and(|s| s.contains("No such file or directory")),
                    "{name}: {u:?}"
                );
            }
            Ok(binding) if !reads => {
                assert!(!layout.exists(), "binding {name} made {}", layout.display());
                if matches!(command, For::Publish | For::Push | For::Left) {
                    binding.seams.store.put_bytes(b"abc").unwrap();
                    assert!(
                        profiles::store::layout::Layout::open(&layout).is_ok(),
                        "{name}'s first put made no layout"
                    );
                    fs::remove_dir_all(&layout).unwrap();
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
            "nix_cache"
        ]
    );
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

// Requirement: A file that writes `[gate]` is unreadable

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

/// That every operation `store` is asked answers `not`, so a store that
/// cannot be opened is read as unreadable in the opening's words.
fn answers_every_operation(store: &dyn Store, not: &SeamError) {
    let digest = Digest::of(b"an index");
    let name = Name::new("v0.1.0");
    let eco = Ecosystem::new("eco");
    let answers = [
        store.put_bytes(b"abc").map(|_| ()),
        store.claims_of(&digest).map(|_| ()),
        store.name(&name, &digest, None),
        store.resolve(&name).map(|_| ()),
        store.read(&digest).map(|_| ()),
        store
            .versions(&eco, &EcosystemName::new("timber"))
            .map(|_| ()),
    ];
    for answer in answers {
        assert_eq!(answer.as_ref().err(), Some(not), "{answer:?}");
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
    // A host that never published has no given layout: the store answers
    // every operation with the opening's words, and none is made.
    answers_every_operation(binding.seams.store.as_ref(), &opening(&host.given_layout()));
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
    match host.bind(&repo, For::Verify) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Store);
            assert!(u.what.starts_with(&layout.display().to_string()), "{u:?}");
        }
        other => panic!("verify over no given layout answered {:?}", other.err()),
    }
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
    let left = binding.seams.roots.left(&app).unwrap();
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

// Requirement: Prune binds the landing, the policy and the store's cache alone

#[test]
fn prunes_registry_store_reaches_the_cache_repository_alone() {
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

    let prune = host.bind(host.dir.path(), For::Prune).unwrap();
    let before = stub.asked().len();
    let listed = prune.seams.store.cache_entries().unwrap();
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert_eq!(
        prune
            .seams
            .store
            .remove_cache_entry(&BuildId::new("b7e1"), &bytes),
        Ok(())
    );
    let asked = asked_of(&stub, before);
    assert!(
        !asked.is_empty()
            && asked
                .iter()
                .all(|r| r.as_deref() == Some("acme/store/acme/site/cache/moon")),
        "{asked:?}"
    );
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
    answers_every_operation(binding.seams.store.as_ref(), &opening(&host.given_layout()));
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

// Requirement: An attached host binds no registry for an account's drive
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

#[test]
fn an_attached_hosts_publish_of_an_accounts_drive_is_unreadable_naming_the_drive() {
    let host = Host::new();
    let (repo, layout) = a_layout_host(&host);
    let accounts = accounts(&host, true);
    for command in [For::Publish, For::Rebuild, For::Push, For::Left, For::Prune] {
        match host.bind_attached(&repo, command, &accounts) {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.contains("d1"), "{command:?}: {u:?}");
                let said = u.said.unwrap_or_default();
                assert!(said.contains("d1"), "{command:?}: {said}");
                assert!(said.contains("sign-in"), "{command:?}: {said}");
            }
            Err(other) => panic!("{command:?} answered {other:?}"),
            Ok(_) => panic!("{command:?} bound a store for an account's drive"),
        }
    }
    assert!(
        !layout.exists(),
        "a layout was made at {}",
        layout.display()
    );
    assert!(!open::folder(&host.state(), &d1()).exists());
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
fn names_the_remote_that_the_landing_names_as_git_has_it_written() {
    let host = Host::new();
    let (repo, _) = committed(&host, Some(Path::new("https://github.com/acme/shop.git")));
    let git = git2::Repository::open(&repo).unwrap();
    git.remote("fork", "https://ci:s3cret@github.com/ann/shop.git")
        .unwrap();
    git.config()
        .unwrap()
        .set_str(
            "url.https://mirror.example/.insteadOf",
            "https://github.com/",
        )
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
