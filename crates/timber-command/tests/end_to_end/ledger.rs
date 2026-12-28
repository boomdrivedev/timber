//! `timber ledger stores` and a publish as the built binary, in a scratch
//! home whose folders are the test's own, on a host where `timber
//! init` never ran: the command is absent naming `timber init`, and the
//! publish, whose refusal it records in the drive's store, answers with no
//! head's warning; neither makes `ledger/host/`
//! (store-heads: A host with no trust domain writes no head; timber ledger
//! stores with no domain is absent). Every head written is the core's and
//! the profiles' unit tests', over the fakes and keys made in software.

use std::fs;
use std::path::Path;
use std::process::Output;

use tempfile::TempDir;

use crate::scratch::{Scratch, HOME_ENV};

/// The built binary run with `args` in `dir`, its home, configuration,
/// state, cache and data under `home`, git's own configuration sealed.
fn timber(home: &Path, dir: &Path, args: &[&str]) -> Output {
    command(home, dir, args).output().expect("the binary runs")
}

/// The command that [`timber`] runs.
fn command(home: &Path, dir: &Path, args: &[&str]) -> std::process::Command {
    let mut command = std::process::Command::new(crate::program::timber());
    command
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap_or(dir))
        .env_remove("TIMBER_DRIVE");
    for (name, folder) in HOME_ENV {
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

/// The folder of the store `ledger_local` in the home's data folder.
fn ledger_local(home: &Path) -> std::path::PathBuf {
    home.join("data/timber/ledger/host")
}

// Requirement: timber ledger stores with no domain is absent

#[test]
fn ledger_stores_on_a_host_with_no_domain_exits_4_naming_timber_init() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    for json in [false, true] {
        let args: &[&str] = if json {
            &["ledger", "stores", "--json"]
        } else {
            &["ledger", "stores"]
        };
        let out = timber(&home, &dir, args);
        assert_eq!(out.status.code(), Some(4), "{}", said(&out));
        assert!(said(&out).contains("timber init"), "{}", said(&out));
    }
    assert!(
        !ledger_local(&home).exists(),
        "timber ledger stores made ledger_local"
    );
}

// Requirement: A host with no ledger is told from an error

#[test]
fn the_entries_the_signing_key_and_a_given_head_exit_4_on_a_host_with_no_ledger() {
    let scratch = TempDir::new().unwrap();
    let (home, dir) = (
        scratch.path().join("home"),
        scratch.path().join("elsewhere"),
    );
    fs::create_dir_all(&dir).unwrap();
    let head = r#"{"store":"rollway","drive":"d1","size":1,"root":"AA==","checkpoint":""}"#;
    fs::write(dir.join("head.json"), head).unwrap();
    for args in [
        ["ledger", "entries", "--json"],
        ["keys", "signing", "--json"],
        ["ledger", "head", "--json"],
    ] {
        let given = fs::File::open(dir.join("head.json")).unwrap();
        let out = command(&home, &dir, &args).stdin(given).output().unwrap();
        assert_eq!(out.status.code(), Some(4), "{}", said(&out));
        let answer: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(answer["version"], 1, "{answer}");
        assert_eq!(answer["answer"], "absent", "{answer}");
        assert!(said(&out).contains("timber init"), "{}", said(&out));
    }
    assert!(!ledger_local(&home).exists(), "a question made a ledger");
}

// Requirement: A host with no trust domain writes no head

#[test]
fn a_publish_on_a_host_with_no_domain_warns_of_no_head_and_makes_no_ledger() {
    let scratch = Scratch::new();
    scratch.named("acme/app");
    let repo = &scratch.repo;
    repo.git(&["checkout", "-q", "-b", "feature"]);
    repo.write("crates/lib/src/lib.rs", "// a feature not landed\n");
    let unlanded = repo.commit("feat: not landed");
    let home = TempDir::new().unwrap();
    let out = timber(home.path(), &repo.path, &["publish", &unlanded]);
    let words = said(&out);
    assert_ne!(out.status.code(), Some(0), "{words}");
    assert!(!words.contains("warning:"), "{words}");
    assert!(
        home.path()
            .join("state/timber/stores/timber_local")
            .exists(),
        "the publish recorded nothing in the drive's store: {words}"
    );
    assert!(
        !ledger_local(home.path()).exists(),
        "a publish on a host with no domain made ledger_local: {words}"
    );
}
