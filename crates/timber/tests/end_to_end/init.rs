//! `timber init` as the built binary, in a scratch home whose state
//! folder is the test's own, in a folder that is no repository: what
//! needs no touch of a security key. A host with no domain and no `--key`,
//! and an owner's key that is no security key, are each refused before
//! any key signs, and the ledger holds no entry
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
//! every-tool-takes-a-passkey-and-both-security-key-types). The rest is
//! the core's and the command's unit tests', over keys made in software.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;
use timber::profiles::domain::LocalLedger;
use timber_seams::domain::Ledger;

/// A plain `ssh-ed25519` public key, as `ssh-keygen -t ed25519` writes
/// one.
const PLAIN: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl owner@laptop\n";

/// The built binary run with `args` in `dir`, a folder that is no
/// repository, its home, configuration, state, cache and data under
/// `home`, and `TIMBER_DRIVE` naming a drive.
fn timber(home: &Path, dir: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_timber"));
    command
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CEILING_DIRECTORIES", dir)
        .env("TIMBER_DRIVE", "d1");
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

/// The entries the ledger of the home's state folder holds.
fn entries(home: &Path) -> usize {
    LocalLedger::at(&home.join("state/timber"))
        .entries()
        .unwrap()
        .len()
}

// Requirement: A host with no domain names the owner's key

#[test]
fn init_with_no_key_outside_any_repository_is_refused_naming_key() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let out = timber(&home, &dir, &["init"]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let text = said(&out);
    assert!(
        text.contains("no trust domain") && text.contains("--key"),
        "{text}"
    );
    assert_eq!(entries(&home), 0);
    assert!(
        !home.join("state/timber/stores/ledger_d1").exists(),
        "init made a store of the drive TIMBER_DRIVE names"
    );
    assert!(!dir.join(".git").exists() && !dir.join(".config").exists());
}

// Requirement: An owner's key is a security key

#[test]
fn init_with_a_plain_key_is_refused_naming_its_type_and_writes_no_entry() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let key = scratch.path().join("id_ed25519");
    fs::write(key.with_extension("pub"), PLAIN).unwrap();
    let out = timber(
        &home,
        &dir,
        &["init", "--key", key.to_str().unwrap(), "--json"],
    );
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(document["answer"], "refused", "{document}");
    let words = document["refused"]["said"].as_str().unwrap_or_default();
    assert!(words.contains("ssh-ed25519"), "{words}");
    assert!(words.contains(key.to_str().unwrap()), "{words}");
    assert_eq!(entries(&home), 0);
}
