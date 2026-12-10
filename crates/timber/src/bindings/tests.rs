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
use timber_seams::{ChannelId, ChannelName, SignerId};

use super::*;
use crate::profiles::landing::checkout;
use crate::profiles::run::stand_in::StandIn;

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
    /// the repository at `repository`, its keeper the drive `local`'s
    /// store in the host's own state folder, synced nowhere, and starting
    /// no serving process.
    fn bind(&self, repository: &Path, command: For) -> SeamResult<Binding> {
        bind_in(
            &self.file(),
            Some(&self.home()),
            Some(self.data().as_os_str()),
            repository,
            command,
            &crate::profiles::ledger::drive::open::local(),
            &KeeperPlace {
                state: self.state(),
                accounts: None,
                start: std::sync::Arc::new(|| panic!("a binding's test started a serving process")),
            },
        )
    }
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

#[test]
fn each_table_is_read() {
    let host = Host::new();
    host.write(
        "[store]\nlayout = \"~/.local/share/timber/layout\"\n\n\
         [landing]\nbranch = { remote = \"origin\" }\n\n\
         [signing]\nsigner = \"laptop\"\nkey = \"/keys/laptop\"\n",
    );
    let bindings = host.read().unwrap();
    assert_eq!(bindings.file, host.file());
    let store = bindings.store.unwrap();
    assert_eq!(store.key(), "layout");
    assert_eq!(
        store.path(),
        Ok(host.home().join(".local/share/timber/layout"))
    );
    let landing = bindings.landing.unwrap();
    assert_eq!(landing.key(), "branch");
    assert_eq!(
        landing.options::<Remote>(),
        Ok(Remote {
            remote: Some("origin".into())
        })
    );
    assert_eq!(
        bindings.signing,
        Some(Signing::HostKey {
            signer: SignerId::new("laptop"),
            key: PathBuf::from("/keys/laptop"),
        })
    );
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

#[test]
fn a_key_under_the_home_is_expanded_and_tables_left_out_are_none() {
    let host = Host::new();
    host.write("[signing]\nsigner = \"laptop\"\nkey = \"~/.config/timber/signing\"\n");
    let bindings = host.read().unwrap();
    assert_eq!(bindings.store, None);
    assert_eq!(bindings.landing, None);
    assert_eq!(
        bindings.signing,
        Some(Signing::HostKey {
            signer: SignerId::new("laptop"),
            key: host.home().join(".config/timber/signing"),
        })
    );
    host.write("[landing]\nbranch = {}\n");
    let landing = host.read().unwrap().landing.unwrap();
    assert_eq!(landing.options::<Remote>(), Ok(Remote { remote: None }));
    assert_eq!(host.read().unwrap().signing, None);
}

#[test]
fn no_file_reads_as_an_empty_file() {
    let host = Host::new();
    let empty = Bindings {
        file: host.file(),
        store: None,
        landing: None,
        signing: None,
        sigstore: None,
        trust: Vec::new(),
        credentials: Credentials {
            file: host.file(),
            paths: BTreeMap::new(),
        },
        adapters: Vec::new(),
    };
    assert_eq!(host.read(), Ok(empty.clone()));
    host.write("");
    assert_eq!(host.read(), Ok(empty));
}

#[test]
fn a_given_tables_answers_name_the_file_and_the_table_as_given() {
    let host = Host::new();
    let file = host.file();
    let given = Table::given(&file, "store", "layout", "data/timber/layout".into());
    match given.path() {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, Source::host(&file));
            assert_eq!(
                u.what,
                format!("{}, [store] layout (given)", file.display())
            );
            assert_eq!(
                u.said.as_deref(),
                Some("data/timber/layout is a relative path; a path here is absolute or begins ~/")
            );
        }
        other => panic!("a relative given layout answered {other:?}"),
    }
    let given = Table::given(&file, "store", "layout", "/data/timber/layout".into());
    assert_eq!(given.path(), Ok(PathBuf::from("/data/timber/layout")));
    assert_eq!(
        given.unreadable("said"),
        SeamError::unreadable(
            &Source::host(&file),
            format!("{}, [store] layout (given)", file.display()),
            Some("said".into())
        )
    );
}

// Requirement: The file names the credentials a target's tool reads

#[test]
fn credentials_a_home_path_is_expanded_and_the_file_at_it_never_opened() {
    use std::os::unix::fs::PermissionsExt;

    let host = Host::new();
    let secrets = host.home().join(".local/share/secrets");
    fs::create_dir_all(&secrets).unwrap();
    // A file no one may open, and one that is not there: reading the
    // bindings opens neither.
    let sealed = secrets.join("dash0-dashboards");
    fs::write(&sealed, "auth_abc").unwrap();
    fs::set_permissions(&sealed, fs::Permissions::from_mode(0o000)).unwrap();
    host.write(
        "[credentials]\n\
         dash0-dashboards = \"~/.local/share/secrets/dash0-dashboards\"\n\
         elsewhere = \"/run/secrets/not-there\"\n",
    );
    let credentials = host.read().unwrap().credentials;
    assert_eq!(credentials.file, host.file());
    assert_eq!(
        credentials.paths,
        BTreeMap::from([
            ("dash0-dashboards".to_string(), sealed.clone()),
            (
                "elsewhere".to_string(),
                PathBuf::from("/run/secrets/not-there")
            ),
        ])
    );
    assert_eq!(credentials.path("dash0-dashboards"), Some(sealed.as_path()));
    assert_eq!(credentials.path("another"), None);
    fs::set_permissions(&sealed, fs::Permissions::from_mode(0o600)).unwrap();
}

// Requirement: A broken credentials table binds nothing

#[test]
fn credentials_no_table_names_none_and_publish_binds_as_before() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    let publish = bound(&host, &layout, true, For::Publish).unwrap();
    assert_eq!(publish.signer, Some(SignerId::new("laptop")));
    let credentials = host.read().unwrap().credentials;
    assert_eq!(credentials.file, host.file());
    assert!(credentials.paths.is_empty(), "{credentials:?}");
}

#[test]
fn a_registry_binds_a_store_named_by_its_host_and_root() {
    let host = Host::new();
    host.write("[store]\nregistry = \"localhost:5000/timber\"\n\n[landing]\nbranch = {}\n");
    let binding = host.bind(host.dir.path(), For::Verify).unwrap();
    assert_eq!(
        binding.store,
        Source::new(Seam::Store, "registry localhost:5000/timber")
    );

    let port = crate::profiles::store::registry::served::unanswered();
    host.write(&format!(
        "[store]\nregistry = \"127.0.0.1:{port}/timber\"\n\n[landing]\nbranch = {{}}\n\n\
         [signing]\nsigner = \"laptop\"\nkey = \"~/.config/timber/signing\"\n"
    ));
    let binding = host.bind(host.dir.path(), For::Publish).unwrap();
    match binding
        .seams
        .store
        .resolve(&timber_seams::Name::new("artifact/eco/site@1.0.0"))
    {
        Err(SeamError::Unreadable(u)) => assert_eq!(
            u.source,
            Source::new(Seam::Store, format!("OCI registry 127.0.0.1:{port}/timber"))
        ),
        other => panic!("a registry nothing listens for answered {other:?}"),
    }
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
fn a_check_jobs_store_is_bound_for_the_given_remotes_repository() {
    use crate::profiles::store::registry::stub::{Behaviour, Stub};
    let stub = Stub::start(Behaviour::default(), &[]);
    let host = Host::new();
    checkout_of(&host, "https://github.com/acme/site");
    host.write(&format!(
        "[store]\nregistry = \"{}\"\n",
        stub.repository("acme/store")
    ));
    let binding = host.bind(host.dir.path(), For::Left).unwrap();
    binding
        .seams
        .store
        .put_bytes(b"a check job's entry")
        .unwrap();
    let asked = asked_of(&stub, 0);
    assert!(
        !asked.is_empty()
            && asked
                .iter()
                .all(|r| r.as_deref() == Some("acme/store/acme/site/cache/moon")),
        "{asked:?}"
    );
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
fn publish_makes_the_layout_it_names_and_verify_never_does() {
    let host = Host::new();
    let layout = host.dir.path().join("layouts").join("laptop");
    let verify = bound(&host, &layout, true, For::Verify);
    assert!(
        matches!(&verify, Err(SeamError::Unreadable(u)) if u.source.seam == Seam::Store
            && u.said.as_deref().is_some_and(|s| s.contains("No such file or directory"))),
        "{:?}",
        verify.err()
    );
    assert!(!layout.exists(), "verify made {}", layout.display());

    let publish = bound(&host, &layout, true, For::Publish).unwrap();
    assert!(
        !layout.exists(),
        "binding a publish made {}",
        layout.display()
    );
    assert_eq!(publish.signer, Some(SignerId::new("laptop")));
    let held = publish.seams.store.put_bytes(b"abc").unwrap();
    assert_eq!(held.digest, Digest::of(b"abc"));
    assert!(
        profiles::store::layout::Layout::open(&layout).is_ok(),
        "publish made no layout"
    );
    assert!(bound(&host, &layout, false, For::Verify).is_ok());
}

#[test]
fn the_store_is_named_by_its_key_and_its_path_under_the_home() {
    let host = Host::new();
    host.write(
        "[store]\nlayout = \"~/layout\"\n\n[landing]\nbranch = {}\n\n\
         [signing]\nsigner = \"laptop\"\nkey = \"~/.config/timber/signing\"\n",
    );
    let binding = host.bind(host.dir.path(), For::Publish).unwrap();
    assert_eq!(
        binding.store,
        Source::new(
            Seam::Store,
            format!("layout {}", host.home().join("layout").display())
        )
    );
}

#[test]
fn with_no_signing_the_host_only_verifies() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    let binding = bound(&host, &layout, false, For::Verify).unwrap();
    assert_eq!(binding.signer, None);
    assert_eq!(binding.seams.signers.len(), 4);
    for signer in &binding.seams.signers {
        match signer.sign(&claim(), &SignerId::new("laptop")) {
            Err(SeamError::Absent(a)) => {
                assert_eq!(a.source.seam, Seam::Signer);
                assert!(a.what.contains("no identity is at hand"), "{a:?}");
            }
            other => panic!("a verify-only signer answered {other:?}"),
        }
    }
}

#[test]
fn a_file_naming_no_ledger_binds_the_keeper_to_the_drives_store() {
    let host = Host::new();
    let repo = repository(&host);
    named_acme_app(&repo);
    let layout = host.dir.path().join("layout");
    host.write(&format!("[store]\nlayout = \"{}\"\n", layout.display()));
    let binding = host.bind(&repo, For::Publish).unwrap();
    assert!(
        !host.state().join("stores").exists(),
        "binding the keeper opened its store"
    );
    match binding.seams.ledger.chain(&stable()) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source.seam, Seam::Ledger);
            assert!(a.what.contains("stable"), "{a:?}");
        }
        other => panic!("the keeper answered {other:?}"),
    }
    assert!(
        host.state().join("stores").join("timber_local").exists(),
        "the keeper is not the drive local's store in the state folder"
    );
    let refs = git2::Repository::open(&repo).unwrap();
    assert!(
        refs.references_glob("refs/timber/*")
            .unwrap()
            .next()
            .is_none(),
        "the keeper wrote a ref of the repository"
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
fn a_checkout_whose_remote_names_no_repository_binds_a_keeper_answering_unreadable() {
    let host = Host::new();
    let repo = repository(&host);
    let layout = host.dir.path().join("layout");
    let binding = bound_with(&host, &repo, &layout, "", true, For::Status).unwrap();
    unnamed_keeper(&binding);
    assert!(
        !host.state().join("stores").exists(),
        "a keeper of no repository opened its store"
    );
}
#[test]
fn an_apply_binds_every_target_built_through_a_store_it_never_makes() {
    let host = Host::new();
    let layout = host.dir.path().join("layouts").join("laptop");
    let apply = bound(&host, &layout, true, For::Apply);
    assert!(
        matches!(&apply, Err(SeamError::Unreadable(u)) if u.source.seam == Seam::Store
            && u.said.as_deref().is_some_and(|s| s.contains("No such file or directory"))),
        "{:?}",
        apply.err()
    );
    assert!(!layout.exists(), "apply made {}", layout.display());

    profiles::store::layout::Layout::create(&layout).unwrap();
    let before = files(&layout);
    let binding = bound(&host, &layout, true, For::Apply).unwrap();
    let profiles: Vec<&str> = binding.seams.targets.keys().map(|p| p.as_str()).collect();
    assert_eq!(
        profiles,
        ["alchemy", "clan", "dash0", "github_release", "nix_cache"]
    );
    assert!(binding
        .seams
        .target(&timber_seams::TargetProfile::new("nix_cache"))
        .is_some());
    assert!(binding.seams.projections.is_empty());
    assert_eq!(files(&layout), before, "binding an apply wrote the layout");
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
            "dash0",
            "fly",
            "github_release",
            "nix_cache"
        ]
    );
}

#[test]
fn a_file_with_no_adapters_binds_timbers_own_alone() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    let binding = bound(&host, &layout, false, For::Apply).unwrap();
    assert!(host.read().unwrap().adapters.is_empty());
    let own: Vec<String> = profiles::target::shipped()
        .unwrap()
        .into_iter()
        .map(|d| d.name)
        .chain(["clan", "dash0", "github_release", "nix_cache"].map(String::from))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let profiles: Vec<&str> = binding.seams.targets.keys().map(|p| p.as_str()).collect();
    assert_eq!(profiles, own);
}

// Requirement: Apply binds the host's signer to sign its report

#[test]
fn an_apply_signs_as_the_signer_signing_names_and_binds_every_other_verify_only() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    let binding = bound(&host, &layout, true, For::Apply).unwrap();
    assert_eq!(binding.signer, Some(SignerId::new("laptop")));
    let follow = bound(&host, &layout, true, For::Follow).unwrap();
    assert_eq!(
        binding.seams.signers.len(),
        follow.seams.signers.len(),
        "an apply binds other signers than a follow"
    );
    for signer in &binding.seams.signers[1..] {
        match signer.sign(&claim(), &SignerId::new("laptop")) {
            Err(SeamError::Absent(a)) => {
                assert_eq!(a.source.seam, Seam::Signer);
                assert!(a.what.contains("no identity is at hand"), "{a:?}");
            }
            other => panic!("a signer after the host's answered {other:?}"),
        }
    }
}

// Requirement: `timber follow` binds the host's signer to sign each move

#[test]
fn follow_binds_the_signer_signing_names_to_sign_and_every_other_verify_only() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    let promote = bound(&host, &layout, true, For::Promote).unwrap();
    let follow = bound(&host, &layout, true, For::Follow).unwrap();
    assert_eq!(follow.signer, Some(SignerId::new("laptop")));
    assert_eq!(promote.signer, None, "a promote bound a signer to sign");
    assert_eq!(follow.store, promote.store);
    assert_eq!(follow.drive, promote.drive);
    assert_eq!(
        follow.seams.signers.len(),
        promote.seams.signers.len(),
        "a follow binds other signers than a promote"
    );
    assert_eq!(
        follow.seams.projections.len(),
        promote.seams.projections.len()
    );
    for signer in &follow.seams.signers[1..] {
        match signer.sign(&claim(), &SignerId::new("laptop")) {
            Err(SeamError::Absent(a)) => assert_eq!(a.source.seam, Seam::Signer),
            other => panic!("a signer after the host's answered {other:?}"),
        }
    }
}

#[test]
fn a_follow_with_no_file_signs_as_the_given_host_key() {
    let host = Host::new();
    let (repo, _) = committed(&host, None);
    profiles::store::layout::Layout::create(host.given_layout()).unwrap();
    let follow = host
        .bind(&repo, For::Follow)
        .unwrap_or_else(|not| panic!("follow bound nothing: {not}"));
    assert_eq!(follow.signer, Some(given_signer(&host)));
}

#[test]
fn an_apply_with_no_file_signs_as_the_given_host_key_made_at_its_first_sign() {
    let host = Host::new();
    let (repo, head) = committed(&host, None);
    let apply = host.bind(&repo, For::Apply);
    // The given layout is opened and never made: a host that never
    // published has none to apply from.
    assert!(
        matches!(&apply, Err(SeamError::Unreadable(u)) if u.source.seam == Seam::Store),
        "{:?}",
        apply.err()
    );
    profiles::store::layout::Layout::create(host.given_layout()).unwrap();
    let apply = host.bind(&repo, For::Apply).unwrap();
    assert_given(&host, &apply, &repo, &head);
    assert_eq!(apply.signer, Some(given_signer(&host)));
    let key = host.data().join(profiles::signer::HOST_KEY);
    assert!(!key.exists(), "binding an apply made {}", key.display());
    let signer = apply.signer.clone().unwrap();
    apply.seams.signers[0].sign(&claim(), &signer).unwrap();
    assert!(
        key.is_file(),
        "the first sign made no key at {}",
        key.display()
    );
}

#[test]
fn status_and_policy_bind_no_signer_whatever_the_file_names() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    for command in [For::Status, For::Policy] {
        assert_eq!(
            bound(&host, &layout, true, command).unwrap().signer,
            None,
            "{command:?}"
        );
    }
}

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
    };
    let host_key = binding.seams.signers[0].verify(&envelope, std::slice::from_ref(&fleet));
    assert!(
        matches!(host_key, Err(SeamError::Refused(_))),
        "{host_key:?}"
    );
    match binding.seams.signers[1].verify(&envelope, &[fleet]) {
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
/// keeper keeps that repository's records.
fn named_acme_app(repo: &Path) {
    git2::Repository::open(repo)
        .unwrap()
        .remote("origin", "https://github.com/acme/app.git")
        .unwrap();
}

/// A file binding the layout at `layout`, a branch with no remote,
/// `ledger` as its `[ledger]` where it is not empty and, where `signing`,
/// the signer `laptop`; and the binding it makes for `command` in
/// `repo`.
fn bound_with(
    host: &Host,
    repo: &Path,
    layout: &Path,
    ledger: &str,
    signing: bool,
    command: For,
) -> SeamResult<Binding> {
    let signing = if signing {
        "\n[signing]\nsigner = \"laptop\"\nkey = \"~/.config/timber/signing\"\n"
    } else {
        ""
    };
    let ledger = if ledger.is_empty() {
        String::new()
    } else {
        format!("\n[ledger]\n{ledger}\n")
    };
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n{ledger}{signing}",
        layout.display()
    ));
    host.bind(repo, command)
}

#[test]
fn a_ledger_table_is_unreadable_naming_it_and_where_each_chain_is_kept() {
    let host = Host::new();
    let repo = repository(&host);
    let layout = host.dir.path().join("layout");
    for ledger in [
        "git_ref = {}",
        "git_ref = { remote = \"origin\" }",
        "store = {}",
    ] {
        for command in [For::Promote, For::Status, For::Publish] {
            match bound_with(&host, &repo, &layout, ledger, true, command) {
                Err(SeamError::Unreadable(u)) => {
                    assert!(u.what.contains("[ledger]"), "{ledger}: {u:?}");
                    let said = u.said.as_deref().unwrap_or_default();
                    assert!(
                        said.contains("each chain is kept in timber's store for the drive"),
                        "{ledger}: {said}"
                    );
                }
                Err(other) => panic!("{ledger} answered {other:?}"),
                Ok(_) => panic!("{ledger} bound {command:?}"),
            }
        }
    }
    assert!(!layout.exists(), "a refused file made {}", layout.display());
    assert!(
        !host.state().exists(),
        "a refused file touched the state folder"
    );
}
#[test]
fn a_publishs_first_binding_makes_the_layout_and_the_moon_caches_store_reads_it() {
    let host = Host::new();
    let layout = host.dir.path().join("layouts").join("laptop");
    let binding = bound(&host, &layout, true, For::Publish).unwrap();
    let digest = binding.seams.store.put_bytes(b"an archive").unwrap().digest;
    let moon = binding
        .seams
        .projection(&timber_seams::Ecosystem::new("moon-cache"))
        .expect("the moon cache is bound");
    let entries = [timber_seams::CacheEntry {
        build: timber_seams::BuildId::new("b7e1"),
        digest,
    }];
    let checkout = host.dir.path().display().to_string();
    moon.render(timber_seams::Contents::CacheEntries(&entries), &checkout)
        .unwrap();
    let archive = host.dir.path().join(".moon/cache/outputs/b7e1.tar.gz");
    assert_eq!(fs::read(&archive).unwrap(), b"an archive");
}

#[test]
fn sync_is_bound_as_verify_is_and_never_makes_the_layout() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    assert!(
        matches!(bound(&host, &layout, false, For::Sync), Err(SeamError::Unreadable(u)) if u.source.seam == Seam::Store),
        "sync bound a layout that is not there"
    );
    assert!(!layout.exists(), "sync made {}", layout.display());
    profiles::store::layout::Layout::create(&layout).unwrap();
    let binding = bound(&host, &layout, false, For::Sync).unwrap();
    assert_eq!(binding.signer, None);
}

#[test]
fn a_push_needs_no_signing_and_makes_a_missing_layout() {
    let host = Host::new();
    let layout = host.dir.path().join("layouts").join("landing");
    let binding = bound(&host, &layout, false, For::Push).unwrap();
    assert_eq!(binding.signer, None);
    assert!(!layout.exists(), "binding a push made {}", layout.display());
    let digest = binding.seams.store.put_bytes(b"an archive").unwrap().digest;
    assert_eq!(digest, Digest::of(b"an archive"));
    assert!(
        profiles::store::layout::Layout::open(&layout).is_ok(),
        "push made no layout"
    );
    assert!(
        binding
            .seams
            .projection(&timber_seams::Ecosystem::new("moon-cache"))
            .is_some(),
        "the moon cache is not bound"
    );
}

#[test]
fn rebuild_is_bound_as_verify_is_and_never_makes_the_layout() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    let rebuild = bound(&host, &layout, false, For::Rebuild);
    assert!(
        matches!(&rebuild, Err(SeamError::Unreadable(u)) if u.source.seam == Seam::Store
            && u.said.as_deref().is_some_and(|s| s.contains("No such file or directory"))),
        "{:?}",
        rebuild.err()
    );
    assert!(!layout.exists(), "rebuild made {}", layout.display());
    profiles::store::layout::Layout::create(&layout).unwrap();
    let binding = bound(&host, &layout, false, For::Rebuild).unwrap();
    assert_eq!(binding.signer, None);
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
    };
    assert_eq!(host.read().unwrap().trust, std::slice::from_ref(&gate));
    let binding = host.bind(host.dir.path(), For::Sync).unwrap();
    assert_eq!(binding.trust, [gate]);
}

#[test]
fn a_file_naming_no_trust_trusts_no_signer_and_binds_as_before() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    assert_eq!(bound(&host, &layout, true, For::Publish).unwrap().trust, []);
    assert_eq!(host.read().unwrap().trust, []);
    assert_eq!(bound(&host, &layout, true, For::Verify).unwrap().trust, []);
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

#[test]
fn a_registry_alone_binds_a_push_before_a_landing() {
    let host = Host::new();
    host.write("[store]\nregistry = \"localhost:5000/timber\"\n");
    let binding = host.bind(host.dir.path(), For::Left).unwrap();
    assert_eq!(
        binding.store,
        Source::new(Seam::Store, "registry localhost:5000/timber")
    );
}

#[test]
fn a_push_before_a_landing_binds_where_the_given_landing_cannot_and_no_other_command_does() {
    let host = Host::new();
    let (repo, _) = with_remotes(&host, &["github", "gitlab"]);
    host.write("[store]\nregistry = \"localhost:5000/timber\"\n");
    for command in [
        For::Push,
        For::Verify,
        For::Sync,
        For::Rebuild,
        For::Publish,
    ] {
        match host.bind(&repo, command) {
            Err(SeamError::Unreadable(u)) => assert_eq!(u.source, branch(), "{command:?}"),
            other => panic!("{command:?} answered {:?}", other.err()),
        }
    }
    let binding = host.bind(&repo, For::Left).unwrap();
    assert_eq!(
        binding.seams.landing.landed(
            &timber_seams::Branch::new("main"),
            &timber_seams::Revision::new("4f2a9c1")
        ),
        Err(SeamError::absent(
            &Source::new(Seam::Landing, "unbound"),
            "binding of the landing"
        ))
    );
}

#[test]
fn a_push_before_a_landing_on_a_file_naming_a_landing_binds_it() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    let binding = bound(&host, &layout, false, For::Left).unwrap();
    let answer = binding.seams.landing.landed(
        &timber_seams::Branch::new("main"),
        &timber_seams::Revision::new("4f2a9c1"),
    );
    assert_ne!(
        answer,
        Err(SeamError::absent(
            &Source::new(Seam::Landing, "unbound"),
            "binding of the landing"
        )),
        "the file's landing was not bound"
    );
}

// Requirement: A file that writes `[gate]` is unreadable

#[test]
fn a_file_that_writes_gate_is_unreadable_naming_it_and_binds_nothing() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    for gate in [
        "publish = {}",
        "job = \"the release job a push to main wakes\"",
    ] {
        host.write(&format!(
            "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n[gate]\n{gate}\n",
            layout.display()
        ));
        for command in [For::Publish, For::Follow, For::Status] {
            match host.bind(host.dir.path(), command) {
                Err(SeamError::Unreadable(u)) => {
                    assert!(u.what.contains("[gate]"), "{gate}: {u:?}");
                    let said = u.said.as_deref().unwrap_or_default();
                    assert!(said.contains("timber follow"), "{gate}: {said}");
                }
                Err(other) => panic!("{gate} answered {other:?}"),
                Ok(_) => panic!("{gate} bound {command:?}"),
            }
        }
    }
    assert!(!layout.exists(), "a refused file made {}", layout.display());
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
fn status_bound_by_a_landing_alone_reads_each_chain_from_the_drives_store() {
    let host = Host::new();
    let repo = repository(&host);
    named_acme_app(&repo);
    host.write("[landing]\nbranch = { remote = \"origin\" }\n");
    let binding = host
        .bind(&repo, For::Status)
        .unwrap_or_else(|not| panic!("a landing alone bound nothing: {not}"));
    assert_eq!(binding.signer, None, "status bound a signer");
    reads_the_drives_store(&host, &repo, &binding);
    assert!(
        !host.given_layout().exists(),
        "status made the given layout"
    );
}

#[test]
fn status_binds_a_store_that_cannot_be_opened_answering_its_words() {
    let host = Host::new();
    let repo = repository(&host);
    let layout = host.dir.path().join("layout");
    host.write(&format!(
        "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n",
        layout.display()
    ));
    let binding = host
        .bind(&repo, For::Status)
        .unwrap_or_else(|not| panic!("a missing layout bound nothing: {not}"));
    assert!(!layout.exists(), "status made {}", layout.display());
    assert_eq!(
        binding.store,
        Source::new(Seam::Store, format!("layout {}", layout.display())),
        "the store is named as the file names it"
    );
    // The landing names no remote, so the keeper names no repository
    // and answers unreadable naming the landing's remote, as every event
    // names its repository by it, whatever the layout answers.
    unnamed_keeper(&binding);
    let not = opening(&layout);
    match &not {
        SeamError::Unreadable(u) => {
            assert!(
                u.source.profile.contains(&layout.display().to_string()),
                "{u:?}"
            );
            let said = u.said.as_deref().unwrap_or_default();
            assert!(said.contains("No such file or directory"), "{said}");
        }
        other => panic!("opening no layout answered {other:?}"),
    }
    answers_every_operation(binding.seams.store.as_ref(), &not);
    assert!(!layout.exists(), "status's store made {}", layout.display());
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

#[test]
fn a_directory_git_cannot_open_is_unreadable_in_gits_words() {
    let host = Host::new();
    let dir = host.dir.path().join("plain");
    fs::create_dir(&dir).unwrap();
    match profiles::landing::given(&host.file(), &dir) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, sluice());
            let said = u.said.unwrap();
            assert!(said.starts_with("fatal: not a git repository"), "{said}");
        }
        other => panic!("no repository answered {:?}", other.err()),
    }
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
            read: timber_seams::Read::Source,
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

#[test]
fn one_remote_of_another_name_is_read() {
    let host = Host::new();
    let (repo, head) = with_remotes(&host, &["github"]);
    assert_eq!(
        profiles::landing::given_remote(&host.file(), &repo),
        Ok(Some("github".to_string()))
    );
    let (landing, _) = profiles::landing::given(&host.file(), &repo).unwrap();
    assert_eq!(
        remote_read(&host, landing.as_ref(), &head).as_deref(),
        Some("github")
    );
}

#[test]
fn no_remote_reads_the_repositorys_own_refs() {
    let host = Host::new();
    let (repo, head) = with_remotes(&host, &[]);
    assert_eq!(
        profiles::landing::given_remote(&host.file(), &repo),
        Ok(None)
    );
    let (landing, _) = profiles::landing::given(&host.file(), &repo).unwrap();
    assert_eq!(remote_read(&host, landing.as_ref(), &head), None);
}

#[test]
fn several_remotes_none_origin_are_unreadable_naming_each_and_the_landing_table() {
    let host = Host::new();
    let (repo, _) = with_remotes(&host, &["gitlab", "github"]);
    let unreadable = SeamError::unreadable(
        &branch(),
        format!("the landing remote of the checkout at {}", repo.display()),
        Some(format!(
            "the checkout has the remotes github, gitlab, none of them origin; name one in \
             [landing] remote of {}",
            host.file().display()
        )),
    );
    assert_eq!(
        profiles::landing::given_remote(&host.file(), &repo),
        Err(unreadable.clone())
    );
    assert_eq!(
        profiles::landing::given(&host.file(), &repo).err(),
        Some(unreadable)
    );
}

#[test]
fn a_written_landing_with_no_remote_reads_its_own_refs_in_a_clone() {
    let host = Host::new();
    let (repo, head) = with_remotes(&host, &["origin"]);
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    let binding = bound_with(&host, &repo, &layout, "", false, For::Verify).unwrap();
    assert_eq!(
        remote_read(&host, binding.seams.landing.as_ref(), &head),
        None
    );
}

// Requirement: A table the file leaves out is bound to its given profile,
// the keeper timber's store for the drive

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

/// That `binding`'s keeper answers `stable`'s chain from the drive
/// `local`'s store in `host`'s state folder, holding none, with no ref of
/// the repository at `repo` fetched or written: no remote is reached for
/// a chain.
fn reads_the_drives_store(host: &Host, repo: &Path, binding: &Binding) {
    let before = refs(repo);
    match binding.seams.ledger.chain(&stable()) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source, Source::new(Seam::Ledger, "drive, timber_local"));
        }
        other => panic!("the keeper answered {other:?}"),
    }
    assert!(
        host.state().join("stores").join("timber_local").exists(),
        "the keeper is not the drive local's store in the state folder"
    );
    assert_eq!(refs(repo), before, "a chain's read fetched or wrote a ref");
}

#[test]
fn no_ledger_table_keeps_the_chain_in_the_drives_store_and_reaches_no_remote() {
    let host = Host::new();
    let (repo, _) = committed(&host, None);
    git2::Repository::open(&repo)
        .unwrap()
        .remote("origin", "https://unreachable.invalid/acme/app.git")
        .unwrap();
    reads_the_drives_store(&host, &repo, &promote(&host, &repo));
    reads_the_drives_store(&host, &repo, &host.bind(&repo, For::Status).unwrap());
}

#[test]
fn a_written_landings_remote_carries_no_chain() {
    let host = Host::new();
    let (repo, _) = with_remotes(&host, &["origin"]);
    git2::Repository::open(&repo)
        .unwrap()
        .remote("upstream", "https://unreachable.invalid/acme/app.git")
        .unwrap();
    host.write("[landing]\nbranch = { remote = \"upstream\" }\n");
    reads_the_drives_store(&host, &repo, &promote(&host, &repo));
}

#[test]
fn a_fresh_repositorys_keeper_answers_that_no_chain_is_held() {
    let host = Host::new();
    let repo = repository(&host);
    named_acme_app(&repo);
    reads_the_drives_store(&host, &repo, &host.bind(&repo, For::Status).unwrap());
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
/// keeper the drive's store, which keeps no records for a checkout whose
/// remote names no repository, every signer profile, and the host's own publish
/// telling its gate.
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
    unnamed_keeper(binding);
    assert_eq!(binding.seams.signers.len(), 4);
}

/// That `binding`'s keeper, in a checkout whose remote names no
/// repository, answers unreadable naming the landing's remote, its store
/// unopened.
fn unnamed_keeper(binding: &Binding) {
    match binding.seams.ledger.chain(&stable()) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Ledger);
            assert!(u.what.contains("landing's remote"), "{u:?}");
        }
        other => panic!("the keeper of no named repository answered {other:?}"),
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
        for command in [For::Verify, For::Sync, For::Rebuild, For::Push] {
            let binding = host.bind(&repo, command).unwrap();
            assert_given(&host, &binding, &repo, &head);
            assert_eq!(binding.signer, None, "{command:?}");
        }
        let promote = host.bind(&repo, For::Promote).unwrap();
        assert_given(&host, &promote, &repo, &head);
        assert_eq!(promote.signer, None, "a promote bound a signer to sign");
        assert_eq!(host.file().exists(), text.is_some(), "a file was written");
        assert!(
            !host.data().join(profiles::signer::HOST_KEY).exists(),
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
    unnamed_keeper(&binding);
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
    unnamed_keeper(&binding);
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
    let key = host.data().join(profiles::signer::HOST_KEY);
    assert!(!key.exists(), "binding made {}", key.display());
    let signer = binding.signer.clone().expect("a publish signs");
    binding.seams.signers[0].sign(&claim(), &signer).unwrap();
    assert!(
        key.is_file(),
        "the first sign made no key at {}",
        key.display()
    );
    assert!(
        !host.home().join(".local/share").exists(),
        "the home's data directory was written"
    );
    let home = host.home().join(".local/share/timber/layout");
    for data in [None, Some(OsStr::new(""))] {
        let binding = bind(&host.file(), Some(&host.home()), data, &repo, For::Publish).unwrap();
        assert_eq!(
            binding.store,
            Source::new(Seam::Store, format!("layout {}", home.display()))
        );
    }
}

#[test]
fn several_remotes_none_origin_are_unreadable_for_every_command_and_make_no_layout() {
    let host = Host::new();
    let (repo, _) = with_remotes(&host, &["github", "gitlab"]);
    let said = format!(
        "the checkout has the remotes github, gitlab, none of them origin; name one in \
         [landing] remote of {}",
        host.file().display()
    );
    for command in [For::Publish, For::Verify, For::Status] {
        match host.bind(&repo, command) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, branch(), "{command:?}");
                assert_eq!(u.said.as_deref(), Some(said.as_str()));
            }
            other => panic!("{command:?} answered {:?}", other.err()),
        }
    }
    assert!(!host.data().exists(), "an unreadable landing left a layout");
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
fn a_layouts_binding_answers_no_root() {
    let host = Host::new();
    checkout_of(&host, "https://github.com/acme/site.git");
    host.write("[landing]\nbranch = { remote = \"origin\" }\n");
    let binding = host.bind(host.dir.path(), For::Publish).unwrap();
    assert_eq!(binding.seams.roots.bound(), Ok(None));
    let app = RepositoryName {
        owner: "acme".into(),
        name: "app".into(),
    };
    match binding.seams.roots.left(&app) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source, Source::host(host.file()));
            assert!(a.what.contains("root left acme/app"), "{}", a.what);
            assert!(a.what.contains("[store] layout (given)"), "{}", a.what);
        }
        Err(not) => panic!("a layout's root left answered {not:?}"),
        Ok(_) => panic!("a layout bound a root left"),
    }
    assert!(!host.given_layout().exists(), "the layout was made");
}

#[test]
fn a_binding_with_no_landing_remote_answers_its_root_absent() {
    let host = Host::new();
    host.write("[store]\nregistry = \"localhost:5000/timber\"\n\n[landing]\nbranch = {}\n");
    let binding = host.bind(host.dir.path(), For::Publish).unwrap();
    match binding.seams.roots.bound() {
        Err(SeamError::Absent(a)) => {
            assert!(a.what.contains("remote of the landing"), "{}", a.what)
        }
        other => panic!("a binding with no landing remote answered {other:?}"),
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
fn prune_makes_no_layout() {
    let host = Host::new();
    let repo = repository(&host);
    let binding = host
        .bind(&repo, For::Prune)
        .unwrap_or_else(|not| panic!("prune bound nothing: {not}"));
    let layout = host.given_layout();
    match binding.seams.store.cache_entries() {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Store);
            assert!(
                u.said
                    .as_deref()
                    .is_some_and(|s| s.contains("No such file or directory")),
                "{u:?}"
            );
        }
        other => panic!("a layout that is not there listed {other:?}"),
    }
    assert!(!layout.exists(), "prune made {}", layout.display());
    assert!(!host.data().exists(), "prune made the data directory");
}

#[test]
fn prune_binds_no_ledger_and_reaches_no_signer() {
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
    match binding.seams.ledger.chain(&stable) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source.seam, Seam::Ledger);
            assert!(a.what.contains("binding of the keeper"), "{a:?}");
        }
        other => panic!("prune's ledger answered {other:?}"),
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
/// which landing a checkout is set up for. The home holds a trusted root
/// that parses, the public-good instance's, at
/// `~/.config/timber/sigstore/trusted_root.json`, so a case can name it
/// beside a signing configuration that does not.
fn bound_for_each_command(text: &str) -> String {
    let host = Host::new();
    let sigstore = host.home().join(".config/timber/sigstore");
    fs::create_dir_all(&sigstore).unwrap();
    fs::write(
        sigstore.join("trusted_root.json"),
        sigstore_trust_root::SIGSTORE_PRODUCTION_TRUSTED_ROOT,
    )
    .unwrap();
    host.write(text);
    assert!(
        host.read().map_or(true, |read| read.landing.is_some()),
        "a case the reader reads names [landing], so its binding starts no git"
    );
    let checkout = host.dir.path().join("checkout");
    let asked =
        COMMANDS.map(|(command, of)| (command.to_string(), host.bind(&checkout, of).map(drop)));
    crate::wrong::answers(asked).replace(&host.dir.path().display().to_string(), "<scratch>")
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
/// orders them: the passkey profile last.
const VERIFY_ONLY: [&str; 4] = ["host key", "KMS key", "workflow identity", "passkey"];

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

#[test]
fn a_promote_on_a_host_key_host_binds_every_signer_verify_only() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    let promote = bound(&host, &layout, true, For::Promote).unwrap();
    assert_eq!(promote.signer, None);
    assert_eq!(none_signs_as(&promote, "laptop"), VERIFY_ONLY);
}

#[test]
fn a_promote_with_no_file_reads_and_makes_no_host_key() {
    let host = Host::new();
    let (repo, _) = committed(&host, None);
    profiles::store::layout::Layout::create(host.given_layout()).unwrap();
    // A public half no read could parse, so a binding that read it would
    // say so.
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

// Requirement: Every host binds the passkey profile for verify

#[test]
fn every_host_binds_the_passkey_profile_last_and_verify_only() {
    let host = Host::new();
    let layout = host.dir.path().join("layout");
    profiles::store::layout::Layout::create(&layout).unwrap();
    for (signing, command) in [
        (true, For::Verify),
        (true, For::Publish),
        (true, For::Follow),
        (true, For::Apply),
        (true, For::Status),
        (false, For::Sync),
        (false, For::Rebuild),
    ] {
        let binding = bound(&host, &layout, signing, command).unwrap();
        let last = binding.seams.signers.last().expect("a signer is bound");
        match last.sign(&claim(), &SignerId::new("laptop")) {
            Err(SeamError::Absent(a)) => {
                assert_eq!(
                    a.source,
                    profiles::signer::passkey::Passkeys::source(),
                    "{command:?}"
                );
                assert!(a.what.contains("on their own device"), "{a:?}");
            }
            other => panic!("{command:?}'s last signer answered {other:?}"),
        }
        assert_eq!(binding.seams.signers.len(), 4, "{command:?}");
    }
    let status = bound(&host, &layout, true, For::Status).unwrap();
    assert_eq!(status.signer, None, "status names a signer");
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
        }]
    );
    let status = host.bind(host.dir.path(), For::Status).unwrap();
    assert_eq!(status.signer, None);
    assert_eq!(status.seams.signers.len(), 4);
}
