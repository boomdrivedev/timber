//! `timber init` as the built binary, in a scratch home whose state
//! folder is the test's own, on throwaway plain SSH keys that each test
//! makes with `ssh-keygen` and that sign with no touch
//! (no-gate-task-signs-with-a-persons-key). A domain is made in a checkout,
//! which the run leaves as it was; with two keys; and again with
//! `TIMBER_DRIVE` naming a drive, which the ledger `ledger_local` does not
//! follow. A host with no domain and no `--key`, and a key of a type that
//! signs no person's act, are each refused before any key signs, in a
//! folder that is no repository, and the ledger holds no entry
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
//! timbers-key-store-decides-which-key-signs). A ledger that the test holds
//! past the wait leaves the run unreadable. The rest is the core's and the
//! command's unit tests', over keys made in software. Needs ssh-keygen, so
//! it is in the tools layer.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use tempfile::TempDir;
use timber_command::profiles::domain::{LocalLedger, WAIT};
use timber_seams::domain::{KeyEvent, Ledger};

/// A P-256 public key that is no security key's, a type that signs no
/// person's act.
const P256: &str = "ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBDL5xYb2d6zw0ghoTkKIDNTAkGEjZUWzeVDD5WtIRSDInRrck13jDr1H6a1sroRRX6FaoUn4lfRv9NcvLcS8a1Q= owner@laptop\n";

/// The built binary run with `args` in `dir`, a folder that is no
/// repository, its home, configuration, state, cache and data under
/// `home`, `TIMBER_DRIVE` naming a drive, and the pinned `ssh-keygen` first
/// on its `PATH`.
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
        .env("TIMBER_DRIVE", "d1")
        .env("PATH", path());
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

/// `PATH` with the pinned `ssh-keygen`'s folder first.
fn path() -> OsString {
    let program = crate::scratch::ssh_keygen();
    let mut folders: Vec<PathBuf> = program
        .parent()
        .map(Path::to_path_buf)
        .into_iter()
        .collect();
    folders.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    std::env::join_paths(folders).unwrap()
}

/// A throwaway plain SSH key that `ssh-keygen` makes at `name` in `folder`,
/// with no passphrase: the private half's path, its public half beside it.
fn made_key(folder: &Path, name: &str) -> PathBuf {
    let file = folder.join(name);
    let made = Command::new(crate::scratch::ssh_keygen())
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "a test's own", "-f"])
        .arg(&file)
        .output()
        .expect("ssh-keygen runs");
    assert!(made.status.success(), "{}", said(&made));
    file
}

/// This computer's own key, a file that the home's `[signing]` names, signing
/// as `delta`. Each test here names one: with none, the binary would keep a key
/// in the key store of the computer that runs the test.
fn computers_key(home: &Path) -> PathBuf {
    let key = home.join("keys/delta");
    fs::create_dir_all(key.parent().unwrap()).unwrap();
    let made = Command::new(crate::scratch::ssh_keygen())
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "delta", "-f"])
        .arg(&key)
        .output()
        .expect("ssh-keygen runs");
    assert!(made.status.success(), "{}", said(&made));
    let settings = home.join("config/timber/config.toml");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    fs::write(
        settings,
        format!("[signing]\nsigner = \"delta\"\nkey = {key:?}\n"),
    )
    .unwrap();
    key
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
    // A commit starts git's own upkeep, which goes on after it and holds a
    // lock among the objects: the folder is compared whole, so git does none.
    for (setting, value) in [("maintenance.auto", "false"), ("gc.auto", "0")] {
        crate::scratch::git(&checkout, &["config", setting, value]);
    }
    fs::write(
        checkout.join(crate::scratch::POLICY_FILE),
        "[cache]\nexpire_after = \"7d\"\n",
    )
    .unwrap();
    crate::scratch::git(&checkout, &["add", "-A"]);
    crate::scratch::git(&checkout, &["commit", "-q", "-m", "chore: the policy"]);
    let before = snapshot(&checkout);
    let key = made_key(scratch.path(), "id_ed25519");
    let own = computers_key(&home);
    let own_bytes = fs::read(&own).unwrap();

    let out = timber(&home, &checkout, &["init", "--key", key.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let held = ledger(&home).entries().unwrap();
    assert_eq!(held.len(), 2);
    let KeyEvent::MachineRegistered {
        machine, key: line, ..
    } = &held[1].event
    else {
        panic!("the second entry is {:?}", held[1].event);
    };
    let public = fs::read_to_string(weir_sign::public_key_path(&own)).unwrap();
    assert_eq!(public, format!("{line} {machine}\n"));
    assert_eq!(machine, "delta");
    assert_eq!(fs::read(&own).unwrap(), own_bytes, "init replaced the key");
    let KeyEvent::First { key: held_key, .. } = &held[0].event else {
        panic!("the first entry is {:?}", held[0].event);
    };
    let public = fs::read_to_string(weir_sign::public_key_path(&key)).unwrap();
    assert!(public.starts_with(held_key.as_str()), "{held_key}");
    assert!(said(&out).contains("signs with no touch"), "{}", said(&out));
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

// Requirement: timber init registers the owner's second key

/// Two plain keys own the domain, and `timber keys` lists both as the
/// owner's, each by the entry that registered it.
#[test]
fn init_with_two_plain_keys_makes_a_domain_whose_owner_holds_both() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let (one, two) = (
        made_key(scratch.path(), "one"),
        made_key(scratch.path(), "two"),
    );
    let (one, two) = (one.to_str().unwrap(), two.to_str().unwrap());
    computers_key(&home);
    let out = timber(&home, &dir, &["init", "--key", one, "--second-key", two]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(!said(&out).contains("warning"), "{}", said(&out));

    let out = timber(&home, &dir, &["keys", "--json"]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let listed: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let domain = &listed["value"]["domain"];
    let owner = &domain["principals"][0];
    assert_eq!(owner["kind"], "owner", "{listed}");
    let registered: Vec<_> = owner["keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|key| key["registered"].as_u64())
        .collect();
    assert_eq!(registered, [Some(1), Some(3)], "{listed}");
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
    let key = made_key(scratch.path(), "id_ed25519");
    computers_key(&home);

    let out = timber(
        &home,
        &dir,
        &["init", "--key", key.to_str().unwrap(), "--json"],
    );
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
    assert_eq!(entries(&home), 2);
    assert_eq!(
        stores(&home),
        ["ledger_local"],
        "init made a store of the drive TIMBER_DRIVE names"
    );
}

// Requirement: timber init makes no second ledger

#[test]
fn init_where_the_ledger_is_gone_makes_no_second_one() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let key = made_key(scratch.path(), "id_ed25519");
    computers_key(&home);
    let init = ["init", "--key", key.to_str().unwrap()];
    let out = timber(&home, &dir, &init);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let store = ledger(&home).folder().unwrap();
    fs::remove_dir_all(&store).unwrap();
    let out = timber(&home, &dir, &init);
    assert_eq!(out.status.code(), Some(3), "{}", said(&out));
    assert!(said(&out).contains("ledger/host"), "{}", said(&out));
    assert!(!said(&out).contains("no touch"), "{}", said(&out));
    assert!(!store.exists(), "init made a second ledger");
}

// Requirement: timber init begins a new ledger once the old one's folder is away

/// With the old ledger's folder moved away, `--second-key` alone is refused
/// and makes nothing, and `--key` makes a new domain, says that the old one is
/// gone, and says it once.
#[test]
fn init_begins_a_new_ledger_once_the_old_ones_folder_is_away_and_says_so_once() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let (one, two) = (
        made_key(scratch.path(), "one"),
        made_key(scratch.path(), "two"),
    );
    let (one, two) = (one.to_str().unwrap(), two.to_str().unwrap());
    computers_key(&home);
    let out = timber(&home, &dir, &["init", "--key", one]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let old = ledger(&home).entries().unwrap();
    assert_eq!(old.len(), 2);
    let folder = home.join("data/timber/ledger/host");
    fs::rename(&folder, scratch.path().join("away")).unwrap();

    let out = timber(&home, &dir, &["init", "--second-key", two]);
    assert_eq!(out.status.code(), Some(3), "{}", said(&out));
    assert!(
        said(&out).contains("entries 1 to 2 are missing"),
        "{}",
        said(&out)
    );
    assert!(!said(&out).contains("no touch"), "{}", said(&out));
    assert!(!folder.exists(), "init made a ledger with no --key");

    let gone = "old ledger of keys, of 2 entries, is gone";
    let out = timber(&home, &dir, &["init", "--key", two]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let error = String::from_utf8_lossy(&out.stderr);
    assert_eq!(error.matches(gone).count(), 1, "{error}");
    assert!(error.contains(old[0].leaf.as_str()), "{error}");
    let new = ledger(&home).entries().unwrap();
    assert_eq!(new.len(), 2);
    assert_ne!(new[0].leaf, old[0].leaf);
    let kept = fs::read(home.join("state/timber/ledger/host/last-head.json")).unwrap();
    let kept: serde_json::Value = serde_json::from_slice(&kept).unwrap();
    assert_eq!(kept["domain"], new[0].leaf.as_str(), "{kept}");

    let out = timber(&home, &dir, &["init", "--key", two]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(!said(&out).contains(gone), "{}", said(&out));
    assert_eq!(ledger(&home).entries().unwrap(), new);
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
    let key = made_key(scratch.path(), "id_ed25519");
    computers_key(&home);
    let holder = ledger(&home);
    // A store that is not there is not held by a read of it.
    fs::create_dir_all(holder.folder().unwrap()).unwrap();
    assert_eq!(holder.entries().unwrap(), []);

    let started = Instant::now();
    let out = timber(&home, &dir, &["init", "--key", key.to_str().unwrap()]);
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
    let key = made_key(scratch.path(), "id_ed25519");
    computers_key(&home);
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

// Requirement: An owner's key is a security key or a plain SSH key

#[test]
fn init_with_a_key_of_another_type_is_refused_naming_its_type_and_writes_no_entry() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let key = scratch.path().join("id_ecdsa");
    fs::write(weir_sign::public_key_path(&key), P256).unwrap();
    computers_key(&home);
    let out = timber(
        &home,
        &dir,
        &["init", "--key", key.to_str().unwrap(), "--json"],
    );
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(document["error"]["kind"], "refused", "{document}");
    let words = document["error"]["said"].as_str().unwrap_or_default();
    assert!(
        words.contains("a key of type ecdsa-sha2-nistp256"),
        "{words}"
    );
    assert!(words.contains(key.to_str().unwrap()), "{words}");
    assert_eq!(entries(&home), 0);
}
