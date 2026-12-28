//! `timber init` as the built binary, in a scratch home whose state
//! folder is the test's own. A host with no domain and no `--key`, and an
//! owner's key that is no security key, are each refused before any key
//! signs, in a folder that is no repository, and the ledger holds no
//! entry
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
//! every-tool-takes-a-passkey-and-both-security-key-types). A domain is
//! made with no touch through a stand-in for `ssh-keygen`, first on the
//! binary's `PATH`, which writes the signatures that the test made with a
//! key in software: in a checkout, which the run leaves as it was, and
//! again with `TIMBER_DRIVE` naming a drive, which the ledger
//! `ledger_local` does not follow. A ledger that the test holds past the
//! wait leaves the run unreadable. The rest is the core's and the
//! command's unit tests', over keys made in software.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tempfile::TempDir;
use timber_command::profiles::domain::{LocalLedger, WAIT};
use timber_core::domain::{domain_made, NAMESPACE};
use timber_fakes::{SoftKey, SoftType};
use timber_seams::domain::{KeyEvent, Ledger};
use timber_seams::utc;

/// A plain `ssh-ed25519` public key, as `ssh-keygen -t ed25519` writes
/// one.
const PLAIN: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl owner@laptop\n";

/// The built binary run with `args` in `dir`, a folder that is no
/// repository, its home, configuration, state, cache and data under
/// `home`, and `TIMBER_DRIVE` naming a drive.
fn timber(home: &Path, dir: &Path, args: &[&str]) -> Output {
    command(home, dir, args).output().expect("the binary runs")
}

/// The command [`timber`] runs.
fn command(home: &Path, dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(crate::program::timber());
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
    command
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

/// The entries the home's ledger holds.
fn entries(home: &Path) -> usize {
    ledger(home).entries().unwrap().len()
}

/// The software security key the owner's key files stand for.
fn owner() -> SoftKey {
    SoftKey::new(SoftType::Ed25519Sk, 1)
}

/// The owner's key files in `folder`: `id_ed25519_sk`, a private half
/// that nothing may read, and `id_ed25519_sk.pub`, the public half of
/// [`owner`]; answers the private half's path.
fn owner_key_files(folder: &Path) -> PathBuf {
    let file = folder.join("id_ed25519_sk");
    fs::write(&file, "the private half, which ssh-keygen alone reads\n").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    fs::write(
        weir_sign::public_key_path(&file),
        format!("{}\n", owner().line()),
    )
    .unwrap();
    file
}

/// A stand-in for `ssh-keygen` in a folder of its own. It reads the act
/// on standard input and writes the signature that the test made with
/// [`owner`] in software of the domain's first entry at the moment the
/// act's last line names, for each second from shortly before the test to
/// five minutes after, so `ssh-keygen -Y sign` signs as a security key
/// signs with no touch. It reads no key file.
struct StandIn {
    folder: TempDir,
}

impl StandIn {
    fn new() -> StandIn {
        let folder = TempDir::new().unwrap();
        let signatures = folder.path().join("signatures");
        fs::create_dir(&signatures).unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        for second in now - 5..now + 300 {
            let at = utc(second);
            let act = domain_made(&owner().line(), &at);
            fs::write(signatures.join(&at), owner().sign(NAMESPACE, &act).unwrap()).unwrap();
        }
        let program = folder.path().join("ssh-keygen");
        fs::write(
            &program,
            "#!/bin/sh\n\
             dir=\"$(dirname \"$0\")\"\n\
             at=\"$(tail -n 1)\"\n\
             exec cat \"$dir/signatures/$at\"\n",
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        StandIn { folder }
    }

    /// `PATH` with the stand-in's folder first.
    fn path(&self) -> OsString {
        let mut folders = vec![self.folder.path().to_path_buf()];
        folders.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        std::env::join_paths(folders).unwrap()
    }
}

/// Every file under `folder`, by its path below it, with its bytes.
fn snapshot(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(&next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let below = path.strip_prefix(folder).unwrap().to_path_buf();
                found.push((below, fs::read(&path).unwrap()));
            }
        }
    }
    found.sort();
    found
}

/// The names of the stores in the ledger's own folder; the state folder
/// holds none.
fn stores(home: &Path) -> Vec<String> {
    assert!(!home.join("state/timber/stores").exists());
    let mut names: Vec<String> = fs::read_dir(home.join("data/timber/ledger/host/stores"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// Requirement: timber init prints the table that pins the domain

#[test]
fn init_makes_a_domain_in_a_checkout_prints_its_pin_and_leaves_the_checkout_as_it_was() {
    let scratch = TempDir::new().unwrap();
    let (home, checkout) = (scratch.path().join("home"), scratch.path().join("checkout"));
    fs::create_dir_all(checkout.join(".config")).unwrap();
    crate::scratch::git(&checkout, &["init", "-q", "-b", crate::scratch::MAIN]);
    fs::write(
        checkout.join(crate::scratch::POLICY_FILE),
        "[cache]\nkeep_days = 7\n",
    )
    .unwrap();
    crate::scratch::git(&checkout, &["add", "-A"]);
    crate::scratch::git(&checkout, &["commit", "-q", "-m", "chore: the policy"]);
    let before = snapshot(&checkout);
    let key = owner_key_files(scratch.path());
    let stand_in = StandIn::new();

    let out = command(&home, &checkout, &["init", "--key", key.to_str().unwrap()])
        .env("PATH", stand_in.path())
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let held = ledger(&home).entries().unwrap();
    assert_eq!(held.len(), 1);
    assert!(matches!(held[0].event, KeyEvent::First { .. }));
    let printed = String::from_utf8_lossy(&out.stdout);
    assert!(
        printed.contains(&format!(
            "pin it in .config/timber.toml:\n  [roots.local]\n  domain = \"{}\"\n",
            held[0].leaf
        )),
        "{printed}"
    );
    assert_eq!(snapshot(&checkout), before, "init changed the checkout");
    assert_eq!(
        crate::scratch::git(&checkout, &["status", "--porcelain", "--ignored"]),
        ""
    );
}

// Requirement: The local domain's ledger is the store ledger_local

#[test]
fn init_run_again_reads_the_first_entry_of_ledger_local_and_makes_no_store_of_timber_drive() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let key = owner_key_files(scratch.path());
    let stand_in = StandIn::new();

    let out = command(
        &home,
        &dir,
        &["init", "--key", key.to_str().unwrap(), "--json"],
    )
    .env("PATH", stand_in.path())
    .output()
    .expect("the binary runs");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let made: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let digest = made["value"]["domain"]["digest"].clone();
    assert!(digest.as_str().is_some(), "{made}");

    let out = timber(
        &home,
        &dir,
        &["init", "--key", key.to_str().unwrap(), "--json"],
    );
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let again: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(again["value"]["domain"]["digest"], digest, "{again}");
    assert_eq!(again["value"]["written"], serde_json::json!([]), "{again}");
    assert_eq!(entries(&home), 1);
    assert_eq!(
        stores(&home),
        ["ledger_local"],
        "init made a store of the drive TIMBER_DRIVE names"
    );
}

// Requirement: A command opens the ledger alone and waits its turn

#[test]
fn init_against_a_ledger_held_past_the_wait_is_unreadable_naming_ledger_local() {
    assert_eq!(WAIT, Duration::from_secs(30));
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let key = owner_key_files(scratch.path());
    let stand_in = StandIn::new();
    let holder = ledger(&home);
    assert_eq!(holder.entries().unwrap(), []);

    let started = Instant::now();
    let out = command(&home, &dir, &["init", "--key", key.to_str().unwrap()])
        .env("PATH", stand_in.path())
        .output()
        .expect("the binary runs");
    let waited = started.elapsed();
    assert_eq!(out.status.code(), Some(3), "{}", said(&out));
    assert!(said(&out).contains("ledger_local"), "{}", said(&out));
    assert!(waited >= WAIT, "init answered after {waited:?}");
    drop(holder);
    assert_eq!(entries(&home), 0, "init wrote the held ledger");
}

// Requirement: A host with no domain names the owner's key

#[test]
fn init_with_the_second_key_alone_outside_any_repository_is_refused_naming_key() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let key = owner_key_files(scratch.path());
    let out = timber(
        &home,
        &dir,
        &["init", "--second-key", key.to_str().unwrap()],
    );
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
