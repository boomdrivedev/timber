//! `timber keys` as the built binary, in a scratch home whose state folder
//! is the test's own, in a folder that is no repository, with a `PATH`
//! that holds no program, so no `ssh-keygen` can sign: a host with no
//! domain is absent naming `timber init`, and a person's new key of a type
//! that signs no person's act is refused naming its type before any key
//! signs (timber-manages-every-key-of-every-principal,
//! timbers-key-store-decides-which-key-signs). Every change
//! that a key signs is the core's and the command's unit tests', over
//! keys made in software.

use std::fs;
use std::path::Path;
use std::process::Output;

use tempfile::TempDir;
use timber_command::profiles::domain::LocalLedger;
use timber_core::domain::{domain_made, NAMESPACE};
use timber_fakes::{SoftKey, SoftType};
use timber_seams::domain::{KeyEvent, Ledger, Sshsig};

/// A P-256 public key that is no security key's, a type that signs no
/// person's act.
const P256: &str = "ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBDL5xYb2d6zw0ghoTkKIDNTAkGEjZUWzeVDD5WtIRSDInRrck13jDr1H6a1sroRRX6FaoUn4lfRv9NcvLcS8a1Q=";

/// The built binary run with `args` in `dir`, its home, configuration,
/// state, cache and data under `home`, and a `PATH` that holds no
/// program.
fn timber(home: &Path, dir: &Path, args: &[&str]) -> Output {
    let mut command = std::process::Command::new(crate::program::timber());
    command
        .args(args)
        .current_dir(dir)
        .env("PATH", "/nonexistent")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CEILING_DIRECTORIES", dir);
    for (name, folder) in crate::scratch::HOME_ENV {
        let folder = home.join(folder);
        fs::create_dir_all(&folder).unwrap();
        command.env(name, folder);
    }
    command.output().expect("the binary runs")
}

/// What the binary said, its standard output and its standard error.
fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The ledger of the home's data folder.
fn ledger(home: &Path) -> LocalLedger {
    LocalLedger::under(Some(&home.join("data")), &home.join("state/timber"))
}

// Requirement: timber keys with no domain is absent

#[test]
fn keys_on_a_host_with_no_domain_exits_4_naming_timber_init() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let out = timber(&home, &dir, &["keys"]);
    assert_eq!(out.status.code(), Some(4), "{}", said(&out));
    assert!(said(&out).contains("timber init"), "{}", said(&out));
    assert_eq!(ledger(&home).entries().unwrap(), []);
    assert!(!dir.join(".git").exists() && !dir.join(".config").exists());
}

// Requirement: A person's key is a security key or a plain SSH key

#[test]
fn keys_add_of_a_key_of_another_type_exits_1_naming_its_type_before_any_key_signs() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let owner = SoftKey::new(SoftType::Plain, 1);
    let at = "2026-12-13T09:00:00Z";
    {
        let ledger = ledger(&home);
        let first = KeyEvent::First {
            key: owner.line(),
            signature: Sshsig::new(
                owner
                    .sign(NAMESPACE, &domain_made(&owner.line(), at))
                    .unwrap(),
            ),
            at: at.into(),
        };
        ledger.append(None, &first).unwrap();
    }
    let key = scratch.path().join("id_ed25519");
    fs::write(&key, "the private half, which ssh-keygen alone reads\n").unwrap();
    fs::write(
        weir_sign::public_key_path(&key),
        format!("{}\n", owner.line()),
    )
    .unwrap();
    let other = scratch.path().join("id_ecdsa");
    fs::write(&other, "the private half, which ssh-keygen alone reads\n").unwrap();
    fs::write(weir_sign::public_key_path(&other), format!("{P256}\n")).unwrap();
    let out = timber(
        &home,
        &dir,
        &[
            "keys",
            "add",
            "--me",
            "--ssh-key",
            other.to_str().unwrap(),
            "--key",
            key.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(document["error"]["kind"], "refused", "{document}");
    let words = document["error"]["said"].as_str().unwrap_or_default();
    assert!(
        words.contains("a key of type ecdsa-sha2-nistp256"),
        "{words}"
    );
    assert!(
        words.contains("a person's key is a security key"),
        "{words}"
    );
    assert!(words.contains("or a plain SSH key, ssh-ed25519"), "{words}");
    assert_eq!(
        ledger(&home).entries().unwrap().len(),
        1,
        "an entry was written"
    );
}
