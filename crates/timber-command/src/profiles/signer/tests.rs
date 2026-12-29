//! The bindings file's `[signing]` read by the signer profiles' family, a
//! host key or a KMS key, and the order every signer profile is bound in,
//! none of it reading a file or reaching a service.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::json;
use tempfile::TempDir;
use timber_seams::{Claim, ClaimKind, Digest, Revision, Seam, SeamError, SeamResult, Source};

use super::*;
use crate::bindings::{self, DriveStorePlace, For};
use crate::profiles::store::layout::Layout;
use crate::Binding;

const ARN: &str = "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";

fn file() -> PathBuf {
    PathBuf::from("/config/timber/config.toml")
}

/// `[signing]` as `text` holds it, read by the family.
fn signing(text: &str) -> SeamResult<Signing> {
    let table: toml::Table = toml::from_str(text).unwrap();
    read(&file(), Some(Path::new("/home/a")), &table)
}

fn key() -> KeyArn {
    KeyArn::parse(ARN).unwrap()
}

/// The binding the bindings file `file` makes for `command` in the
/// repository at `repository`, with no home and the data directory
/// `data`: its drive store the drive `local`'s store in a state folder in
/// `dir`, starting no serving process, so no binding reads this process's
/// `XDG_STATE_HOME`.
fn binding_of(
    dir: &Path,
    file: &Path,
    data: Option<&Path>,
    repository: &Path,
    command: For,
) -> SeamResult<Binding> {
    bindings::bind_in(
        file,
        None,
        data.map(Path::as_os_str),
        repository,
        command,
        &crate::profiles::drive_store::drive::open::local(),
        &DriveStorePlace {
            state: dir.join("state/timber"),
            accounts: None,
            job: None,
            start: std::sync::Arc::new(|| panic!("a signer's test started a serving process")),
            cloud: None,
            run_registry: None,
        },
    )
}

/// Each profile's `[signing]` reads as that profile, signing as the
/// identity it names: a KMS key as its ARN, a workflow identity and a
/// host key as their signer.
#[test]
fn each_profiles_signing_reads_as_it_and_signs_as_its_identity() {
    for (text, read, signer) in [
        (format!("kms = \"{ARN}\""), Signing::Kms(key()), ARN),
        (
            "signer = \"main\"\nworkflow = \"github-actions\"".into(),
            Signing::Workflow {
                signer: SignerId::new("main"),
            },
            "main",
        ),
        (
            "signer = \"laptop\"\nkey = \"~/.config/timber/signing\"".into(),
            Signing::HostKey {
                signer: SignerId::new("laptop"),
                key: PathBuf::from("/home/a/.config/timber/signing"),
            },
            "laptop",
        ),
    ] {
        assert_eq!(signing(&text), Ok(read.clone()), "{text}");
        assert_eq!(read.signer(), SignerId::new(signer), "{text}");
    }
}

#[test]
fn the_profile_signing_is_bound_first_and_the_other_verify_only() {
    let host_key = Signing::HostKey {
        signer: SignerId::new("laptop"),
        key: PathBuf::from("/no/such/key"),
    };
    assert_eq!(
        plan(Some(&host_key)),
        [
            Bound::HostKey(HostKey::new(SignerId::new("laptop"), "/no/such/key")),
            Bound::Kms(None),
            Bound::Workflow(None),
        ]
    );
    assert_eq!(
        plan(Some(&Signing::Kms(key()))),
        [
            Bound::Kms(Some(key())),
            Bound::HostKey(HostKey::verifying()),
            Bound::Workflow(None),
        ]
    );
    assert_eq!(
        plan(None),
        [
            Bound::HostKey(HostKey::verifying()),
            Bound::Kms(None),
            Bound::Workflow(None),
        ]
    );
    let main = Signing::Workflow {
        signer: SignerId::new("main"),
    };
    assert_eq!(
        plan(Some(&main)),
        [
            Bound::Workflow(Some(SignerId::new("main"))),
            Bound::HostKey(HostKey::verifying()),
            Bound::Kms(None),
        ]
    );
    let instance = workflow::Instance::public_good();
    assert_eq!(bind(Some(&host_key), &instance).len(), 3);
    assert_eq!(bind(Some(&main), &instance).len(), 3);
    assert_eq!(bind(None, &instance).len(), 3);
}

#[test]
fn a_key_service_host_is_bound_for_publish_signing_as_the_arn() {
    let dir = TempDir::new().unwrap();
    let file = bindings::path(Some(dir.path().join("config").as_os_str()), None).unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(
        &file,
        format!(
            "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n\n[signing]\nkms = \"{ARN}\"\n",
            dir.path().join("layout").display()
        ),
    )
    .unwrap();
    let binding = binding_of(dir.path(), &file, None, dir.path(), For::Publish).unwrap();
    assert_eq!(binding.signer, Some(SignerId::new(ARN)));
    let claim = Claim {
        subject: Digest::of(b"an artifact"),
        kind: ClaimKind::Provenance,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: json!({}),
    };
    // Asked as another identity, each answers absent, reaching nothing,
    // and names itself: the KMS key first, then the verify-only host key,
    // the verify-only workflow identity and a person's key.
    let [first, second, third, last] = binding.seams.signers.as_slice() else {
        panic!("{} signers are bound", binding.seams.signers.len())
    };
    for (signer, source) in [
        (first, Kms::source()),
        (second, HostKey::source()),
        (third, workflow::Workflow::source()),
        (last, person_key::PersonKey::source()),
    ] {
        match signer.sign(&claim, &SignerId::new("laptop")) {
            Err(SeamError::Absent(a)) => {
                assert_eq!(a.source, source);
                assert_eq!(a.source.seam, Seam::Signer);
            }
            other => panic!("{source} answered {other:?}"),
        }
    }
}

// Requirement: The given host key signs as the host's name

/// The words of an unreadable answer from the host key profile, once it
/// names `what`.
fn unreadable_naming(answer: SeamResult<SignerId>, what: &str) -> String {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source, HostKey::source());
            assert_eq!(u.what, what);
            u.said.expect("the words it was read with")
        }
        other => panic!("answered {other:?}, not unreadable naming {what}"),
    }
}

#[test]
fn a_host_signs_as_its_first_label_in_lower_case() {
    assert_eq!(host_signer("Laptop.local"), Ok(SignerId::new("laptop")));
    assert_eq!(host_signer("desk"), Ok(SignerId::new("desk")));
    assert_eq!(
        host_signer("Build-7.ci.example.com"),
        Ok(SignerId::new("build-7"))
    );
    for empty in ["", ".local"] {
        let said = unreadable_naming(host_signer(empty), "the host's name");
        assert!(said.contains("has no first label"), "{said}");
    }
}

#[test]
fn the_public_halfs_name_wins_over_the_hosts() {
    let dir = TempDir::new().unwrap();
    let public = dir.path().join("signing.pub");
    let key =
        ssh_key::PrivateKey::random(&mut ssh_key::rand_core::OsRng, ssh_key::Algorithm::Ed25519)
            .unwrap();
    let line = key.public_key().to_openssh().unwrap();
    fs::write(&public, format!("{line} laptop\n")).unwrap();
    assert_eq!(given_signer(&public), Ok(SignerId::new("laptop")));
    fs::remove_file(&public).unwrap();
    // With no public half, the host's own name as it is now.
    let host = given_signer(&public).unwrap();
    assert!(!host.as_str().is_empty());
    assert!(!host.as_str().contains('.'), "{host}");
    assert_eq!(host.as_str(), host.as_str().to_lowercase());
}

#[test]
fn a_public_half_with_no_key_line_or_no_signer_is_unreadable_naming_it() {
    let dir = TempDir::new().unwrap();
    let public = dir.path().join("signing.pub");
    let what = format!("the public key file {}", public.display());
    fs::write(&public, "\n").unwrap();
    assert_eq!(
        unreadable_naming(given_signer(&public), &what),
        format!("{} holds no key line", public.display())
    );
    fs::write(&public, "no key here\n").unwrap();
    let words = ssh_key::PublicKey::from_openssh("no key here")
        .unwrap_err()
        .to_string();
    assert_eq!(unreadable_naming(given_signer(&public), &what), words);
    let key =
        ssh_key::PrivateKey::random(&mut ssh_key::rand_core::OsRng, ssh_key::Algorithm::Ed25519)
            .unwrap();
    fs::write(
        &public,
        format!("{}\n", key.public_key().to_openssh().unwrap()),
    )
    .unwrap();
    assert_eq!(
        unreadable_naming(given_signer(&public), &what),
        format!(
            "{}'s key line names no signer after its key",
            public.display()
        )
    );
}

// Requirement: Every host binds every signer profile for verify

/// A bindings file under `dir` naming a layout made there and a branch,
/// and no `[signing]`; its path.
fn unsigned_file(dir: &Path) -> PathBuf {
    let file = bindings::path(Some(dir.join("config").as_os_str()), None).unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let layout = dir.join("layout");
    Layout::create(&layout).unwrap();
    fs::write(
        &file,
        format!(
            "[store]\nlayout = \"{}\"\n\n[landing]\nbranch = {{}}\n",
            layout.display()
        ),
    )
    .unwrap();
    file
}

/// An OpenSSH public key line naming `signer`.
fn public_line(signer: &str) -> String {
    let key =
        ssh_key::PrivateKey::random(&mut ssh_key::rand_core::OsRng, ssh_key::Algorithm::Ed25519)
            .unwrap();
    format!("{} {signer}\n", key.public_key().to_openssh().unwrap())
}

/// The names of the files in `dir`.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    names
}

/// The path beside which the given host key's public half lies, under the data directory `data`.
fn given_key(data: &Path) -> PathBuf {
    data.join("timber/host/signing.key")
}

#[test]
fn a_host_naming_no_signer_publishes_with_the_given_key_in_the_data_directory_as_its_public_halfs_name(
) {
    let dir = TempDir::new().unwrap();
    let file = unsigned_file(dir.path());
    let data = dir.path().join("data");
    let key = given_key(&data);
    fs::create_dir_all(key.parent().unwrap()).unwrap();
    // An earlier timber's file, which a sign refuses: a bind reads none.
    fs::write(&key, "not a key").unwrap();
    fs::set_permissions(&key, fs::Permissions::from_mode(0o000)).unwrap();
    fs::write(public_half(&key), public_line("laptop")).unwrap();
    let laptop = SignerId::new("laptop");
    for command in [For::Publish, For::Follow] {
        let binding = binding_of(dir.path(), &file, Some(&data), dir.path(), command).unwrap();
        assert_eq!(binding.signer, Some(laptop.clone()), "{command:?}");
        assert_eq!(binding.seams.signers.len(), 4);
    }
    let signing = given(&data).unwrap();
    assert_eq!(
        signing,
        Signing::Given {
            signer: laptop.clone(),
            key: key.clone(),
        }
    );
    assert_eq!(
        plan(Some(&signing)),
        [
            Bound::HostKey(HostKey::given(laptop, &key)),
            Bound::Kms(None),
            Bound::Workflow(None),
        ]
    );
    fs::set_permissions(&key, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(fs::read(&key).unwrap(), b"not a key");
    assert_eq!(
        names(key.parent().unwrap()),
        ["signing.key", "signing.key.pub"]
    );
    assert_eq!(names(file.parent().unwrap()), ["config.toml"]);
}

#[test]
fn with_no_public_half_the_given_signer_is_the_hosts_name_and_nothing_is_made() {
    let dir = TempDir::new().unwrap();
    let file = unsigned_file(dir.path());
    let data = dir.path().join("data");
    let host = given_signer(&public_half(&given_key(&data))).unwrap();
    let binding = binding_of(dir.path(), &file, Some(&data), dir.path(), For::Publish).unwrap();
    assert_eq!(binding.signer, Some(host));
    assert!(!data.exists(), "binding made {}", data.display());
    assert_eq!(names(file.parent().unwrap()), ["config.toml"]);
}

#[test]
fn a_host_naming_no_signer_binds_both_verify_only_for_every_other_command() {
    let dir = TempDir::new().unwrap();
    let file = unsigned_file(dir.path());
    let data = dir.path().join("data");
    // A public half no read could parse, so a bind that read it would
    // say so.
    let public = public_half(&given_key(&data));
    fs::create_dir_all(public.parent().unwrap()).unwrap();
    fs::write(&public, "no key here\n").unwrap();
    for command in [
        For::Verify,
        For::Sync,
        For::Push,
        For::Rebuild,
        For::Promote,
    ] {
        let binding = binding_of(dir.path(), &file, Some(&data), dir.path(), command).unwrap();
        assert_eq!(binding.signer, None, "{command:?}");
        assert_eq!(binding.seams.signers.len(), 4);
    }
    assert_eq!(
        plan(None),
        [
            Bound::HostKey(HostKey::verifying()),
            Bound::Kms(None),
            Bound::Workflow(None),
        ]
    );
    assert_eq!(names(public.parent().unwrap()), ["signing.key.pub"]);
    assert_eq!(names(file.parent().unwrap()), ["config.toml"]);
}

#[test]
fn with_neither_the_data_directory_nor_the_home_a_publish_naming_no_signer_is_absent() {
    let dir = TempDir::new().unwrap();
    let file = unsigned_file(dir.path());
    match binding_of(dir.path(), &file, None, dir.path(), For::Publish) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source, Source::host(&file));
            assert_eq!(
                a.what,
                "binding of the signer: neither XDG_DATA_HOME nor HOME is set to place \
                 timber/host/signing.key"
            );
        }
        other => panic!(
            "a publish with no data directory answered {:?}",
            other.err()
        ),
    }
}

// Requirement: timber init says where no yes counts for good

#[test]
fn a_signer_that_signs_no_head_is_said_in_one_line_and_a_host_key_is_not() {
    let signer = SignerId::new("laptop");
    let path = PathBuf::from("/key");
    for signs in [
        Signing::HostKey {
            signer: signer.clone(),
            key: path.clone(),
        },
        Signing::Given {
            signer: signer.clone(),
            key: path,
        },
    ] {
        assert_eq!(signs_no_head(&signs), None);
    }
    for (signing, with) in [
        (Signing::Kms(key()), "a key in a key service"),
        (Signing::Workflow { signer }, "a workflow identity"),
    ] {
        let said = signs_no_head(&signing).unwrap();
        assert!(said.contains(with), "{said}");
        assert!(said.contains("counts, but not for good"), "{said}");
        assert_eq!(said.lines().count(), 1);
    }
}

// Requirement: A table the file leaves out is bound to its given profile

#[test]
fn a_key_service_alone_signs_through_it_into_the_given_layout_and_makes_no_host_key() {
    let dir = TempDir::new().unwrap();
    let file = bindings::path(Some(dir.path().join("config").as_os_str()), None).unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, format!("[signing]\nkms = \"{ARN}\"\n")).unwrap();
    let data = dir.path().join("data");
    let repo = dir.path().join("repo");
    git2::Repository::init_opts(
        &repo,
        git2::RepositoryInitOptions::new().initial_head("main"),
    )
    .unwrap();
    let _git = crate::profiles::landing::checkout::git();
    let binding = binding_of(dir.path(), &file, Some(&data), &repo, For::Publish).unwrap();
    assert_eq!(binding.signer, Some(SignerId::new(ARN)));
    assert_eq!(
        plan(Some(&Signing::Kms(key()))),
        [
            Bound::Kms(Some(key())),
            Bound::HostKey(HostKey::verifying()),
            Bound::Workflow(None),
        ]
    );
    let layout = data.join("timber/layout");
    assert_eq!(
        binding.store,
        Source::new(Seam::Store, format!("layout {}", layout.display()))
    );
    binding.seams.store.put_bytes(b"abc").unwrap();
    assert!(
        layout.join("oci-layout").is_file(),
        "publish made no layout"
    );
    assert_eq!(names(file.parent().unwrap()), ["config.toml"]);
}

/// The host's own signer as the host trusts it for reading
/// (the-host-binds-its-seams-in-one-file): read from its key's public
/// half, over keys made fresh in a temporary directory.
mod own {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    use serde_json::json;
    use ssh_key::rand_core::OsRng;
    use ssh_key::{Algorithm, LineEnding, PrivateKey};
    use tempfile::TempDir;
    use timber_seams::{Claim, ClaimKind, Digest, Revision, SeamError, SignedAs, Signer, SignerId};

    use super::super::*;

    /// A fresh Ed25519 key written to `signing` in `dir`, mode 0600, and its
    /// public half beside it as ssh-keygen writes it; answers the key's path
    /// and the public half's line.
    fn key_and_public_half(dir: &Path) -> (PathBuf, String) {
        let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).expect("an Ed25519 key");
        let path = dir.join("signing");
        key.write_openssh_file(&path, LineEnding::LF)
            .expect("the key file written");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("the key file's mode");
        let line = format!(
            "{} laptop@host",
            key.public_key().to_openssh().expect("the public half")
        );
        fs::write(public_half(&path), format!("{line}\n")).expect("the public half written");
        (path, line)
    }

    fn signing(key: &Path) -> Signing {
        Signing::HostKey {
            signer: SignerId::new("laptop"),
            key: key.to_path_buf(),
        }
    }

    /// The words of an unreadable answer naming the public half beside `key`.
    fn unreadable(answer: SeamResult<Option<NamedSigner>>, key: &Path) -> String {
        match answer {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, HostKey::source());
                assert_eq!(
                    u.what,
                    format!(
                        "the public key file {}, which the host's own signer laptop is trusted by",
                        public_half(key).display()
                    )
                );
                u.said.expect("the reader's words")
            }
            other => panic!("expected unreadable, got {other:?}"),
        }
    }

    #[test]
    fn a_host_naming_no_signing_or_signing_with_the_given_key_has_no_own_signer_to_trust() {
        assert_eq!(own(None), Ok(None));
        let dir = TempDir::new().unwrap();
        let (key, _) = key_and_public_half(dir.path());
        let given = Signing::Given {
            signer: SignerId::new("laptop"),
            key,
        };
        assert_eq!(own(Some(&given)), Ok(None));
    }

    #[test]
    fn a_key_service_signer_is_its_own_by_its_key_arn() {
        let arn = "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";
        let key = kms::KeyArn::parse(arn).unwrap();
        assert_eq!(
            own(Some(&Signing::Kms(key))),
            Ok(Some(NamedSigner {
                id: SignerId::new(arn),
                verified_by: arn.into(),
                kinds: vec![],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            }))
        );
    }

    #[test]
    fn the_own_signer_is_named_by_its_public_half_and_may_claim_nothing_of_itself() {
        let dir = TempDir::new().unwrap();
        let (key, line) = key_and_public_half(dir.path());
        assert_eq!(
            own(Some(&signing(&key))),
            Ok(Some(NamedSigner {
                id: SignerId::new("laptop"),
                verified_by: line,
                kinds: vec![],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            }))
        );
    }

    #[test]
    fn a_claim_the_host_signed_verifies_as_its_own_signer_by_its_public_half() {
        let dir = TempDir::new().unwrap();
        let (key, _) = key_and_public_half(dir.path());
        let claim = Claim {
            subject: Digest::of(b"an index"),
            kind: ClaimKind::Provenance,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body: json!({}),
        };
        let host = HostKey::new(SignerId::new("laptop"), &key);
        let envelope = host.sign(&claim, &SignerId::new("laptop")).unwrap();
        // Read with the private key gone: the public half alone verifies.
        fs::remove_file(&key).unwrap();
        let mut trusted = own(Some(&signing(&key))).unwrap().unwrap();
        trusted.kinds = vec![ClaimKind::Provenance];
        let made = HostKey::verifying()
            .verify(&envelope, std::slice::from_ref(&trusted), SignedAs::Claim)
            .unwrap();
        assert_eq!(made.signer, SignerId::new("laptop"));
    }

    #[test]
    fn a_missing_or_broken_public_half_is_unreadable_naming_it() {
        let dir = TempDir::new().unwrap();
        let (key, _) = key_and_public_half(dir.path());

        fs::remove_file(public_half(&key)).unwrap();
        let said = unreadable(own(Some(&signing(&key))), &key);
        assert!(said.contains("No such file"), "{said}");

        fs::write(public_half(&key), "\n\n").unwrap();
        let said = unreadable(own(Some(&signing(&key))), &key);
        assert_eq!(
            said,
            format!("{} holds no key line", public_half(&key).display())
        );

        fs::write(public_half(&key), "ssh-ed25519 not-a-key laptop@host\n").unwrap();
        let said = unreadable(own(Some(&signing(&key))), &key);
        assert!(!said.is_empty());
    }
}

// Requirement: `[sigstore]` names the Sigstore instance

#[test]
fn sigstore_names_another_instance_by_its_root_and_signing_configuration() {
    let dir = TempDir::new().unwrap();
    let at = dir.path().join(".config/timber/sigstore");
    fs::create_dir_all(&at).unwrap();
    fs::write(
        at.join("trusted_root.json"),
        sigstore_trust_root::SIGSTORE_PRODUCTION_TRUSTED_ROOT,
    )
    .unwrap();
    fs::write(
        at.join("signing_config.json"),
        sigstore_trust_root::SIGSTORE_PRODUCTION_SIGNING_CONFIG,
    )
    .unwrap();
    let table: toml::Table = toml::from_str(
        "root = \"~/.config/timber/sigstore/trusted_root.json\"\n\
         signing = \"~/.config/timber/sigstore/signing_config.json\"",
    )
    .unwrap();
    let sigstore = timber_verify::trust::read_sigstore(
        &file().display().to_string(),
        Some(dir.path()),
        &table,
    )
    .unwrap();
    assert_eq!(
        sigstore,
        Sigstore {
            root: at.join("trusted_root.json"),
            signing: at.join("signing_config.json"),
        }
    );
    let instance = instance(&file(), Some(&sigstore)).unwrap();
    assert!(format!("{instance:?}").contains("trusted_root.json"));
    let given = instance_of_none();
    assert_eq!(format!("{given:?}"), "Sigstore's public-good instance");
}

/// The instance bound where the file names no `[sigstore]`, no file read.
fn instance_of_none() -> workflow::Instance {
    instance(Path::new("/no/such/config.toml"), None).unwrap()
}
